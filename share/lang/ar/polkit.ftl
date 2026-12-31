
# machine translated (Arabic), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = كلمة مرور المسؤول

# SAFETY: needs a human review before it ships
# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = كلمة مرور { $user }

# SAFETY: needs a human review before it ships
# Button that lets the step go ahead once the password is typed.
polkit-allow = سماح

# SAFETY: needs a human review before it ships
# Button that stops the step and closes the question.
polkit-cancel = إلغاء

# SAFETY: needs a human review before it ships
# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = كلمة المرور غير صحيحة. حاول مرة أخرى.

# Name a screen reader speaks for the password question window.
polkit-spoken = كلمة المرور

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [zero] لا طلبات أخرى تنتظر.
        [one] هناك طلب آخر ينتظر.
        [two] هناك طلبان آخران ينتظران.
        [few] هناك { $n } طلبات أخرى تنتظر.
        [many] هناك { $n } طلبًا آخر ينتظر.
       *[other] هناك { $n } طلب آخر ينتظر.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = تحتاج الأقراص إلى كلمة مرور مسؤول لأخذ لقطة قبل توفير المساحة.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = تحتاج الأقراص إلى كلمة مرور مسؤول لإيقاف ملف التبديل أثناء توفير المساحة.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = تحتاج الأقراص إلى كلمة مرور مسؤول لتشغيل ملف التبديل من جديد.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = تشغيل التحديث التلقائي

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = إيقاف التحديث التلقائي

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = إضافة الشخص { $name }
polkit-step-password = تغيير كلمة مرور { $name }
polkit-step-admin-on = جعل { $name } مسؤولًا
polkit-step-admin-off = إزالة صلاحية المسؤول عن { $name }
polkit-step-delete = حذف الشخص { $name } وملفاته
polkit-step-face = تغيير صورة { $name }
polkit-step-face-remove = إزالة صورة { $name }
polkit-step-hands-clicker = إبقاء مساعد النقر مشغَّلًا عند تسجيل الدخول
polkit-step-hands-plugin = حفظ اختيار الفأرة ولوحة المفاتيح لـ { $name }
polkit-step-chip-reseal = تجديد فتح القرص بالشريحة
polkit-step-locale = إضافة اللغة { $name }
polkit-step-locale-remove = إزالة اللغة { $name }
polkit-step-hostname = تغيير اسم الحاسوب إلى { $name }
polkit-step-apt-refresh = البحث عن تحديثات Debian
polkit-step-apt-upgrade = تحديث حزم Debian وTrindle
polkit-step-apt-upgrade-named =
    { $count ->
        [zero] تحديث Trindle
        [one] تحديث حزمة Debian ‏{ $names } وTrindle
        [two] تحديث حزمتي Debian وTrindle: { $names }
        [few] تحديث { $count } حزم Debian وTrindle: { $names }
        [many] تحديث { $count } حزمة Debian وTrindle: { $names }
       *[other] تحديث { $count } حزمة Debian وTrindle: { $names }
    }
polkit-step-apt-upgrade-debian = تحديث حزم Debian
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [zero] تحديث حزم Debian
        [one] تحديث حزمة Debian ‏{ $names }
        [two] تحديث حزمتي Debian: { $names }
        [few] تحديث { $count } حزم Debian: { $names }
        [many] تحديث { $count } حزمة Debian: { $names }
       *[other] تحديث { $count } حزمة Debian: { $names }
    }
polkit-step-apt-upgrade-trindle = تحديث Trindle
polkit-step-source-add = تثبيت { $name }
polkit-step-source-custom = إضافة مصدر البرامج { $name }
polkit-step-source-remove = إزالة { $name }
polkit-step-charge-limit-on = تحديد الشحن بنسبة 80%
polkit-step-charge-limit-off = السماح بالشحن حتى 100%
polkit-step-boot-menu-shown = إظهار قائمة الإقلاع
polkit-step-boot-menu-hidden = إخفاء قائمة الإقلاع
polkit-step-update-checks-on = تشغيل البحث عن التحديثات
polkit-step-update-checks-off = إيقاف البحث عن التحديثات
polkit-step-security-updates-on = تشغيل التحديثات الأمنية التلقائية
polkit-step-security-updates-off = إيقاف التحديثات الأمنية التلقائية
polkit-step-radio-wifi = تشغيل Wi-Fi
polkit-step-radio-bluetooth = تشغيل Bluetooth
polkit-step-bluetooth-off = إيقاف Bluetooth
polkit-step-bluetooth-hide = إخفاء الحاسوب عن الأجهزة الأخرى
polkit-step-firewall-sharing-on = السماح للحواسيب الأخرى بالوصول إلى المجلدات المشتركة
polkit-step-firewall-sharing-off = منع الحواسيب الأخرى من الوصول إلى المجلدات المشتركة
polkit-step-firewall-on = تشغيل جدار الحماية
polkit-step-firewall-off = إيقاف جدار الحماية
polkit-step-firewall-plugin = فتح منافذ جدار الحماية للإضافة { $name }
polkit-step-firewall-plugin-close = إغلاق منافذ جدار الحماية للإضافة { $name }
polkit-step-firewall-port-open = فتح منفذ جدار الحماية { $name }
polkit-step-firewall-port-close = إغلاق منفذ جدار الحماية { $name }
polkit-step-firmware-update = تحديث البرنامج الثابت
polkit-step-firmware-update-named = تحديث البرنامج الثابت لـ { $names }
polkit-step-tailscale-on = تشغيل Tailscale
polkit-step-tailscale-off = إيقاف Tailscale
polkit-step-remove = إزالة { $name }
polkit-step-install = تثبيت { $name }
polkit-step-flatpak-on = تثبيت Flatpak
polkit-step-flatpak-off = إزالة Flatpak وتطبيقاته
polkit-step-wifi-driver-install = تثبيت مشغل Wi-Fi
polkit-step-dns-on = تشغيل DNS الخاص
polkit-step-dns-off = إيقاف DNS الخاص
polkit-step-dns-allow = عدم حظر { $name } أبدًا
polkit-step-dns-block = حظر { $name } من جديد
polkit-step-dns-provider = استخدام { $name } لـ DNS الخاص
polkit-step-plugin-catalogue-restart = إعادة تشغيل فهرس الإضافات
polkit-step-snapshot-create = أخذ لقطة
polkit-step-snapshot-delete = حذف اللقطة { $name }
polkit-step-snapshot-restore = استعادة اللقطة { $name }
polkit-step-snapshot-forget = حذف النظام المحفوظ بعد الاستعادة
polkit-step-zram-on = تشغيل الذاكرة المضغوطة
polkit-step-zram-off = إيقاف الذاكرة المضغوطة
polkit-step-home-snapshots-on = تشغيل لقطات المجلد الشخصي
polkit-step-home-snapshots-off = إيقاف لقطات المجلد الشخصي
polkit-step-home-snapshots-keep = تغيير مدة الاحتفاظ بلقطات المجلد الشخصي
polkit-step-home-snapshots-clear = حذف كل لقطات المجلد الشخصي
polkit-step-split-lock-on = تشغيل إبطاء القفل المنقسم
polkit-step-split-lock-off = إيقاف إبطاء القفل المنقسم
polkit-step-games-drive = استخدام القرص للألعاب
polkit-step-games-drive-forget = التوقف عن استخدام القرص للألعاب
polkit-step-voice-install = تثبيت Voice
polkit-step-voice-remove = إزالة Voice
polkit-step-voice-tools-remove = إزالة أدوات Voice
polkit-step-mount = ربط المشاركة { $name }
polkit-step-unmount = فصل المشاركة { $name }
polkit-step-unmount-all = فصل كل المشاركات
polkit-step-sharing-setup = إعداد مشاركة المجلدات
polkit-step-sharing-password = تغيير كلمة مرور المشاركة
polkit-step-read-only-on = تشغيل حماية النظام
polkit-step-read-only-off = إيقاف حماية النظام
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = تغيير إعدادات النظام
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } و{ $n } أخرى
## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = تشغيل { $name } بصفة مسؤول
# The live system's installer asking for the password.
polkit-run-installer = تثبيت Trindle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = تشغيل الإضافة { $name } بصفة مسؤول
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (بطلب من { $asker })
# When only the program that asked is known.
polkit-asked-only-by = وصول المسؤول لـ { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = تسجيل دخول { $name } تلقائيًا

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = إيقاف تسجيل دخول { $name } تلقائيًا

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = نقل فتح القرص إلى الشريحة

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = تعيين كلمة مرور القرص

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = عرض رمز الهاتف
polkit-step-chip-repair = إصلاح ملفات بدء التشغيل
polkit-step-smb-new = فتح مجلد مشترك على حاسوب لم يُستخدم من قبل
polkit-step-smb-outside = فتح مجلد مشترك خارج الشبكة المحلية
polkit-step-hands-clicker-off = إيقاف مساعد النقر
polkit-step-hands-plugin-drop = إزالة اختيار الفأرة ولوحة المفاتيح لـ { $name }

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = تشغيل القراءة بصوت عالٍ
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = تشغيل لوحة المفاتيح على الشاشة
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = اعتبار { $name } لوحة مفاتيح أو فأرة حقيقية
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = إقران { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = إقران لوحة المفاتيح { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = إقران الفأرة { $name }
polkit-ask-forget = إزالة { $name }
polkit-pair-code = اكتب على لوحة المفاتيح، ثم اضغط Enter
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = جعل الحاسوب مرئيًا للأجهزة الأخرى
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = السماح لـ { $name } بالتحكم في لوحة المفاتيح والفأرة والحافظة
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = السماح لـ { $name } بمشاركة الفأرة ولوحة المفاتيح مع حاسوب آخر
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = مشاركة { $name } مع برامج الذكاء الاصطناعي
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = كلمة المرور
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = لم تُدخَل كلمة المرور
