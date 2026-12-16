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

use std::{future::Future, io, net::SocketAddr, pin::Pin, time::Duration};

use async_trait::async_trait;
use smol::io::{AsyncRead, AsyncWrite};
use url::Url;

use crate::util::logger::verbose;

#[cfg(all(unix, feature = "p2p-unix"))]
use std::io::ErrorKind;

/// TLS upgrade mechanism
pub(crate) mod tls;
pub use tls::tls_provider;

/// SOCKS5 proxy client
#[cfg(feature = "p2p-socks5")]
pub mod socks5;

/// TCP transport
pub(crate) mod tcp;

#[cfg(feature = "p2p-tor")]
/// Tor transport
pub(crate) mod tor;

#[cfg(feature = "p2p-nym")]
/// Nym transport
pub(crate) mod nym;

/// Unix socket transport
#[cfg(all(unix, feature = "p2p-unix"))]
pub(crate) mod unix;

/// QUIC transport
#[cfg(feature = "p2p-quic")]
pub(crate) mod quic;

/// Dialer variants
#[derive(Debug, Clone)]
pub enum DialerVariant {
    /// Plain TCP
    Tcp(tcp::TcpDialer),

    /// TCP with TLS
    TcpTls(tcp::TcpDialer),

    #[cfg(feature = "p2p-tor")]
    /// Tor
    Tor(tor::TorDialer),

    #[cfg(feature = "p2p-tor")]
    /// Tor with TLS
    TorTls(tor::TorDialer),

    #[cfg(feature = "p2p-nym")]
    /// Nym
    Nym(nym::NymDialer),

    #[cfg(feature = "p2p-nym")]
    /// Nym with TLS
    NymTls(nym::NymDialer),

    /// Unix socket
    #[cfg(all(unix, feature = "p2p-unix"))]
    Unix(unix::UnixDialer),

    /// SOCKS5 proxy
    #[cfg(feature = "p2p-socks5")]
    Socks5(socks5::Socks5Dialer),

    /// SOCKS5 proxy with TLS
    #[cfg(feature = "p2p-socks5")]
    Socks5Tls(socks5::Socks5Dialer),

    /// QUIC (with built-in TLS)
    Quic(quic::QuicDialer),
}

/// Listener variants
#[derive(Debug, Clone)]
pub enum ListenerVariant {
    /// Plain TCP
    Tcp(tcp::TcpListener),

    /// TCP with TLS
    TcpTls(tcp::TcpListener),

    #[cfg(feature = "p2p-tor")]
    /// Tor
    Tor(tor::TorListener),

    #[cfg(all(unix, feature = "p2p-unix"))]
    /// Unix socket
    Unix(unix::UnixListener),

    #[cfg(feature = "p2p-quic")]
    /// QUIC (with built-in TLS)
    Quic(quic::QuicListener),
}

/// A dialer that is able to transparently operate over arbitrary transports.
pub struct Dialer {
    /// The endpoint to connect to
    endpoint: Url,
    /// The dialer variant (transport protocol)
    variant: DialerVariant,
    /// Marker if TLS client certificate should be provided for this instance
    provide_tls_client_cert: bool,
}

macro_rules! enforce_hostport {
    ($endpoint:ident) => {
        if $endpoint.host_str().is_none() || $endpoint.port().is_none() {
            return Err(io::Error::from_raw_os_error(libc::ENETUNREACH))
        }
    };
}

#[cfg(all(unix, feature = "p2p-unix"))]
macro_rules! enforce_abspath {
    ($endpoint:ident) => {
        if $endpoint.host_str().is_some() || $endpoint.port().is_some() {
            return Err(io::Error::from_raw_os_error(libc::ENETUNREACH))
        }

        if $endpoint.to_file_path().is_err() {
            return Err(io::Error::from_raw_os_error(libc::ENETUNREACH))
        }
    };
}

/// Dial the resolved socket addresses in order and return the first
/// successful stream. Hostnames can resolve to multiple address families
/// (e.g. an AAAA record alongside an A record), and any single one of them
/// can be unreachable from the local network, so every address is attempted
/// before giving up. If all of them fail, the last error is returned.
async fn dial_socket_addrs<T, F, Fut>(
    addrs: Vec<SocketAddr>,
    timeout: Option<Duration>,
    mut dial: F,
) -> io::Result<T>
where
    F: FnMut(SocketAddr, Option<Duration>) -> Fut,
    Fut: Future<Output = io::Result<T>>,
{
    let mut last_err = None;

    for addr in addrs {
        match dial(addr, timeout).await {
            Ok(stream) => return Ok(stream),
            Err(e) => {
                verbose!("[P2P] Failed dialing {addr}: {e}");
                last_err = Some(e);
            }
        }
    }

    Err(last_err
        .unwrap_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "No addresses to dial")))
}

impl Dialer {
    /// Instantiate a new [`Dialer`] with the given [`Url`] and datastore path.
    pub async fn new(
        endpoint: Url,
        datastore: Option<String>,
        i2p_socks5_proxy: Option<Url>,
        provide_tls_client_cert: bool,
    ) -> io::Result<Self> {
        match endpoint.scheme().to_lowercase().as_str() {
            "tcp" => {
                // Build a TCP dialer
                enforce_hostport!(endpoint);
                let variant = tcp::TcpDialer::new(None).await?;
                let variant = DialerVariant::Tcp(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            "tcp+tls" => {
                // Build a TCP dialer wrapped with TLS
                enforce_hostport!(endpoint);
                let variant = tcp::TcpDialer::new(None).await?;
                let variant = DialerVariant::TcpTls(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-tor")]
            "tor" => {
                // Build a Tor dialer
                enforce_hostport!(endpoint);
                let variant = tor::TorDialer::new(datastore).await?;
                let variant = DialerVariant::Tor(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-tor")]
            "tor+tls" => {
                // Build a Tor dialer wrapped with TLS
                enforce_hostport!(endpoint);
                let variant = tor::TorDialer::new(datastore).await?;
                let variant = DialerVariant::TorTls(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-nym")]
            "nym" => {
                // Build a Nym dialer
                enforce_hostport!(endpoint);
                let variant = nym::NymDialer::new().await?;
                let variant = DialerVariant::Nym(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-nym")]
            "nym+tls" => {
                // Build a Nym dialer wrapped with TLS
                enforce_hostport!(endpoint);
                let variant = nym::NymDialer::new().await?;
                let variant = DialerVariant::NymTls(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(all(unix, feature = "p2p-unix"))]
            "unix" => {
                // Build a Unix socket dialer
                enforce_abspath!(endpoint);
                let variant = unix::UnixDialer::new().await?;
                let variant = DialerVariant::Unix(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-socks5")]
            "socks5" => {
                // Build a SOCKS5 dialer
                enforce_hostport!(endpoint);
                let variant = socks5::Socks5Dialer::new(&endpoint).await?;
                let variant = DialerVariant::Socks5(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-socks5")]
            "socks5+tls" => {
                // Build a SOCKS5 dialer with TLS encapsulation
                enforce_hostport!(endpoint);
                let variant = socks5::Socks5Dialer::new(&endpoint).await?;
                let variant = DialerVariant::Socks5Tls(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-i2p")]
            "i2p" => {
                // Build a Socks5 Dialer for I2p
                enforce_hostport!(endpoint);
                let mut url = i2p_socks5_proxy.unwrap();
                url.set_path(&format!("{}:{}", endpoint.host().unwrap(), endpoint.port().unwrap()));
                let variant = socks5::Socks5Dialer::new(&url).await?;
                let variant = DialerVariant::Socks5(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-i2p")]
            "i2p+tls" => {
                // Build a SOCKS5 dialer with TLS encapsulation for I2p
                enforce_hostport!(endpoint);
                let mut url = i2p_socks5_proxy.unwrap();
                url.set_path(&format!("{}:{}", endpoint.host().unwrap(), endpoint.port().unwrap()));
                url.set_scheme("socks5+tls").unwrap();
                let variant = socks5::Socks5Dialer::new(&url).await?;
                let variant = DialerVariant::Socks5Tls(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            #[cfg(feature = "p2p-quic")]
            "quic" => {
                // Build a QUIC dialer (TLS is built-in)
                enforce_hostport!(endpoint);
                let variant = quic::QuicDialer::new().await?;
                let variant = DialerVariant::Quic(variant);
                Ok(Self { endpoint, variant, provide_tls_client_cert })
            }

            x => {
                verbose!("[P2P] Requested unsupported transport: {x}");
                Err(io::Error::from_raw_os_error(libc::ENETUNREACH))
            }
        }
    }

    /// Dial an instantiated [`Dialer`]. This creates a connection and returns a stream.
    /// The Tor-based Dialer variants can panic: this is intended. There exists validation
    /// for hosts and ports in other parts of the codebase. A panic occurring here
    /// likely indicates a configuration issue on the part of the user. It is preferable
    /// in this case that the user is alerted to this problem via a panic.
    pub async fn dial(&self, timeout: Option<Duration>) -> io::Result<Box<dyn PtStream>> {
        match &self.variant {
            DialerVariant::Tcp(dialer) => {
                let addrs = self.endpoint.socket_addrs(|| None)?;
                let stream =
                    dial_socket_addrs(addrs, timeout, |addr, t| dialer.do_dial(addr, t)).await?;
                Ok(Box::new(stream))
            }

            DialerVariant::TcpTls(dialer) => {
                let addrs = self.endpoint.socket_addrs(|| None)?;
                let stream =
                    dial_socket_addrs(addrs, timeout, |addr, t| dialer.do_dial(addr, t)).await?;
                let tlsupgrade = tls::TlsUpgrade::new(self.provide_tls_client_cert).await?;
                let stream = tlsupgrade.upgrade_dialer_tls(stream, timeout).await?;
                Ok(Box::new(stream))
            }

            #[cfg(feature = "p2p-tor")]
            DialerVariant::Tor(dialer) => {
                let host = self.endpoint.host_str().unwrap();
                let port = self.endpoint.port().unwrap();
                let stream = dialer.do_dial(host, port, timeout).await?;
                Ok(Box::new(stream))
            }

            #[cfg(feature = "p2p-tor")]
            DialerVariant::TorTls(dialer) => {
                let host = self.endpoint.host_str().unwrap();
                let port = self.endpoint.port().unwrap();
                let stream = dialer.do_dial(host, port, timeout).await?;
                let tlsupgrade = tls::TlsUpgrade::new(self.provide_tls_client_cert).await?;
                let stream = tlsupgrade.upgrade_dialer_tls(stream, timeout).await?;
                Ok(Box::new(stream))
            }

            #[cfg(feature = "p2p-nym")]
            DialerVariant::Nym(_dialer) => {
                todo!();
            }

            #[cfg(feature = "p2p-nym")]
            DialerVariant::NymTls(_dialer) => {
                todo!();
            }

            #[cfg(all(unix, feature = "p2p-unix"))]
            DialerVariant::Unix(dialer) => {
                let path = match self.endpoint.to_file_path() {
                    Ok(v) => v,
                    Err(_) => return Err(io::Error::new(ErrorKind::Unsupported, "Invalid path")),
                };
                let stream = dialer.do_dial(path).await?;
                Ok(Box::new(stream))
            }

            #[cfg(feature = "p2p-socks5")]
            DialerVariant::Socks5(dialer) => {
                let stream = dialer.do_dial().await?;
                Ok(Box::new(stream))
            }

            #[cfg(feature = "p2p-socks5")]
            DialerVariant::Socks5Tls(dialer) => {
                let stream = dialer.do_dial().await?;
                let tlsupgrade = tls::TlsUpgrade::new(self.provide_tls_client_cert).await?;
                let stream = tlsupgrade.upgrade_dialer_tls(stream, timeout).await?;
                Ok(Box::new(stream))
            }

            #[cfg(feature = "p2p-quic")]
            DialerVariant::Quic(dialer) => {
                let addrs = self.endpoint.socket_addrs(|| None)?;
                let stream =
                    dial_socket_addrs(addrs, timeout, |addr, t| dialer.do_dial(addr, t)).await?;
                Ok(Box::new(stream))
            }
        }
    }

    /// Return a reference to the `Dialer` endpoint
    pub fn endpoint(&self) -> &Url {
        &self.endpoint
    }
}

/// A listener that is able to transparently listen over arbitrary transports.
pub struct Listener {
    /// The address to open the listener on
    endpoint: Url,
    /// The listener variant (transport protocol)
    variant: ListenerVariant,
    /// Marker if TLS client cert should be required for this instance
    require_tls_client_cert: bool,
}

impl Listener {
    /// Instantiate and bind listeners for every provided endpoint.
    pub async fn listen_all(
        endpoints: impl IntoIterator<Item = Url>,
        datastore: Option<String>,
        require_tls_client_cert: bool,
    ) -> io::Result<Vec<Box<dyn PtListener>>> {
        let mut listeners = Vec::new();
        for endpoint in endpoints {
            let listener = Self::new(endpoint, datastore.clone(), require_tls_client_cert).await?;
            listeners.push(listener.listen().await?);
        }
        Ok(listeners)
    }

    /// Instantiate a new [`Listener`] with the given [`Url`] and datastore path.
    /// Must contain a scheme, host string, and a port.
    pub async fn new(
        endpoint: Url,
        datastore: Option<String>,
        require_tls_client_cert: bool,
    ) -> io::Result<Self> {
        match endpoint.scheme().to_lowercase().as_str() {
            "tcp" => {
                // Build a TCP listener
                enforce_hostport!(endpoint);
                let variant = tcp::TcpListener::new(1024).await?;
                let variant = ListenerVariant::Tcp(variant);
                Ok(Self { endpoint, variant, require_tls_client_cert })
            }

            "tcp+tls" => {
                // Build a TCP listener wrapped with TLS
                enforce_hostport!(endpoint);
                let variant = tcp::TcpListener::new(1024).await?;
                let variant = ListenerVariant::TcpTls(variant);
                Ok(Self { endpoint, variant, require_tls_client_cert })
            }

            #[cfg(feature = "p2p-tor")]
            "tor" => {
                // Build a Tor Hidden Service listener
                enforce_hostport!(endpoint);
                let variant = tor::TorListener::new(datastore).await?;
                let variant = ListenerVariant::Tor(variant);
                Ok(Self { endpoint, variant, require_tls_client_cert })
            }

            #[cfg(all(unix, feature = "p2p-unix"))]
            "unix" => {
                enforce_abspath!(endpoint);
                let variant = unix::UnixListener::new().await?;
                let variant = ListenerVariant::Unix(variant);
                Ok(Self { endpoint, variant, require_tls_client_cert })
            }

            #[cfg(feature = "p2p-quic")]
            "quic" => {
                enforce_hostport!(endpoint);
                let variant = quic::QuicListener::new().await?;
                let variant = ListenerVariant::Quic(variant);
                Ok(Self { endpoint, variant, require_tls_client_cert })
            }

            x => {
                verbose!("[P2P] Requested unsupported transport: {x}");
                Err(io::Error::from_raw_os_error(libc::ENETUNREACH))
            }
        }
    }

    /// Listen on an instantiated [`Listener`].
    /// This will open a socket and return the listener.
    pub async fn listen(&self) -> io::Result<Box<dyn PtListener>> {
        match &self.variant {
            ListenerVariant::Tcp(listener) => {
                let sockaddr = self.endpoint.socket_addrs(|| None)?;
                let l = listener.do_listen(sockaddr[0]).await?;
                Ok(Box::new(l))
            }

            ListenerVariant::TcpTls(listener) => {
                let sockaddr = self.endpoint.socket_addrs(|| None)?;
                let l = listener.do_listen(sockaddr[0]).await?;
                let tlsupgrade = tls::TlsUpgrade::new(self.require_tls_client_cert).await?;
                let l = tlsupgrade.upgrade_listener_tcp_tls(l).await?;
                Ok(Box::new(l))
            }

            #[cfg(feature = "p2p-tor")]
            ListenerVariant::Tor(listener) => {
                let port = self.endpoint.port().unwrap();
                let l = listener.do_listen(port).await?;
                Ok(Box::new(l))
            }

            #[cfg(all(unix, feature = "p2p-unix"))]
            ListenerVariant::Unix(listener) => {
                let path = match self.endpoint.to_file_path() {
                    Ok(v) => v,
                    Err(_) => return Err(io::Error::new(ErrorKind::Unsupported, "Invalid path")),
                };
                let l = listener.do_listen(&path).await?;
                Ok(Box::new(l))
            }

            #[cfg(feature = "p2p-quic")]
            ListenerVariant::Quic(listener) => {
                let sockaddr = self.endpoint.socket_addrs(|| None)?;
                let l = listener.do_listen(sockaddr[0]).await?;
                Ok(Box::new(l))
            }
        }
    }

    /// Should only be called after `listen()` in order to behave correctly.
    pub async fn endpoint(&self) -> Url {
        match &self.variant {
            ListenerVariant::Tcp(listener) | ListenerVariant::TcpTls(listener) => {
                let mut endpoint = self.endpoint.clone();

                // Endpoint *must* always have a port set.
                // This is enforced by the enforce_hostport!() macro in Listener::new().
                let port = self.endpoint.port().unwrap();

                // `port == 0` means we got the OS to assign a random listen port to us.
                // Get the port from the listener and modify the endpoint.
                if port == 0 {
                    // Was `.listen()` called yet? Otherwise do nothing
                    if let Some(actual_port) = listener.port.get() {
                        endpoint.set_port(Some(*actual_port)).unwrap();
                    }
                }

                endpoint
            }

            #[cfg(feature = "p2p-tor")]
            ListenerVariant::Tor(listener) => listener.endpoint.get().unwrap().clone(),

            #[cfg(feature = "p2p-quic")]
            ListenerVariant::Quic(listener) => {
                let mut endpoint = self.endpoint.clone();
                let port = self.endpoint.port().unwrap();

                if port == 0 {
                    if let Some(actual_port) = listener.port.get() {
                        endpoint.set_port(Some(*actual_port)).unwrap();
                    }
                }

                endpoint
            }

            #[allow(unreachable_patterns)]
            _ => self.endpoint.clone(),
        }
    }
}

/// Wrapper trait for async streams
pub trait PtStream: AsyncRead + AsyncWrite + Unpin + Send {}

impl PtStream for smol::net::TcpStream {}

impl PtStream for futures_rustls::TlsStream<smol::net::TcpStream> {}

#[cfg(feature = "p2p-tor")]
impl PtStream for arti_client::DataStream {}

#[cfg(feature = "p2p-tor")]
impl PtStream for futures_rustls::TlsStream<arti_client::DataStream> {}

#[cfg(all(unix, feature = "p2p-unix"))]
impl PtStream for smol::net::unix::UnixStream {}

#[cfg(feature = "p2p-quic")]
impl PtStream for quic::QuicStream {}

/// A transport negotiation produced after accepting an underlying connection.
pub type PtNegotiation =
    Pin<Box<dyn Future<Output = io::Result<(Box<dyn PtStream>, Url)>> + Send + 'static>>;

/// Wrapper trait for async listeners.
///
/// `next()` accepts the underlying transport connection and returns the
/// remaining negotiation separately so callers can continue accepting while
/// TLS, Tor, or QUIC setup is in progress.
#[async_trait]
pub trait PtListener: Send + Unpin {
    async fn next(&self) -> io::Result<PtNegotiation>;
}
