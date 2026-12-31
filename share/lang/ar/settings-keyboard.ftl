
# machine translated (Arabic), not yet reviewed by a person.

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = لوحة المفاتيح والفأرة

# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = تخطيط لغة كتابة caps lock لوحة مفاتيح على الشاشة زر حلقة فأرة لوحة اللمس سرعة المؤشر نقر تمرير عجلة أبطأ أسرع طبيعي أعسر إضافة اختصار مفاتيح إعادة تعيين تغيير تبديل ctrl escape super alt mac أزرار جانبية ضغطة خفيفة مطوّلة صنعتها برامج keyd

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = الكتابة بتخطيط { $layout }.

# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt وShift يبدّلان إلى { $layout }.

# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Caps Lock لا يفعل شيئًا.

# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Caps Lock يعمل بوصفه { $key }.

# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = Ctrl آخر

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace

# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = قائمة تخطيطات لوحة المفاتيح مفقودة.

# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = لوحة المفاتيح

# Heading of the line in that card.
settings-keyboard-no-list-heading = قائمة تخطيطات لوحة المفاتيح غير متاحة

# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = لتثبيتها، شغّل الأمر: sudo apt install xkb-data

# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
        [zero] لم يتغيّر أي مفتاح أو زر.
        [one] تغيّر مفتاح أو زر واحد.
        [two] تغيّر مفتاحان أو زران.
        [few] تغيّرت { $n } مفاتيح وأزرار.
        [many] تغيّر { $n } مفتاحًا وزرًا.
       *[other] تغيّر { $n } مفتاح وزر.
    }

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = التخطيط

# Heading of the layout line, and the name of its list.
settings-keyboard-layout = التخطيط

# Heading of the variant line, and the name of its list.
settings-keyboard-variant = الصيغة

# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = القياسية

# First choice in the list of second layouts: no second layout.
settings-keyboard-none = بلا

# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = التبديل إلى

# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = قيد الاستخدام الآن

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Caps Lock

# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = Ctrl آخر

# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape

# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace

# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = لا شيء

# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = مفتاح Caps Lock

# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = زر لوحة المفاتيح في الحلقة
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = زر لوحة المفاتيح في الشريط

# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = مفاتيح أخرى

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = لا يستطيع أي برنامج تغييره.

# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = اضغط المفتاح أو زر الفأرة المراد تغييره.

# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = لم يُضغط أي مفتاح، لذلك لم يُضف شيء.

# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = اكتب المفتاح الذي تريد استخدامه بدلًا منه، مثل Escape أو Ctrl+C، أو اكتب Nothing.

# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = تعذّر على Trindle معرفة أي مفتاح كان ذلك. اختر المفتاح من القائمة بدلًا من ذلك.

# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = كل لوحة مفاتيح وفأرة

# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = يلغيه تغيير أدناه

# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = غيّر { $key } على

# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = غيّر { $key } إلى

# Name of the bin button that takes a change away.
settings-keyboard-take-away = إزالة التغيير

# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = تم تجاهل السطر { $n }: { $why }

# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = تعذّرت قراءة المفاتيح المغيّرة

# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = تعمل المفاتيح كالمعتاد إلى أن يستطيع Trindle قراءة التغييرات. { $why }

# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = المفتاح أو الزر

# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = اضغط مفتاحًا أو زرًا

# Heading of the line for changing a key or button.
settings-keyboard-keys-add = تغيير مفتاح

# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = سبق تغيير { $key }.

# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = المفاتيح والأزرار

# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = يمكن لأي مفتاح أو زر فأرة أن يفعل شيئًا آخر. يمكن أن يصبح مفتاحًا أو زرًا آخر، أو مفاتيح تُضغط معًا مثل Ctrl+C، أو مفاتيح تُضغط واحدًا بعد الآخر مثل H, I. ويمكنه أيضًا ألا يفعل شيئًا، أو أن يفعل شيئًا عند النقر الخفيف وشيئًا آخر عند الإبقاء، مثل Escape عند النقر الخفيف وCtrl عند الإبقاء. يعمل ذلك في كل مكان بدءًا من شاشة تسجيل الدخول. تفتح Ctrl وAlt ومفتاح F دائمًا طرفية نصية، وكتابة trindle-settings --keys default هناك تعيد كل مفتاح إلى حاله.

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = بدّل بين Ctrl وCaps Lock

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Caps Lock هو Escape عند النقر الخفيف، وCtrl عند الإبقاء

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = بدّل بين Escape وCaps Lock

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = بدّل بين Alt وSuper، كما في لوحة مفاتيح Mac

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = الأزرار الجانبية للفأرة تنسخ وتلصق

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
# SAFETY: needs a human review before it ships
settings-keyboard-made-switch = ثق بـ { $name }

# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = لا شيء حتى الآن

# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = أجهزة تصنعها البرامج

# Words behind the i of that card.
settings-keyboard-made-about = يمكن لأدوات إعادة التعيين ومشغّلات الألعاب أن تصنع لوحة مفاتيح أو فأرة خاصة بها. يمكن لمفاتيحها ونقراتها أن تكتب وتلعب، لكنها لا تستطيع الضغط على الأزرار المحمية، مثل إيقاف التشغيل أو السماح، ولا الإجابة عن سؤال موجّه إلى الشخص الجالس أمام الحاسوب. شغّل أحدها ليتمكن من الضغط على الأزرار المحمية أيضًا. أما الأسئلة التي تطلب كلمة مرور أو موافقة من هاتف فلا تزال تقبل فقط لوحة مفاتيح الحاسوب نفسه أو فأرته أو لوحة اللمس، سلكية أو عبر Bluetooth.

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = وحدة تحكم { $vendor }:{ $product }

# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $name } على { $title }

# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = إجراءات { $title }

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = بدّل بين A وB

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = بدّل بين X وY

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = عكس العصا اليمنى

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = اختصارات الإضافات

# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } غير مستخدم: { $why }

# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = مفاتيح { $label }

# Title of the mouse card.
settings-keyboard-mouse-title = الفأرة

# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = سرعة المؤشر

# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = سرعة التمرير

# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = التمرير الطبيعي

# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = اليد اليسرى

# Heading and switch name for the clicking helper.
settings-keyboard-clicker = مساعد النقر

# Title of the touchpad card.
settings-keyboard-touchpad-title = لوحة اللمس

# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = النقر بالطرق
settings-keyboard-tap-drag = السحب بعد النقر

# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = إيقاف أثناء الكتابة

# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = أبطأ

# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = عادية

# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = أسرع

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = منافذ USB

# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } وتعذّر على Trindle أيضًا التراجع عن التغيير: { $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = ناقص
settings-keyboard-key-equals = يساوي
settings-keyboard-key-backspace = Backspace
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = القوس المربع الأيسر
settings-keyboard-key-right-bracket = القوس المربع الأيمن
settings-keyboard-key-enter = Enter
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = الفاصلة المنقوطة
settings-keyboard-key-apostrophe = الفاصلة العليا
settings-keyboard-key-grave = علامة النبر
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = الشرطة المائلة العكسية
settings-keyboard-key-comma = الفاصلة
settings-keyboard-key-full-stop = النقطة
settings-keyboard-key-slash = الشرطة المائلة
settings-keyboard-key-right-shift = Shift الأيمن
settings-keyboard-key-keypad-star = النجمة في لوحة الأرقام
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = المسافة
settings-keyboard-key-caps-lock = Caps Lock
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Scroll Lock
settings-keyboard-key-keypad-minus = ناقص في لوحة الأرقام
settings-keyboard-key-keypad-plus = زائد في لوحة الأرقام
settings-keyboard-key-keypad-full-stop = النقطة في لوحة الأرقام
settings-keyboard-key-extra-backslash = شرطة مائلة عكسية إضافية
settings-keyboard-key-keypad-enter = Enter في لوحة الأرقام
settings-keyboard-key-right-ctrl = Ctrl الأيمن
settings-keyboard-key-keypad-slash = الشرطة المائلة في لوحة الأرقام
settings-keyboard-key-print-screen = Print Screen
settings-keyboard-key-right-alt = Alt الأيمن
settings-keyboard-key-home = Home
settings-keyboard-key-up = سهم الأعلى
settings-keyboard-key-page-up = Page Up
settings-keyboard-key-left = سهم اليسار
settings-keyboard-key-right = سهم اليمين
settings-keyboard-key-end = End
settings-keyboard-key-down = سهم الأسفل
settings-keyboard-key-page-down = Page Down
settings-keyboard-key-insert = Insert
settings-keyboard-key-delete = Delete
settings-keyboard-key-mute = كتم الصوت
settings-keyboard-key-volume-down = خفض الصوت
settings-keyboard-key-volume-up = رفع الصوت
settings-keyboard-key-power = الطاقة
settings-keyboard-key-keypad-equals = يساوي في لوحة الأرقام
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = Super الأيمن
settings-keyboard-key-menu = القائمة
settings-keyboard-key-stop = إيقاف
settings-keyboard-key-undo = تراجع
settings-keyboard-key-copy = نسخ
settings-keyboard-key-paste = لصق
settings-keyboard-key-find = بحث
settings-keyboard-key-cut = قص
settings-keyboard-key-help = مساعدة
settings-keyboard-key-calculator = الآلة الحاسبة
settings-keyboard-key-sleep = سكون
settings-keyboard-key-mail = البريد
settings-keyboard-key-back = رجوع
settings-keyboard-key-forward = تقدّم
settings-keyboard-key-next-track = المقطع التالي
settings-keyboard-key-play-pause = تشغيل أو إيقاف مؤقت
settings-keyboard-key-previous-track = المقطع السابق
settings-keyboard-key-stop-playing = إيقاف المقطع
settings-keyboard-key-home-page = الصفحة الرئيسية
settings-keyboard-key-brightness-down = خفض السطوع
settings-keyboard-key-brightness-up = رفع السطوع
settings-keyboard-key-left-click = نقرة يسرى
settings-keyboard-key-right-click = نقرة يمنى
settings-keyboard-key-middle-click = نقرة وسطى
settings-keyboard-key-back-button = زر الرجوع
settings-keyboard-key-forward-button = زر التقدّم
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = { $digit } في لوحة الأرقام
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = الزر { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = المفتاح { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = { $tap } عند النقر الخفيف، { $hold } عند الإبقاء
# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = لقطات الشاشة والتقارير والاختصارات

# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = التقاط صورة للشاشة

# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = إظهار الاختصارات

# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = التقاط صورة للشاشة الآن

# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = إظهار القائمة الآن

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = إعادة تشغيل سطح المكتب

# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = إعادة تشغيل الحلقة والأجزاء المساعدة
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = إعادة تشغيل الشريط والأجزاء المساعدة

# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = إعادة تشغيل كل شيء

# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = مفاتيح { $label }

# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = إعادة التشغيل الآن مع إبقاء النوافذ المفتوحة

# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = يسأل ثم يعيد تشغيل كل شيء

# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = أُعيد التشغيل

# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = اختصار آخر يستخدم { $keys } بالفعل.

# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = تعذّر الحفظ. { $why }

# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = الإبلاغ عن مشكلة أو إرسال ملاحظات

# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = الإبلاغ عن مشكلة أو إرسال ملاحظات الآن

# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = تعذّر حفظ التغيير لتعذّر قراءة المفاتيح المغيّرة. لم يتغيّر شيء.
