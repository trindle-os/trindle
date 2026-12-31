
# machine translated (Arabic), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = تثبيت { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = الترحيب

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = القرص

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = الخصوصية

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = كلمة المرور

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = الحساب

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = الجاهزية

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = التثبيت

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = تم

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = جارٍ التحضير

# Red line at the foot when the installer's helper could not be started.
installer-no-start = تعذّر بدء المثبّت: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = تعذّرت قراءة الخطة.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = تعذّرت قراءة الخطة: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = توقف التثبيت. لم يُكتب شيء آخر.

# Name of the round button at the foot that goes back a page.
installer-back = رجوع

# Name of the main button at the foot that goes to the next page.
installer-next = التالي

# SAFETY: needs a human review before it ships
# Name of the main button at the foot of the Ready page that starts the install.
installer-install = تثبيت

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = إعادة التشغيل الآن

# Beside the keyboard test box on the first page.
installer-try-keyboard = جرّب لوحة المفاتيح

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = اكتب لتجربة لوحة المفاتيح

# SAFETY: needs a human review before it ships
# Note beside Install after one press, when the second press writes beside another system.
installer-arm = انقر مرة أخرى للتثبيت

# SAFETY: needs a human review before it ships
# Note beside Install after one press, when the second press erases a whole disk.
installer-arm-erase = انقر مرة أخرى للمسح والتثبيت

# Note beside Next on the first page while no language is chosen.
installer-missing-language = اختر لغة
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = اختر لغة Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = اختر لوحة مفاتيح

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = اختر منطقة زمنية

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = اختر قرصًا

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = جارٍ قراءة الأقراص مجددًا

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = اكتب كلمة مرور القرص نفسها مرتين

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = أدخل اسم تسجيل الدخول

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = أدخل اسمًا للحاسوب

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = اكتب كلمة المرور مرتين

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = اختر الحلقة أو الشريط

installer-flatpak-no-browser = لن يُثبَّت أي متصفح ويب

# Title of the first page.
installer-welcome-title = مرحبًا بك في { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = لغتك
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = لغة Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = لوحة المفاتيح

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = الوقت

# Under a card's head while nothing has been chosen in its list.
installer-select = اختر

# Title of the disk page.
installer-disks-title = قرص { $name }

# Sentence under the title of the disk page.
installer-disks-help = يُستبدل كل ما على القرص المختار، إلا إذا اختير التثبيت بجانب ما هو موجود عليه.

# Shown when the chosen disk is too small for the install.
installer-disks-none = لم يجد Trindle قرصًا كبيرًا بما يكفي. يحتاج إلى 20 GB.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = مسح القرص كله

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = مشاركة القرص مع { $what }

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } تبقى لما هو موجود الآن، و{ $mine } لـ Trindle

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }، { $size }

# Name of a partition with nothing on it.
installer-empty-space = مساحة فارغة

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } و{ $last }

# Under a disk's name: what is on it.
installer-disk-has = عليه { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = عليه { $list }، مشفّر

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = عليه نظام مشفّر

# Under a disk's name: there is nothing on it.
installer-disk-empty = فارغ

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = عليه ملفات، لكن لا نظام يعرفه Trindle

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = ملف التبادل، { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = إنشاء ملف تبادل

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = تثبيت Flatpak

# The two answers to that card's question.
installer-flatpak-yes = نعم
installer-flatpak-no = لا

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = الإقلاع الآمن (Secure Boot) مفعّل، لذلك لا يمكن الإسبات، لكن ملف التبادل يفيد حين تنفد الذاكرة. لا يُنشأ إلا إذا كان في القرص مساحة وفيرة.

# Title of the page about encrypting the disk.
installer-privacy-title = تشفير القرص

# Head of the card with the three choices.
installer-privacy-locked = قفل القرص

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = بلا تشفير

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = تشفير، وطلب كلمة المرور عند بدء التشغيل

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = تشفير، والفتح بشريحة TPM

# Head of the card about the TPM chip.
installer-privacy-about = شريحة TPM

# In the card about the chip, on a computer that has one.
installer-privacy-chip = في الحاسوب شريحة TPM. أول تشغيل بعد التثبيت يطلب كلمة المرور مرة واحدة أثناء إعداد الشريحة. بعد ذلك تفتح الشريحة القرص. احتفظ بكلمة المرور. ستلزم إذا استُبدلت الشريحة أو نُقل القرص إلى حاسوب آخر.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = ليس في الحاسوب شريحة TPM يستطيع Trindle استخدامها، لذلك تُطلب كلمة المرور عند كل تشغيل.

# Title of the disk password page.
installer-disk-title = كلمة مرور القرص

# SAFETY: needs a human review before it ships
# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = كلمة مرور القرص

# Name of the round button that makes up a passphrase.
installer-disk-suggest = اقتراح عبارة مرور

# Label and name of the second box of a password, where it is typed again.
installer-same-again = تكرار كلمة المرور

# SAFETY: needs a human review before it ships
# Red line under the password boxes when the two do not match.
installer-mismatch = كلمتا المرور غير متطابقتين.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = نسخة ورقية

# Words in that card.
installer-disk-write-down-text = دوّن كلمة المرور على ورقة واحتفظ بها في مكان آمن بعيدًا عن الحاسوب. بدونها لن يستطيع أحد فتح القرص أبدًا. ولا طريق للعودة. عبارة مرور من أربع كلمات عادية يسهل كتابتها ويصعب تخمينها.

# Title of the account page.
installer-you-title = حساب المستخدم

# Head of the card with the name boxes.
installer-account = الأسماء

# Label and name of the box for the person's name.
installer-your-name = الاسم الكامل

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = محمد أحمد
installer-user-name-example = mohamed
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = اسم تسجيل الدخول

# Label and name of the box for the computer's name.
installer-host-name = اسم الحاسوب

# Head of the card with the password boxes.
installer-your-password = كلمة المرور

# SAFETY: needs a human review before it ships
# Label and name of the first password box.
installer-password = كلمة المرور

# Label of the strength meter and the name a screen reader gives it.
installer-strength = قوة كلمة المرور

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = أدخل اسم تسجيل الدخول.

# Red line under the account boxes: a name is too long.
installer-name-too-long = هذا الاسم طويل جدًا.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = ابدأ بحرف a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = استخدم a-z و0-9 و- و_ فقط.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = هذا الاسم يستخدمه النظام بالفعل.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = أدخل اسمًا للحاسوب.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = استخدم الحروف والأرقام و- فقط.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = تُخمَّن فورًا.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [zero] تُخمَّن في أقل من دقيقة.
        [one] تُخمَّن في نحو دقيقة واحدة.
        [two] تُخمَّن في نحو دقيقتين.
        [few] تُخمَّن في نحو { $n } دقائق.
        [many] تُخمَّن في نحو { $n } دقيقة.
       *[other] تُخمَّن في نحو { $n } دقيقة.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [zero] تُخمَّن في أقل من ساعة.
        [one] تُخمَّن في نحو ساعة واحدة.
        [two] تُخمَّن في نحو ساعتين.
        [few] تُخمَّن في نحو { $n } ساعات.
        [many] تُخمَّن في نحو { $n } ساعة.
       *[other] تُخمَّن في نحو { $n } ساعة.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [zero] تُخمَّن في أقل من يوم.
        [one] تُخمَّن في نحو يوم واحد.
        [two] تُخمَّن في نحو يومين.
        [few] تُخمَّن في نحو { $n } أيام.
        [many] تُخمَّن في نحو { $n } يومًا.
       *[other] تُخمَّن في نحو { $n } يوم.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [zero] يستغرق تخمينها أقل من سنة.
        [one] يستغرق تخمينها نحو سنة واحدة.
        [two] يستغرق تخمينها نحو سنتين.
        [few] يستغرق تخمينها نحو { $n } سنوات.
        [many] يستغرق تخمينها نحو { $n } سنة.
       *[other] يستغرق تخمينها نحو { $n } سنة.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = يستغرق تخمينها أطول من كل التاريخ المدوَّن.

# Title of the Ready page.
installer-ready-title = جاهز للتثبيت

# Head of the card about security updates.
installer-ready-security = تحديثات الأمان

# In the card about security updates.
installer-ready-security-text = يثبّت { $name } إصلاحات الأمان من Debian كل يوم. للإيقاف: الإعدادات، عن الحاسوب.
installer-ready-notice = برنامج مجاني مفتوح المصدر بموجب GNU GPL الإصدار 3، دون أي ضمان.

# SAFETY: needs a human review before it ships
# Sentence under the title when a whole disk will be replaced.
installer-ready-replaced = سيُستبدل كل ما على { $disk }.

# SAFETY: needs a human review before it ships
# Sentence under the title when the install goes beside what is there.
installer-ready-kept = يبقى كل ما على { $part }، لكن انسخه احتياطيًا أولًا. قد يؤدي انقطاع الكهرباء أثناء التصغير إلى فقدان الملفات.

# Sentence under the title when no disk has been chosen.
installer-ready-none = لم يُختر قرص

# SAFETY: needs a human review before it ships
# Name of a row in the list: the whole disk will be used.
installer-ready-whole = كامل { $disk }

# SAFETY: needs a human review before it ships
# Words of that row.
installer-ready-whole-text = يُستبدل كل ما عليه بـ { $name }.

# SAFETY: needs a human review before it ships
# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = بجانب { $part }

# Words of that row.
installer-ready-beside-text = يُصغَّر { $part } إلى { $size }، ويُثبَّت { $name } في المساحة المحرَّرة.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = لا قرص

# Words of that row.
installer-ready-no-disk-text = اختر قرصًا.

# SAFETY: needs a human review before it ships
# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = غير مشفّر

# SAFETY: needs a human review before it ships
# Words of that row.
installer-ready-plain-text = يستطيع أي شخص يُخرج القرص أن يقرأه.

# SAFETY: needs a human review before it ships
# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = مشفّر

# Words of that row when a password is typed at each start.
installer-ready-locked-password = تُكتب كلمة المرور عند كل تشغيل.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = تُكتب كلمة المرور مرة واحدة، ثم تفتح شريحة TPM القرص.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = مع ملف تبديل بحجم { $gb } غيغابايت.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = يحتاج إلى شريحة TPM يستطيع Trindle استخدامها.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = في الحاسوب شريحة TPM يمكنها فتح قرص مشفّر.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = ليس في الحاسوب شريحة TPM يستطيع Trindle استخدامها.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle بلغة { $trindle }، ولوحة مفاتيح { $keyboard }، وتوقيت { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = جارٍ تثبيت { $name }

# Head of the card that holds the short tour.
installer-tour = جولة قصيرة

# Title of the last page.
installer-done-title = تم تثبيت { $name }

# Head of the card that repeats the warning about the disk password.
installer-done-keep = كلمة مرور القرص

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = القرص مشفّر. أول تشغيل يطلب كلمة مرور القرص مرة واحدة أثناء إعداد الشريحة، ثم يُفتح القرص تلقائيًا. دوّن كلمة المرور على ورقة واحتفظ بها في مكان آمن بعيدًا عن الحاسوب. بدونها لن يستطيع أحد فتح القرص أبدًا.

# In that card when the password is typed at each start.
installer-keep-password = القرص مشفّر. إن لم يتم ذلك بعد، دوّن كلمة مرور القرص على ورقة واحتفظ بها في مكان آمن بعيدًا عن الحاسوب. بدونها لن يستطيع أحد فتح القرص أبدًا.

# Title of the first slide.
installer-slide-ring = كل شيء في دائرة واحدة
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = كل شيء في قائمة واحدة

# Words of the first slide.
installer-slide-ring-text = حرّك المؤشر إلى حافة الشاشة وانقر لفتح الحلقة. البرامج على الحافة الخارجية، والوقت والمفاتيح في الوسط.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = اضغط الزر في الطرف الأيمن من الشريط، أو مفتاح Super، لفتح القائمة. البرامج في القائمة، مع منزلقَي الصوت والسطوع والمفاتيح بجانبها.

# Title of the second slide.
installer-slide-snapshots = تراجع عن تحديث سيئ

# Words of the second slide.
installer-slide-snapshots-text = يأخذ Trindle لقطة للنظام قبل كل تغيير في البرمجيات وبعده. أعد النظام إلى أي منها من الإعدادات، أو من قائمة الإقلاع إذا لم يبدأ الحاسوب.

# Title of the third slide.
installer-slide-apps = تطبيقات لا تعيق طريقك

# Words of the third slide.
installer-slide-apps-text = تطبيقات Flathub وتطبيقات Debian نفسها وAppImage ومصادر البرمجيات كلها في مكان واحد، مع نسخ احتياطية يمكن نقلها إلى حاسوب آخر.

# Title of the fourth slide.
installer-slide-yours = لمسة شخصية

# Words of the fourth slide.
installer-slide-yours-text = اختر الفاتح أو الداكن، واختر الأصوات، واستخدم حافظة تتذكر ما نُسخ.

# Title of the fifth slide.
installer-slide-small = صغير وهادئ

# Words of the fifth slide.
installer-slide-small-text = يستهلك سطح المكتب القليل من الذاكرة ويبدأ في بضع ثوانٍ، فيبدو الحاسوب المحمول القديم جديدًا من جديد.

# Title of the tour slide about the ring.
installer-tour-ring = الحلقة هي سطح المكتب كله

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = انقر عند حافة الشاشة فتُفتح الحلقة

# Note on the ring picture, at the time.
installer-tour-ring-time = الوقت والتاريخ في الوسط

# Note on the ring picture, at the programs.
installer-tour-ring-programs = البرامج على الحافة الخارجية

# Note on the ring picture, at the switches.
installer-tour-ring-switches = مفاتيح للصوت والشاشة وكل التطبيقات وإبقاء الجهاز مستيقظًا وإيقاف التشغيل

# Title of the tour slide about Settings.
installer-tour-settings = الإعدادات، بكلمات بسيطة

# Note on the Settings picture, at Network.
installer-tour-settings-network = الانضمام إلى شبكة Wi-Fi من الشبكة

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = فاتح أو داكن، في أي وقت

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = عشرون لونًا، أو اكتب لونًا آخر

# Title of the tour slide about Apps.
installer-tour-apps = التطبيقات، لكل شيء آخر

# Note on the Apps picture, at the list.
installer-tour-apps-many = آلاف البرامج المجانية، من Flathub وDebian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = تحديثات لكل شيء، بما في ذلك Trindle نفسه

# Title of the tour slide about voice control.
installer-tour-voice = التحدث إلى الحاسوب

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = التحكم الصوتي في الإعدادات، ثم الحلقة
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = التحكم الصوتي في الإعدادات، ثم الشريط

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = اضغط «أضف التحكم الصوتي» مرة واحدة. حجم التنزيل نحو 150 MB ويستغرق بضع دقائق

# Note on the voice picture, about what to say.
installer-tour-voice-say = ثم اضغط على وسط الحلقة وقل اسم تطبيق، أو «أعلى»، أو «إعدادات Wi-Fi»
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = ثم اضغط مع الاستمرار على زر القائمة وقل اسم تطبيق، أو «أعلى»، أو «إعدادات Wi-Fi»

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = يُفهم الكلام على الحاسوب ولا يُرسَل إلى أي مكان آخر أبدًا

# Title of the tour slide about snapshots.
installer-tour-snapshots = ارجع إلى ما قبل التغيير

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = يأخذ Trindle لقطة قبل كل تحديث

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = إذا تعطل شيء، ارجع من قائمة الإقلاع

# Name of the picture of the ring, and the head of its card.
installer-live-caption = الحلقة، وفيها كل شيء
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = الشريط، وفيه قائمته

# Head of the card with the three first things to do.
installer-live-begin = البدء

# Name of the first thing to do.
installer-live-open = افتح الحلقة
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = افتح القائمة

# Name of the second thing to do.
installer-live-speak = استخدام التحكم الصوتي

# Name of the third thing to do.
installer-live-tab = كل شيء في الحلقة
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = كل شيء في القائمة

# The choice of the dark look.
installer-live-dark = داكن

# The choice of the light look.
installer-live-light = فاتح

# Name the screen reader gives to the choice between dark and light.
installer-live-look = فاتح أو داكن

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = تجوّل أولًا

# SAFETY: needs a human review before it ships
# Name of the main button that opens the installer.
installer-live-install = تثبيت { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = جارٍ تقسيم القرص

# Foot of the install page while the disk is prepared.
installer-step-prepare = جارٍ تحضير القرص

# Foot of the install page while a place is made beside another system.
installer-step-place = جارٍ إنشاء أقسام لـ Trindle

# Foot of the install page while the disk is looked at.
installer-step-check = جارٍ فحص ما هو موجود على القرص

# Foot of the install page while another system is made smaller.
installer-step-smaller = جارٍ تصغير النظام الآخر

# Foot of the install page while the disk is encrypted.
installer-step-lock = جارٍ تشفير القرص

# Foot of the install page while the TPM chip is set up.
installer-step-chip = جارٍ إعداد شريحة TPM

# Foot of the install page while the system is copied.
installer-step-copy = جارٍ نسخ Trindle إلى القرص

# Foot of the install page while settings are written.
installer-step-settings = جارٍ كتابة الإعدادات

# Foot of the install page while the person's account is made.
installer-step-account = جارٍ إنشاء الحساب

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = جارٍ إزالة الملفات المطلوبة لعصا USB فقط

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = إضافة Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = جارٍ إنشاء ملفات بدء التشغيل

# Foot of the install page while the boot menu is set up.
installer-step-boot = جارٍ إعداد قائمة الإقلاع

# Foot of the install page while snapshots are set up.
installer-step-snapshots = جارٍ إعداد اللقطات

# Foot of the install page at the very end.
installer-step-finishing = جارٍ الإنهاء

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = تعذّر بدء { $program }: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = لم ينتهِ { $program }. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = تعذّرت كتابة { $path }: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } ليس قرصًا.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } ليس قرصًا.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = لم يُختر قرص.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = اسم تسجيل الدخول هذا لا يستطيع Trindle استخدامه.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = اسم الحاسوب هذا لا يستطيع Trindle استخدامه.

# Red line at the foot: the language cannot be used.
installer-bad-language = هذه اللغة لا يستطيع Trindle استخدامها.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = لوحة المفاتيح هذه لا يستطيع Trindle استخدامها.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = المنطقة الزمنية هذه لا يستطيع Trindle استخدامها.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = يحتوي هذا الاسم على حرف لا يستطيع Trindle استخدامه.

# Red line at the foot: a password has a line break in it.
# SAFETY: needs a human review before it ships
installer-bad-password = لا يمكن أن تحتوي كلمة المرور على فاصل أسطر.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = يحتاج الجزء الثاني من المثبّت إلى العمل بصلاحيات root.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = ليس في القرص قسم إقلاع للمشاركة، لذلك لا يمكن تثبيت Trindle بجانب ما هو موجود عليه.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = تعذّر على Trindle العثور على القسم الجديد.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = تعذّرت قراءة حجم { $part }.

# SAFETY: needs a human review before it ships
# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = لا يستطيع Trindle تصغير أقسام { $fs }.

# SAFETY: needs a human review before it ships
# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = لا يستطيع Trindle تصغير قسم من نوع غير معروف.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = تلزم كلمة مرور لتشفير القرص.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = كلمة مرور من 4 إلى 12 رقمًا فقط ستُقرأ على أنها رمز PIN.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = تعذّر نسخ النظام: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = تعذّر نسخ النظام. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = لا توجد مساحة كافية لملف التبديل.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = المساحة أصغر من أن تتسع لملف تبادل.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = تعذّر على Trindle قراءة موضع ملف التبادل على القرص.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = تعذّر على Trindle التعرف على الأقسام الجديدة.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = تعذّر ضبط المنطقة الزمنية: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = تعذّر على Trindle تثبيت قائمة الإقلاع.

# Name of that button after one press, when a second press goes ahead.
installer-sure = تأكيد التثبيت

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = اعرض ما هو مفتوح، واستخدم الحافظة، وأظهر سطح المكتب بزر واحد

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } هو الذاكرة المحمولة التي يعمل منها Trindle.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } قيد الاستخدام. أغلق ما يستخدمه ثم اخترْه مرة أخرى.

# Said beside how far the install has got, once it has started.
installer-started = جارٍ التثبيت

# The button that ends an install under way.
installer-halt = إيقاف

# Beside Stop after its first press.
installer-halt-sure = إيقاف التثبيت؟ لقد ذهب المحتوى القديم للقرص بالفعل.

# While an install is being stopped.
installer-halting = جارٍ الإيقاف

# When Stop could not let go of the disk.
installer-halt-stuck = تعذّر على Trindle تحرير القرص. أعد تشغيل الحاسوب لتحاول مرة أخرى.

# The copy is done and the person is still answering.
installer-step-waiting = تم النسخ. بانتظار الإجابات.

installer-already-running = برنامج تثبيت آخر يعمل بالفعل.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = يحتاج Trindle إلى 1 GB من الذاكرة على الأقل، وذاكرة الحاسوب أقل من ذلك.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = تشفير القرص يحتاج إلى بدء التشغيل عبر UEFI، والحاسوب لا يستخدمه.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = كان نظام Windows على { $part } في السبات أو أُغلق مع البدء السريع. قد يؤدي تصغيره الآن إلى فقدان ملفاته. شغّل Windows، واختر إعادة التشغيل، ثم حاول مرة أخرى.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = تم تثبيت Trindle، لكنه لم يستطع إعداد اللقطات: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = تم تثبيت Trindle، لكنه لم يستطع إضافة اللقطات إلى قائمة الإقلاع: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = لم يكتمل إعداد كل شيء

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = تعذّر على Trindle إنشاء عبارة مرور. اكتب واحدة بدلًا من ذلك.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } ليس القرص الذي ظهر لك. اختر القرص مرة أخرى.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = البرنامج الثابت بمعمارية 32 بت، لذا يحتاج Trindle إلى القرص كله.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } لا يستخدم جدول أقسام GPT، لذلك لا يمكن تثبيت Trindle بجانب ما هو موجود عليه.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = قسم الإقلاع في القرص أصغر من أن يُشارَك، لذلك لا يمكن تثبيت Trindle بجانب ما هو موجود عليه.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = ثُبّت Trindle، لكنه لم يتمكن من إنشاء ملف التبادل: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = تعذّر على Trindle التعرّف على { $dev } بعد إعداده.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = سيُستبدل كل ما على { $disk } ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }، { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = توقف { $program } قبل أن ينتهي: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = تعذّر إعداد شريحة TPM، لذلك يطلب القرص كلمة المرور في كل مرة يبدأ فيها الحاسوب.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = تم تثبيت Trindle، لكن شاشة كلمة مرور القرص قد تستخدم لوحة مفاتيح أمريكية.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = تم تثبيت Trindle، لكنه لم يستطع تشغيل شاشة تسجيل الدخول: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = تم تثبيت Trindle، لكن تعذّرت إضافة Flatpak: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = تمت إضافة Flatpak، لكن أجزاءه ستبقى عند إيقافه: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = تم تثبيت Trindle، لكنه لن يتلقى تحديثاته بنفسه بعد: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = ثُبّت Trindle، لكن اللقطات اليومية للمجلد الرئيسي متوقفة. شغّلها من الإعدادات، اللقطات.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = تم تثبيت Trindle، لكنه لم يستطع إضافة نفسه إلى قائمة الإقلاع في الحاسوب: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = تعذّرت إزالة حساب الفلاشة { $user } من النظام الجديد.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = أصغر من ذاكرة الحاسوب، لذلك لا يمكنه الإسبات.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB، يكفي للإسبات

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = حجم ملف التبادل

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = يجري تثبيت Trindle

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = لم يجد Trindle قرصاً يستطيع استخدامه. يحتاج إلى 20 غيغابايت. بعض الحواسيب المحمولة تخفي القرص: اضبط وضع التخزين في BIOS على AHCI. وإذا كان Windows عليه، فأعدّ Windows لـ AHCI أولاً، وإلا فلن يعمل.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = تعذّرت قراءة حزم Flatpak الموجودة على الذاكرة

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = تم تثبيت Trindle، لكن نسخة Flatpak من الذاكرة ما زالت على القرص: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = تشفير، والفتح بشريحة TPM ورمز PIN

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = في الحاسوب شريحة TPM. أول تشغيل بعد التثبيت يطلب كلمة المرور مرة واحدة أثناء إعداد الشريحة. بعد ذلك تفتح الشريحة القرص عند كتابة رمز PIN، وتقفل نفسها بعد عدة رموز PIN غير صحيحة. احتفظ بكلمة المرور. ستلزم إذا نُسي رمز PIN أو استُبدلت الشريحة أو نُقل القرص إلى حاسوب آخر.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = رمز PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = أعد كتابة رمز PIN

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = يجب أن يتكون رمز PIN من 6 إلى 12 رقمًا.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = رمزا PIN غير متطابقين.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = اكتب رمز PIN نفسه مرتين

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = يلزم رمز PIN من 6 إلى 12 رقمًا للشريحة.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = تُكتب كلمة المرور مرة واحدة، ثم تفتح شريحة TPM القرص برمز PIN.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = القرص مشفّر. أول تشغيل يطلب كلمة مرور القرص مرة واحدة أثناء إعداد الشريحة، ثم تفتح الشريحة القرص برمز PIN. دوّن كلمة المرور على ورقة واحتفظ بها في مكان آمن بعيدًا عن الحاسوب. بدونها لن يستطيع أحد فتح القرص أبدًا.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = مع Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = بدون Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle بيتا
# Line under the beta heading.
installer-beta-line = ملاحظاتك موضع ترحيب كبير.
# Button in the beta note that opens the report window.
installer-beta-send = الإبلاغ عن مشكلة أو إرسال ملاحظات
installer-privacy-chip-bios = يتطلب بدء تشغيل UEFI.
installer-privacy-chip-32 = يتطلب بدء تشغيل UEFI بإصدار 64 بت.
installer-chip-needs-64 = تتطلب شريحة TPM بدء تشغيل UEFI بإصدار 64 بت، وهو غير متوفر في الحاسوب.
