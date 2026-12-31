
# machine translated (German), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } ist über einen Schalter oder eine Taste am Computer selbst ausgeschaltet. Schalte das wieder ein und versuche es dann noch einmal.

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = Das System blockiert { $radio }, und Trindle konnte die Sperre nicht aufheben.


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = Das gespeicherte Passwort wurde nicht akzeptiert. Das Netzwerk entfernen, dann erneut verbinden.

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle konnte das Netzwerk nicht finden. Namen und Reichweite prüfen.

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = Mit dem Netzwerk verbunden, aber keine Adresse erhalten. Erneut versuchen oder den Router neu starten.

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = Verbindung mit dem Netzwerk nicht möglich. Näher an den Router gehen, dann erneut versuchen.

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = Das Passwort ist für Wi-Fi nicht verwendbar. Prüfen, dann erneut versuchen.

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = Verbindung mit dem Netzwerk nicht möglich. Erneut versuchen.

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = mit Passwort zu öffnen

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = mit Passwort zu öffnen und zu ändern

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = jeder in der Nähe kann öffnen

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = jeder in der Nähe kann ändern

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }

# Tip of the round button that stops sharing a folder; the folder's name follows.
# SAFETY: needs a human review before it ships
settings-network-stop-sharing = Freigabe von { $name } beenden

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = Nicht verwaltet

# State of a network device that cannot be used.
settings-network-state-unavailable = Nicht verfügbar

# State of a network device that is not connected.
settings-network-state-disconnected = Getrennt

# State of a network device that is getting ready to connect.
settings-network-state-preparing = Wird vorbereitet

# State of a network device that is being set up.
settings-network-state-configuring = Wird eingerichtet

# State of a network device that needs a password.
# SAFETY: needs a human review before it ships
settings-network-state-needs-password = Braucht ein Passwort

# State of a network device that is getting an address.
settings-network-state-address = Adresse wird bezogen

# State of a network device whose connection is being checked.
settings-network-state-checking = Wird geprüft

# State of a network device that is waiting.
settings-network-state-waiting = Wartet

# State of a network device that is connected.
settings-network-state-connected = Verbunden

# State of a network device that is disconnecting.
settings-network-state-disconnecting = Wird getrennt

# State of a network device that failed.
settings-network-state-failed = Fehlgeschlagen

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = Per Kabel verbunden und über Wi-Fi mit { $name }.

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] Verbunden mit { $name }. Das Signal ist stark.
        [good] Verbunden mit { $name }. Das Signal ist gut.
        [fair] Verbunden mit { $name }. Das Signal ist mittelstark.
       *[other] Verbunden mit { $name }. Das Signal ist schwach.
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = Per Kabel verbunden.

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi ist aus.

# Headline of the page when not connected.
settings-network-top-none = Nicht verbunden. Wähle unten ein Netzwerk.

# Headline of the page while the networks are looked for.
settings-network-top-looking = Netzwerke werden gesucht …

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = Trindle kann keine Netzwerke anzeigen, weil NetworkManager nicht läuft.

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = Der Systembus

# Name of the page in the list of settings pages and its heading.
settings-network-title = Netzwerk

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi wlan drahtlos internet ethernet kabel passwort verbinden firewall freigabe teilen drucker ordner vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] Starkes Signal von { $name }.
        [good] Gutes Signal von { $name }.
        [fair] Mittleres Signal von { $name }.
       *[other] Schwaches Signal von { $name }.
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Noch kein Treiber für den WLAN-Chip.

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = Kein funktionierendes Wi-Fi.

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = Aus. Schalte es ein, um dich mit einem Netzwerk zu verbinden.

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = Mit keinem Netzwerk verbunden

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Wi-Fi verwenden

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi und Kabel

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = Verbindungen von anderen Computern

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = Freigegebene Ordner werden gesucht …

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = Die freigegebenen Ordner konnten nicht gelesen werden

# Line in the Sharing card when folders are shared but the switch is off.
# SAFETY: needs a human review before it ships
settings-network-not-reachable = Noch nicht erreichbar

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = Keine freigegebenen Ordner

# Heading of the Sharing card.
# SAFETY: needs a human review before it ships
settings-network-sharing = Freigabe

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = Wird beendet …

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = Warten auf das Passwort …

# Shown beside the sharing switch after other computers were allowed in.
# SAFETY: needs a human review before it ships
settings-network-sharing-allowed = Freigabe ist an

# Shown beside the sharing switch after other computers were kept out.
# SAFETY: needs a human review before it ships
settings-network-kept-out = Blockiert

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Wi-Fi ließ sich nicht einschalten. Erneut versuchen.

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Wi-Fi ließ sich nicht ausschalten. Erneut versuchen.

# Name of a wired network device that has no name of its own.
settings-network-ethernet = Ethernet

# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = Trennen

# Tip of the button that connects a network or a cable.
settings-network-connect = Verbinden

# Shown under a network or cable while it is being connected.
settings-network-connecting = Verbindung wird hergestellt …

# Line in the Networks in range card when there are none.
settings-network-none-in-range = Keine Netzwerke in Reichweite

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = Netzwerke in Reichweite

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = Schalte Wi-Fi ein, um die Netzwerke in Reichweite zu sehen.

# Part of a network's small line: it is saved on this computer.
settings-network-saved = Gespeichert

# Part of a network's small line: it needs a password.
settings-network-secured = Gesichert

# Part of a network's small line: it has no password and is not encrypted.
# SAFETY: needs a human review before it ships
settings-network-open = Offen, nicht verschlüsselt

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s

# Tip of the bin button that forgets a saved network.
settings-network-forget = Netzwerk entfernen

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = Das Netzwerk ließ sich nicht entfernen. Erneut versuchen.

# Placeholder of the box where a network's password is typed.
# SAFETY: needs a human review before it ships
settings-network-password = Passwort

# Tip of the button that joins the network.
# SAFETY: needs a human review before it ships
settings-network-join = Verbinden

# Tip of the button that closes the box without joining.
# SAFETY: needs a human review before it ships
settings-network-cancel = Abbrechen

# Shown under a network while it is being joined.
settings-network-joining = Verbindung wird hergestellt …

# Said in red when a Wi-Fi password is too short.
# SAFETY: needs a human review before it ships
settings-network-password-short = Wi-Fi-Passwörter haben mindestens 8 Zeichen.

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = Verstecktem Netzwerk beitreten

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = Netzwerkname

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = Passwort (optional)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = Tippe den Namen des Netzwerks ein.

# Shown under a network after it was joined.
settings-network-joined = Verbunden

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } Das Netzwerk wurde trotzdem gespeichert. Entferne es, bevor du dich erneut verbindest.

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = Trennen nicht möglich. Erneut versuchen.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = Offene Ports

# Help text (i button) of the Open ports card.
settings-network-ports-about = Jeder Port ist geschlossen, außer der Computer hat zuerst den anderen kontaktiert. Ein Programm, das auf Verbindungen wartet, etwa ein Spieleserver oder ein Sync-Werkzeug, ist erst erreichbar, wenn sein Port geöffnet ist. Ein offener Port lässt jeden Computer im selben lokalen Netzwerk herein, nie das weite Internet. In einem Café-, Hotel- oder Büronetzwerk gehören dazu alle dort. Zum Öffnen oder Schließen eines Ports ist das Passwort des Administrators nötig.

# Line in the Open ports card when no port is open.
settings-network-ports-none = Keine Ports geöffnet

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = { $port } entfernen

# Heading of the line that opens a port.
settings-network-port-add = Port öffnen

# Placeholder in the box where the port number is typed.
settings-network-port-number = Portnummer

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = Protokoll

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = Beide

# Button that opens the typed port.
settings-network-port-open = Öffnen

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = Gib eine Zahl von 1 bis 65535 ein.

# Red words when the port is already open.
settings-network-port-already = Port ist bereits offen

# Said under the line once the port is open.
settings-network-port-opened = Geöffnet

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = Braucht einen Benutzernamen

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = Das Netzwerk braucht außer dem Passwort einen Benutzernamen. Trindle kann sich mit solchen Netzwerken noch nicht verbinden.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = Die Sicherheit des Netzwerks wird noch nicht unterstützt.

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = Datei importieren
# Line in the VPN card when none is imported.
settings-network-vpn-none = Noch keine VPNs
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = VPN-Datei wählen
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = VPN-Dateien
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = Import läuft …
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
settings-network-vpn-remove = VPN entfernen
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = Eine .conf- oder .ovpn-Datei wählen.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = Die Datei selbst wählen, keinen Link und keinen Ordner.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = Die Datei ist zu groß.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = Die Datei konnte nicht gelesen werden.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = Die Datei ist keine VPN-Datei.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = Die Datei konnte nicht importiert werden. Prüfen, ob es eine WireGuard- oder OpenVPN-Datei ist.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = OpenVPN ist auf diesem Computer nicht installiert.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = Die Datei verweist auf Dateien außerhalb ihres Ordners.
settings-network-vpn-unsupported = Benötigt Dateien, die nicht kopiert werden können.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = Verbindung nicht möglich. Erneut versuchen.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = Das VPN braucht Benutzername und Passwort. Trindle kann sie noch nicht abfragen.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = Das VPN konnte nicht entfernt werden. Erneut versuchen.
