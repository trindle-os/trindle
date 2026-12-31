
# machine translated (Urdu), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } کمپیوٹر کے اپنے سوئچ یا کلید سے بند ہے۔ اسے چالو کریں، پھر دوبارہ کوشش کریں۔

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = { $radio } سسٹم نے بلاک کیا ہوا ہے، اور یہ بلاک ہٹایا نہیں جا سکا۔


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = محفوظ پاس ورڈ قبول نہیں ہوا۔ نیٹ ورک ہٹائیں، پھر دوبارہ شامل ہوں۔

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle کو نیٹ ورک نہیں ملا۔ اس کا نام دیکھیں، اور یہ کہ وہ حد میں ہے۔

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = نیٹ ورک میں شامل ہو گیا مگر کوئی پتہ نہیں ملا۔ دوبارہ کوشش کریں، یا راؤٹر دوبارہ شروع کریں۔

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = نیٹ ورک میں شامل نہیں ہو سکا۔ راؤٹر کے قریب جائیں، پھر دوبارہ کوشش کریں۔

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = پاس ورڈ Wi-Fi کے لیے استعمال نہیں ہو سکتا۔ اسے چیک کریں، پھر دوبارہ کوشش کریں۔

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = نیٹ ورک میں شامل نہیں ہو سکا۔ دوبارہ کوشش کریں۔

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = پاس ورڈ سے کھلتا ہے

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = پاس ورڈ سے کھولا اور بدلا جا سکتا ہے

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = آس پاس کا کوئی بھی کھول سکتا ہے

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = آس پاس کا کوئی بھی بدل سکتا ہے

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }

# Tip of the round button that stops sharing a folder; the folder's name follows.
# SAFETY: needs a human review before it ships
settings-network-stop-sharing = { $name } کی شیئرنگ بند کریں

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = غیر زیر انتظام

# State of a network device that cannot be used.
settings-network-state-unavailable = دستیاب نہیں

# State of a network device that is not connected.
settings-network-state-disconnected = منقطع

# State of a network device that is getting ready to connect.
settings-network-state-preparing = تیار ہو رہا ہے

# State of a network device that is being set up.
settings-network-state-configuring = سیٹ اپ ہو رہا ہے

# State of a network device that needs a password.
# SAFETY: needs a human review before it ships
settings-network-state-needs-password = پاس ورڈ چاہیے

# State of a network device that is getting an address.
settings-network-state-address = پتہ حاصل ہو رہا ہے

# State of a network device whose connection is being checked.
settings-network-state-checking = جانچ ہو رہی ہے

# State of a network device that is waiting.
settings-network-state-waiting = انتظار میں

# State of a network device that is connected.
settings-network-state-connected = منسلک

# State of a network device that is disconnecting.
settings-network-state-disconnecting = منقطع ہو رہا ہے

# State of a network device that failed.
settings-network-state-failed = ناکام

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = تار سے منسلک ہے، اور Wi-Fi پر { $name } سے بھی۔

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] { $name } سے منسلک ہے۔ سگنل مضبوط ہے۔
        [good] { $name } سے منسلک ہے۔ سگنل اچھا ہے۔
        [fair] { $name } سے منسلک ہے۔ سگنل درمیانہ ہے۔
       *[other] { $name } سے منسلک ہے۔ سگنل کمزور ہے۔
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = تار سے منسلک ہے۔

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi بند ہے۔

# Headline of the page when not connected.
settings-network-top-none = منسلک نہیں۔ نیچے سے کوئی نیٹ ورک چنیں۔

# Headline of the page while the networks are looked for.
settings-network-top-looking = نیٹ ورک تلاش کیے جا رہے ہیں…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = Trindle نیٹ ورک نہیں دکھا سکتا کیونکہ NetworkManager نہیں چل رہا۔

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = سسٹم بس

# Name of the page in the list of settings pages and its heading.
settings-network-title = نیٹ ورک

# Words the settings search looks for on this page (not shown).
settings-network-keywords = وائی فائی wifi wi-fi وائرلیس انٹرنیٹ ایتھرنیٹ تار پاس ورڈ منسلک فائر وال شیئرنگ شیئر پرنٹر فولڈر vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] { $name } سے مضبوط سگنل۔
        [good] { $name } سے اچھا سگنل۔
        [fair] { $name } سے درمیانہ سگنل۔
       *[other] { $name } سے کمزور سگنل۔
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Wi-Fi چپ کے لیے ابھی ڈرائیور نہیں ہے۔

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = کام کرنے والا Wi-Fi نہیں ہے۔

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = بند۔ نیٹ ورک سے جڑنے کے لیے اسے چالو کریں۔

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = کسی نیٹ ورک پر نہیں

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Wi-Fi استعمال کریں

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi اور تار

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = دوسرے کمپیوٹرز سے کنکشن

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = شیئر کیے گئے فولڈرز تلاش کیے جا رہے ہیں…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = شیئر کیے گئے فولڈرز پڑھے نہیں جا سکے

# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = ابھی رسائی نہیں

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = کوئی مشترکہ فولڈر نہیں

# Heading of the Sharing card.
settings-network-sharing = شیئرنگ

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = بند کیا جا رہا ہے…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = پاس ورڈ کا انتظار ہے…

# Shown beside the sharing switch after other computers were allowed in.
# SAFETY: needs a human review before it ships
settings-network-sharing-allowed = شیئرنگ چالو ہے

# Shown beside the sharing switch after other computers were kept out.
# SAFETY: needs a human review before it ships
settings-network-kept-out = روک دیا گیا

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Wi-Fi چالو نہیں ہو سکا۔ دوبارہ کوشش کریں۔

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Wi-Fi بند نہیں ہو سکا۔ دوبارہ کوشش کریں۔

# Name of a wired network device that has no name of its own.
settings-network-ethernet = ایتھرنیٹ

# Tip of the button that disconnects a network or a cable.
# SAFETY: needs a human review before it ships
settings-network-disconnect = منقطع کریں

# Tip of the button that connects a network or a cable.
settings-network-connect = جوڑیں

# Shown under a network or cable while it is being connected.
settings-network-connecting = جڑ رہا ہے...

# Line in the Networks in range card when there are none.
settings-network-none-in-range = حد میں کوئی نیٹ ورک نہیں

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = حد میں موجود نیٹ ورکس

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = حد میں موجود نیٹ ورکس دیکھنے کے لیے Wi-Fi چالو کریں۔

# Part of a network's small line: it is saved on this computer.
settings-network-saved = محفوظ شدہ

# Part of a network's small line: it needs a password.
settings-network-secured = محفوظ

# Part of a network's small line: it has no password and is not encrypted.
settings-network-open = کھلا، مخفی نہیں

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s

# Tip of the bin button that forgets a saved network.
settings-network-forget = نیٹ ورک ہٹائیں

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = نیٹ ورک ہٹایا نہیں جا سکا۔ دوبارہ کوشش کریں۔

# Placeholder of the box where a network's password is typed.
# SAFETY: needs a human review before it ships
settings-network-password = پاس ورڈ

# Tip of the button that joins the network.
settings-network-join = شامل ہوں

# Tip of the button that closes the box without joining.
# SAFETY: needs a human review before it ships
settings-network-cancel = منسوخ کریں

# Shown under a network while it is being joined.
settings-network-joining = شامل ہو رہا ہے...

# Said in red when a Wi-Fi password is too short.
# SAFETY: needs a human review before it ships
settings-network-password-short = Wi-Fi پاس ورڈ کم از کم 8 حروف کے ہوتے ہیں۔

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = پوشیدہ نیٹ ورک میں شامل ہوں

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = نیٹ ورک کا نام

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = پاس ورڈ (اختیاری)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = نیٹ ورک کا نام لکھیں۔

# Shown under a network after it was joined.
settings-network-joined = شامل ہو گیا

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } نیٹ ورک پھر بھی محفوظ ہو گیا۔ دوبارہ شامل ہونے سے پہلے اسے ہٹائیں۔

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = منقطع نہیں ہو سکا۔ دوبارہ کوشش کریں۔

# Heading of the card that lists the ports opened by hand.
settings-network-ports = کھلے پورٹ

# Help text (i button) of the Open ports card.
settings-network-ports-about = ہر پورٹ بند رہتا ہے، سوائے اس کے کہ کمپیوٹر نے دوسرے کمپیوٹر سے پہلے رابطہ کیا ہو۔ جو پروگرام کنکشن کا انتظار کرتا ہے، جیسے گیم سرور یا سنک ٹول، اس تک تب تک نہیں پہنچا جا سکتا جب تک اس کا پورٹ نہ کھولا جائے۔ کھلا پورٹ اسی مقامی نیٹ ورک کے کسی بھی کمپیوٹر کو اندر آنے دیتا ہے، وسیع انٹرنیٹ کو کبھی نہیں۔ کیفے، ہوٹل یا دفتر کے نیٹ ورک پر اس میں وہاں موجود سب لوگ شامل ہیں۔ پورٹ کھولنے یا بند کرنے کے لیے ایڈمنسٹریٹر کا پاس ورڈ چاہیے۔

# Line in the Open ports card when no port is open.
settings-network-ports-none = کوئی پورٹ نہیں کھلا

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = { $port } ہٹائیں

# Heading of the line that opens a port.
settings-network-port-add = پورٹ کھولیں

# Placeholder in the box where the port number is typed.
settings-network-port-number = پورٹ نمبر

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = پروٹوکول

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = دونوں

# Button that opens the typed port.
settings-network-port-open = کھولیں

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = 1 سے 65535 تک کا نمبر لکھیں۔

# Red words when the port is already open.
settings-network-port-already = پورٹ پہلے سے کھلا ہے

# Said under the line once the port is open.
settings-network-port-opened = کھل گیا

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = صارف نام چاہیے

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = نیٹ ورک کو پاس ورڈ کے ساتھ صارف نام بھی چاہیے۔ Trindle ابھی ایسے نیٹ ورکس میں شامل نہیں ہو سکتا۔
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = نیٹ ورک کی سیکیورٹی ابھی تعاون یافتہ نہیں ہے۔

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = فائل درآمد کریں
# Line in the VPN card when none is imported.
settings-network-vpn-none = ابھی کوئی VPN نہیں
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = VPN فائل منتخب کریں
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = VPN فائلیں
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = درآمد ہو رہی ہے…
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
settings-network-vpn-remove = VPN ہٹائیں
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = .conf یا .ovpn فائل منتخب کریں۔
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = لنک یا فولڈر نہیں، فائل خود منتخب کریں۔
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = فائل بہت بڑی ہے۔
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = فائل پڑھی نہیں جا سکی۔
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = یہ VPN فائل نہیں ہے۔
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = فائل درآمد نہیں ہو سکی۔ دیکھیں کہ یہ WireGuard یا OpenVPN فائل ہے۔
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = اس کمپیوٹر پر OpenVPN نصب نہیں ہے۔
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = فائل اپنے فولڈر سے باہر کی فائلوں کا حوالہ دیتی ہے۔
settings-network-vpn-unsupported = ایسی فائلیں درکار ہیں جو کاپی نہیں ہو سکتیں۔
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = کنیکٹ نہیں ہو سکا۔ دوبارہ کوشش کریں۔
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = VPN کو صارف نام اور پاس ورڈ چاہیے۔ Trindle ابھی انہیں نہیں پوچھ سکتا۔
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = VPN ہٹایا نہیں جا سکا۔ دوبارہ کوشش کریں۔
