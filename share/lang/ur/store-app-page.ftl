
# machine translated (Urdu), not yet reviewed by a person.

# Under the app's name: its one line, with the maker left out because the app has none to show.
store-app-line-said = { $said }

# Under the app's name when only the maker is known.
store-app-line-by = بنانے والا: { $by }

# Under the app's name: its one line, then who made it.
store-app-line-both = { $said }، بنانے والا: { $by }

# The state beside the dot while the app is being taken off.
# SAFETY: needs a human review before it ships
store-app-state-removing = ہٹائی جا رہی ہے

# The state beside the dot while the app is being fetched.
store-app-state-downloading = ڈاؤن لوڈ ہو رہی ہے

# The state beside the dot while Flatpak is putting the fetched app in.
store-app-state-putting-in = انسٹال ہو رہی ہے

# The state beside the dot while the app's own update goes in.
store-app-state-updating = اپ ڈیٹ ہو رہی ہے

# The state beside the dot for an installed app whose updates are held back and whose version is not known.
store-app-state-held = انسٹال شدہ، اپ ڈیٹس روکی گئی ہیں

# The state beside the dot for an installed app whose updates are held back.
store-app-state-held-version = انسٹال شدہ، ورژن { $version } پر اپ ڈیٹس روکی گئی ہیں

# The state beside the dot for an installed app with an update waiting; the end says what waits.
store-app-state-waiting = انسٹال شدہ، { $waits }

# The same, with the installed version.
store-app-state-waiting-version = انسٹال شدہ، ورژن { $version }، { $waits }

# The state beside the dot for an installed app that is up to date.
store-app-state-current = انسٹال شدہ، تازہ ترین

# The same, with the installed version.
store-app-state-current-version = انسٹال شدہ، ورژن { $version }، تازہ ترین

# The state beside the dot for an app that is not installed and whose size is not known.
store-app-state-absent = انسٹال نہیں ہے

# The same, with the size of the download.
store-app-state-absent-size = انسٹال نہیں ہے، { $size } ڈاؤن لوڈ کرنا ہوگا

# Word beside the spinner while the app is being taken off.
# SAFETY: needs a human review before it ships
store-app-busy-removing = ہٹائی جا رہی ہے

# Word beside the spinner while the app is being put in.
store-app-busy-installing = انسٹال ہو رہی ہے

# Tip and spoken name of the round button that gives up a download.
# SAFETY: needs a human review before it ships
store-app-stop = روکیں

# Tip and spoken name of the round button that takes the app off.
# SAFETY: needs a human review before it ships
store-app-remove = ان انسٹال کریں

# Round button beside Update or Release that opens the app.
store-app-open-round = کھولیں

# Main button that releases an app whose updates are held back.
store-app-release = اپ ڈیٹس کی اجازت دیں

# Main button that updates the app.
store-app-update = اپ ڈیٹ کریں

# Main button that opens the app.
store-app-open = کھولیں

# Main button that installs the app.
store-app-install = انسٹال کریں

# Button that opens the app's website.
store-app-website = ویب سائٹ

# In the picture frame when the app has no pictures.
store-app-no-pictures = کوئی تصویر نہیں

# In the picture frame when the picture could not be fetched.
store-app-picture-missed = Trindle تصویر حاصل نہیں کر سکا۔

# In the picture frame while the picture is being fetched.
store-app-picture-fetching = تصویر حاصل کی جا رہی ہے…

# In the picture frame when the computer has no internet.
store-app-picture-offline = تصاویر دیکھنے کے لیے انٹرنیٹ سے جڑیں۔

# Between the picture buttons: which picture, when it has no caption.
store-app-picture-of = تصویر { $at } از { $n }

# Between the picture buttons: which picture, then its caption.
store-app-picture-of-caption = تصویر { $at } از { $n }: { $caption }

# Tip of the round button that shows the picture before.
store-app-picture-earlier = پچھلی تصویر

# Tip of the round button that shows the picture after.
store-app-picture-later = اگلی تصویر

# Licence shown in Facts for an app that is not open source.
store-app-proprietary = ملکیتی

# Name of the Facts card.
store-app-facts = معلومات

# Facts line: the size of the download.
store-app-fact-download = ڈاؤن لوڈ کا سائز

# Facts line: where the app comes from.
store-app-fact-source = ماخذ

# Facts line: the version.
store-app-fact-version = ورژن

# Facts line: the licence of an open source app.
store-app-fact-licence = لائسنس

# Facts line: the licence of an app that is not open source.
store-app-fact-licence-closed = لائسنس، اوپن سورس نہیں

# Facts line: who made the app.
store-app-fact-made-by = بنانے والا

# Under the stars: how many people rated the app.
store-app-rating-from = { $stars }  { $n ->
        [one] { $count } ریٹنگ سے
       *[other] { $count } ریٹنگز سے
    }

# Under the stars when nobody has rated the app.
store-app-rating-none = ابھی تک کوئی ریٹنگ نہیں

# Under the stars when ratings cannot be fetched.
store-app-rating-none-offline = دکھانے کے لیے کوئی ریٹنگ نہیں

# Under the stars while the ratings are being fetched.
store-app-rating-looking = ریٹنگز تلاش کی جا رہی ہیں…

# Last line of the Rating card: where the ratings come from.
store-app-rating-source = GNOME کی اوپن ریویو سروس سے

# Last line of the Rating card when there is no internet.
store-app-rating-offline = کمپیوٹر انٹرنیٹ سے منسلک نہیں ہے

# Name of the Rating card.
store-app-rating = ریٹنگ

# Text of the About card when the app says nothing of itself.
store-app-no-description = کوئی تفصیل نہیں

# Name of the About card.
store-app-about = تعارف

# Heading of a review that has no title.
store-app-review-no-title = بغیر عنوان

# Under What people say when nobody has written.
store-app-people-none = ابھی تک کوئی ریویو نہیں

# Under What people say when there is no internet.
store-app-people-offline = جائزے پڑھنے کے لیے انٹرنیٹ سے جڑیں۔

# Under What people say while reviews are being fetched.
store-app-people-looking = جائزے لوڈ ہو رہے ہیں…

# Name of the card of reviews.
store-app-people = جائزے
# Name of a star row in the ratings bars, such as 5 ★. { $n } is the number of stars.
store-app-stars = { $n } ★
# Under a review: who wrote it and when. { $who } is the name, { $when } the date.
store-review-by-when = { $who }، { $when }

# Facts line: when the app's project was made.
store-app-fact-created = بنایا گیا

