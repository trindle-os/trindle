
# machine translated (Arabic), not yet reviewed by a person.

# Name of the Settings page about displays, in the list and as its heading.
settings-display-title = الشاشة

# Words a person might type into the Settings search to find the display page; separate them with spaces.
settings-display-keywords = شاشة عرض دقة حجم تكبير تصغير تدوير تحديث إضاءة ليلية دافئة ضوء أزرق مساء عيون screen monitor resolution size scale zoom bigger smaller rotate refresh night light warm blue light evening eyes

# Introduction under the heading of the display page, and the words behind the page i.
settings-display-help = تُطبَّق التغييرات فورًا. إذا ظهرت الشاشة بشكل خاطئ فلا داعي لفعل شيء: تعود بعد 15 ثانية ما لم يُضغط الإبقاء.

# Question along the bottom of the page while a change of displays waits to be kept.
settings-display-foot-keep = الإبقاء على الترتيب؟

# Sentence at the top of the page while the displays are being found.
settings-display-looking = جارٍ فحص الشاشات…

# Sentence at the top of the page when no display was found.
settings-display-none-found = تعذّر العثور على شاشة.

# First half of the sentence at the top of the page: no display is in use.
settings-display-used-none = لا توجد شاشة قيد الاستخدام

# First half of the sentence at the top of the page: one display is in use.
settings-display-used-one = شاشة واحدة قيد الاستخدام

# First half of the sentence at the top of the page; { $n } is how many displays are in use.
settings-display-used-many =
    { $n ->
        [zero] لا توجد شاشات قيد الاستخدام
        [one] شاشة واحدة قيد الاستخدام
        [two] شاشتان قيد الاستخدام
        [few] { $n } شاشات قيد الاستخدام
        [many] { $n } شاشة قيد الاستخدام
       *[other] { $n } شاشة قيد الاستخدام
    }

# Second half of the sentence at the top of the page: night light is off.
settings-display-warm-off = الإضاءة الليلية متوقفة

# Second half of the sentence at the top of the page; { $from } and { $to } are times.
settings-display-warm-times = الإضاءة الليلية تدفّئ الشاشة من { $from } إلى { $to }

# Second half of the sentence at the top of the page: night light follows the sun.
settings-display-warm-sun = الإضاءة الليلية تدفّئ الشاشة من الغروب إلى الشروق

# Sentence at the top of the page; { $used } says how many displays are in use and { $warm } what night light does.
settings-display-sum-up = { $used }؛ { $warm }.

# Choice in the list of rotations: not rotated.
settings-display-turn-normal = عادي

# Choice in the list of rotations: turned a quarter to the right.
settings-display-turn-right = مدار إلى اليمين

# Choice in the list of rotations: turned a quarter to the left.
settings-display-turn-left = مدار إلى اليسار

# Choice in the list of rotations: turned upside down.
settings-display-turn-upside = مقلوب

# Choice in the list of where a display sits: to the right of the other.
settings-display-place-right = يمين

# Choice in the list of where a display sits: to the left of the other.
settings-display-place-left = يسار

# Choice in the list of where a display sits: above the other.
settings-display-place-above = فوق

# Choice in the list of where a display sits: below the other.
settings-display-place-below = تحت

# A screen resolution; { $width } and { $height } are the dots across and down.
settings-display-mode = { $width } × { $height }

# A screen resolution with its refresh rate; { $width } and { $height } are the dots across and down and { $hz } the times a second.
settings-display-mode-hz = { $width } × { $height } بمعدل { $hz } Hz

# Choice in the list of resolutions that is the screen's own; { $mode } is the resolution.
settings-display-recommended = { $mode }  (موصى بها)

# A refresh rate; { $hz } is the times a second.
settings-display-hz = { $hz } Hz

# Choice in the list of sizes that is the standard one; { $percent } is the percent.
settings-display-size-standard = { $percent }%  (قياسي)

# Name of the list of resolutions; { $display } is the display.
settings-display-resolution-of = دقة { $display }

# Name of the list of sizes; { $display } is the display.
settings-display-size-on = الحجم على { $display }

# Name of the list of rotations; { $display } is the display.
settings-display-rotation-of = تدوير { $display }

# Heading of the resolution line.
settings-display-resolution = الدقة

# Heading of the size line.
settings-display-size = الحجم

# Heading of the rotation line.
settings-display-rotation = التدوير

# Heading of the line, and name of its switch, that turns a display on or off.
settings-display-use = استخدام الشاشة

# Small words under that line for the only display in use.
settings-display-use-only = لا يمكن إيقاف الشاشة الوحيدة قيد الاستخدام.

# Name of the list of where a display sits, and heading of its line when there are more than two displays; { $display } is the display.
settings-display-place-name = موضع { $display }

# Heading of the line for placing the second display, when there are only two.
settings-display-place-it = الموضع

# Small words under a display's placing line; { $display } is the display and { $other } the one it is placed beside.
settings-display-relative = { $display } بالنسبة إلى { $other }

# Title of the card about where displays sit.
settings-display-arrangement-title = الترتيب

# Small words on that card while fewer than two displays are in use.
settings-display-arrangement-waits = يحتاج ترتيب الشاشات إلى شاشتين.

# Red words when the desktop refused a change of displays and gave no reason.
settings-display-refused = تعذّر تغيير الشاشات. حاول مرة أخرى.

# Said aloud after the displays changed; { $seconds } is how long until they go back.
settings-display-aloud-changed =
    { $seconds ->
        [zero] تغيّرت الشاشات. تعود بعد { $seconds } ثانية ما لم يُضغط الإبقاء.
        [one] تغيّرت الشاشات. تعود بعد { $seconds } ثانية ما لم يُضغط الإبقاء.
        [two] تغيّرت الشاشات. تعود بعد { $seconds } ثانية ما لم يُضغط الإبقاء.
        [few] تغيّرت الشاشات. تعود بعد { $seconds } ثوانٍ ما لم يُضغط الإبقاء.
        [many] تغيّرت الشاشات. تعود بعد { $seconds } ثانية ما لم يُضغط الإبقاء.
       *[other] تغيّرت الشاشات. تعود بعد { $seconds } ثانية ما لم يُضغط الإبقاء.
    }

# Red words when a change of displays could not be undone; { $why } is the desktop's reason.
settings-display-not-undone = تعذّر التراجع عن التغيير. { $why }

# Red words when the arrangement could not be kept for the next login.
settings-display-not-kept = الترتيب قيد الاستخدام، لكن تعذّر حفظه لتسجيل الدخول التالي. حاول مرة أخرى.

# Heading of the line under the picture of the displays when the desktop refused a change.
settings-display-nothing-changed = لم يتغيّر شيء

# Small words under that line.
settings-display-refused-change = تعذّر تغيير الشاشات. حاول مرة أخرى.

# Title of the night light card.
settings-display-night-title = الإضاءة الليلية

# Heading of the night light line, and name of its switch.
settings-display-night = الإضاءة الليلية

# Small words under the When line; { $zone } is the time zone.
settings-display-when-zone = الغروب والشروق في { $zone }.

# Small words under the When line when the time zone gives no place.
settings-display-when-no-place = يستخدم Trindle أوقاتًا محددة لأنه لا يعرف وقت الغروب.

# Choice in the When list: from sunset to sunrise.
settings-display-when-sun = من الغروب إلى الشروق

# Choice in the When list: between times the person sets.
settings-display-when-times = أوقات محددة

# Heading of the When line, and name of its list.
settings-display-when = الجدول

# Heading of the line, and name of its list, for the time night light starts.
settings-display-from = من

# Heading of the line, and name of its list, for the time night light ends.
settings-display-to = إلى

# Heading of the warmth line, and name of its slider.
settings-display-warmth = الدفء

# Small word under the left end of the warmth slider.
settings-display-little = قليل

# Small word under the right end of the warmth slider.
settings-display-very = دافئ جدًا

# Spoken description of the strip of colours night light runs through.
settings-display-strip = من القليل من الدفء إلى الدفء الشديد

# Spoken description of the picture of the displays when none is in use.
settings-display-no-display-tip = لا توجد شاشة قيد الاستخدام

# Spoken description of the picture of the displays when one is in use; { $name } is its name and { $res } its resolution.
settings-display-one-display-tip = { $name }، { $res }

# Spoken description of the picture of the displays when several are in use; { $n } is how many.
settings-display-many-displays-tip =
    { $n ->
        [zero] لا توجد شاشات
        [one] شاشة واحدة
        [two] شاشتان، كما هما مرتبتان
        [few] { $n } شاشات، كما هي مرتبة
        [many] { $n } شاشة، كما هي مرتبة
       *[other] { $n } شاشة، كما هي مرتبة
    }

# Word drawn in the picture of the displays when none is in use.
settings-display-no-display = لا شاشة

# Name of the large picture of the displays.
settings-display-your-displays = الشاشات

# Small words under Nothing to show on when the desktop listed no displays.
settings-display-listed-none = لم يجد Trindle أي شاشة.

# Title of the card shown when no display was found.
settings-display-none-title = لم يُعثر على شاشات

# Heading of the line in that card.
settings-display-none-heading = لم يُعثر على شاشات

# Title of the card about the graphics card.
settings-display-graphics-title = الرسومات

# Words behind the i of that card.
settings-display-graphics-about = تستخدم بطاقة رسوميات NVIDIA برنامج التشغيل المفتوح. وهي تعمل، لكن البطاقة من نحو عام 2022 فصاعدًا تبدو بطيئة، لأن برنامج التشغيل المفتوح لا يستطيع رفع سرعة البطاقة. يمكن تثبيت برنامج تشغيل NVIDIA الخاص بدلًا منه.

# Heading of the line about an NVIDIA card on the open driver.
settings-display-nvidia = برنامج تشغيل NVIDIA المفتوح

# Words of the link that opens help about the NVIDIA driver.
settings-display-nvidia-help = مساعدة بشأن برنامج التشغيل

# Choice in the list of where a display sits: on top of the other, both showing the same picture.
settings-display-place-same = نفس الصورة على كليهما

# Title of the card, with more than one screen, that chooses where apps open.
settings-display-main-title = الشاشة الرئيسية

# Name of the list of screens apps open on.
settings-display-main = شاشة التطبيقات

# Last choice in that list: apps open on the screen the pointer is on.
settings-display-main-pointer = الشاشة التي عليها المؤشر

# Title of the card that lists touch screens and pen devices.
settings-display-touch-title = اللمس والقلم

# First choice in a touch or pen device's list: the computer picks the screen.
settings-display-touch-auto = تلقائي

# Name of the switch, on a tablet, that turns the picture when the tablet is turned. Off keeps the screen as it is.
settings-display-auto-turn = تدوير تلقائي

# Title of the card with the switch for the brightness keys on external screens.
settings-display-ddc-title = مفاتيح السطوع

# Name of the switch that lets the brightness keys change external screens as well.
settings-display-ddc = الشاشات الخارجية
