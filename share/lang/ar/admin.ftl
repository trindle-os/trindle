
# machine translated (Arabic), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = لا يمكن استخدام اسم الدخول ذلك.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = اسم الدخول هذا طويل جداً.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = لا يوجد شخص باسم { $name }.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } حساب نظام، لذلك لم يغيّره Trindle.

# Red words in Settings when no password reached the helper that sets it.
# SAFETY: needs a human review before it ships
admin-password-none = لم تُعطَ كلمة مرور.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
# SAFETY: needs a human review before it ships
admin-password-short =
    { $n ->
        [zero] يجب ألا تقل كلمة المرور عن { $n } حرف.
        [one] يجب ألا تقل كلمة المرور عن حرف واحد.
        [two] يجب ألا تقل كلمة المرور عن حرفين.
        [few] يجب ألا تقل كلمة المرور عن { $n } أحرف.
        [many] يجب ألا تقل كلمة المرور عن { $n } حرفاً.
       *[other] يجب ألا تقل كلمة المرور عن { $n } حرف.
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = لا يمكن أن تحتوي كلمة المرور على فاصل أسطر.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } موجود بالفعل.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-only-admin = { $name } هو المسؤول الوحيد، لذلك يجب أن يبقى مسؤولاً.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = لا يمكن حذف الحساب المسجَّل دخوله.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-delete-picture-kept = حذف Trindle حساب { $name }، لكنه لم يتمكن من إزالة صورته على شاشة الدخول: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = هذه الصورة كبيرة جداً.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = هذه ليست صورة صنعها Trindle.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = لم يتمكن Trindle من إعطاء شاشة الدخول إذن الوصول إلى مجلد الصور: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = هذا ليس اسم لغة.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = لم يتمكن Trindle من قراءة قائمة اللغات في Debian: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian لا يتعرف على اللغة { $code }.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = اسم الحاسوب لا يستخدم إلا الأحرف والأرقام والشرطات. ويمكن أن يصل طوله إلى 63 حرفاً، ولا يجوز أن يبدأ بشرطة أو ينتهي بها.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = حد الشحن مفعّل الآن، لكنه يضيع عند إطفاء الحاسوب: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = الشحن حتى الامتلاء مفعّل الآن، لكن الحد يعود عند التشغيل التالي للحاسوب: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
admin-sharing-still-on = لا يزال بإمكان الحواسيب الأخرى الاتصال، لأن Trindle لم يتمكن من إيقاف المشاركة: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = هذا ليس معرّف إضافة.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = لا يوجد هذا الشخص.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = لا يوجد مجلد لهذا الشخص.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = لم يتمكن Trindle من حفظ قائمة الإضافات المسموح بها: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = لا توجد هذه الإضافة.

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = لم يتم تحديث شيء. لم يتمكن Trindle من معرفة الإصدار المثبّت منه، فلم يستطع استثناء تحديثه هو.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = تثبيت التحديثات

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = الانتظار بضع دقائق بعد آخر تحديث

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = ترتيب ما بعد التثبيت

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = تثبيت Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = هذا ليس اسم حزمة.

# Red words when the package to remove is not installed.
admin-package-not-installed = هذه الحزمة غير مثبّتة.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = هذا جهاز لا يعرفه fwupd.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }؛ { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = لا يعرف Trindle من طلب تشغيل Tailscale.

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = لم يبدأ الحجب في الوقت المناسب.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = الحجب ليس متوقفاً تماماً: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = لم يتمكن Trindle من إعادة { $path }: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = هذا ليس اسم موقع.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = لا يوجد خادم بهذا الاسم.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = توقف { $tool } قبل أن يحصل على كل ما يحتاجه، لذلك لم ينتهِ العمل: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = فشل { $tool }.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
admin-file-not-removed = تعذّر على Trindle إزالة { $path }: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = لم يتغير شيء، لأن Trindle لم يتمكن من قراءة { $path }: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } ولم يتمكن Trindle كذلك من إعادة الأشياء إلى ما كانت عليه: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = تلك المدة ليست من الخيارات المتاحة.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = تعذّر على Trindle العثور على لقطات المجلد الرئيسي.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = يوجد ملف في الموضع الذي يجب أن يكون فيه مجلد لقطات المجلد الرئيسي.

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = لا يعرف Trindle من طلب ذلك.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = يعمل عبر pkexec فقط.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = هذا ليس اسم حاسوب.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = هذا ليس اسم مجلد مشترك.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = هذا ليس عنوان حاسوب.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = هذا ليس مسار مجلد مشترك.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = لا يمكن هنا إغلاق إلا المجلدات المشتركة الخاصة بالشخص نفسه.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = لا يوجد مجلد مشترك مفتوح هناك.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = غيّر شيء ما { $path } منذ أن أعدّه Trindle، لذلك لا شيء متصل هناك.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } تغيّر عمّا تركه Trindle.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = عدد المجلدات المشتركة المفتوحة كبير جداً.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } غير مثبّت. وهو يأتي مع حزمة { $package } من Debian.

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = تعذّر على Trindle قراءة بيانات الدخول.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = لم يتمكن Trindle من قراءة ما هو مركّب: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = لا يزال أحد البرامج يستخدم شيئاً في المجلد. أغلق البرنامج ثم حاول مرة أخرى.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = لا يستجيب ذلك الحاسوب. يُغلق المجلد المشترك عند تسجيل الخروج.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = كلمة مرور المسؤول مطلوبة لحاسوب خارج الشبكة المحلية.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = هذا ليس معرّف مستخدم.

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = تعذّر على Trindle إنشاء مجموعة sambashare.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = الحصول على Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = إعداد المشاركة

# Red words in Settings when a sharing password is set before sharing is set up.
admin-sharing-not-set-up = المشاركة غير مُعدّة بعد. شارك مجلداً أولاً.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = لا يزال الحاسوب ظاهراً على الشبكة: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = هذا ليس رقم لقطة.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = أُخذت من الإعدادات

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = لم يتمكن Trindle من معرفة القرص الذي عليه النظام.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
# SAFETY: needs a human review before it ships
admin-system-subvolume = النظام ليس في وحدة Btrfs فرعية خاصة به، لذلك لا يستطيع Trindle استبداله بلقطة.

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = لم يتمكن Trindle من الحصول على مفتاح التوقيع من { $url }.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = لم يرسل ذلك العنوان مفتاح توقيع.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = مفتاح التوقيع من { $url } لا يطابق المفتاح المعروف. لم يُضف شيء.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = لم يتغير شيء، لأن Trindle لم يتمكن من قراءة { $path }: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = الحصول على مفتاح توقيعه

# Second line of the progress while a source is added.
admin-step-adding-source = إضافته وقراءة قائمته

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = تعذّر على Trindle استخدام المصدر. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = لم يتمكن Trindle من استخدام المصدر، لذلك أزاله من جديد. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = لا يستطيع { $user } تشغيله أو إيقافه بعد: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = لم يتمكن Trindle من تشغيله لـ{ $user }: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-claude-kvm = لم يتمكن Trindle من السماح لـ{ $user } باستخدام الأجهزة الافتراضية التي يحتاجها Cowork: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-docker = لم يتمكن Trindle من السماح لـ{ $user } باستخدامه دون كلمة مرور: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = تم تثبيت { $name }، لكن Trindle لم يتمكن من إنهاء إعداده: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = تثبيته

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = هذا ليس واحداً من المصادر الجاهزة.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } غير مصنوع لذلك النوع من الحواسيب ({ $arch }).

# Last line of the progress while a program is installed.
admin-step-setting-up = إعداده

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = يجب أن يكون كل عنوان عنوان ويب عادياً يبدأ بـ https://.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = يجب أن يكون الإصدار (suite) والمكوّنات كلمات عادية.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = هذا ليس اسم حزمة.

# First line of the progress while a source and its program are taken away.
admin-step-removing = إزالته

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = قراءة القوائم من جديد

# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = لا تُزال هنا إلا المصادر التي أضافها Trindle.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = المصدر لا يزال موجوداً: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = اللقطة { $n } غير موجودة على القرص.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-not-ready = لم يتغير شيء، لأن Trindle لم يتمكن من تجهيز اللقطة. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-aside = لم يتمكن Trindle من وضع النظام الحالي جانباً: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-stranded = النظام الحالي اسمه الآن { $aside } بدلاً من { $sub }، ولن يبدأ الحاسوب حتى يُسمّى { $sub } من جديد: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = لم يتمكن Trindle من نقل اللقطات: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }؛ { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-in-place = لم يتمكن Trindle من وضع اللقطة في مكانها: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = لم يتمكن Trindle من تحديث قائمة الأنظمة التي وُضعت جانباً: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
admin-restore-not-removed = تعذّر على Trindle إزالة { $names }.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = أُزيلت لعدم الحاجة إليها: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = لم تُثبَّت كل التحديثات. المؤجَّل منها: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = { $feature } متوقف لأن برنامج تشغيله ({ $driver }، DKMS) لا يمكن بناؤه لنواة Linux الجديدة بعد.

admin-driver-off = لا يمكن بناء برنامج التشغيل ({ $driver }، DKMS) لنواة Linux الجديدة بعد. الميزات التي تحتاج إليه متوقفة.

# Said once after the drivers that are off.
admin-driver-off-rest = تم تثبيت النواة وبقية التحديث.

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = الكاميرا الافتراضية

admin-language-in-use = { $code } هي اللغة التي يبدأ بها الحاسوب، لذلك لا يمكن إزالتها.

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = لا يوجد إبطاء للقفل المنقسم لإيقافه.

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = لم يتمكن Trindle من العثور على هذا القرص، أو أنه قرص النظام.

# The drive could not be closed where it was open.
admin-games-drive-busy = القرص قيد الاستخدام. أغلق أي ملفات أو برامج مفتوحة عليه ثم حاول مرة أخرى: { $why }

# Another software change has the read-only system open.
admin-system-busy = هناك تغيير آخر في البرامج قيد التنفيذ. حاول مرة أخرى عند انتهائه.

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = لم يتغير شيء، لأن Trindle لم يتمكن من فتح قفل النظام: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = لم يتمكن Trindle من قفل النظام مرة أخرى. يُقفل عند التشغيل التالي: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = لم يتمكن Trindle من إبقاء /usr/local قابلاً للكتابة: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = لا يشغّله إلا حساب الجذر، وليس عبر pkexec.

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = يحتاج إلى Btrfs.

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = اللقطة في مكانها، ويبدأ الحاسوب منها. لم يتمكن Trindle من إنهاء تنظيف النظام القديم، ويحاول مرة أخرى عند التشغيل التالي للحاسوب: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = يمكن فتح { $most } منافذ على الأكثر.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = لم يتمكن Trindle من حفظ قائمة المنافذ المفتوحة: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = جدار الحماية ما زال يعمل: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = تطلب الإضافة الآن منافذ شبكة غير المسموح بها. اسمح لها من جديد لفتحها.

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = لا يمكن إضافة برنامج إلا للشخص الذي يطلب ذلك.

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = استُخدم الاسم نفسه في استرجاع آخر قبل لحظات. انتظر بضع ثوانٍ ثم حاول مرة أخرى.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = تعذّر على Trindle فصل { $path }: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [zero] لم يبقَ أي مجلد مشترك متصلًا.
        [one] لم يستجب مجلد مشترك واحد، لذلك لا يزال متصلًا. يُفصل عند إيقاف الحاسوب.
        [two] لم يستجب مجلدان مشتركان، لذلك لا يزالان متصلين. يُفصلان عند إيقاف الحاسوب.
        [few] لم تستجب { $n } مجلدات مشتركة، لذلك لا تزال متصلة. تُفصل عند إيقاف الحاسوب.
        [many] لم يستجب { $n } مجلدًا مشتركًا، لذلك لا تزال متصلة. تُفصل عند إيقاف الحاسوب.
       *[other] لم يستجب { $n } مجلد مشترك، لذلك لا تزال متصلة. تُفصل عند إيقاف الحاسوب.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = تعذّر على Trindle إيقاف ملف التبديل { $path }: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = تعذّر على Trindle إعادة تشغيل ملف التبديل { $path }: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } ليس من ملفات التبديل في النظام.

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = لن يستخدم Trindle ملف التبديل { $path }، لأن غير المسؤول يستطيع تغيير { $why } أو قراءته.

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = تعذّر على Trindle معرفة مكان ملف التبديل الآن. قد لا يعمل الاستئناف من السبات.

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = يعمل السبات من جديد بعد إعادة التشغيل.

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = يجري إعداد الشريحة الآن. انتظر حتى ينتهي.

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = كلمة مرور القرص غير صحيحة.

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = كلمات مرور خاطئة كثيرة. انتظر دقيقة ثم أعد المحاولة.

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = فتحت الشريحة القرص عند التشغيل الأخير، فلا حاجة لأي إجراء.

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = تغيّر القرص منذ بدء الحاسوب. أعد التشغيل ثم حاول مجدداً.

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = لم يتم العثور على شريحة الأمان. شغّلها في BIOS ثم حاول مجدداً.

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = أداة إعداد الشريحة، clevis، غير مثبّتة.

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = لا توجد مساحة في القرص لمفتاح آخر.

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = تعذّر إعداد الشريحة. ما زال القرص يُفتح بكلمة المرور.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = تغيّرت ملفات بدء التشغيل خارج التحديث، لذا لم تُعَدّ الشريحة.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = لم يستخدم هذا التشغيل ملفات بدء التشغيل الحالية. أعد التشغيل، ثم حاول مرة أخرى.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = يحمّل BIOS برنامج تشغيل أو برنامجًا من قرص قبل Trindle، لذا لم تُجهَّز الشريحة. أوقف ذلك في BIOS، ثم أعد التشغيل.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = هذا ليس تشغيل Trindle المعتاد، لذا لم تُجهَّز الشريحة. لا يزال القرص يُفتح بكلمة مروره.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = الإقلاع الآمن متوقف، لذا لم تُجهَّز الشريحة. شغّله في BIOS، ثم أعد التشغيل.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = تغيّرت مفاتيح Secure Boot، لذا لم تُعدّ الشريحة.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = لم تعد الشريحة تفتح القرص، لذا لا يمكن استبدال كلمة مرور منسية.


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = لا يمكن تغيير قائمة الإقلاع بينما يعمل الحاسوب من لقطة. أعد تشغيله بشكل عادي أولاً.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = لا توجد قائمة إقلاع يستطيع Trindle تغييرها.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = قائمة الإقلاع قيد التغيير بالفعل. حاول مرة أخرى بعد قليل.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = لم يتمكن Trindle من حفظ اختيار قائمة الإقلاع: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = استغرق إنشاء قائمة الإقلاع وقتاً طويلاً، لذلك تُركت كما كانت.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = لم يتمكن Trindle من إنشاء قائمة الإقلاع: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = لم يُثبَّت، لأنه سيزيل { $list }.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = هذه ليست من الإضافات الاختيارية.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = لم تُزَل، لأن ذلك سيزيل معها { $list }.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = تعذّرت إزالة { $place }: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = المجلد الرئيسي للحساب { $name } ليس مجلده الخاص، لذا تُركت بيانات Flatpak فيه.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = تعذّر فتح المجلد الرئيسي للحساب { $name }، لذا تُركت بيانات Flatpak فيه: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = نسخة برنامج تشغيل Wi-Fi غير موجودة على الحاسوب.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = لم يُثبَّت، لأن { $path } ربما تغيّر.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = لم يُثبَّت، لأن نسخة برنامج تشغيل Wi-Fi تالفة.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = لم يُثبَّت، لأنه يحتاج أيضاً إلى { $list } من الإنترنت.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = نسخة برنامج تشغيل Wi-Fi مخصصة لنواة Linux أخرى. صِل كبلاً، أو هاتفاً عبر USB، ثم افتح المزيد.

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = لا يمكن بناء برنامج تشغيل Wi-Fi للنواة الحالية، لذلك أُزيل مرة أخرى.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = مع تفعيل Secure Boot، لا يعمل برنامج التشغيل إلا بعد تثبيت Trindle. ثبّت Trindle، ثم ثبّت برنامج التشغيل هناك.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = استخدم أحرفاً وأرقاماً فقط، حتى 64.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = مفتاح برنامج التشغيل غير موجود على الحاسوب. ثبّت برنامج التشغيل أولاً.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = لا توجد ذاكرة مضغوطة يستطيع Trindle تغييرها.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = تعذّر تشغيل الذاكرة المضغوطة: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = تعذّر إيقاف الذاكرة المضغوطة: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = كان تحديث أمني لا يزال قيد التثبيت بعد { $seconds } ثانية، فأُطفئ الحاسوب دون انتظار أكثر.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = تطبيقات Flatpak مفتوحة: { $list }. أغلقها أولاً، ثم أوقف Flatpak.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = هذه الحزم لم تكن على الحاسوب قبل تشغيل Flatpak، وما زالت موجودة: { $list }.

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = تعذّرت قراءة قائمة الحزم المحفوظة من قبل تشغيل Flatpak، لذا لم يُفحص ما تُرك: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = يوجد بداخله قرص أو مجلد مشترك موصول

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = لم يتم تحديث أي شيء. تعذرت قراءة مصادر التحديثات.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = يجب أن يتكون رمز PIN من 6 إلى 12 رقمًا.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } لا يستطيع تسجيل الدخول، لذلك لم يغيّر Trindle شيئًا.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = تعذّر ضبط تسجيل الدخول التلقائي. إعدادات شاشة تسجيل الدخول مفقودة.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = تسجيل الدخول التلقائي مضبوط بالفعل بطريقة أخرى، لذلك لم يغيّر Trindle شيئًا.

admin-cache-changed = تغيّرت الملفات في { $path } أثناء نسخها، لذا لم يُنقل شيء.
admin-cache-kept = تم الإبقاء على { $path }: ليس كل ما فيه موجودًا في المجلد الجديد.
admin-cache-refused = تُرك { $path } كما هو: إنه رابط أو نقطة تركيب أو ليس مجلد الشخص نفسه.
admin-cache-failed = لم يُحوَّل مجلد التخزين المؤقت الخاص بـ { $name } إلى وحدة تخزين فرعية: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = رقم PIN غير صحيح.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = كلمة المرور الجديدة تعمل، لكن تعذّرت إزالة القديمة.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = ملفات بدء التشغيل لا تطابق الحزم المثبّتة، لذا لم يُصلَح شيء.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = يحتوي مجلد بدء التشغيل الاحتياطي على محمّل الإقلاع لنظام آخر، لذا لم يُصلَح شيء.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = يبدأ BIOS بتشغيل شيء غير Trindle أولاً، لذا لم يُصلَح شيء.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = يحمّل BIOS برنامج تشغيل أو برنامجاً من قرص قبل Trindle، لذا لم يُصلَح شيء.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = لا يمكن إصلاح ملفات بدء التشغيل من لقطة. أعد تشغيل الحاسوب بشكل عادي أولاً.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = كلمة مرور المسؤول مطلوبة لحاسوب لم يُستخدم من قبل.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = تغيّر الجهاز منذ عرضه. لم يُقرن أي شيء.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = لوحة المفاتيح الوحيدة المتصلة. صِل لوحة مفاتيح أخرى أولًا.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = ضع الجهاز في وضع الإقران أولًا. لم يُحذف أي شيء.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = لا توجد شاشة لعرض رمز الإقران. لم يُحذف أي شيء.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = البلوتوث مفتوح لبرامج أخرى. لم يُقرن أي شيء.
