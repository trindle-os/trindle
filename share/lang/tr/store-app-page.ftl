
# machine translated (Turkish), not yet reviewed by a person.

# Under the app's name: its one line, with the maker left out because the app has none to show.
store-app-line-said = { $said }

# Under the app's name when only the maker is known.
store-app-line-by = { $by } tarafından

# Under the app's name: its one line, then who made it.
store-app-line-both = { $said }, { $by } tarafından

# The state beside the dot while the app is being taken off.
store-app-state-removing = Kaldırılıyor

# The state beside the dot while the app is being fetched.
store-app-state-downloading = İndiriliyor

# The state beside the dot while Flatpak is putting the fetched app in.
store-app-state-putting-in = Kuruluyor

# The state beside the dot while the app's own update goes in.
store-app-state-updating = Güncelleniyor

# The state beside the dot for an installed app whose updates are held back and whose version is not known.
store-app-state-held = Kurulu, güncellemeler tutuluyor

# The state beside the dot for an installed app whose updates are held back.
store-app-state-held-version = Kurulu, güncellemeler { $version } sürümünde tutuluyor

# The state beside the dot for an installed app with an update waiting; the end says what waits.
store-app-state-waiting = Kurulu, { $waits }

# The same, with the installed version.
store-app-state-waiting-version = Kurulu, sürüm { $version }, { $waits }

# The state beside the dot for an installed app that is up to date.
store-app-state-current = Kurulu, güncel

# The same, with the installed version.
store-app-state-current-version = Kurulu, sürüm { $version }, güncel

# The state beside the dot for an app that is not installed and whose size is not known.
store-app-state-absent = Kurulu değil

# The same, with the size of the download.
store-app-state-absent-size = Kurulu değil, { $size } indirilecek

# Word beside the spinner while the app is being taken off.
store-app-busy-removing = Kaldırılıyor

# Word beside the spinner while the app is being put in.
store-app-busy-installing = Kuruluyor

# Tip and spoken name of the round button that gives up a download.
# SAFETY: needs a human review before it ships
store-app-stop = Durdur

# Tip and spoken name of the round button that takes the app off.
# SAFETY: needs a human review before it ships
store-app-remove = Yüklemeyi kaldır

# Round button beside Update or Release that opens the app.
store-app-open-round = Aç

# Main button that releases an app whose updates are held back.
# SAFETY: needs a human review before it ships
store-app-release = Güncellemelere izin ver

# Main button that updates the app.
# SAFETY: needs a human review before it ships
store-app-update = Güncelle

# Main button that opens the app.
store-app-open = Aç

# Main button that installs the app.
# SAFETY: needs a human review before it ships
store-app-install = Kur

# Button that opens the app's website.
store-app-website = Web sitesi

# In the picture frame when the app has no pictures.
store-app-no-pictures = Resim yok

# In the picture frame when the picture could not be fetched.
store-app-picture-missed = Trindle resmi alamadı.

# In the picture frame while the picture is being fetched.
store-app-picture-fetching = Resim alınıyor…

# In the picture frame when the computer has no internet.
store-app-picture-offline = Resimleri görmek için internete bağlanın.

# Between the picture buttons: which picture, when it has no caption.
store-app-picture-of = Resim { $at } / { $n }

# Between the picture buttons: which picture, then its caption.
store-app-picture-of-caption = Resim { $at } / { $n }: { $caption }

# Tip of the round button that shows the picture before.
store-app-picture-earlier = Önceki resim

# Tip of the round button that shows the picture after.
store-app-picture-later = Sonraki resim

# Licence shown in Facts for an app that is not open source.
store-app-proprietary = Özel mülk

# Name of the Facts card.
store-app-facts = Bilgiler

# Facts line: the size of the download.
store-app-fact-download = İndirme boyutu

# Facts line: where the app comes from.
store-app-fact-source = Kaynak

# Facts line: the version.
store-app-fact-version = Sürüm

# Facts line: the licence of an open source app.
store-app-fact-licence = Lisans

# Facts line: the licence of an app that is not open source.
store-app-fact-licence-closed = Lisans, açık kaynak değil

# Facts line: who made the app.
store-app-fact-made-by = Yapan

# Under the stars: how many people rated the app.
store-app-rating-from = { $stars }  { $n ->
        [one] { $count } değerlendirme
       *[other] { $count } değerlendirme
    }

# Under the stars when nobody has rated the app.
store-app-rating-none = Henüz değerlendirme yok

# Under the stars when ratings cannot be fetched.
store-app-rating-none-offline = Gösterilecek değerlendirme yok

# Under the stars while the ratings are being fetched.
store-app-rating-looking = Değerlendirmeler aranıyor…

# Last line of the Rating card: where the ratings come from.
store-app-rating-source = GNOME'un açık değerlendirme hizmetinden

# Last line of the Rating card when there is no internet.
store-app-rating-offline = Bilgisayar internete bağlı değil

# Name of the Rating card.
store-app-rating = Değerlendirme

# Text of the About card when the app says nothing of itself.
store-app-no-description = Açıklama yok

# Name of the About card.
store-app-about = Hakkında

# Heading of a review that has no title.
store-app-review-no-title = Başlık yok

# Under What people say when nobody has written.
store-app-people-none = Henüz yorum yok

# Under What people say when there is no internet.
store-app-people-offline = Yorumları okumak için internete bağlanın.

# Under What people say while reviews are being fetched.
store-app-people-looking = Yorumlar yükleniyor…

# Name of the card of reviews.
store-app-people = Yorumlar
# Name of a star row in the ratings bars, such as 5 ★. { $n } is the number of stars.
store-app-stars = { $n } ★
# Under a review: who wrote it and when. { $who } is the name, { $when } the date.
store-review-by-when = { $who }, { $when }

# Facts line: when the app's project was made.
store-app-fact-created = Oluşturuldu

