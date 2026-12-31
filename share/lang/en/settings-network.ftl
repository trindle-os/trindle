# Settings, Network page and the radio words shared with Bluetooth.

## Radio switches (src/common/rfkill.rs)

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } is switched off by a switch or key on the computer itself. Switch it on, then try again.
# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = The system is blocking { $radio }, and Trindle couldn't remove the block.

## Network page (src/settings/panels/network.rs)

# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = The saved password wasn't accepted. Remove the network, then join again.
# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle couldn't find the network. Check its name and that it is in range.
# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = Joined the network but got no address. Try again, or restart the router.
# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = Couldn't join the network. Move closer to the router, then try again.
# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = The password can't be used for Wi-Fi. Check it, then try again.
# Said in red when joining a network failed for no known reason.
settings-network-join-refused = Couldn't join the network. Try again.
# Small line of a shared folder: who may open it with a password.
settings-network-access-open = open with a password
# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = open and change with a password
# Small line of a shared folder: anyone on the local network may open it.
settings-network-access-guests-open = anyone nearby can open
# Small line of a shared folder: anyone on the local network may change it.
settings-network-access-guests-change = anyone nearby can change
# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }
# Tip of the round button that stops sharing a folder; the folder's name follows.
settings-network-stop-sharing = Stop sharing { $name }
# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = Unmanaged
# State of a network device that cannot be used.
settings-network-state-unavailable = Unavailable
# State of a network device that is not connected.
settings-network-state-disconnected = Disconnected
# State of a network device that is getting ready to connect.
settings-network-state-preparing = Preparing
# State of a network device that is being set up.
settings-network-state-configuring = Setting up
# State of a network device that needs a password.
settings-network-state-needs-password = Needs a password
# State of a network device that is getting an address.
settings-network-state-address = Getting an address
# State of a network device whose connection is being checked.
settings-network-state-checking = Checking
# State of a network device that is waiting.
settings-network-state-waiting = Waiting
# State of a network device that is connected.
settings-network-state-connected = Connected
# State of a network device that is disconnecting.
settings-network-state-disconnecting = Disconnecting
# State of a network device that failed.
settings-network-state-failed = Failed
# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = Connected by cable, and to { $name } over Wi-Fi.
# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] Connected to { $name }. The signal is strong.
        [good] Connected to { $name }. The signal is good.
        [fair] Connected to { $name }. The signal is fair.
       *[other] Connected to { $name }. The signal is weak.
    }
# Headline of the page when connected by cable only.
settings-network-top-cable = Connected by cable.
# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi is off.
# Headline of the page when not connected.
settings-network-top-none = Not connected. Choose a network below.
# Headline of the page while the networks are looked for.
settings-network-top-looking = Looking for networks…
# Headline of the page when NetworkManager is not running.
settings-network-top-gone = Trindle can't show networks because NetworkManager isn't running.
# The word for the system bus in "The system bus is not available".
settings-network-the-bus = The system bus
# Name of the page in the list of settings pages and its heading.
settings-network-title = Network
# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi wireless internet ethernet wired password connect firewall sharing share printer folder vpn
# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] Strong signal from { $name }.
        [good] Good signal from { $name }.
        [fair] Fair signal from { $name }.
       *[other] Weak signal from { $name }.
    }
# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = No driver for the Wi-Fi chip yet.
# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = No working Wi-Fi.
# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = Off. Switch it on to join a network.
# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = Not on a network
# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Use Wi-Fi
# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi
# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi and cable
# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = Connections from other computers
# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = Looking for shared folders…
# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = Couldn't read the shared folders
# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = Not reachable yet
# Line in the Sharing card when no folder is shared.
settings-network-no-shared = No shared folders
# Heading of the Sharing card.
settings-network-sharing = Sharing
# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = Stopping…
# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = Waiting for the password…
# Shown beside the sharing switch after other computers were allowed in.
settings-network-sharing-allowed = Sharing is on
# Shown beside the sharing switch after other computers were kept out.
settings-network-kept-out = Blocked
# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Couldn't switch Wi-Fi on. Try again.
# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Couldn't switch Wi-Fi off. Try again.
# Name of a wired network device that has no name of its own.
settings-network-ethernet = Ethernet
# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = Disconnect
# Tip of the button that connects a network or a cable.
settings-network-connect = Connect
# Shown under a network or cable while it is being connected.
settings-network-connecting = Connecting…
# Line in the Networks in range card when there are none.
settings-network-none-in-range = No networks in range
# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = Networks in range
# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = Switch on Wi-Fi to see the networks in range.
# Part of a network's small line: it is saved on this computer.
settings-network-saved = Saved
# Part of a network's small line: it needs a password.
settings-network-secured = Secured
# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = Needs a username
# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = The network needs a username as well as a password. Trindle can't join those yet.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = The network's security isn't supported yet.
# Part of a network's small line: it has no password and is not encrypted.
settings-network-open = Open, not encrypted
# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s
# Tip of the minus button that removes a saved network.
settings-network-forget = Remove network
# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = Couldn't remove the network. Try again.
# Placeholder of the box where a network's password is typed.
settings-network-password = Password
# Tip of the button that joins the network.
settings-network-join = Join
# Tip of the button that closes the box without joining.
settings-network-cancel = Cancel
# Shown under a network while it is being joined.
settings-network-joining = Joining…
# Said in red when a Wi-Fi password is too short.
settings-network-password-short = Wi-Fi passwords have at least 8 characters.
# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = Join hidden network
# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = Network name
# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = Password (optional)
# Said in red when no name was typed for a hidden network.
settings-network-name-needed = Type the network's name.
# Shown under a network after it was joined.
settings-network-joined = Joined
# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } The network was saved anyway. Remove it before joining again.
# Said in red when a network would not disconnect.
settings-network-disconnect-failed = Couldn't disconnect. Try again.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = Open ports

# Help text (i button) of the Open ports card.
settings-network-ports-about = Every port is closed unless the computer contacted the other one first. A program that waits for connections, such as a game server or sync tool, can't be reached until its port is opened. An open port lets in any computer on the same local network, never the wider internet. On a café, hotel or office network, that includes everyone there. Opening or closing a port needs the administrator's password.

# Line in the Open ports card when no port is open.
settings-network-ports-none = No ports opened



# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = Remove { $port }

# Heading of the line that opens a port.
settings-network-port-add = Open port


# Placeholder in the box where the port number is typed.
settings-network-port-number = Port number

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = Protocol

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = Both

# Button that opens the typed port.
settings-network-port-open = Open

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = Type a number from 1 to 65535.

# Red words when the port is already open.
settings-network-port-already = Port is already open

# Said under the line once the port is open.
settings-network-port-opened = Opened

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = Import file
# Line in the VPN card when none is imported.
settings-network-vpn-none = No VPNs yet
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = Choose VPN file
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = VPN files
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = Importing…
# Part of a VPN's small line: the kind is WireGuard. Keep the name as it is.
settings-network-vpn-wireguard = WireGuard
# Part of a VPN's small line: the kind is OpenVPN. Keep the name as it is.
settings-network-vpn-openvpn = OpenVPN
# Part of a VPN's small line: the kind is L2TP. Keep the name as it is.
settings-network-vpn-l2tp = L2TP
# Part of a VPN's small line: the kind is OpenConnect. Keep the name as it is.
settings-network-vpn-openconnect = OpenConnect
# Part of a VPN's small line: the kind is PPTP. Keep the name as it is.
settings-network-vpn-pptp = PPTP
# Part of a VPN's small line: the kind is strongSwan. Keep the name as it is.
settings-network-vpn-strongswan = strongSwan
# Part of a VPN's small line: the kind is SSTP. Keep the name as it is.
settings-network-vpn-sstp = SSTP
# Tip of the minus button that removes an imported VPN, pressed twice.
settings-network-vpn-remove = Remove VPN
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = Choose a .conf or .ovpn file.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = Choose the file itself, not a link or folder.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = The file is too large.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = Couldn't read the file.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = The file isn't a VPN file.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = Couldn't import the file. Check that it is a WireGuard or OpenVPN file.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = OpenVPN isn't installed on this computer.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = The file refers to files outside its folder.
settings-network-vpn-unsupported = Needs files that cannot be copied.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = Couldn't connect. Try again.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = The VPN needs a username and password. Trindle can't ask for them yet.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = Couldn't remove the VPN. Try again.
