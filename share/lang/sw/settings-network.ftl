
# machine translated (Swahili), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } imezimwa kwa swichi au kitufe kwenye kompyuta yenyewe. Iwashe, kisha jaribu tena.

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = Mfumo unazuia { $radio }, na Trindle haikuweza kuondoa kizuizi hicho.


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = Nenosiri lililohifadhiwa halikukubaliwa. Ondoa mtandao, kisha jiunge tena.

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle haikupata mtandao. Angalia jina lake na kwamba uko karibu.

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = Imejiunga na mtandao lakini haikupata anwani. Jaribu tena, au anzisha upya kipanga njia.

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = Haikuweza kujiunga na mtandao. Sogea karibu na kipanga njia, kisha jaribu tena.

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = Nenosiri haliwezi kutumika kwa Wi-Fi. Liangalie, kisha jaribu tena.

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = Haikuweza kujiunga na mtandao. Jaribu tena.

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = kufungua kwa nenosiri

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = kufungua na kubadilisha kwa nenosiri

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = yeyote aliye karibu anaweza kufungua

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = yeyote aliye karibu anaweza kubadilisha

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }

# Tip of the round button that stops sharing a folder; the folder's name follows.
# SAFETY: needs a human review before it ships
settings-network-stop-sharing = Acha kushiriki { $name }

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = Haisimamiwi

# State of a network device that cannot be used.
settings-network-state-unavailable = Haipatikani

# State of a network device that is not connected.
settings-network-state-disconnected = Imekatwa

# State of a network device that is getting ready to connect.
settings-network-state-preparing = Inajiandaa

# State of a network device that is being set up.
settings-network-state-configuring = Inaandaliwa

# State of a network device that needs a password.
settings-network-state-needs-password = Inahitaji nenosiri

# State of a network device that is getting an address.
settings-network-state-address = Inapata anwani

# State of a network device whose connection is being checked.
settings-network-state-checking = Inakaguliwa

# State of a network device that is waiting.
settings-network-state-waiting = Inasubiri

# State of a network device that is connected.
settings-network-state-connected = Imeunganishwa

# State of a network device that is disconnecting.
settings-network-state-disconnecting = Inakatwa

# State of a network device that failed.
settings-network-state-failed = Imeshindwa

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = Imeunganishwa kwa kebo, na kwa { $name } kupitia Wi-Fi.

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] Imeunganishwa na { $name }. Mawimbi ni yenye nguvu.
        [good] Imeunganishwa na { $name }. Mawimbi ni mazuri.
        [fair] Imeunganishwa na { $name }. Mawimbi ni ya wastani.
       *[other] Imeunganishwa na { $name }. Mawimbi ni hafifu.
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = Imeunganishwa kwa kebo.

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi imezimwa.

# Headline of the page when not connected.
settings-network-top-none = Haijaunganishwa. Chagua mtandao hapa chini.

# Headline of the page while the networks are looked for.
settings-network-top-looking = Inatafuta mitandao…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = Trindle haiwezi kuonyesha mitandao kwa sababu NetworkManager haiendeshwi.

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = Basi ya mfumo

# Name of the page in the list of settings pages and its heading.
settings-network-title = Mtandao

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi pasiwaya intaneti ethernet kebo nenosiri unganisha firewall kushiriki printa folda wireless internet wired password connect sharing share printer folder vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] Mawimbi yenye nguvu kutoka { $name }.
        [good] Mawimbi mazuri kutoka { $name }.
        [fair] Mawimbi ya wastani kutoka { $name }.
       *[other] Mawimbi hafifu kutoka { $name }.
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Bado hakuna kiendeshi cha chipu ya Wi-Fi.

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = Hakuna Wi-Fi inayofanya kazi.

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = Imezimwa. Iwashe ili ujiunge na mtandao.

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = Haijajiunga na mtandao

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Tumia Wi-Fi

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi na kebo

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = Miunganisho kutoka kompyuta nyingine

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = Inatafuta folda zilizoshirikiwa…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = Folda zilizoshirikiwa hazikuweza kusomwa

# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = Bado hazipatikani

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = Hakuna folda zilizoshirikiwa

# Heading of the Sharing card.
settings-network-sharing = Kushiriki

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = Inasimamisha…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = Inasubiri nenosiri…

# Shown beside the sharing switch after other computers were allowed in.
# SAFETY: needs a human review before it ships
settings-network-sharing-allowed = Kushiriki kumewashwa

# Shown beside the sharing switch after other computers were kept out.
# SAFETY: needs a human review before it ships
settings-network-kept-out = Zimezuiwa

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Haikuweza kuwasha Wi-Fi. Jaribu tena.

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Haikuweza kuzima Wi-Fi. Jaribu tena.

# Name of a wired network device that has no name of its own.
settings-network-ethernet = Ethernet

# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = Kata muunganisho

# Tip of the button that connects a network or a cable.
settings-network-connect = Unganisha

# Shown under a network or cable while it is being connected.
settings-network-connecting = Inaunganisha…

# Line in the Networks in range card when there are none.
settings-network-none-in-range = Hakuna mitandao iliyo karibu

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = Mitandao iliyo karibu

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = Washa Wi-Fi ili kuona mitandao iliyo karibu.

# Part of a network's small line: it is saved on this computer.
settings-network-saved = Imehifadhiwa

# Part of a network's small line: it needs a password.
settings-network-secured = Imelindwa

# Part of a network's small line: it has no password and is not encrypted.
settings-network-open = Wazi, haijasimbwa

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s

# Tip of the bin button that forgets a saved network.
settings-network-forget = Ondoa mtandao

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = Haikuweza kuondoa mtandao. Jaribu tena.

# Placeholder of the box where a network's password is typed.
# SAFETY: needs a human review before it ships
settings-network-password = Nenosiri

# Tip of the button that joins the network.
settings-network-join = Jiunge

# Tip of the button that closes the box without joining.
# SAFETY: needs a human review before it ships
settings-network-cancel = Ghairi

# Shown under a network while it is being joined.
settings-network-joining = Inajiunga…

# Said in red when a Wi-Fi password is too short.
# SAFETY: needs a human review before it ships
settings-network-password-short = Manenosiri ya Wi-Fi yana angalau herufi 8.

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = Jiunge na mtandao uliofichwa

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = Jina la mtandao

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = Nenosiri (si lazima)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = Andika jina la mtandao.

# Shown under a network after it was joined.
settings-network-joined = Imejiunga

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } Mtandao ulihifadhiwa hata hivyo. Uondoe kabla ya kujiunga tena.

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = Haikuweza kukata muunganisho. Jaribu tena.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = Milango iliyofunguliwa

# Help text (i button) of the Open ports card.
settings-network-ports-about = Kila mlango umefungwa isipokuwa kompyuta iliwasiliana kwanza na ile nyingine. Programu inayosubiri miunganisho, kama seva ya mchezo au zana ya kusawazisha, haiwezi kufikiwa hadi mlango wake ufunguliwe. Mlango uliofunguliwa huruhusu kompyuta yoyote kwenye mtandao ule ule wa ndani, kamwe si intaneti pana. Kwenye mtandao wa mkahawa, hoteli au ofisi, hiyo inajumuisha kila mtu aliye pale. Kufungua au kufunga mlango kunahitaji nenosiri la msimamizi.

# Line in the Open ports card when no port is open.
settings-network-ports-none = Hakuna milango iliyofunguliwa

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = Ondoa { $port }

# Heading of the line that opens a port.
settings-network-port-add = Fungua mlango

# Placeholder in the box where the port number is typed.
settings-network-port-number = Nambari ya mlango

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = Itifaki

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = Zote mbili

# Button that opens the typed port.
settings-network-port-open = Fungua

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = Andika nambari kutoka 1 hadi 65535.

# Red words when the port is already open.
settings-network-port-already = Mlango tayari uko wazi

# Said under the line once the port is open.
settings-network-port-opened = Umefunguliwa

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = Inahitaji jina la mtumiaji

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = Mtandao unahitaji jina la mtumiaji pamoja na nenosiri. Trindle bado haiwezi kujiunga na mitandao hiyo.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = Usalama wa mtandao bado hautumiki.

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = Leta faili
# Line in the VPN card when none is imported.
settings-network-vpn-none = Bado hakuna VPN
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = Chagua faili ya VPN
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = Faili za VPN
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = Inaleta…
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
settings-network-vpn-remove = Ondoa VPN
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = Chagua faili ya .conf au .ovpn.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = Chagua faili yenyewe, si kiungo wala folda.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = Faili ni kubwa mno.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = Faili haikuweza kusomwa.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = Faili hii si faili ya VPN.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = Faili haikuweza kuletwa. Angalia kama ni faili ya WireGuard au OpenVPN.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = OpenVPN haijasakinishwa kwenye kompyuta hii.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = Faili inarejelea faili nje ya folda yake.
settings-network-vpn-unsupported = Inahitaji faili ambazo haziwezi kunakiliwa.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = Haikuweza kuunganisha. Jaribu tena.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = VPN inahitaji jina la mtumiaji na nenosiri. Trindle bado haiwezi kuviomba.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = VPN haikuweza kuondolewa. Jaribu tena.
