# Main menu
menu-channels-title = CHANNELS
menu-contacts-title = CONTACTS
menu-theme = THEME
menu-language = LANGUAGE
menu-about = about
menu-exit-app = exit app

# Channel / contact menus
menu-your-public-key = YOUR PUBLIC KEY
menu-add-contact = add contact
menu-add-channel = add channel
menu-generate-key = generate key
menu-cancel = cancel
menu-done = done
menu-name-placeholder = NAME
menu-key-placeholder = KEY
menu-channel-name-placeholder = #NAME
menu-channel-key-placeholder = KEY (OPTIONAL)

# Net status overlay
net-p2p = P2P
net-on = on
net-off = off
net-transport = Transport
net-outbound = OUTBOUND

# Settings
settings-title = SETTINGS
settings-search-placeholder = SEARCH...

setting-chat-font-size-title = Chat font size
setting-chat-font-size-desc =
    Chat font size in pixels.

# Settings info overlay
setting-chat-is-enabled-title = Enable chat
setting-chat-is-enabled-desc =
    Connect to the darkirc network and show the chat screen.

    When disabled, the chat screen is hidden and the plugin opens no connections.
setting-net-transport-title = Transport
setting-net-transport-desc =
    How the app reaches darkfi nodes.

    tcp connects directly over TCP with TLS. tor routes traffic through the Tor network,
    hiding your IP address from the nodes you talk to, at the cost of extra latency.

    Changing this takes effect for new connections.
setting-wallet-tcp-rpc-title = darkfid TCP endpoint
setting-wallet-tcp-rpc-desc =
    JSON-RPC endpoint of the darkfid node used when the transport is tcp.

    The wallet syncs its balance and sends transactions through this node.
setting-wallet-tor-rpc-title = darkfid Tor endpoint
setting-wallet-tor-rpc-desc =
    JSON-RPC endpoint of the darkfid node used when the transport is tor.

    The wallet syncs its balance and sends transactions through this node.
setting-theme-title = Theme
setting-theme-desc =
    Color scheme and styling of the whole app.

    Switching themes applies instantly.
setting-locale-title = Language
setting-locale-desc = Language used across the app.
setting-win-scale-title = Window scale
setting-win-scale-desc = Scales all interface elements.
setting-win-sample-count-title = Antialiasing (MSAA)
setting-win-sample-count-desc =
    Number of samples used for multisample antialiasing (MSAA).

    Higher values give smoother edges at a GPU performance cost. 1 disables
    antialiasing. Takes effect after restarting the app.
setting-audio-master-volume-title = Master volume
setting-audio-master-volume-desc =
    Overall loudness of app sounds and notifications, from 0 (muted) to 100.

# Wallet
wallet-receive-btn = receive
wallet-send-btn = send
wallet-receive-title = RECEIVE
wallet-send-title = SEND
wallet-tokens-title = TOKENS
wallet-chat-btn = CHAT
wallet-token-label = Token
wallet-recipient-label = Recipient
wallet-recipient-address-placeholder = recipient address
wallet-tx-fee-label = Transaction fee
wallet-tx-in-process = Transaction in process...
wallet-tx-sending = Sending
wallet-tx-to = to
wallet-tx-confirmed = Transaction successful
wallet-tx-failed = Transaction failed
wallet-tx-sent = Sent
wallet-tx-failed-to-send = Failed to send
wallet-primary-address = Primary address
wallet-pick-token = Pick a token to send
wallet-add-recipient = add recipient
wallet-add-amount = add amount
wallet-building-tx = building tx...
wallet-close = close
wallet-available = { $amount } available

# Chat command help
chat-nick-desc = Change your nickname
chat-me-desc = Send an action message

# Chatview file transfer status
chatview-file-status-initializing = starting fud
chatview-file-status-idle = tap to download
chatview-file-status-downloading = downloading
chatview-file-status-downloaded = downloaded

# Edit action menu
edit-menu-copy = Copy
edit-menu-paste = Paste
edit-menu-select-all = Select All
