/* This file is part of DarkFi (https://dark.fi)
 *
 * Copyright (C) 2020-2026 Dyne.org foundation
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as
 * published by the Free Software Foundation, either version 3 of the
 * License, or (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

//! P2P protocol handlers for the Event Graph.
//!
//! Each peer connection spawns a [`ProtocolEventGraph`] instance that
//! manages message subscriptions and handles incoming events, sync
//! requests, and bidirectional range queries.

use std::{
    collections::{BTreeMap, HashSet, VecDeque},
    str::FromStr,
    sync::{
        atomic::{AtomicUsize, Ordering::SeqCst},
        Arc,
    },
};

use darkfi_sdk::{crypto::poseidon_hash, pasta::pallas};
use darkfi_serial::{
    async_trait, deserialize_async_partial, serialize_async, FutAsyncWriteExt, SerialDecodable,
    SerialEncodable,
};
use smol::Executor;
use tracing::{debug, error, warn};

use super::{
    event::Header,
    filter_requested_event_rep,
    rln::{self, prepare_slash_proof_request, sss_recover, RLNNode, RlnProver, SlashBlob},
    Event, EventGraphPtr, LayerUTips, NULL_ID, NULL_PARENTS, N_EVENT_PARENTS,
};
use crate::{
    impl_p2p_message,
    net::{
        metering::MeteringConfiguration, ChannelPtr, Message, MessageSubscription, ProtocolBase,
        ProtocolBasePtr, ProtocolJobsManager, ProtocolJobsManagerPtr,
    },
    system::msleep,
    util::time::NanoTimestamp,
    Error, Result,
};

/// After this many malicious-looking messages from a single peer, we
/// drop the connection.
const MALICIOUS_THRESHOLD: usize = 5;

/// If a peer sends more than this many unique events within
/// [`WINDOW_EXPIRY_TIME`], we ban them.
const WINDOW_MAXSIZE: usize = 200;

/// Rolling window length for the flood-detection counter.
const WINDOW_EXPIRY_TIME: NanoTimestamp = NanoTimestamp::from_secs(60);

/// Rolling window length for the outbound broadcast rate limiter.
const RATELIMIT_EXPIRY_TIME: NanoTimestamp = NanoTimestamp::from_secs(10);
/// Rate limiter activates above this many broadcasts in the window.
const RATELIMIT_MIN_COUNT: usize = 6;
/// Reference point for computing sleep time: when count = this value...
const RATELIMIT_SAMPLE_IDX: usize = 10;
/// Sleep this many milliseconds before broadcasting.
const RATELIMIT_SAMPLE_SLEEP: usize = 1000;

/// Maximum number of recursive round-trips when fetching missing
/// parent events from a peer during `handle_event_put`.
///
/// # Why this limit exists
///
/// When we receive a new event whose parents we don't have, we ask
/// the sender for them. Those parents may themselves reference unknown
/// grandparents, so we ask again, and so on. A malicious peer can exploit
/// this by fabricating an arbitrarily deep chain, forcing us into an
/// unbounded loop of network requests.
///
/// # What happens when the limit is hit
///
/// The event (and its unresolvable ancestry) is dropped, and the
/// peer's malicious counter is incremented. This is safe because:
///
/// * **Legitimate DAGs** rarely reach this depth. With 5 parents
///   per event and concurrent users, cross-references keep the
///   effective depth well below 1000.
/// * **The header-sync path** (`dag_sync`) is unaffected - it
///   fetches all headers in bulk by layer, with no recursion.
///   A node that's 1000+ layers behind should be using `dag_sync`
///   rather than relying on `EventPut` catch-up.
/// * **After a full sync**, subsequent `EventPut` events will
///   typically reference parents that are already known, so the
///   depth stays near 1.
const MAX_PARENT_FETCH_DEPTH: usize = 1000;

/// Capacity of the bounded broadcast channel. When the channel is
/// full, new relay events are dropped rather than blocking the
/// event processing loop - this provides backpressure and prevents
/// unbounded memory growth under sustained load.
const BROADCASTER_CAPACITY: usize = 256;

/// Maximum event bodies a peer may request in one `EventReq`.
pub const MAX_EVENT_REQ_IDS: usize = 128;
/// Maximum event bodies accepted in one `EventRep`.
pub const MAX_EVENT_REP_EVENTS: usize = MAX_EVENT_REQ_IDS;
/// Maximum tips a peer may include in one `HeaderReq`.
pub const MAX_HEADER_REQ_TIPS: usize = 1024;
/// Maximum headers returned in one `HeaderRep`.
pub const MAX_HEADER_REP_HEADERS: usize = 4096;
/// Maximum tips returned in one `TipRep`.
pub const MAX_TIP_REP_TIPS: usize = 1024;
/// Maximum events served for one paginated range request.
pub const MAX_RANGE_PAGE_SIZE: usize = 100;

// Metering: raw-count (score 1) over a 10s window. Over threshold the queue
// sleeps `(total - threshold) * sleep_step` ms; inbound sleeps in the handler,
// outbound sleeps 2x before send. Sum of thresholds is the global drop limit.
const METER_GOSSIP: MeteringConfiguration = MeteringConfiguration {
    threshold: 100,
    sleep_step: 100,
    expiry_time: NanoTimestamp::from_secs(10),
};
const METER_RARE: MeteringConfiguration = MeteringConfiguration {
    threshold: 10,
    sleep_step: 500,
    expiry_time: NanoTimestamp::from_secs(10),
};
const METER_SYNC_BULK: MeteringConfiguration = MeteringConfiguration {
    threshold: 600,
    sleep_step: 25,
    expiry_time: NanoTimestamp::from_secs(10),
};
const METER_SYNC_PAGE: MeteringConfiguration = MeteringConfiguration {
    threshold: 60,
    sleep_step: 150,
    expiry_time: NanoTimestamp::from_secs(10),
};
const METER_RANGE: MeteringConfiguration = MeteringConfiguration {
    threshold: 100,
    sleep_step: 150,
    expiry_time: NanoTimestamp::from_secs(10),
};

// Wire caps (enforced before deserialization). Derived from the protocol
// maxima above so compliant messages pass; content/proof ceilings are the
// tunable assumptions.
pub const EVENT_CONTENT_MAX_BYTES: u64 = 256 * 1024; // app payload ceiling (e.g. TaU snapshots)
const RLN_PROOF_MAX_BYTES: u64 = 8192; // halo2 Proof bytes ceiling (raise if circuits grow)
const RLN_BLOB_MAX_BYTES: u64 = 3 + RLN_PROOF_MAX_BYTES + 32 + 32 + 8 + 32; // varint+proof+y+nullifier+limit+root
const HEADER_BYTES: u64 = 8 + (N_EVENT_PARENTS as u64 * 32) + 8 + 32; // ts + parents + layer + hash
const EVENT_MAX_BYTES: u64 = HEADER_BYTES + 5 + EVENT_CONTENT_MAX_BYTES; // header + content-len + content
const TIPS_MAX_BYTES: u64 = 3 + ((8 + 3 + 32) * MAX_TIP_REP_TIPS as u64); // worst-case: 1 tip/layer
const DAG_NAME_MAX_BYTES: u64 = 1 + 64;

pub(crate) fn count_layer_tips(tips: &LayerUTips) -> usize {
    tips.values().map(HashSet::len).sum()
}

pub(crate) fn cap_layer_tips(tips: &LayerUTips, limit: usize) -> LayerUTips {
    let mut out = BTreeMap::new();
    let mut remaining = limit;

    for (layer, hashes) in tips {
        if remaining == 0 {
            break
        }

        let mut sorted: Vec<_> = hashes.iter().copied().collect();
        sorted.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
        let take = sorted.len().min(remaining);
        if take > 0 {
            out.insert(*layer, sorted.into_iter().take(take).collect());
            remaining -= take;
        }
    }

    out
}

/// Match one parent-fetch response against the exact request and update the
/// outstanding frontier only if the response resolves at least one missing ID.
pub(crate) fn filter_parent_event_rep(
    requested: &[blake3::Hash],
    missing: &mut HashSet<blake3::Hash>,
    known: &mut HashSet<blake3::Hash>,
    events: Vec<Event>,
    blobs: Vec<Vec<u8>>,
) -> Result<Vec<(Event, Vec<u8>)>> {
    let (matched_events, matched_blobs, _) = filter_requested_event_rep(requested, events, blobs)?;
    let resolves_missing = matched_events.iter().any(|event| {
        let id = event.id();
        missing.contains(&id) && !known.contains(&id)
    });
    if !resolves_missing {
        return Err(Error::DagSyncFailed)
    }

    let mut resolved = Vec::with_capacity(matched_events.len());
    for (event, blob) in matched_events.into_iter().zip(matched_blobs) {
        let id = event.id();
        if missing.remove(&id) && known.insert(id) {
            resolved.push((event, blob));
        }
    }

    if resolved.is_empty() {
        return Err(Error::DagSyncFailed)
    }

    Ok(resolved)
}

struct MovingWindow {
    times: VecDeque<NanoTimestamp>,
    expiry_time: NanoTimestamp,
}

impl MovingWindow {
    fn new(expiry: NanoTimestamp) -> Self {
        Self { times: VecDeque::new(), expiry_time: expiry }
    }

    fn clean(&mut self) {
        while let Some(ts) = self.times.front() {
            match ts.elapsed() {
                Ok(elapsed) if elapsed >= self.expiry_time => {
                    self.times.pop_front();
                }
                Err(_) => {
                    self.times.pop_front();
                } // future timestamp - remove
                _ => break,
            }
        }
    }

    fn ticktock(&mut self) {
        self.clean();
        self.times.push_back(NanoTimestamp::current_time());
    }

    fn count(&self) -> usize {
        self.times.len()
    }
}

/// Broadcast a new event (header + content + optional RLN blob).
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct EventPut(pub Event, pub Vec<u8>);
impl_p2p_message!(
    EventPut,
    "EventGraph::EventPut",
    EVENT_MAX_BYTES + RLN_BLOB_MAX_BYTES,
    1,
    METER_GOSSIP
);

/// Broadcast a static-DAG event (RLN registration / slashing).
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct StaticPut(pub Event, pub Vec<u8>);
impl_p2p_message!(
    StaticPut,
    "EventGraph::StaticPut",
    EVENT_MAX_BYTES + RLN_BLOB_MAX_BYTES,
    1,
    METER_RARE
);

/// Request full events by their IDs.
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct EventReq(pub Vec<blake3::Hash>);
impl_p2p_message!(
    EventReq,
    "EventGraph::EventReq",
    1 + (32 * MAX_EVENT_REQ_IDS as u64),
    1,
    METER_SYNC_BULK
);

/// Reply with full events, plus optional aligned blobs.
///
/// `events` and `blobs` are aligned by index: `blobs[i]` is the
/// original RLN blob for `events[i]`. For non-genesis events,
/// peers MUST supply a non-empty blob - the recipient's
/// `dag_insert_with_blobs` rejects events without one. An empty
/// blob is acceptable only for genesis-shaped events.
///
/// `blobs.len() != events.len()` is wire-compatible: missing
/// trailing entries are treated as empty, which on non-genesis
/// events means rejection.
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct EventRep(pub Vec<Event>, pub Vec<Vec<u8>>);
impl_p2p_message!(
    EventRep,
    "EventGraph::EventRep",
    1 + (EVENT_MAX_BYTES * MAX_EVENT_REP_EVENTS as u64) +
        1 +
        (RLN_BLOB_MAX_BYTES * MAX_EVENT_REP_EVENTS as u64),
    1,
    METER_SYNC_BULK
);

/// Broadcast a single header (unused in current flow, reserved).
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct HeaderPut(pub Header);
impl_p2p_message!(HeaderPut, "EventGraph::HeaderPut", HEADER_BYTES, 1, METER_GOSSIP);

/// Request headers that the peer has but we don't, given our tips.
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct HeaderReq(pub String, pub LayerUTips);
impl_p2p_message!(
    HeaderReq,
    "EventGraph::HeaderReq",
    DAG_NAME_MAX_BYTES + TIPS_MAX_BYTES,
    1,
    METER_SYNC_PAGE
);

/// Reply with headers.
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct HeaderRep(pub Vec<Header>);
impl_p2p_message!(
    HeaderRep,
    "EventGraph::HeaderRep",
    3 + (HEADER_BYTES * MAX_HEADER_REP_HEADERS as u64),
    1,
    METER_SYNC_PAGE
);

/// Request a peer's current unreferenced tips for a DAG.
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct TipReq(pub String);
impl_p2p_message!(TipReq, "EventGraph::TipReq", DAG_NAME_MAX_BYTES, 1, METER_SYNC_PAGE);

/// Reply with unreferenced tips.
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct TipRep(pub LayerUTips);
impl_p2p_message!(TipRep, "EventGraph::TipRep", TIPS_MAX_BYTES, 1, METER_SYNC_PAGE);

/// Pagination direction for [`RangeReq`].
#[derive(Clone, Debug, SerialEncodable, SerialDecodable)]
pub enum SyncDirection {
    /// Ascending timestamps (older -> newer).
    /// Used for catching up from a known position.
    Forward,
    /// Descending timestamps (newer -> older).
    /// Used for loading the latest messages first and scrolling backward.
    Backward,
}

/// Exclusive cursor for bidirectional range pagination.
///
/// The event ID makes pagination stable when several events share the same
/// millisecond timestamp and a page cuts through that timestamp bucket.
#[derive(Clone, Copy, Debug, SerialEncodable, SerialDecodable)]
pub struct RangeCursor {
    /// Event timestamp in milliseconds.
    pub timestamp: u64,
    /// Event ID within the timestamp bucket.
    pub event_id: blake3::Hash,
}

impl RangeCursor {
    /// Cursor for loading from the newest event backwards.
    pub fn newest() -> Self {
        Self { timestamp: u64::MAX, event_id: blake3::Hash::from_bytes([0; 32]) }
    }

    /// Cursor for loading from the oldest event forwards.
    pub fn oldest() -> Self {
        Self { timestamp: 0, event_id: blake3::Hash::from_bytes([0; 32]) }
    }
}

/// Bidirectional content pagination request.
///
/// The responder uses its [`crate::event_graph::TimeIndex`] to serve events after the exclusive
/// cursor in the requested direction, up to `limit` events. This is the
/// primary message for lazy content fetching - the requester already has
/// headers (DAG structure) and wants bodies.
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct RangeReq {
    /// Which DAG to query (genesis timestamp as string).
    pub dag_name: String,
    /// Exclusive pagination cursor.
    pub cursor: RangeCursor,
    /// Which direction to paginate.
    pub direction: SyncDirection,
    /// Maximum number of events to return.
    pub limit: u32,
}
impl_p2p_message!(
    RangeReq,
    "EventGraph::RangeReq",
    DAG_NAME_MAX_BYTES + 40 + 8 + 4,
    1,
    METER_RANGE
);

/// Reply to a [`RangeReq`] with events and aligned RLN blobs.
///
/// `events` and `blobs` follow the same alignment rule as [`EventRep`]:
/// `blobs[i]` is the original RLN blob for `events[i]`. Non-genesis
/// events must carry a non-empty blob so the requester can re-verify
/// lazy-loaded content before inserting it. `next_cursor` is the exclusive
/// cursor for the next page; `exhausted` means this peer had no more indexed
/// events in the requested direction.
#[derive(Clone, SerialEncodable, SerialDecodable)]
pub struct RangeRep(pub Vec<Event>, pub Vec<Vec<u8>>, pub RangeCursor, pub bool);
impl_p2p_message!(
    RangeRep,
    "EventGraph::RangeRep",
    1 + (EVENT_MAX_BYTES * MAX_RANGE_PAGE_SIZE as u64) +
        1 +
        (RLN_BLOB_MAX_BYTES * MAX_RANGE_PAGE_SIZE as u64) +
        40 +
        1,
    1,
    METER_RANGE
);

/// Per-connection protocol handler for the Event Graph.
///
/// One instance is created for each peer connection. It subscribes
/// to all Event Graph P2P message types and spawns async tasks for:
///
/// * `handle_event_put` - real-time ingestion of new events,
///   including RLN proof verification and recursive parent fetching
///   (bounded by `MAX_PARENT_FETCH_DEPTH`).
/// * `handle_static_put` - RLN registration and slashing events.
/// * `handle_event_req` - serving event content to peers (only
///   for IDs we've previously broadcast, to prevent DAG enumeration).
/// * `handle_header_req` - serving headers the peer is missing.
/// * `handle_tip_req` - serving our unreferenced tips.
/// * `handle_range_req` - serving bidirectional paginated content
///   (the primary mechanism for lazy content fetching).
/// * `broadcast_rate_limiter` - rate-limiting outbound event
///   relay through a bounded channel with adaptive sleep.
///
/// RLN share metadata is **not** stored on this struct - it lives on
/// [`crate::event_graph::EventGraph::rln_state`] so that duplicate/reuse detection works
/// across all peer connections, not just the one that relayed a
/// particular event.
pub struct ProtocolEventGraph {
    channel: ChannelPtr,
    event_graph: EventGraphPtr,
    ev_put_sub: MessageSubscription<EventPut>,
    st_put_sub: MessageSubscription<StaticPut>,
    ev_req_sub: MessageSubscription<EventReq>,
    ev_rep_sub: MessageSubscription<EventRep>,
    _hdr_put_sub: MessageSubscription<HeaderPut>,
    hdr_req_sub: MessageSubscription<HeaderReq>,
    _hdr_rep_sub: MessageSubscription<HeaderRep>,
    tip_req_sub: MessageSubscription<TipReq>,
    _tip_rep_sub: MessageSubscription<TipRep>,
    range_req_sub: MessageSubscription<RangeReq>,
    _range_rep_sub: MessageSubscription<RangeRep>,
    malicious_count: AtomicUsize,
    jobsman: ProtocolJobsManagerPtr,
    broadcaster_push: smol::channel::Sender<EventPut>,
    broadcaster_pull: smol::channel::Receiver<EventPut>,
}

#[async_trait]
impl ProtocolBase for ProtocolEventGraph {
    async fn start(self: Arc<Self>, ex: Arc<Executor<'_>>) -> Result<()> {
        self.jobsman.clone().start(ex.clone()).await?;
        self.jobsman.clone().spawn(self.clone().handle_event_put(), ex.clone()).await;
        self.jobsman.clone().spawn(self.clone().handle_static_put(), ex.clone()).await;
        self.jobsman.clone().spawn(self.clone().handle_event_req(), ex.clone()).await;
        self.jobsman.clone().spawn(self.clone().handle_header_req(), ex.clone()).await;
        self.jobsman.clone().spawn(self.clone().handle_tip_req(), ex.clone()).await;
        self.jobsman.clone().spawn(self.clone().handle_range_req(), ex.clone()).await;
        self.jobsman.clone().spawn(self.clone().broadcast_rate_limiter(), ex.clone()).await;
        Ok(())
    }

    fn name(&self) -> &'static str {
        "ProtocolEventGraph"
    }
}

impl ProtocolEventGraph {
    /// Register message dispatchers and subscribe to all channels.
    pub async fn init(eg: EventGraphPtr, channel: ChannelPtr) -> Result<ProtocolBasePtr> {
        let msg_subsystem = channel.message_subsystem();
        msg_subsystem.add_dispatch::<EventPut>().await;
        msg_subsystem.add_dispatch::<StaticPut>().await;
        msg_subsystem.add_dispatch::<EventReq>().await;
        msg_subsystem.add_dispatch::<EventRep>().await;
        msg_subsystem.add_dispatch::<HeaderPut>().await;
        msg_subsystem.add_dispatch::<HeaderReq>().await;
        msg_subsystem.add_dispatch::<HeaderRep>().await;
        msg_subsystem.add_dispatch::<TipReq>().await;
        msg_subsystem.add_dispatch::<TipRep>().await;
        msg_subsystem.add_dispatch::<RangeReq>().await;
        msg_subsystem.add_dispatch::<RangeRep>().await;

        let (push, pull) = smol::channel::bounded(BROADCASTER_CAPACITY);

        Ok(Arc::new(Self {
            channel: channel.clone(),
            event_graph: eg,
            ev_put_sub: channel.subscribe_msg().await?,
            st_put_sub: channel.subscribe_msg().await?,
            ev_req_sub: channel.subscribe_msg().await?,
            ev_rep_sub: channel.subscribe_msg().await?,
            _hdr_put_sub: channel.subscribe_msg().await?,
            hdr_req_sub: channel.subscribe_msg().await?,
            _hdr_rep_sub: channel.subscribe_msg().await?,
            tip_req_sub: channel.subscribe_msg().await?,
            _tip_rep_sub: channel.subscribe_msg().await?,
            range_req_sub: channel.subscribe_msg().await?,
            _range_rep_sub: channel.subscribe_msg().await?,
            malicious_count: AtomicUsize::new(0),
            jobsman: ProtocolJobsManager::new("ProtocolEventGraph", channel),
            broadcaster_push: push,
            broadcaster_pull: pull,
        }))
    }

    /// Increment the malicious counter; drop peer if threshold reached.
    async fn strike(self: Arc<Self>) -> Result<()> {
        let n = self.malicious_count.fetch_add(1, SeqCst);
        if n + 1 >= MALICIOUS_THRESHOLD {
            error!(
                target: "event_graph::protocol",
                "[EVENTGRAPH] Peer {} reached malicious threshold",
                self.channel.display_address(),
            );
            self.channel.stop().await;
            return Err(Error::ChannelStopped)
        }

        warn!(
            target: "event_graph::protocol",
            "[EVENTGRAPH] Peer {} sent malicious data ({}/{})",
            self.channel.display_address(), n + 1, MALICIOUS_THRESHOLD,
        );

        Ok(())
    }

    async fn handle_event_put(self: Arc<Self>) -> Result<()> {
        let mut bantimes = MovingWindow::new(WINDOW_EXPIRY_TIME);

        loop {
            let (event, mut blob) = match self.ev_put_sub.receive().await {
                Ok(v) => (v.0.clone(), v.1.clone()),
                Err(_) => continue,
            };
            if !self.event_graph.rln_enabled() {
                blob.clear();
            }

            if !self.event_graph.is_synced() {
                continue
            }

            _ = self.ev_rep_sub.clean().await;

            // Extract genesis info and immediately release the lock.
            let genesis_ts = self.event_graph.current_genesis.read().await.header.timestamp;
            let dag_name = genesis_ts.to_string();
            let eid = event.id();

            // Already known means the body is present. A header-only sync can
            // populate `header_tree` without `main_tree`; a later live EventPut
            // must still be allowed to deliver the body and blob.
            {
                let store = self.event_graph.dag_store.read().await;
                if let Some(slot) = store.get_slot(&genesis_ts) {
                    if slot.main_tree.contains_key(eid.as_bytes()).unwrap_or(false) {
                        continue
                    }
                }
            }

            // Flood protection.
            bantimes.ticktock();
            if bantimes.count() > WINDOW_MAXSIZE {
                self.channel.ban().await;
                return Err(Error::MaliciousFlood)
            }

            // Reject events from before the current rotation period.
            if event.header.timestamp < genesis_ts {
                continue
            }

            // Cheap structural validation happens before RLN proof verification
            // so malformed content, timestamps, or parent sets cannot force
            // expensive proof work or mutate RLN metadata.
            if !event.validate_new() ||
                (event.content().len() as u64) > self.event_graph.config.event_content_max_bytes
            {
                self.clone().strike().await?;
                continue
            }

            // RLN: every non-genesis event MUST carry a signal proof when RLN
            // is enabled. With RLN disabled, blobs are ignored and events are
            // admitted based on DAG structure only.
            if self.event_graph.rln_enabled() {
                if event.header.parents != NULL_PARENTS {
                    if blob.is_empty() {
                        self.clone().strike().await?;
                        continue
                    }
                } else if !blob.is_empty() {
                    self.clone().strike().await?;
                    continue
                }
            }

            // Fetch missing parents (depth-bounded)
            // See MAX_PARENT_FETCH_DEPTH doc for why this is bounded.
            let mut missing = HashSet::new();
            {
                let store = self.event_graph.dag_store.read().await;
                if let Some(slot) = store.get_slot(&genesis_ts) {
                    for pid in event.header.parents.iter() {
                        if *pid != NULL_ID &&
                            !slot.header_tree.contains_key(pid.as_bytes()).unwrap_or(true)
                        {
                            missing.insert(*pid);
                        }
                    }
                }
            }

            if !missing.is_empty() &&
                !self.clone().fetch_parents(&mut missing, &dag_name, genesis_ts).await
            {
                // Depth exceeded or peer misbehaved
                continue
            }

            let structurally_valid = {
                let store = self.event_graph.dag_store.read().await;
                match store.get_slot(&genesis_ts) {
                    Some(slot) => match event
                        .dag_validate(&slot.header_tree, &self.event_graph.config, genesis_ts)
                        .await
                    {
                        Ok(valid) => valid,
                        Err(e) => {
                            error!(
                                target: "event_graph::protocol",
                                "[EVENTGRAPH] Failed validating event {} before RLN verification: {e}",
                                event.id(),
                            );
                            false
                        }
                    },
                    None => false,
                }
            };
            if !structurally_valid {
                self.clone().strike().await?;
                continue
            }

            if self.event_graph.rln_enabled() &&
                event.header.parents != NULL_PARENTS &&
                self.verify_rln_signal(&event, &blob).await
            {
                continue
            }

            // Commit the already-verified signal without re-running RLN proof
            // verification. `verify_rln_signal` above recorded the share, so
            // the post-verification helper stores the blob, inserts the header,
            // and then inserts the event body without calling the verifier a
            // second time.
            if self.event_graph.insert_verified_signal(&event, &blob, &dag_name).await.is_err() {
                self.clone().strike().await?;
                continue
            }

            // Relay to other peers (bounded - drops if channel full)
            let _ = self.broadcaster_push.try_send(EventPut(event, blob));
        }
    }

    /// Recursively fetch missing parent events, up to
    /// [`MAX_PARENT_FETCH_DEPTH`] rounds.
    /// Returns `true` on success.
    async fn fetch_parents(
        self: Arc<Self>,
        missing: &mut HashSet<blake3::Hash>,
        dag_name: &str,
        dag_ts: u64,
    ) -> bool {
        // received[layer] = Vec<(event, blob)> - keeping events
        // paired with their blobs through the layer ordering so we
        // can re-verify proofs at insert time. Non-genesis parents
        // without blobs are rejected by dag_insert_with_blobs.
        let mut received: BTreeMap<u64, Vec<(Event, Vec<u8>)>> = BTreeMap::new();
        let mut known = HashSet::new();
        let mut depth = 0usize;

        while !missing.is_empty() {
            depth += 1;
            if depth > MAX_PARENT_FETCH_DEPTH {
                error!(
                    target: "event_graph::protocol",
                    "[EVENTGRAPH] Parent fetch depth exceeded ({})",
                    MAX_PARENT_FETCH_DEPTH,
                );
                let _ = self.clone().strike().await;
                return false
            }

            let requested: Vec<_> = missing.iter().copied().collect();
            if self.channel.send(&EventReq(requested.clone())).await.is_err() {
                return false
            }

            let timeout =
                self.event_graph.p2p.settings().read().await.outbound_connect_timeout_max();

            let Ok(rep) = self.ev_rep_sub.receive_with_timeout(timeout).await else {
                self.channel.stop().await;
                return false
            };
            if rep.0.iter().any(|e| {
                (e.content().len() as u64) > self.event_graph.config.event_content_max_bytes
            }) {
                let _ = self.clone().strike().await;
                return false
            }

            let parents = match filter_parent_event_rep(
                &requested,
                missing,
                &mut known,
                rep.0.clone(),
                rep.1.clone(),
            ) {
                Ok(parents) => parents,
                Err(e) => {
                    warn!(
                        target: "event_graph::protocol",
                        "[EVENTGRAPH] parent fetch made no progress or returned invalid data: {e}",
                    );
                    let _ = self.clone().strike().await;
                    return false
                }
            };

            for (parent, blob) in parents {
                received.entry(parent.header.layer).or_default().push((parent.clone(), blob));

                // Check for more unknown grandparents.
                let store = self.event_graph.dag_store.read().await;
                if let Some(slot) = store.get_slot(&dag_ts) {
                    for gp in parent.header.parents.iter() {
                        if *gp != NULL_ID &&
                            !missing.contains(gp) &&
                            !known.contains(gp) &&
                            !slot.header_tree.contains_key(gp.as_bytes()).unwrap_or(true)
                        {
                            missing.insert(*gp);
                        }
                    }
                }
            }
        }

        // Flatten in layer order so parents are inserted before
        // children (dag_insert structurally validates parents).
        let pairs: Vec<(Event, Vec<u8>)> = received.into_values().flatten().collect();
        let events: Vec<Event> = pairs.iter().map(|(e, _)| e.clone()).collect();
        let blobs: Vec<Vec<u8>> = pairs.iter().map(|(_, b)| b.clone()).collect();
        let headers: Vec<Header> = events.iter().map(|e| e.header.clone()).collect();

        if self.event_graph.header_dag_insert(headers, dag_name).await.is_err() {
            return false
        }

        // dag_insert_with_blobs verifies each event's blob and skips events
        // that fail RLN re-verification or parent-body closure. Parent fetch is
        // strict: if any fetched parent body failed to commit, the original
        // child must not proceed to RLN verification.
        if self.event_graph.dag_insert_with_blobs(&events, &blobs, dag_name).await.is_err() {
            return false
        }

        let store = self.event_graph.dag_store.read().await;
        let Some(slot) = store.get_slot(&dag_ts) else { return false };
        for event in &events {
            if !slot.main_tree.contains_key(event.id().as_bytes()).unwrap_or(false) {
                return false
            }
        }

        true
    }

    /// Verify an RLN signal proof. Returns `true` if the event
    /// should be rejected (proof invalid, duplicate, or slashable).
    ///
    /// The actual verification logic lives on
    /// [`crate::event_graph::EventGraph::rln_verify_signal`] - this method is a thin
    /// wrapper that translates the [`rln::SignalCheck`] outcome
    /// into "accept or reject" plus the slash side effect.
    async fn verify_rln_signal(&self, event: &Event, blob: &[u8]) -> bool {
        if !self.event_graph.rln_enabled() {
            return false
        }

        match self.event_graph.rln_verify_signal(event, blob).await {
            rln::SignalCheck::Accepted => false,
            rln::SignalCheck::Rejected => true,
            rln::SignalCheck::Slashable(shares) => {
                self.slash(shares).await;
                true
            }
        }
    }

    /// Execute the slashing procedure: SSS-recover `identity_secret_hash`
    /// from the conflicting shares, derive the corresponding commitment
    /// directly, and broadcast the slash proof.
    ///
    /// With the spec-aligned signal circuit (`a_0 = identity_secret_hash`),
    /// the recovered value uniquely determines the commitment via a
    /// single Poseidon hash. The previous brute-force loop over
    /// `1..=MAX_MSG_LIMIT` is gone - `user_message_limit` is already
    /// baked into `identity_secret_hash`, so the verifier doesn't
    /// need to know it explicitly.
    async fn slash(&self, shares: Vec<(pallas::Base, pallas::Base)>) {
        if !self.event_graph.rln_enabled() {
            return
        }

        let identity_secret_hash = match sss_recover(&shares) {
            Ok(s) => s,
            Err(e) => {
                error!(target: "event_graph::protocol", "[RLN] SSS recovery failed: {e}");
                return
            }
        };

        let commitment = poseidon_hash([identity_secret_hash]);

        // Sanity check: the commitment we recovered must be in the
        // tree. If it isn't, something has gone wrong (the proofs
        // were against a stale root we no longer have, or we have a
        // bug). Either way, do not broadcast a bogus slash.
        {
            let Ok(id_state) = self.event_graph.rln_identity_state() else { return };
            let id_state = id_state.read().await;
            if !id_state.contains(&commitment) {
                warn!(
                    target: "event_graph::protocol",
                    "[RLN] Recovered commitment is not a current tree leaf; skipping slash",
                );
                return
            }
        }

        let request = {
            let Ok(id) = self.event_graph.rln_identity_state() else { return };
            let id = id.read().await;
            prepare_slash_proof_request(identity_secret_hash, &id)
        };
        let root = request.merkle_root;
        let Ok(zk_keys) = self.event_graph.rln_zk_keys() else { return };
        let proof = match zk_keys.prove_slash(request).await {
            Ok(response) => response.proof,
            Err(e) => {
                error!(target: "event_graph::protocol", "[RLN] Slash proof creation failed: {e}");
                return
            }
        };
        // The proving request captures only the membership path and root. The
        // actual removal happens when commit_verified_static_event applies the
        // verified slashing event, the same state transition remote slashes use.

        let slash_blob = SlashBlob { proof, identity_secret_hash, merkle_root: root };
        let blob = serialize_async(&slash_blob).await;
        let node = RLNNode::Slashing(commitment);
        let ev = match Event::new_static(serialize_async(&node).await, &self.event_graph).await {
            Ok(ev) => ev,
            Err(e) => {
                error!(target: "event_graph::protocol", "[RLN] Slash event creation failed: {e}");
                return
            }
        };
        if let Err(e) = self.event_graph.commit_verified_static_event(&ev, &blob, &node).await {
            error!(target: "event_graph::protocol", "[RLN] Slash static commit failed: {e}");
            return
        }
        let _ = self.event_graph.static_broadcast(ev, blob).await;
    }

    async fn handle_static_put(self: Arc<Self>) -> Result<()> {
        let mut bantimes = MovingWindow::new(WINDOW_EXPIRY_TIME);
        loop {
            let (event, blob) = match self.st_put_sub.receive().await {
                Ok(v) => (v.0.clone(), v.1.clone()),
                Err(_) => continue,
            };
            if !self.event_graph.is_synced() {
                continue
            }
            let eid = event.id();
            if self.event_graph.static_dag.contains_key(eid.as_bytes())? {
                continue
            }

            // Validate event structure and parents BEFORE touching
            // the identity tree.
            bantimes.ticktock();
            if bantimes.count() > WINDOW_MAXSIZE {
                self.channel.ban().await;
                return Err(Error::MaliciousFlood)
            }
            if !event.validate_new_static() ||
                (event.content().len() as u64) > self.event_graph.config.event_content_max_bytes
            {
                self.clone().strike().await?;
                continue
            }
            let mut orphan = false;
            for p in event.header.parents.iter() {
                if *p != NULL_ID && !self.event_graph.static_dag.contains_key(p.as_bytes())? {
                    orphan = true;
                    break
                }
            }
            if orphan {
                self.clone().strike().await?;
                continue
            }

            if !self.event_graph.rln_enabled() {
                if let Err(e) = self.event_graph.commit_static_event_unverified(&event, &[]).await {
                    warn!(
                        target: "event_graph::protocol",
                        "[EVENTGRAPH] unverified static commit failed: {e}",
                    );
                    continue
                }
                self.event_graph.static_broadcast(event, Vec::new()).await?;
                continue
            }

            let rln_node: RLNNode = match deserialize_async_partial(event.content()).await {
                Ok((v, _)) => v,
                Err(_) => continue,
            };
            if blob.is_empty() {
                continue
            }

            // Decision is made by EventGraph::rln_verify_static_event,
            // a pure verification function (no state mutation). Accepted events
            // are committed through one helper so the static DAG is durable
            // before RLN state, while subscribers are notified only after the
            // RLN apply step.
            match self
                .event_graph
                .rln_verify_static_event(&rln_node, &blob, event.header.timestamp)
                .await
            {
                rln::StaticEventCheck::AcceptedRegistration(_) |
                rln::StaticEventCheck::AcceptedSlash(_) => {
                    if let Err(e) = self
                        .event_graph
                        .commit_verified_static_event(&event, &blob, &rln_node)
                        .await
                    {
                        warn!(
                            target: "event_graph::protocol",
                            "[RLN] commit_verified_static_event failed: {e}",
                        );
                        continue
                    }
                }
                rln::StaticEventCheck::Rejected => continue,
                rln::StaticEventCheck::Malicious => {
                    self.clone().strike().await?;
                    continue
                }
            }

            self.event_graph.static_broadcast(event, blob).await?;
        }
    }

    async fn handle_event_req(self: Arc<Self>) -> Result<()> {
        loop {
            let ids = match self.ev_req_sub.receive().await {
                Ok(v) => v.0.clone(),
                Err(_) => continue,
            };
            if !self.event_graph.is_synced() {
                continue
            }
            if ids.len() > MAX_EVENT_REQ_IDS {
                self.clone().strike().await?;
                continue
            }

            // Only serve IDs we've previously broadcast (prevents
            // arbitrary DAG enumeration by malicious peers). The
            // static DAG is exempt from this check because its
            // contents are public consensus state (RLN registrations
            // and slashes) - serving those freely has no privacy
            // cost, and it's required so that a peer performing
            // `static_sync` can walk ancestry via EventReq.
            //
            // For both static and rotating-DAG events, we include
            // the original RLN blob (proof + public inputs + ...)
            // so the requester can re-verify the proof at sync time.
            // The blobs vector is index-aligned with `events`; an
            // empty entry means we don't have the blob, which can
            // legitimately happen for events inserted before the
            // current blob-storage code paths existed.
            let bcast = self.event_graph.broadcasted_ids.read().await;
            let mut events = vec![];
            let mut blobs: Vec<Vec<u8>> = vec![];
            for id in &ids {
                let in_static =
                    self.event_graph.static_dag.contains_key(id.as_bytes()).unwrap_or(false);
                if !in_static && !bcast.contains(id) {
                    self.clone().strike().await?;
                    continue
                }
                if let Some(ev) = self.event_graph.fetch_event_from_dags(id).await? {
                    let blob = if !self.event_graph.rln_enabled() {
                        Vec::new()
                    } else if in_static {
                        self.event_graph.static_blob_fetch(id).unwrap_or(None).unwrap_or_default()
                    } else {
                        self.event_graph.dag_blob_fetch(id).unwrap_or(None).unwrap_or_default()
                    };
                    if self.event_graph.rln_enabled() && !in_static && blob.is_empty() {
                        // Rotating-DAG event without a blob. Don't ship
                        // it, just log loudly.
                        warn!(
                            target: "event_graph::handle_event_req",
                            "[EVENTGRAPH] declining to serve event {} - missing blob in \
                            local dag_blobs",
                            id,
                        );
                        continue
                    }
                    events.push(ev);
                    blobs.push(blob);
                }
            }
            drop(bcast);

            if !events.is_empty() {
                let mut b = self.event_graph.broadcasted_ids.write().await;
                for ev in &events {
                    for p in ev.header.parents.iter() {
                        if *p != NULL_ID {
                            b.insert(*p);
                        }
                    }
                }
                drop(b);
                self.channel.send(&EventRep(events, blobs)).await?;
            }
        }
    }

    async fn handle_header_req(self: Arc<Self>) -> Result<()> {
        loop {
            let Ok(v) = self.hdr_req_sub.receive().await else { continue };
            if !self.event_graph.is_synced() {
                continue
            }
            let (dag_name, tips) = (&v.0, &v.1);
            if count_layer_tips(tips) > MAX_HEADER_REQ_TIPS {
                self.clone().strike().await?;
                continue
            }
            let dag_ts = match u64::from_str(dag_name) {
                Ok(v) => v,
                Err(_) => continue,
            };
            {
                let s = self.event_graph.dag_store.read().await;
                if s.get_slot(&dag_ts).is_none() {
                    continue
                }
            }
            let hdrs = self.event_graph.fetch_headers_with_tips(dag_name, tips).await?;

            // Register every header ID we are about to reveal as
            // "broadcasted." A peer that just received these headers
            // via HeaderRep will follow up with EventReq for the
            // bodies. `handle_event_req` strikes any peer that asks
            // for an ID not present in `broadcasted_ids` (the check
            // exists to prevent arbitrary DAG enumeration). Without
            // this insert the legitimate header-then-body sync flow
            // racks up MALICIOUS_THRESHOLD strikes per batch and the
            // peer gets dropped.
            //
            // `handle_tip_req` already does the analogous insert for
            // the tip IDs it ships, and `handle_event_req` does it
            // for the parents of events it serves. This fills the
            // missing third side of the same pattern.
            {
                let mut b = self.event_graph.broadcasted_ids.write().await;
                for h in &hdrs {
                    b.insert(h.id());
                }
            }

            self.channel.send(&HeaderRep(hdrs)).await?;
        }
    }

    async fn handle_tip_req(self: Arc<Self>) -> Result<()> {
        loop {
            let dag_name = match self.tip_req_sub.receive().await {
                Ok(v) => v.0.clone(),
                Err(_) => continue,
            };
            if !self.event_graph.is_synced() {
                continue
            }

            let layers = match dag_name.as_str() {
                "static-dag" => match self.event_graph.static_unreferenced_tips().await {
                    Ok(tips) => tips,
                    Err(e) => {
                        warn!(target: "event_graph::protocol", "failed to scan static DAG tips: {e}");
                        continue
                    }
                },
                _ => {
                    let ts = match u64::from_str(&dag_name) {
                        Ok(v) => v,
                        Err(_) => continue,
                    };
                    let store = self.event_graph.dag_store.read().await;
                    match store.get_slot(&ts) {
                        Some(s) => s.tips.clone(),
                        None => continue,
                    }
                }
            };

            let layers = cap_layer_tips(&layers, MAX_TIP_REP_TIPS);

            let mut b = self.event_graph.broadcasted_ids.write().await;
            for tips in layers.values() {
                for t in tips {
                    b.insert(*t);
                }
            }
            drop(b);
            self.channel.send(&TipRep(layers)).await?;
        }
    }

    /// Serve a DAG-scoped paginated content request with aligned RLN blobs.
    async fn handle_range_req(self: Arc<Self>) -> Result<()> {
        loop {
            let req = match self.range_req_sub.receive().await {
                Ok(v) => v,
                Err(_) => continue,
            };
            if !self.event_graph.is_synced() {
                continue
            }
            let limit = (req.limit as usize).min(MAX_RANGE_PAGE_SIZE);
            let (events, blobs, next_cursor, exhausted) = match self
                .event_graph
                .fetch_page_with_blobs(&req.dag_name, req.cursor, req.direction.clone(), limit)
                .await
            {
                Ok(page) => page,
                Err(e) => {
                    warn!(
                        target: "event_graph::protocol",
                        "[EVENTGRAPH] refusing invalid RangeReq for dag={}: {e}",
                        req.dag_name,
                    );
                    (vec![], vec![], req.cursor, true)
                }
            };
            self.channel.send(&RangeRep(events, blobs, next_cursor, exhausted)).await?;
        }
    }

    async fn broadcast_rate_limiter(self: Arc<Self>) -> Result<()> {
        let mut rl = MovingWindow::new(RATELIMIT_EXPIRY_TIME);
        loop {
            let Ok(ep) = self.broadcaster_pull.recv().await else {
                warn!(target: "event_graph::protocol", "broadcaster channel closed");
                return Ok(())
            };
            rl.ticktock();
            if rl.count() > RATELIMIT_MIN_COUNT {
                let ms = ((rl.count() - RATELIMIT_MIN_COUNT) * RATELIMIT_SAMPLE_SLEEP /
                    (RATELIMIT_SAMPLE_IDX - RATELIMIT_MIN_COUNT)) as u64;
                msleep(ms).await;
            }
            if let Err(e) = self
                .event_graph
                .p2p
                .broadcast_with_exclude(&ep, &[self.channel.address().clone()])
                .await
            {
                debug!(target: "event_graph::protocol", "Broadcast was not admitted: {e}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use darkfi_sdk::pasta::pallas;
    use darkfi_serial::serialize_async;

    use super::*;
    use crate::zk::proof::Proof;

    fn max_event() -> Event {
        Event {
            header: Header {
                timestamp: u64::MAX,
                parents: [blake3::hash(b"p"); N_EVENT_PARENTS],
                layer: u64::MAX,
                content_hash: blake3::hash(b"c"),
            },
            content: vec![0u8; EVENT_CONTENT_MAX_BYTES as usize],
        }
    }

    #[test]
    fn evgr_message_caps_cover_max_payloads() {
        let dag = "0".repeat(64);
        let mut tips = LayerUTips::new();
        for layer in 0..MAX_TIP_REP_TIPS as u64 {
            tips.insert(layer, [blake3::hash(&layer.to_le_bytes())].into_iter().collect());
        }

        let ev = max_event();
        let blob = vec![0u8; RLN_PROOF_MAX_BYTES as usize];
        let cases: &[(&str, u64, Vec<u8>)] = &[
            (
                "EventReq",
                1 + (32 * MAX_EVENT_REQ_IDS as u64),
                smol::block_on(serialize_async(&EventReq(vec![
                    blake3::hash(b"id");
                    MAX_EVENT_REQ_IDS
                ]))),
            ),
            (
                "EventPut",
                EVENT_MAX_BYTES + RLN_BLOB_MAX_BYTES,
                smol::block_on(serialize_async(&EventPut(ev.clone(), blob.clone()))),
            ),
            (
                "EventRep",
                1 + (EVENT_MAX_BYTES * MAX_EVENT_REP_EVENTS as u64) +
                    1 +
                    (RLN_BLOB_MAX_BYTES * MAX_EVENT_REP_EVENTS as u64),
                smol::block_on(serialize_async(&EventRep(
                    vec![ev.clone(); MAX_EVENT_REP_EVENTS],
                    vec![blob.clone(); MAX_EVENT_REP_EVENTS],
                ))),
            ),
            (
                "HeaderReq",
                DAG_NAME_MAX_BYTES + TIPS_MAX_BYTES,
                smol::block_on(serialize_async(&HeaderReq(dag.clone(), tips.clone()))),
            ),
            (
                "HeaderRep",
                3 + (HEADER_BYTES * MAX_HEADER_REP_HEADERS as u64),
                smol::block_on(serialize_async(&HeaderRep(vec![
                    ev.header.clone();
                    MAX_HEADER_REP_HEADERS
                ]))),
            ),
            (
                "RangeRep",
                1 + (EVENT_MAX_BYTES * MAX_RANGE_PAGE_SIZE as u64) +
                    1 +
                    (RLN_BLOB_MAX_BYTES * MAX_RANGE_PAGE_SIZE as u64) +
                    40 +
                    1,
                smol::block_on(serialize_async(&RangeRep(
                    vec![ev.clone(); MAX_RANGE_PAGE_SIZE],
                    vec![blob.clone(); MAX_RANGE_PAGE_SIZE],
                    RangeCursor::newest(),
                    true,
                ))),
            ),
        ];
        for (name, cap, bytes) in cases {
            let len = bytes.len() as u64;
            assert!(len <= *cap, "{name}: {len} > {cap}");
        }

        let rln = rln::Blob {
            proof: Proof::new(vec![0u8; RLN_PROOF_MAX_BYTES as usize]),
            y: pallas::Base::from(0u64),
            internal_nullifier: pallas::Base::from(0u64),
            user_msg_limit: u64::MAX,
            merkle_root: pallas::Base::from(0u64),
        };
        assert!(smol::block_on(serialize_async(&rln)).len() as u64 <= RLN_BLOB_MAX_BYTES);
    }
}
