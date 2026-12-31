
# machine translated (Arabic), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = تم إيقاف { $radio } بمفتاح أو زر على الحاسوب نفسه. شغّله ثم حاول مرة أخرى.

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = النظام يحظر { $radio }، وتعذّر على Trindle إزالة الحظر.


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = لم تُقبل كلمة المرور المحفوظة. أزل الشبكة، ثم انضم إليها من جديد.

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = تعذّر على Trindle العثور على الشبكة. تحقق من اسمها ومن أنها في النطاق.

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = تم الانضمام إلى الشبكة دون الحصول على عنوان. حاول مرة أخرى، أو أعد تشغيل الراوتر.

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = تعذّر الانضمام إلى الشبكة. اقترب من الراوتر ثم حاول مرة أخرى.

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = لا يمكن استخدام كلمة المرور لشبكة Wi-Fi. تحقق منها ثم حاول مرة أخرى.

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = تعذّر الانضمام إلى الشبكة. حاول مرة أخرى.

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = يُفتح بكلمة مرور

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = يُفتح ويُغيَّر بكلمة مرور

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = أي شخص قريب يستطيع فتحه

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = أي شخص قريب يستطيع تغييره

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }

# Tip of the round button that stops sharing a folder; the folder's name follows.
# SAFETY: needs a human review before it ships
settings-network-stop-sharing = أوقف مشاركة { $name }

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = غير مُدار

# State of a network device that cannot be used.
settings-network-state-unavailable = غير متاح

# State of a network device that is not connected.
settings-network-state-disconnected = غير متصل

# State of a network device that is getting ready to connect.
settings-network-state-preparing = قيد التحضير

# State of a network device that is being set up.
settings-network-state-configuring = قيد الإعداد

# State of a network device that needs a password.
# SAFETY: needs a human review before it ships
settings-network-state-needs-password = يحتاج إلى كلمة مرور

# State of a network device that is getting an address.
settings-network-state-address = يحصل على عنوان

# State of a network device whose connection is being checked.
settings-network-state-checking = قيد الفحص

# State of a network device that is waiting.
settings-network-state-waiting = في الانتظار

# State of a network device that is connected.
settings-network-state-connected = متصل

# State of a network device that is disconnecting.
settings-network-state-disconnecting = يقطع الاتصال

# State of a network device that failed.
settings-network-state-failed = فشل

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = متصل بالكابل، وبالشبكة { $name } عبر Wi-Fi.

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] متصل بالشبكة { $name }. الإشارة قوية.
        [good] متصل بالشبكة { $name }. الإشارة جيدة.
        [fair] متصل بالشبكة { $name }. الإشارة متوسطة.
       *[other] متصل بالشبكة { $name }. الإشارة ضعيفة.
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = متصل بالكابل.

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi متوقف.

# Headline of the page when not connected.
settings-network-top-none = غير متصل. اختر شبكة أدناه.

# Headline of the page while the networks are looked for.
settings-network-top-looking = جارٍ البحث عن شبكات…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = لا يستطيع Trindle عرض الشبكات لأن NetworkManager لا يعمل.

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = ناقل النظام

# Name of the page in the list of settings pages and its heading.
settings-network-title = الشبكة

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi لاسلكي إنترنت ethernet كابل سلكي كلمة مرور اتصال جدار حماية مشاركة طابعة مجلد vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] إشارة قوية من { $name }.
        [good] إشارة جيدة من { $name }.
        [fair] إشارة متوسطة من { $name }.
       *[other] إشارة ضعيفة من { $name }.
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = لا يوجد بعد مشغّل لشريحة Wi-Fi.

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = لا يوجد Wi-Fi يعمل.

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = متوقف. شغّله للانضمام إلى شبكة.

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = غير متصل بشبكة

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = استخدم Wi-Fi

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi والكابل

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = الاتصالات من حواسيب أخرى

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = جارٍ البحث عن المجلدات المشتركة…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = تعذّرت قراءة المجلدات المشتركة

# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = لا يمكن الوصول إليها بعد

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = لا توجد مجلدات مشتركة

# Heading of the Sharing card.
settings-network-sharing = المشاركة

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = جارٍ الإيقاف…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = بانتظار كلمة المرور…

# Shown beside the sharing switch after other computers were allowed in.
# SAFETY: needs a human review before it ships
settings-network-sharing-allowed = المشاركة مفعّلة

# Shown beside the sharing switch after other computers were kept out.
settings-network-kept-out = محظور

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = تعذّر تشغيل Wi-Fi. حاول مرة أخرى.

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = تعذّر إيقاف Wi-Fi. حاول مرة أخرى.

# Name of a wired network device that has no name of its own.
settings-network-ethernet = Ethernet

# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = قطع الاتصال

# Tip of the button that connects a network or a cable.
settings-network-connect = اتصال

# Shown under a network or cable while it is being connected.
settings-network-connecting = جارٍ الاتصال…

# Line in the Networks in range card when there are none.
settings-network-none-in-range = لا توجد شبكات في النطاق

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = الشبكات في النطاق

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = شغّل Wi-Fi لرؤية الشبكات في النطاق.

# Part of a network's small line: it is saved on this computer.
settings-network-saved = محفوظة

# Part of a network's small line: it needs a password.
# SAFETY: needs a human review before it ships
settings-network-secured = محمية

# Part of a network's small line: it has no password and is not encrypted.
# SAFETY: needs a human review before it ships
settings-network-open = مفتوحة، غير مشفّرة

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } ميغابت/ث

# Tip of the bin button that forgets a saved network.
settings-network-forget = إزالة الشبكة

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = تعذّرت إزالة الشبكة. حاول مرة أخرى.

# Placeholder of the box where a network's password is typed.
# SAFETY: needs a human review before it ships
settings-network-password = كلمة المرور

# Tip of the button that joins the network.
settings-network-join = انضمام

# Tip of the button that closes the box without joining.
# SAFETY: needs a human review before it ships
settings-network-cancel = إلغاء

# Shown under a network while it is being joined.
settings-network-joining = جارٍ الانضمام…

# Said in red when a Wi-Fi password is too short.
# SAFETY: needs a human review before it ships
settings-network-password-short = كلمات مرور Wi-Fi لا تقل عن 8 أحرف.

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = الانضمام إلى شبكة مخفية

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = اسم الشبكة

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = كلمة المرور (اختيارية)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = اكتب اسم الشبكة.

# Shown under a network after it was joined.
settings-network-joined = تم الانضمام

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } حُفظت الشبكة مع ذلك. أزلها قبل الانضمام من جديد.

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = تعذّر قطع الاتصال. حاول مرة أخرى.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = المنافذ المفتوحة

# Help text (i button) of the Open ports card.
settings-network-ports-about = كل منفذ مغلق ما لم يتصل الحاسوب بالحاسوب الآخر أولًا. ولا يمكن الوصول إلى برنامج ينتظر الاتصالات، مثل خادم ألعاب أو أداة مزامنة، حتى يُفتح منفذه. المنفذ المفتوح يُدخل أي حاسوب على الشبكة المحلية نفسها، ولا يُدخل الإنترنت الأوسع أبدًا. وعلى شبكة مقهى أو فندق أو مكتب يشمل ذلك كل من هناك. يحتاج فتح منفذ أو إغلاقه إلى كلمة مرور المسؤول.

# Line in the Open ports card when no port is open.
settings-network-ports-none = لا منافذ مفتوحة

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = إزالة { $port }

# Heading of the line that opens a port.
settings-network-port-add = فتح منفذ

# Placeholder in the box where the port number is typed.
settings-network-port-number = رقم المنفذ

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = البروتوكول

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = الاثنان

# Button that opens the typed port.
settings-network-port-open = فتح

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = اكتب رقمًا من 1 إلى 65535.

# Red words when the port is already open.
settings-network-port-already = المنفذ مفتوح بالفعل

# Said under the line once the port is open.
settings-network-port-opened = فُتح

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = يحتاج إلى اسم مستخدم

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = تحتاج الشبكة إلى اسم مستخدم إضافةً إلى كلمة المرور. لا يستطيع Trindle بعدُ الانضمام إلى شبكات تطلب اسم مستخدم.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = أمان الشبكة غير مدعوم بعد.

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = استيراد ملف
# Line in the VPN card when none is imported.
settings-network-vpn-none = لا توجد شبكات VPN بعد
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = اختيار ملف VPN
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = ملفات VPN
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = جارٍ الاستيراد…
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
settings-network-vpn-remove = إزالة VPN
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = اختيار ملف .conf أو .ovpn.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = اختيار الملف نفسه، لا رابطًا ولا مجلدًا.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = الملف كبير جدًا.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = تعذّرت قراءة الملف.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = هذا ليس ملف VPN.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = تعذّر استيراد الملف. التحقق من أنه ملف WireGuard أو OpenVPN.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = OpenVPN غير مثبّت على هذا الكمبيوتر.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = يشير الملف إلى ملفات خارج مجلده.
settings-network-vpn-unsupported = يحتاج إلى ملفات لا يمكن نسخها.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = تعذّر الاتصال. أعد المحاولة.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = تحتاج شبكة VPN إلى اسم مستخدم وكلمة مرور. لا يستطيع Trindle طلبهما بعد.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = تعذّرت إزالة VPN. أعد المحاولة.
