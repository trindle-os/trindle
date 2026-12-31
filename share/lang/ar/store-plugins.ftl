
# machine translated (Arabic), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = افتح الإعدادات

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = تعذّرت إعادة التشغيل: { $why }

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = يحتاج التحديث إلى إذن جديد، لذا ينتظر السماح به.

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = الإصدار { $new } جاهز. الإصدار { $mine } مثبّت.

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = الإصدار { $mine } مثبّت. الإصدار { $new } يحتاج إلى أذونات أكثر: { $more }. { $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = تعود الأزرار عند الانتهاء.

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = جارٍ البحث عن الإضافات…

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = لا إضافات مثبّتة أو متاحة بعد

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
        [zero] لا توجد إضافات مثبّتة بعد. ولا واحدة جاهزة للتثبيت.
        [one] لا توجد إضافات مثبّتة بعد. إضافة واحدة جاهزة للتثبيت.
        [two] لا توجد إضافات مثبّتة بعد. إضافتان جاهزتان للتثبيت.
        [few] لا توجد إضافات مثبّتة بعد. { $n } إضافات جاهزة للتثبيت.
        [many] لا توجد إضافات مثبّتة بعد. { $n } إضافة جاهزة للتثبيت.
       *[other] لا توجد إضافات مثبّتة بعد. { $n } إضافة جاهزة للتثبيت.
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
        [zero] لا توجد إضافات مثبّتة
        [one] إضافة واحدة مثبّتة
        [two] إضافتان مثبّتتان
        [few] { $n } إضافات مثبّتة
        [many] { $n } إضافة مثبّتة
       *[other] { $n } إضافة مثبّتة
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
        [zero] لا إضافة لها تحديث
        [one] إضافة واحدة لها تحديث
        [two] إضافتان لهما تحديث
        [few] { $n } إضافات لها تحديث
        [many] { $n } إضافة لها تحديث
       *[other] { $n } إضافة لها تحديث
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
        [zero] لا تحديثات محجوزة
        [one] تحديث واحد محجوز
        [two] تحديثان محجوزان
        [few] { $n } تحديثات محجوزة
        [many] { $n } تحديثًا محجوزًا
       *[other] { $n } تحديث محجوز
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }. { $held }.

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }.

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }، وكلها محدّثة.

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed }، و{ $have }.

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed }، و{ $have }. { $held }.

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = لا تطلب شيئًا

# On a plugin's card: what it asks for.
store-plugins-asks = تطلب: { $list }

# Title of the Plugins page.
store-plugins-title = الإضافات

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = الإصدار { $mine } مثبّت. الإصدار { $new } جاهز.

# On a plugin's card: its installed version.
store-plugins-version-installed = الإصدار { $version } مثبّت

# On a plugin's card: the version on offer.
store-plugins-version-offered = الإصدار { $version }

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }.

# Tip of the round button that installs a plugin.
store-plugins-install = ثبّت { $name }

# Tip of the round button that releases a plugin whose updates are held back.
store-plugins-release = السماح بالتحديثات لـ{ $name }

# Tip of the round button that updates a plugin to a version.
store-plugins-update-to = حدّث إلى { $version }

# Heading of the card that says where plugins come from.
store-plugins-where = مصادر الإضافات

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = تم تثبيتها، لكن جزءها الذي يعمل في الخلفية لا يعمل: { $why }

# Red words under a plugin that could not be removed; the reason follows.
store-plugins-not-removed = تعذّرت إزالتها: { $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = إضافات اختيارية

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = اتصال المساعد

# The line under the assistant connection's name.
store-extras-mcp-about = يتيح لمساعد ذكاء اصطناعي على الحاسوب قراءة إعداداته، وتغييرها بعد منح الإذن.

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = ثبّت { $name }

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = إلغاء تثبيت { $name }
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = الإضافة غير موجودة
