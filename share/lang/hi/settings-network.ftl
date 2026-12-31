
# machine translated (Hindi), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } कंप्यूटर के ही किसी स्विच या कुंजी से बंद है। उसे चालू करें, फिर दोबारा कोशिश करें।

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = सिस्टम { $radio } को रोक रहा है, और Trindle वह रोक हटा नहीं सका।


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = सहेजा हुआ पासवर्ड स्वीकार नहीं हुआ। नेटवर्क हटाएँ, फिर दोबारा जुड़ें।

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle को नेटवर्क नहीं मिला। उसका नाम जाँचें, और यह भी कि वह पहुँच में है।

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = नेटवर्क से जुड़ गया पर कोई पता नहीं मिला। फिर से आज़माएँ, या राउटर रीस्टार्ट करें।

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = नेटवर्क से जुड़ा नहीं जा सका। राउटर के पास जाएँ, फिर से आज़माएँ।

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = यह पासवर्ड Wi-Fi के लिए इस्तेमाल नहीं हो सकता। उसे जाँचें, फिर से आज़माएँ।

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = नेटवर्क से जुड़ा नहीं जा सका। फिर से आज़माएँ।

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = पासवर्ड से खोलें

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = पासवर्ड से खोलें और बदलें

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = पास का कोई भी खोल सकता है

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = पास का कोई भी बदल सकता है

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }

# SAFETY: needs a human review before it ships
# Tip of the round button that stops sharing a folder; the folder's name follows.
settings-network-stop-sharing = { $name } को साझा करना बंद करें

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = प्रबंधित नहीं

# State of a network device that cannot be used.
settings-network-state-unavailable = उपलब्ध नहीं

# State of a network device that is not connected.
settings-network-state-disconnected = जुड़ा नहीं है

# State of a network device that is getting ready to connect.
settings-network-state-preparing = तैयारी हो रही है

# State of a network device that is being set up.
settings-network-state-configuring = सेट अप हो रहा है

# State of a network device that needs a password.
settings-network-state-needs-password = पासवर्ड चाहिए

# State of a network device that is getting an address.
settings-network-state-address = पता लिया जा रहा है

# State of a network device whose connection is being checked.
settings-network-state-checking = जाँच हो रही है

# State of a network device that is waiting.
settings-network-state-waiting = प्रतीक्षा में

# State of a network device that is connected.
settings-network-state-connected = जुड़ा है

# State of a network device that is disconnecting.
settings-network-state-disconnecting = जुड़ाव हटाया जा रहा है

# State of a network device that failed.
settings-network-state-failed = विफल

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = केबल से जुड़े हैं, और Wi-Fi पर { $name } से भी।

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] { $name } से जुड़े हैं। सिग्नल मज़बूत है।
        [good] { $name } से जुड़े हैं। सिग्नल अच्छा है।
        [fair] { $name } से जुड़े हैं। सिग्नल ठीक-ठाक है।
       *[other] { $name } से जुड़े हैं। सिग्नल कमज़ोर है।
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = केबल से जुड़े हैं।

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi बंद है।

# Headline of the page when not connected.
settings-network-top-none = जुड़े नहीं हैं। नीचे से कोई नेटवर्क चुनें।

# Headline of the page while the networks are looked for.
settings-network-top-looking = नेटवर्क ढूँढे जा रहे हैं…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = Trindle नेटवर्क नहीं दिखा सकता, क्योंकि NetworkManager चल नहीं रहा।

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = सिस्टम बस

# Name of the page in the list of settings pages and its heading.
settings-network-title = नेटवर्क

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi wireless internet ethernet wired password connect firewall sharing share printer folder वाई-फ़ाई वायरलेस इंटरनेट ईथरनेट पासवर्ड जुड़ें फ़ायरवॉल साझा प्रिंटर फ़ोल्डर नेटवर्क vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] { $name } से मज़बूत सिग्नल।
        [good] { $name } से अच्छा सिग्नल।
        [fair] { $name } से ठीक-ठाक सिग्नल।
       *[other] { $name } से कमज़ोर सिग्नल।
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Wi-Fi चिप के लिए अभी ड्राइवर नहीं है।

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = काम करने वाला Wi-Fi नहीं है।

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = बंद है। नेटवर्क से जुड़ने के लिए इसे चालू करें।

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = किसी नेटवर्क पर नहीं

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Wi-Fi इस्तेमाल करें

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi और केबल

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = दूसरे कंप्यूटरों से कनेक्शन

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = साझा फ़ोल्डर ढूँढे जा रहे हैं…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = साझा फ़ोल्डर पढ़े नहीं जा सके

# SAFETY: needs a human review before it ships
# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = अभी पहुँच में नहीं

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = कोई साझा फ़ोल्डर नहीं

# Heading of the Sharing card.
settings-network-sharing = साझा करना

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = बंद किया जा रहा है…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = पासवर्ड का इंतज़ार है…

# SAFETY: needs a human review before it ships
# Shown beside the sharing switch after other computers were allowed in.
settings-network-sharing-allowed = साझा करना चालू है

# SAFETY: needs a human review before it ships
# Shown beside the sharing switch after other computers were kept out.
settings-network-kept-out = रोका गया

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Wi-Fi चालू नहीं हो सका। फिर से आज़माएँ।

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Wi-Fi बंद नहीं हो सका। फिर से आज़माएँ।

# Name of a wired network device that has no name of its own.
settings-network-ethernet = ईथरनेट

# SAFETY: needs a human review before it ships
# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = जुड़ाव हटाएँ

# Tip of the button that connects a network or a cable.
settings-network-connect = जुड़ें

# Shown under a network or cable while it is being connected.
settings-network-connecting = जुड़ रहा है…

# Line in the Networks in range card when there are none.
settings-network-none-in-range = पहुँच में कोई नेटवर्क नहीं

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = पहुँच वाले नेटवर्क

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = पहुँच वाले नेटवर्क देखने के लिए Wi-Fi चालू करें।

# Part of a network's small line: it is saved on this computer.
settings-network-saved = सहेजा हुआ

# Part of a network's small line: it needs a password.
settings-network-secured = सुरक्षित

# SAFETY: needs a human review before it ships
# Part of a network's small line: it has no password and is not encrypted.
settings-network-open = खुला, एन्क्रिप्टेड नहीं

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s

# Tip of the bin button that forgets a saved network.
settings-network-forget = नेटवर्क हटाएँ

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = नेटवर्क हटाया नहीं जा सका। फिर से आज़माएँ।

# Placeholder of the box where a network's password is typed.
settings-network-password = पासवर्ड

# Tip of the button that joins the network.
settings-network-join = जुड़ें

# SAFETY: needs a human review before it ships
# Tip of the button that closes the box without joining.
settings-network-cancel = रद्द करें

# Shown under a network while it is being joined.
settings-network-joining = जुड़ रहा है…

# SAFETY: needs a human review before it ships
# Said in red when a Wi-Fi password is too short.
settings-network-password-short = Wi-Fi पासवर्ड में कम से कम 8 अक्षर होते हैं।

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = छिपे नेटवर्क से जुड़ें

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = नेटवर्क का नाम

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = पासवर्ड (वैकल्पिक)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = नेटवर्क का नाम लिखें।

# Shown under a network after it was joined.
settings-network-joined = जुड़ गया

# SAFETY: needs a human review before it ships
# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } नेटवर्क फिर भी सहेज लिया गया। दोबारा जुड़ने से पहले इसे हटाएँ।

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = डिस्कनेक्ट नहीं हो सका। फिर से आज़माएँ।

# Heading of the card that lists the ports opened by hand.
settings-network-ports = खुले पोर्ट

# Help text (i button) of the Open ports card.
settings-network-ports-about = हर पोर्ट बंद रहता है, जब तक कंप्यूटर ने पहले दूसरे कंप्यूटर से संपर्क न किया हो। जो प्रोग्राम कनेक्शन का इंतज़ार करता है, जैसे गेम सर्वर या सिंक टूल, उस तक तब तक नहीं पहुँचा जा सकता जब तक उसका पोर्ट न खोला जाए। खुला पोर्ट उसी स्थानीय नेटवर्क के किसी भी कंप्यूटर को आने देता है, पूरे इंटरनेट को कभी नहीं। कैफ़े, होटल या दफ़्तर के नेटवर्क पर इसमें वहाँ के सभी लोग शामिल हैं। पोर्ट खोलने या बंद करने के लिए प्रशासक का पासवर्ड चाहिए।

# Line in the Open ports card when no port is open.
settings-network-ports-none = कोई पोर्ट खुला नहीं है

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = { $port } हटाएँ

# Heading of the line that opens a port.
settings-network-port-add = पोर्ट खोलें

# Placeholder in the box where the port number is typed.
settings-network-port-number = पोर्ट नंबर

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = प्रोटोकॉल

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = दोनों

# Button that opens the typed port.
settings-network-port-open = खोलें

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = 1 से 65535 के बीच की संख्या लिखें।

# Red words when the port is already open.
settings-network-port-already = पोर्ट पहले से खुला है

# Said under the line once the port is open.
settings-network-port-opened = खुल गया

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = यूज़रनेम चाहिए

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = नेटवर्क को पासवर्ड के साथ यूज़रनेम भी चाहिए। Trindle अभी ऐसे नेटवर्क से नहीं जुड़ सकता।
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = नेटवर्क की सुरक्षा अभी समर्थित नहीं है।

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = फ़ाइल आयात करें
# Line in the VPN card when none is imported.
settings-network-vpn-none = अभी कोई VPN नहीं
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = VPN फ़ाइल चुनें
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = VPN फ़ाइलें
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = आयात हो रहा है…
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
settings-network-vpn-remove = VPN हटाएँ
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = .conf या .ovpn फ़ाइल चुनें।
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = लिंक या फ़ोल्डर नहीं, फ़ाइल ही चुनें।
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = फ़ाइल बहुत बड़ी है।
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = फ़ाइल पढ़ी नहीं जा सकी।
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = यह VPN फ़ाइल नहीं है।
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = फ़ाइल आयात नहीं हो सकी। जाँचें कि वह WireGuard या OpenVPN फ़ाइल है।
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = इस कंप्यूटर पर OpenVPN स्थापित नहीं है।
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = फ़ाइल अपने फ़ोल्डर के बाहर की फ़ाइलों का उल्लेख करती है।
settings-network-vpn-unsupported = ऐसी फ़ाइलें चाहिए जिन्हें कॉपी नहीं किया जा सकता।
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = कनेक्ट नहीं हो सका। फिर से कोशिश करें।
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = VPN को उपयोगकर्ता नाम और पासवर्ड चाहिए। Trindle अभी उन्हें नहीं पूछ सकता।
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = VPN हटाया नहीं जा सका। फिर से कोशिश करें।
