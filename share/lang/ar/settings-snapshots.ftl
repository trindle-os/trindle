
# machine translated (Arabic), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = اللقطات

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = لقطات لقطة استرجاع تراجع رجوع نسخة احتياطية تحديث تعطل btrfs snapper قائمة الإقلاع grub إصدارات سابقة إصدار أقدم إصدار سابق ملف محذوف إعادة استعادة المنزل نسخ المجلد الرئيسي يومية ملفات مخفية النقطة hidden dot files daily snapshot home folder

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = لم يأخذ Trindle لقطة لأن القرص ممتلئ تقريبًا.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = اليوم في { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = أمس في { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = في { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = تعذّرت إعادة تشغيل الحاسوب. أعد تشغيله من الحلقة بدلًا من ذلك.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = تعذّرت إعادة تشغيل الحاسوب. أعد تشغيله من الشريط بدلًا من ذلك.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = جارٍ أخذ لقطة

# Said beside the set aside line while the space is freed.
settings-snap-freeing = جارٍ التحرير…

# Said beside the set aside line once the space is freed.
settings-snap-freed = تم التحرير

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = جارٍ الاسترجاع

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = بعد إعادة التشغيل التالية، يعود النظام إلى اللقطة { $n }. التغييرات منذ ذلك الحين تُحفظ جانبًا، ولا تضيع.

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = جارٍ الحذف

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = تم الحذف

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = بانتظار كلمة المرور…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = تؤخذ لقطة كل يوم

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = لا لقطات بعد الآن

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = تم الحفظ

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = جارٍ الحذف

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = تم الحذف

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] لا لقطات بعد
        [one] لقطة واحدة
        [two] لقطتان
        [few] { $n } لقطات
        [many] { $n } لقطة
        [zero] { $n } لقطة
       *[other] { $n } لقطة
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = تؤخذ الأولى خلال يوم.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = تشغل { $size }، قيست { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = حذف الكل

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = لقطات المجلد الرئيسي

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = يأخذ كل يوم لقطة واحدة للمجلد الرئيسي كاملًا لكل شخص على الحاسوب، بما في ذلك المجلدات المخفية مثل .config. تُحفظ كل لقطة لعدد الأيام المختار ثم تُزال. يمكن لتطبيق Folders استعادة إصدار أقدم من أي ملف، أو ملف حُذف عن طريق الخطأ: انقر عليه بالزر الأيمن واختر الإصدارات السابقة. يرى كل شخص فقط ما كان يستطيع رؤيته في ذلك اليوم، لذلك تبقى المجلدات الرئيسية الخاصة خاصة. الملف الذي كان الآخرون يستطيعون فتحه يبقى مفتوحًا لهم في تلك اللقطة حتى تُزال. لا يشمل ذلك مجلدًا رئيسيًا على قرص خاص به. هذه اللقطات منفصلة عن لقطات النظام. وهي تستهلك مساحة على القرص: الملف المحذوف أو المعدَّل يشغل مساحة حتى تُزال آخر لقطة تحتويه. حذفها يحرر المساحة فورًا للجميع ولا يمكن التراجع عنه. لا تؤخذ أي لقطة بينما القرص ممتلئ تقريبًا. يلزم إدخال كلمة مرور المسؤول لتغيير أي شيء هنا.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = لقطة يومية للمجلد الرئيسي

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = كل مجلد رئيسي كاملًا، مع المجلدات المخفية، مرة في اليوم. تُحفظ { $time }.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = مدة حفظ اللقطات

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = مدة الاحتفاظ

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = جارٍ فحص اللقطات…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = تعذّرت قراءة اللقطات.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = بدأ التشغيل من اللقطة { $n }، لذلك لا يُحفظ أي شيء يُفعل الآن.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [zero] { $n } لقطة. أحدثها من { $when }.
        [one] لقطة واحدة، من { $when }.
        [two] لقطتان. أحدثهما من { $when }.
        [few] { $n } لقطات. أحدثها من { $when }.
        [many] { $n } لقطة. أحدثها من { $when }.
       *[other] { $n } لقطة. أحدثها من { $when }.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = لا لقطات بعد. تؤخذ لقطة قبل كل تغيير في البرامج.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }، تبقى إلى أن تُحذف

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = استرجاع اللقطة

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = حذف اللقطة

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = أعد التشغيل الآن

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = لم تُعدّ بعد.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = اللقطات غير معدّة. إعادة تثبيت حزمة trindle تعدّها: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = نوع آخر

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = تحتاج اللقطات إلى Btrfs. والنظام يستخدم { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = تحتاج اللقطات إلى Btrfs. والنظام يستخدم { $fs }. اختر Btrfs للنظام عند تثبيت Debian.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = لا لقطات

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = لا لقطات

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = لا لقطات

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = جارٍ التحميل…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = تعذّرت قراءة اللقطات

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = لا شيء بعد

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = أخذ لقطة الآن

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = أعد التشغيل بشكل عادي أولًا.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [zero] لا أنظمة قديمة محفوظة جانبًا بعد الاسترجاع
        [one] نظام قديم واحد محفوظ جانبًا بعد استرجاع
        [two] نظامان قديمان محفوظان جانبًا بعد استرجاعين
        [few] { $n } أنظمة قديمة محفوظة جانبًا بعد استرجاعات
        [many] { $n } نظامًا قديمًا محفوظًا جانبًا بعد استرجاعات
       *[other] { $n } نظام قديم محفوظ جانبًا بعد استرجاعات
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = حذف

# Heading of the card for taking a snapshot.
settings-snap-take-one = لقطة جديدة

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = بدأ من اللقطة { $n }

# Under the Started from snapshot heading.
settings-snap-nothing-kept = لن تُحفظ التغييرات.

# Heading of a line on the Before restoring card.
settings-snap-files-too = الملفات الشخصية في اللقطات

# Heading of the card about what to know before restoring.
settings-snap-before = قبل الاسترجاع

# Help text of the Before restoring card (the information button).
settings-snap-before-about = بدأ التشغيل من لقطة، لذلك لا يُحفظ أي شيء يُفعل الآن. لإبقاء النظام على حاله، انقر استرجاع اللقطة بجانبها في القائمة، ثم أعد التشغيل. قد يكون المجلد الشخصي جزءًا من النظام. وإذا كان كذلك، فإن الاسترجاع يعيد الملفات الشخصية أيضًا إلى ما كانت عليه، لذا انسخ أي شيء جديد إلى مكان آمن أولًا.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = ملفات النظام مقفلة

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = مقفلة

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = غير مقفلة
