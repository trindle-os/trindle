# machine translated (Turkish), not yet reviewed by a person.

# How many apps there are, as part of a line under a page title.
store-grid-apps-count =
    { $n ->
        [one] { $count } uygulama
       *[other] { $count } uygulama
    }

# How many updates wait, as part of the line under the front page's title.
store-grid-updates-waiting =
    { $n ->
        [one] { $count } güncelleme bekliyor
       *[other] { $count } güncelleme bekliyor
    }

# Line under the title of the front page; says how many apps there are and what waits.
store-grid-home-line = Flathub'da seçebileceğiniz { $apps }; { $more }.

# Part of the front page's line when nothing waits to be updated.
store-grid-home-uptodate = her şey güncel


# Line under the title of a search that found nothing.
store-grid-none-found = “{ $text }” ile eşleşen uygulama yok

# Line under the title of an empty page of apps.
store-grid-none-here = Listede henüz uygulama yok

# Under a page of apps: how many are shown of how many there are.
store-grid-showing = { $apps } içinden { $shown } gösteriliyor

# Link under a page of apps that shows more of them.
store-grid-show-more = { $next } tane daha göster

# Under the title of the page that waits for Flathub's list of apps.
store-wait-fetching = Uygulama listesi Flathub'dan getiriliyor. İlk seferde bir dakika sürer.

# Under the title of the waiting page when Flathub could not be reached though the computer is online.
store-wait-no-reach = Uygulamalar, Flathub'a ulaşamadı.

# Under the title of the waiting page when the computer is not connected.
store-wait-offline = İnternete bağlı değil. Bağlanınca liste yeniden getirilir.

# Main button of the waiting page that tries again to fetch Flathub's list.
store-wait-try-again = Yeniden dene

# Name of the way back from an app's page that was opened from the results of a search.
store-back-results = Sonuçlar

# Red words under the search box when no web browser opens a link.
store-no-browser = { $url } adresini açacak bir web tarayıcısı yok. Önce Uygulamalar'dan bir tane kurun.

# Said in the card or under the title while the lists are being read.
store-looking = Bakılıyor…

# Said under an app's row when it was taken off, and the word on its dial.
store-done-removed = Kaldırıldı

# The word on an app's dial when installing or removing did not work.
store-done-not = Başarısız

# The word on an app's dial when it was installed.
store-done-installed = Kuruldu

# Red words under an app when Flatpak gave no reason it would not work.
store-flatpak-refused = Flatpak başarısız oldu.

# Tab of the Installed page that shows everything.
store-tab-all = Tümü

# Tab of the Installed page that shows apps from Flatpak files.
store-tab-flatpak-files = Flatpak dosyaları

# Tab of the Installed page that shows AppImages.
store-tab-appimages = AppImage'lar

# Tab of the Installed page that shows programs from .deb files.
store-tab-deb-files = Deb dosyaları

# Tab of the Installed page that shows plugins.
store-tab-plugins = Eklentiler

# Line under the title of the Installed page when nothing is installed.
store-installed-nothing = Henüz hiçbir şey kurulu değil. Uygulamaları Keşfet'te bulun.

# Line under the title of the Installed page when only plugins are installed.
store-installed-only-plugins =
    { $n ->
        [one] 1 eklenti kurulu
       *[other] { $n } eklenti kurulu
    }

# Start of the Installed page's line when programs are installed.
store-installed-programs =
    { $n ->
        [one] 1 program kurulu
       *[other] { $n } program kurulu
    }

# Start of the Installed page's line when plugins are installed with other things.
store-installed-things = { $n } öğe kurulu

# Installed line when every program is from Flathub.
store-installed-all-flathub =
    { $n ->
        [one] { $start }, Flathub'dan
       *[other] { $start }, hepsi Flathub'dan
    }

# Installed line when every program is from a Flatpak file.
store-installed-all-files =
    { $n ->
        [one] { $start }, bir Flatpak dosyasından
       *[other] { $start }, hepsi Flatpak dosyalarından
    }

# Installed line when every program is an AppImage.
store-installed-all-appimages =
    { $n ->
        [one] { $start }, bir AppImage
       *[other] { $start }, hepsi AppImage
    }

# Installed line when every program is from a .deb file.
store-installed-all-debs =
    { $n ->
        [one] { $start }, bir .deb dosyasından
       *[other] { $start }, hepsi .deb dosyalarından
    }

# Installed line when programs come from several places; the places are listed after the comma.
store-installed-mixed-list = { $start }, { $parts }

# Installed line when plugins or .deb programs are among the apps; the kinds are listed after the colon.
store-installed-mixed-kinds = { $start }: { $parts }

# Part of the Installed line: how many apps are from Flathub.
store-installed-part-flathub = { $n } tanesi Flathub'dan

# Part of the Installed line: how many apps are from Flatpak files.
store-installed-part-files =
    { $n ->
        [one] 1 tanesi bir Flatpak dosyasından
       *[other] { $n } tanesi Flatpak dosyalarından
    }

# Part of the Installed line: how many AppImages there are.
store-installed-part-appimages =
    { $n ->
        [one] 1 AppImage
       *[other] { $n } AppImage
    }

# Part of the Installed line: how many apps there are.
store-installed-part-apps =
    { $n ->
        [one] 1 uygulama
       *[other] { $n } uygulama
    }

# Part of the Installed line: how many programs are from .deb files.
store-installed-part-debs =
    { $n ->
        [one] 1 tanesi bir .deb dosyasından
       *[other] { $n } tanesi .deb dosyalarından
    }

# Part of the Installed line: how many plugins there are.
store-installed-part-plugins =
    { $n ->
        [one] 1 eklenti
       *[other] { $n } eklenti
    }

# The whole Installed line: what is installed, then how up to date it is.
store-installed-line = { $said }. { $state }

# End of the Installed line when the one thing installed is up to date.
store-installed-state-one = Güncel.

# End of the Installed line when everything is up to date.
store-installed-state-all = Hepsi güncel.

# End of the Installed line when some have updates waiting.
store-installed-state-waiting =
    { $n ->
        [one] 1 tanesinin güncellemesi bekliyor.
       *[other] { $n } tanesinin güncellemesi bekliyor.
    }

# Line under the Installed title when the list is narrowed by a search, for programs.
store-installed-match-programs = { $total } programdan { $shown } tanesi “{ $find }” ile eşleşiyor.

# The same when plugins are among the things.
store-installed-match-things = { $total } öğeden { $shown } tanesi “{ $find }” ile eşleşiyor.

# Line under the Installed title while updates go in elsewhere: who is updating, then when the buttons come back.
store-installed-other-busy = { $who } { $back }

# Button at the top of the Installed page that adds an AppImage.
store-installed-add-appimage = AppImage ekle

# Placeholder of the typing box on the Installed page.
store-installed-search = Kurulu olanlarda ara

# Line under the Installed title when an AppImage could not be added.
store-installed-appimage-failed = AppImage eklenemedi.

# In the card of the Installed page when the search matches nothing.
store-installed-no-match = Kurulu olanlardan hiçbiri “{ $find }” ile eşleşmiyor.

# On an installed thing's line: its version.
store-installed-version = sürüm { $version }

# On an installed thing's line: its updates are held back.
store-installed-held = bekletiliyor

# On an installed thing's line: its updates are held back and a newer one waits.
store-installed-held-waits = bekletiliyor; { $waits }

# Tip and spoken name of the button while an app is updating.
store-installed-updating = { $name } güncelleniyor

# Tip and spoken name of the button that updates an app or plugin.
store-installed-update = { $name } öğesini güncelle

# Tip of the round button that shows an installed app's page.
store-installed-about = Hakkında

# Under an installed thing's row while it is being taken off.
store-installed-removing = Kaldırılıyor…

# Red words in the Installed card when the session bus cannot be asked for a file.
store-add-no-bus = Trindle şu an dosya seçiciyi açamıyor.

# Title of the window that asks which AppImage to add.
store-add-choose-title = AppImage seç

# Name of the filter in the window that asks which AppImage to add.
store-add-filter = AppImage'lar

# Red words in the Installed card when the file chooser could not be asked.
store-add-no-chooser = Trindle dosya seçiciyi açamıyor.

# Words in the Installed card while an AppImage is being added.
store-add-adding = Ekleniyor…

# Words under the search box when an AppImage let go on the window is already there.
store-add-already = { $name } zaten kurulu. Kurulu bölümünde bulun.

# Words once an AppImage is in the ring.
store-add-in-ring = Listeye eklendi.

# Red words under the search box when a dropped file is not a Flatpak reference this computer can use.
store-add-bad-ref = Bilgisayarın kullanabileceği bir Flatpak başvurusu değil.

# Words under the search box once a Flatpak reference is installed.
store-add-installed-ref = { $name } kuruldu

# Red words when Flatpak gave no reason it would not install a reference.
store-add-ref-refused = Flatpak bunu kuramadı.

# Red words under the search box when a Flatpak reference could not be installed; the reason follows.
store-add-ref-failed = Trindle { $name } kurulumunu yapamadı. { $why }

# Words in the Installed card while an AppImage replaces another.
store-add-replacing = Değiştiriliyor…
# Red words under the search box when an AppImage is built for Intel or AMD and this computer is not.
store-add-intel = Intel veya AMD bilgisayarlar için yapılmış, bu bilgisayar için değil.
# Red words under the search box when an AppImage is built for ARM and this computer is not.
store-add-arm = ARM bilgisayarlar için yapılmış, bu bilgisayar için değil.
# Red words under the search box when an AppImage is built for 32-bit computers.
store-add-32bit = 32 bit bilgisayarlar için yapılmış, bu bilgisayar için değil.
# Red words under the search box when an AppImage is built for some other kind of computer.
store-add-other-machine = Başka türde bir bilgisayar için yapılmış.
# Red words under the search box when a file is no AppImage program.
store-add-not-appimage = AppImage değil.
store-add-link = Bağlantılar açılmaz. AppImage dosyasının kendisini seçin.
store-add-unreadable = Dosya okunamıyor.

# SAFETY: needs a human review before it ships
# Heading of the question when an AppImage has the name of one already there.
store-replace-head = { $name } zaten var

# Small heading over the AppImage being brought.
store-replace-new = Yeni olan

# Small heading over the AppImage already there.
store-replace-old = Mevcut olan

# Tip of the round button that keeps the AppImage already there.
store-replace-skip = Eskisini koru

# SAFETY: needs a human review before it ships
# Button that replaces the AppImage already there with the new one.
store-replace-do = Değiştir

# SAFETY: needs a human review before it ships
# Heading of the card that asks what to do with a Flatpak being removed.
store-flatpak-ask-head = { $name } yüklemesi kaldırılsın mı?

# Under that heading: how much saved data the app has.
store-flatpak-ask-size = Kayıtlı verileri { $size } yer kaplıyor.

# Under that heading when the app has saved no data.
store-flatpak-ask-none = Kayıtlı verisi yok.

# Under that heading while the size of the saved data is being counted.
store-flatpak-ask-measuring = Kayıtlı verileri ölçülüyor…

# SAFETY: needs a human review before it ships
# Under the choices: the two that delete data cannot be undone.
store-flatpak-ask-undone = Silinen veriler geri getirilemez.

# SAFETY: needs a human review before it ships
# Button: remove the app and leave the data it saved.
store-flatpak-keep = Yüklemeyi kaldır ama verileri koru

# Button (red): remove the app and delete its saved data.
store-flatpak-wipe = Verileriyle birlikte yüklemeyi kaldır

# Button (red): delete only the saved data and keep the app.
store-flatpak-data-only = Yalnızca verileri sil

# Why Delete its data only is greyed.
store-flatpak-data-only-none = Silinecek kayıtlı verisi yok.

# SAFETY: needs a human review before it ships
# Tip of the round button that shuts the card with nothing done.
store-flatpak-cancel = İptal

# Said under the card or the row once only the data has been deleted.
store-flatpak-data-gone = Kayıtlı veriler silindi

# Words while only the data is being deleted.
store-flatpak-data-going = Kayıtlı verileri siliniyor…

# Red words under a button when a job ended and gave no reason.
store-job-no-reason = Bitmedi. Neden bildirilmedi.

# Tip of the round i button beside a refusal that shows what is behind it.
store-show-behind = Sorunu göster

# Note in the Search GitHub card when the computer has no internet.
store-gh-offline-note = Trindle internet bağlantısı olmadan GitHub'da arama yapamadı.

# Note in the Search GitHub card while GitHub is being asked.
store-gh-asking = GitHub denetleniyor…

# Note in the Search GitHub card when GitHub knows nothing more.
store-gh-nothing-more = GitHub'da başka bir şey yok.

# Note in the Search GitHub card while the projects found are looked through.
store-gh-looking =
    { $n ->
        [one] { $n } projede AppImage ve Flatpak dosyaları aranıyor…
       *[other] { $n } projede AppImage ve Flatpak dosyaları aranıyor…
    }

# Note in the Search GitHub card when no match has a file for this computer.
store-gh-none-fit = GitHub'daki eşleşmelerin hiçbirinde bilgisayar için AppImage ya da Flatpak dosyası yok.

# Heading of the card of matches from GitHub.
store-gh-on = GitHub'da

# Heading of the card that holds the search box.
store-gh-search-card = GitHub'da ara


# Line under the title of GitHub's results when the computer has no internet.
store-gh-offline = İnternet bağlantısı olmadan GitHub'da arama yapılamaz.

# On a GitHub project's line: it has a Flatpak file and an AppImage.
store-gh-both-kinds = Flatpak ve AppImage

# Tip of the round button that shows or hides a project's files.
store-gh-see-files = Dosyaları gör

# SAFETY: needs a human review before it ships
# Button that installs a GitHub project or file.
store-gh-install = Kur

# Link to a project's page on GitHub.
store-gh-open = GitHub'da aç

# Under a file of a GitHub project: its kind, its size and its release.
store-gh-file-line = { $kind }, { $size }, sürüm { $tag }

# SAFETY: needs a human review before it ships
# Name of the GitHub key's button and of its box.
store-gh-key = GitHub anahtarı

# SAFETY: needs a human review before it ships
# Name of the GitHub key's button when a key is stored.
store-gh-key-stored = Bir GitHub anahtarı kayıtlı

# In the GitHub key's box: what the key is for.
store-gh-key-words = Büyük olasılıkla anahtar gerekmez. Anahtar olmadan GitHub bilgisayardan saatte 60 isteğe izin verir. Anahtarla 5.000'e izin verir. Anahtar yalnızca herkese açık dosyalara bakmak için kullanılır ve Trindle'a GitHub hesabına hiçbir giriş yolu vermez. Anahtar halkasında saklanır ve yalnızca GitHub'a gönderilir.

# SAFETY: needs a human review before it ships
# Red words under the GitHub key's box when the key could not be removed.
store-gh-key-not-removed = Kaldırılmadı: { $why }

# SAFETY: needs a human review before it ships
# Red words under the GitHub key's box when the key could not be kept.
store-gh-key-not-kept = Kaydedilmedi: { $why }

# SAFETY: needs a human review before it ships
# Placeholder of the GitHub key's box when a key is stored already.
store-gh-key-keep-empty = Korumak için boş bırakın

# Placeholder of the GitHub key's box.
store-gh-key-paste = Anahtarı yapıştır

# Tip of the round button that removes the stored GitHub key.
store-gh-key-remove = Anahtarı kaldır

# Link in the GitHub key's box to the page where a key is made.
store-gh-key-make = GitHub'da anahtar oluştur

# Tip of the round button that keeps the GitHub key typed.
store-gh-key-keep = Anahtarı kaydet

# Red words when a project's newest release has nothing for this computer.
store-gh-nothing-installs = En yeni sürümündeki hiçbir şey bilgisayara kurulamaz.

# Word on the file's dial and under a GitHub file when it was added.
store-added = Eklendi

# Heading of the card that makes a backup.
store-bk-card = Yedekle

# Tip of the round button while the backup is being made.
store-bk-making-tip = Yedek oluşturuluyor

# Main button that makes the backup.
store-bk-make = Yedek oluştur

# Tip of the round button that shows the backup in Folders.
store-bk-show = Klasörü aç

# Name of the switch for the list of apps in a backup.
store-bk-apps = Uygulamalar

# Under the Apps switch: how many Flatpak apps are listed.
store-bk-apps-list =
    { $n ->
        [one] 1 Flatpak uygulamasının listesi.
       *[other] { $n } Flatpak uygulamasının listesi.
    }

# Under the Apps switch: the list, then why the file stays small.
store-bk-apps-sub = { $list }

# Name of the switch for the apps' own data in a backup.
store-bk-data = Uygulamaların kendi verileri

# Name of the switch for AppImages in a backup.
store-bk-appimages = AppImage'lar

# Name of the switch for Trindle's settings in a backup.
store-bk-settings = Trindle ayarları

# Under a switch: what it holds, then how big it is now.
store-bk-now = { $sub } Şu an { $size }.

# Name of the row that says where the backup goes.
store-bk-where = Yedek konumu

# Under that row: the folder and the file's name.
store-bk-where-sub = Ev klasörü, { $name } adıyla

# Heading of the card that puts a backup back.
store-bk-back-card = Yedeği geri yükle

# Tip of the round button, and name of the row, that choose a backup file.
store-bk-choose = Yedek dosyası seç

# Note in the card that puts a backup back.
store-bk-back-note = Geri yükleme, uygulamaları kurar, verilerini ve ayarlarını geri koyar. Belgeler ve resimler yedekte değildir, bu yüzden onları ayrıca kopyalayın.

# Said while a backup is being made.
store-bk-making = Yedekleniyor. Birkaç dakika sürebilir.

# Said when a backup is made: the file and its size.
store-bk-made = Yedek: { $path } ({ $size }). Başka yere götürmek için bir USB belleğe ya da bulut depolamaya kopyalayın.

# Red words when no connection to the file chooser exists.
store-bk-no-bus = Yedek seçilmedi, çünkü Trindle dosya seçiciye bağlanamıyor.

# Title of the window that asks which backup to use.
store-bk-choose-title = Yedek seç

# Name of the filter in the window that asks which backup to use.
store-bk-filter = Trindle ve Flat yedekleri

# Red words when the file chooser gave no answer.
store-bk-no-answer = Yedek seçilmedi, çünkü dosya seçici yanıt vermedi.

# Said while a backup file is read.
store-bk-reading = Yedek okunuyor…

# Said when a backup was put back, after what was done; the first part is given.
store-bk-logout-after = { $last } Tüm ayarları görmek için oturumu kapatıp yeniden açın.

# Said once a Flat backup is read: how many apps and how many have settings.
store-bk-found =
    { $apps ->
        [one] 1 uygulama bulundu, { $with } tanesinin ayarları var. Başlatılıyor…
       *[other] { $apps } uygulama bulundu, { $with } tanesinin ayarları var. Başlatılıyor…
    }

# Line under the title of the Software sources page: how many makers' sources are added.
store-src-line =
    { $n ->
        [0] Henüz yazılım kaynağı eklenmedi.
        [one] 1 yazılım kaynağı eklendi, Debian güncellemeleriyle birlikte güncel tutuluyor.
       *[other] { $n } yazılım kaynağı eklendi, Debian güncellemeleriyle birlikte güncel tutuluyor.
    }

# Under a maker's source that is added and installed.
store-src-added = { $what } eklendi ve güncel tutuluyor.

# Under a maker's source that is added but whose program is not installed.
store-src-no-program = { $what }. Kaynak eklendi, ama program kurulu değil.

# Under a maker's source whose program is installed another way.
store-src-other-way = { $what }. Başka yolla kuruldu.

# Tip of the round button that removes a maker's source and its program.
store-src-remove-both = Kaynağıyla kaldır

# Link to a maker's page, naming the program.
store-src-open = { $name } sayfasını aç

# Tip of the round button that signs in to Tailscale.
store-src-tailscale-sign-in = Tailscale'de oturum aç

# SAFETY: needs a human review before it ships
# Tip of the round button that adds a maker's source, naming the program.
store-src-add = { $name } kaynağını ekle

# Heading of the card of makers' sources that can be added.
store-src-ready = Eklenmeye hazır

# Name of the field for the address of a source.
store-src-address = Adres

# Name of the field for the suite of a source.
store-src-suite = Dağıtım

# Name of the field for the components of a source.
store-src-components = Bileşenler

# SAFETY: needs a human review before it ships
# Name of the field for a source's signing key.
store-src-key = İmza anahtarı

# Name of the field for the program to install from a source.
store-src-program = Kurulacak program

# Placeholder of the program field.
store-src-program-hint = İsteğe bağlı

# Tip of the round button that adds the source typed.
store-src-add-this = Kaynak ekle

# Heading of the card that adds another source.
store-src-another = Başka bir kaynak ekle

# Note in that card.
store-src-another-note = Bir kaynak tüm bilgisayar için güncelleme kurabilir, bu yüzden yalnızca güvenilir yapımcıları ekleyin. Her biri bir yönetici parolası ister.

# Tip of the round button that removes a source that is already on the computer.
store-src-remove-this = Kaynağı kaldır

# Heading of the card of sources already on the computer.
store-src-already = Bilgisayarda zaten olanlar

# Red words when the addresses of a new source are not secure.
store-src-bad-address = Her iki adres de https:// ile başlamalı

# Red words when the suite or components are not plain words.
store-src-bad-words = Dağıtım ve bileşenler düz sözcükler olmalı.

# Red words when the program is not a package name.
store-src-bad-package = Bu bir paket adı değil.

# Word on a source's dial while its job starts.
store-src-starting = Başlatılıyor

# Said under Tailscale's row while its sign-in page is opened.
store-src-opening = Tailscale'in oturum açma sayfası açılıyor…

# Said under Tailscale's row when it is connected.
store-src-connected = Bağlı

# Said under the backup row when its apps come from an http address on the local network: the link is not encrypted, and the restore goes on.
# SAFETY: needs a human review before it ships
store-bk-http-line = Uygulamalara giden bağlantı şifreli değil.

# SAFETY: needs a human review before it ships
# Title of the card shown before a restore from an http address over the internet.
store-bk-http-title = Şifreli değil

# Words of that card.
store-bk-http-card = Bağlantı şifreli değil. Biri yol boyunca gönderilenleri görebilir ya da yedeği başka bir yedekle değiştirebilir.

# Label of the tick box on that card; the restore button works only once it is on.
store-bk-http-tick = Riski kabul et

# SAFETY: needs a human review before it ships
# Button on that card that restores the backup.
store-bk-http-go = Geri yükle

# SAFETY: needs a human review before it ships
# Button on that card that gives the restore up.
store-bk-http-cancel = İptal

# Under that heading when the folder of the saved data cannot be read, so its size is not known.
store-flatpak-ask-uncounted = Kayıtlı verilerinin boyutu ölçülemedi.

# Said before every Add of an AppImage from AppImageHub, in plain ink: what is and is not checked, and how Trindle boxes it.
store-hub-warning = AppImageHub yalnızca projeleri listeler. Kimse onları incelemez ya da taramaz, imzalı olmaları da gerekmez. Trindle her AppImage'ı kendi özel ev klasörü olan bir kutuda çalıştırır. Başta interneti, sesi ve Belgeler, İndirilenler, Resimler, Müzik, Videolar ve Masaüstü klasörlerini kullanabilir. Bunların her biri İzinler'de kapatılabilir.

# Said once where AppImages are listed: the line saying where each comes from is not checked.
store-from-hint = Bir AppImage'ın nereden geldiğini söylemesi yalnızca bir ipucudur. Trindle bunu denetlemez.

# Where an AppImage comes from: a project on GitHub, by its owner and name.
store-from-github = GitHub'da: { $repo }

# The same, with how many stars the project has.
store-from-github-stars =
    { $n ->
        [one] GitHub'da: { $repo }, { $stars } yıldız
       *[other] GitHub'da: { $repo }, { $stars } yıldız
    }

# Where an AppImage comes from: a website, by its name.
store-from-site = GitHub'da değil. Şuradan geliyor: { $site }

# Where an AppImage comes from, for one added by hand.
store-from-unknown = Kaynak bilinmiyor

# Round button that opens the website an AppImage is fetched from.
store-from-site-open = Web sitesini aç

# When an app was last updated.
store-age-updated = Son güncelleme: { $date }

# The same, said in red, when that is more than six months ago.
store-age-updated-old = Son güncelleme: { $date }. Altı aydan uzun süredir güncellenmedi, bu yüzden giderilmemiş güvenlik sorunları olabilir.

# When the source does not say when an app was last updated.
store-age-updated-unknown = Son güncelleme: bilinmiyor

# When an app's project was made.
store-age-created = Oluşturulma: { $date }

# When the source does not say when an app's project was made.
store-age-created-unknown = Oluşturulma: bilinmiyor

# A date the source does not give, on a line of Facts.
store-age-not-known = Bilinmiyor

# Title of the Browse AppImages page's first card, with the plain warning.
store-browse-about = Eklemeden önce

# Title of the card that lists the AppImages.
store-browse-list = AppImage'lar

# The same while AppImageHub's list is being fetched.
store-browse-fetching = AppImageHub listesi getiriliyor…

# The same when the list could not be fetched.
store-browse-failed = Trindle AppImageHub listesini alamadı.

# The same with no internet and no copy kept.
store-browse-offline = İnternet bağlantısı olmadan AppImageHub listesi getirilemez.

# In the list when the kind chosen has none.
store-browse-none = Listelenmiş AppImage yok

# Under the rows: how many are shown of how many.
store-browse-showing = { $n } içinden { $shown } gösteriliyor

# Round button that fetches an AppImage and adds it to Trindle's apps.
store-browse-add = Uygulamalara ekle

# Round button that asks GitHub for a project's dates, stars and files.
store-browse-details = Ayrıntılar ve dosyalar

# Part of the front page's line when nothing is known to wait and looking for updates by itself is switched off in Settings.
store-grid-home-unchecked = güncelleme denetimi kapalı

# One line at the foot of Apps' results when the search asks for ChatGPT, OpenAI or Codex.
store-chatgpt-returns = ChatGPT, OpenAI indirmesini imzaladığında geri dönecek.

# Line under the front page's title when it lists Flathub's apps and AppImageHub's; says how many there are and what waits.
store-grid-home-both = Flathub ve AppImageHub'da seçebileceğiniz { $apps }; { $more }.

# Line under the front page's title when it lists only AppImageHub's apps.
store-grid-home-images = AppImageHub'da seçebileceğiniz { $apps }.

# The same: only Flatpaks.
store-show-flatpaks = Flatpak'ler

# The same: only AppImages.
store-show-appimages = AppImage'lar

# Line under the name of an AppImage on a tile, with what it does.
store-appimage-line = AppImage: { $summary }

# The same when the list says nothing of what it does.
store-appimage-line-bare = AppImage

# Head of the card shown before any AppImage is installed.
store-appimage-warn-head = AppImage'lar denetlenmez. Kimse onları incelemez ya da taramaz.

# Under it: how Trindle boxes an AppImage.
store-appimage-warn-box = Trindle her AppImage'ı kendi özel ev klasörü olan bir kutuda çalıştırır. Başta interneti, sesi ve Belgeler, İndirilenler, Resimler, Müzik, Videolar ve Masaüstü klasörlerini kullanabilir. Bunların her biri İzinler'de kapatılabilir.

# Label of the small tick in that card's corner; once it is set the card never comes again.
store-appimage-warn-hide = Bir daha gösterme

# Button on that card that goes on with the install.
store-appimage-warn-ok = Devam et

# Button on that card that gives the install up.
store-appimage-warn-cancel = İptal

# Printed by the command line after a backup. { $size } is how big the file is.
store-cli-backed-up = yedeklendi ({ $size })

# Printed by the command line after Trindle's own settings were put back.
store-cli-settings-back = Trindle'ın ayarları geri yüklendi

# The row's name, its switch's name, and the ring's tooltip while it works.
store-flatpak-name = Flatpak

# Tooltip of the button, pressed twice, that removes Flatpak completely.
# SAFETY: needs a human review before it ships
store-flatpak-remove = Flatpak yüklemesini kaldır

# Red words under the row after the switch is pressed while Flatpak is on: what removing it deletes.
# SAFETY: needs a human review before it ships
store-flatpak-warning = Flatpak'i, onunla kurulan tüm uygulamaları ve bu uygulamaların verilerini tüm hesaplar için siler. Hiçbir şey geri getirilemez.

# Red words under the row when the switch is pressed to turn Flatpak on with no internet connection.
store-flatpak-offline = İnternet bağlantısı yok. Flatpak internetten kurulur.

# Red words under the Flatpak row when the switch is pressed to turn it off while a Flatpak app is open.
store-flatpak-apps-open = Flatpak uygulamaları açık. Önce bunları kapatın.

# Line under the front page's title when it lists Flathub's apps and Debian's own; says how many there are and what waits.
store-grid-home-flathub-debian = Flathub'da ve Debian'da seçebileceğiniz { $apps }; { $more }.

# Line under the front page's title when it lists AppImageHub's apps and Debian's own; says how many there are and what waits.
store-grid-home-images-debian = AppImageHub'da ve Debian'da seçebileceğiniz { $apps }; { $more }.

# Line under the front page's title when it lists Flathub's, AppImageHub's and Debian's apps; says how many there are and what waits.
store-grid-home-all = Flathub, AppImageHub ve Debian'da seçebileceğiniz { $apps }; { $more }.

# Line under the front page's title when it lists only Debian's own apps.
store-grid-home-debian = Debian'da seçebileceğiniz { $apps }.

# Line under the title when only Debian's apps are chosen and its list of them is not on this computer.
store-debian-no-list = Debian'ın uygulama listesi henüz bilgisayarda yok. Sonraki güncelleme denetimiyle gelir.

# Selector by the title of Discover, a kind and results: every kind of app together.
store-show-all = Tümü

# The same: only Debian's own apps.
store-show-debian = Debian

# Line under the name of one of Debian's own apps on a tile, with what it does.
store-debian-line = Debian: { $summary }

# Line under the name of a Flatpak on a tile of results, with what it does.
store-flatpak-line = Flatpak: { $summary }

# Said under results when one place searched did not answer, so the others' results still show.
store-source-failed = { $source } yanıt vermedi
store-source-fetching = Sonuçlar getiriliyor

# Tip of the round button that installs one of Debian's apps in a box of its own, with no password.
store-debian-install = { $name } uygulamasını kur

# Tip of the round button that takes one of Debian's apps out of its box, with everything it saved.
# SAFETY: needs a human review before it ships
store-debian-remove = { $name } yüklemesini kaldır

# Tip of the round button that takes off the computer one of Debian's apps that an older Trindle installed for everyone, after the administrator's password.
# SAFETY: needs a human review before it ships
store-debian-remove-all = { $name } yüklemesini herkes için kaldır

# Red words under the search box when the app asked for is not in Debian's list of apps on this computer.
store-debian-not-listed = Bu uygulama Debian'ın uygulama listesinde yok.

# Red words when Debian's lists have not been fetched to this computer, so no app can be installed from them.
store-debian-no-lists = Debian'ın uygulama listesi henüz bu bilgisayarda yok. Güncellemeleri denetleyin, sonra yeniden deneyin.

# Red words when the computer could not reach Debian's servers to download an app.
store-debian-offline = Debian sunucularına ulaşılamadı. İnternet bağlantısını denetleyin, sonra yeniden deneyin.

# Red words when apt's download of an app did not give a file. { $name } is the app's name.
store-debian-not-fetched = { $name } Debian'dan indirilemedi. Birkaç dakika sonra yeniden deneyin.
store-debian-large = { $name } büyük bir indirme: { $size }. İndirmek için yeniden kurun.


# Red words when the file that came for an app was not the size Debian's lists give. { $name } is the app's name.
store-debian-cut-short = { $name } indirmesi yarıda kesildi. Yeniden deneyin.

# Red words when the file that came for an app was not that app's package. { $name } is the app's name.
store-debian-wrong-file = { $name } için gelen dosya doğru dosya değildi, bu yüzden hiçbir şey kurulmadı.

# Red words when the disk has no room for an app and what it needs. { $name } is the app's name.
store-debian-disk-full = Diskte { $name } için yeterli yer yok. Biraz yer açın, sonra yeniden deneyin.
store-too-many-installs = Aynı anda en fazla { $most } dosya kurulmayı bekleyebilir.
