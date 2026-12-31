
# machine translated (Arabic), not yet reviewed by a person.

# Window title of the window opened for a .deb file.
store-deb-title = تثبيت حزمة

# Words at the top of the window while the package is read.
store-deb-reading = جارٍ قراءة الحزمة…

# Red words when the file is not a Debian package and may not have finished downloading.
store-deb-not-finished = الملف ليس حزمة Debian يمكن تثبيتها. ربما لم يكتمل تنزيله.

# Words at the top of the window for a package that can be installed.
store-deb-ready = { $name } جاهز للتثبيت في مجلده الخاص.

# Red words at the top of the window for a package made for another kind of computer.
store-deb-elsewhere = الحزمة مخصصة لحواسيب { $arch }، لذا لا يمكن تثبيتها.

# Red words at the top of the window when the package is Trindle itself.
store-deb-trindle = الحزمة هي Trindle نفسه. حدّثه من التحديثات في التطبيقات، لا من ملف.


# Words on the caution card above every package.
store-deb-caution = الحزمة القادمة من خارج Debian وTrindle تُثبَّت في مجلدها الخاص. وهي مقيّدة هناك، لكنها غير معزولة تمامًا. لا تثبّت إلا حزمًا من جهات موثوقة.

# Words at the top of the window once the package is installed.
store-deb-installed = تم تثبيت { $name } في مجلده الخاص.

# In the card that says where the file came from, while it is checked.
store-deb-checking-origin = جارٍ التحقق من مصدر التنزيل…

# Heading in the card that says where the file came from.
store-deb-where = المصدر

# Tip and spoken name of the round button that removes the package and what it saved.
store-deb-remove = إلغاء التثبيت مع البيانات

# Word beside the ring while the package goes in.
store-deb-installing = جارٍ التثبيت

# Main button that installs the package.
store-deb-install = ثبّت

# Main button that installs the same version again.
store-deb-reinstall = أعد التثبيت

# Main button that brings the installed package up to this version.
store-deb-update = حدّث

# Heading of the card for a package not installed yet.
store-deb-goes-in = يُثبَّت في مجلده الخاص المقيّد

# Heading of the card for a package installed at this version.
store-deb-same-version = الإصدار { $version } مثبّت في مجلده الخاص

# Heading of the card for a package installed at another version.
store-deb-other-version = الإصدار { $version } مثبّت في مجلده الخاص

# Facts line: how big the package is once installed.
store-deb-fact-size = الحجم بعد التثبيت

# Facts line: the computer kind it is made for.
store-deb-fact-arch = مخصص لـ

# Text of the About card when the package has no description.
store-deb-no-description = لا وصف

# Words at the top of the window while the package goes in.
store-deb-installing-note = جارٍ التثبيت في مجلده الخاص. قد يستغرق تنزيل الأجزاء التي يحتاجها بضع دقائق.


# Red words at the top of the window when parts the package needs could not be found; the parts follow.
store-deb-missing = تم تثبيته في مجلده الخاص، لكن أجزاء منه مفقودة، فقد لا يبدأ: { $parts }.

# Words at the top of the window once the package is removed.
# SAFETY: needs a human review before it ships
store-deb-removed = أُزيل من مجلده الخاص مع كل ما حفظه.

# Red words when a file is not a Debian package.
store-boxed-not-deb = الملف ليس حزمة Debian يمكن تثبيتها.

# Step shown while a package is unpacked.
store-boxed-unpacking = جارٍ فك ضغط { $name }

# Step shown while a part a package needs is added.
store-boxed-adding = جارٍ إضافة { $part }

# Red words when a file is not a Debian package.
store-parts-not-deb = { $path } ليس حزمة Debian يمكن تثبيتها.

# Red words when a package could not be unpacked.
store-parts-not-unpacked = تعذّر فك ضغط { $path }.

# Red words when the program is not one kept in a box.
store-loose-not-boxed = هذا البرنامج لا يعمل داخل صندوق.

# Name of Trindle's own terminal in the ring.
store-boxed-terminal = الطرفية

# Title of the notice when older programs are off.
store-boxed-x-off = البرامج الأقدم متوقفة

# Body of that notice: where to turn them on.
store-boxed-x-off-where = الإعدادات، الأذونات

# Title of the notice when too many older programs are open.
store-boxed-x-many = برامج قديمة كثيرة جدًا

# Body of that notice.
store-boxed-x-many-close = أغلق واحدًا وحاول مرة أخرى

# Body of the notice that a program could not open because its Xwayland would not start.
store-boxed-x-could-not-open = تعذّر فتح { $app }

# Body of the notice the first time a terminal opens outside its box.
store-boxed-terminal-told = تستطيع الطرفية الوصول إلى جزء من الحاسوب أكبر مما تصل إليه التطبيقات الأخرى. لا تكتب إلا أوامر من أشخاص موثوقين، وبعد فهمها.

# Title of the notice when a plugin allowed the local network has none.
store-boxed-home-off = لا شبكة محلية

# Body of that notice: the plugin's name and why.
store-boxed-home-off-why = لا شبكة لدى { $app }: { $why }

# Why a plugin allowed the local network has none: Trindle could not find its own program.
store-boxed-home-why-self = برنامج Trindle مفقود

# The same: the unshare program is missing.
store-boxed-home-why-unshare = unshare غير مثبّت

# The same: the pasta program is missing.
store-boxed-home-why-pasta = pasta غير مثبّت

# The same: the network room was not made.
store-boxed-home-why-not-made = لم تُعَدّ شبكته

# The same: the room was not a new one, so it was left alone.
store-boxed-home-why-not-new = كانت شبكته موجودة من قبل

# The same: the filter that keeps a box from making a room of its own could not be made.
store-boxed-home-why-filter = لم يستطع Trindle إعداد مرشّح أمان

# The same: the room's rules would not load.
store-boxed-home-why-rules = تعذّر تحميل قواعد شبكته

# The same: a program would not start, with its name and the reason.
store-boxed-home-why-would-not-start = تعذّر بدء { $program }: { $why }

# The same: pasta refused, with what it said.
store-boxed-home-why-pasta-said = أبلغ pasta: { $why }

# The same: pasta could not join the room and said nothing.
store-boxed-home-why-pasta-no-join = تعذّر على pasta الاتصال به

# Said when an app can't be installed because its package has a link as a top folder. { $name } is the folder.
store-parts-link = المجلد الأعلى { $name } رابط، لذلك لا يمكن استخدام الحزمة.

# Said when an app can't be installed in a box because it is a driver or a background service. { $name } is the app.
store-boxed-driver = { $name } برنامج تشغيل أو خدمة تعمل في الخلفية. هذه لا تعمل من مجلدها الخاص، لذلك لم يُثبَّت.
# Reason a program's own network room could not be set up: the firewall tool is missing.
store-home-nft-missing = أداة جدار الحماية nft غير مثبّتة.
# Reason a program's own network room could not be set up: nft's input could not be opened.
store-home-nft-took-nothing = لم تستلم أداة جدار الحماية nft القواعد.
# Reason a program's own network room could not be set up: nft could not be started. { $why } is the system's reason.
store-home-nft-no-start = لم تبدأ أداة جدار الحماية nft: { $why }
# Reason a program's own network room could not be set up: nft gave no reason of its own.
store-home-nft-refused = رفضت أداة جدار الحماية nft القواعد.
store-deb-devices = قد لا تعمل فيه أذرع التحكم والأجهزة الأخرى.

# Title of the notice when a program was given a downloaded file and run in a box with no internet.
store-downloaded-opened = فُتح دون إنترنت

# Body of that notice: why, and what the program was given.
store-downloaded-why = لأنه نُزِّل، لا يستطيع البرنامج إلا قراءة ذلك الملف وحده.

# Title of the notice when the desktop could not be asked for a display for an older program.
store-boxed-x-unasked = لا يمكن للبرامج الأقدم فتح نوافذ

# Body of that notice: what to do.
store-boxed-x-unasked-why = سجّل الخروج ثم الدخول مرة أخرى، ثم حاول من جديد.
