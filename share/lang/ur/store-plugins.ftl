
# machine translated (Urdu), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = سیٹنگز کھولیں

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = دوبارہ شروع نہیں ہو سکا: { $why }

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = اپ ڈیٹ کو ایک نئی اجازت چاہیے، اس لیے یہ اجازت کے انتظار میں ہے۔

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = { $new } تیار ہے۔ { $mine } انسٹال ہے۔

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = ورژن { $mine } انسٹال ہے۔ ورژن { $new } کو مزید اجازتیں چاہییں: { $more }۔ { $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = ختم ہونے پر بٹن واپس آ جاتے ہیں۔

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = پلگ ان تلاش ہو رہے ہیں…

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = ابھی کوئی پلگ ان انسٹال یا دستیاب نہیں

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
        [one] ابھی کوئی پلگ ان انسٹال نہیں ہے۔ 1 انسٹال کے لیے تیار ہے۔
       *[other] ابھی کوئی پلگ ان انسٹال نہیں ہے۔ { $n } انسٹال کے لیے تیار ہیں۔
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
        [one] 1 پلگ ان انسٹال ہے
       *[other] { $n } پلگ ان انسٹال ہیں
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
        [one] 1 کی اپ ڈیٹ موجود ہے
       *[other] { $n } کی اپ ڈیٹ موجود ہے
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
        [one] 1 اپ ڈیٹ روکی گئی ہے
       *[other] { $n } اپ ڈیٹس روکی گئی ہیں
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }۔ { $held }۔

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }۔

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }، سب تازہ ترین۔

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed }، اور { $have }۔

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed }، اور { $have }۔ { $held }۔

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = کچھ نہیں مانگتا

# On a plugin's card: what it asks for.
store-plugins-asks = مانگتا ہے: { $list }

# Title of the Plugins page.
store-plugins-title = پلگ ان

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = ورژن { $mine } انسٹال ہے۔ ورژن { $new } تیار ہے۔

# On a plugin's card: its installed version.
store-plugins-version-installed = ورژن { $version } انسٹال ہے

# On a plugin's card: the version on offer.
store-plugins-version-offered = ورژن { $version }

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }۔

# Tip of the round button that installs a plugin.
# SAFETY: needs a human review before it ships
store-plugins-install = { $name } انسٹال کریں

# Tip of the round button that releases a plugin whose updates are held back.
# SAFETY: needs a human review before it ships
store-plugins-release = { $name } کے لیے اپ ڈیٹس کی اجازت دیں

# Tip of the round button that updates a plugin to a version.
store-plugins-update-to = { $version } پر اپ ڈیٹ کریں

# Heading of the card that says where plugins come from.
store-plugins-where = پلگ ان کے ذرائع

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = یہ انسٹال ہے، مگر اس کا جو حصہ پس منظر میں چلتا ہے وہ نہیں چل رہا: { $why }

# Red words under a plugin that could not be removed; the reason follows.
# SAFETY: needs a human review before it ships
store-plugins-not-removed = اسے ہٹایا نہیں جا سکا: { $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = اختیاری اضافے

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = معاون سے رابطہ

# The line under the assistant connection's name.
store-extras-mcp-about = کمپیوٹر پر AI معاون کو یہ دیکھنے دیتا ہے کہ اسے کیسے ترتیب دیا گیا ہے، اور اجازت ملنے پر اسے بدلنے دیتا ہے۔

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = { $name } انسٹال کریں

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = { $name } ان انسٹال کریں
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = پلگ ان نہیں ملا
