
# machine translated (Turkish), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = { $name } kur

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Hoş geldiniz

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Disk

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Gizlilik

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Parola

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Hesap

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Hazır

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Kuruluyor

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Bitti

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Hazırlanıyor

# Red line at the foot when the installer's helper could not be started.
installer-no-start = Yükleyici başlatılamadı: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Plan okunamadı.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Plan okunamadı: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = Kurulum durdu. Daha fazla bir şey yazılmadı.

# Name of the round button at the foot that goes back a page.
installer-back = Geri

# Name of the main button at the foot that goes to the next page.
installer-next = İleri

# Name of the main button at the foot of the Ready page that starts the install.
# SAFETY: needs a human review before it ships
installer-install = Kur

# Name of the main button at the foot of the last page that restarts the computer.
# SAFETY: needs a human review before it ships
installer-restart = Şimdi yeniden başlat

# Beside the keyboard test box on the first page.
installer-try-keyboard = Klavyeyi deneyin

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Klavyeyi denemek için yazın

# Note beside Install after one press, when the second press writes beside another system.
# SAFETY: needs a human review before it ships
installer-arm = Kurmak için yeniden tıklayın

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = Silip kurmak için yeniden tıklayın

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Dil seçin
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Trindle'ın dilini seçin

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Bir klavye seçin

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Saat dilimi seçin

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Bir disk seçin

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Sürücüler yeniden okunuyor

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Aynı disk parolasını iki kez yazın

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Bir oturum açma adı girin

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Bir bilgisayar adı girin

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Parolayı iki kez yazın

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Halka ya da çubuk seçin

installer-flatpak-no-browser = Hiçbir web tarayıcısı kurulmayacak

# Title of the first page.
installer-welcome-title = { $name } uygulamasına hoş geldiniz

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Dil
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Trindle'ın dili

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Klavye

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Saat

# Under a card's head while nothing has been chosen in its list.
installer-select = Seç

# Title of the disk page.
installer-disks-title = { $name } için disk

# Sentence under the title of the disk page.
installer-disks-help = Seçilen diskteki her şey değiştirilir; zaten orada olanın yanına kurulum seçilirse değiştirilmez.

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle yeterince büyük bir disk bulamadı. 20 GB gerekiyor.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Tüm diski sil

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Diski { $what } ile paylaş

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = Şu an olanlara { $kept }, Trindle'a { $mine } kalır

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Boş alan

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } ve { $last }

# Under a disk's name: what is on it.
installer-disk-has = Üzerinde { $list } var

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Üzerinde { $list } var, şifreli

# Under a disk's name: it holds an encrypted system Trindle cannot read.
# SAFETY: needs a human review before it ships
installer-disk-has-encrypted-system = Üzerinde şifreli bir sistem var

# Under a disk's name: there is nothing on it.
installer-disk-empty = Boş

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Üzerinde dosyalar var, ancak Trindle'ın tanıdığı bir sistem yok

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Takas dosyası, { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = Takas dosyası oluştur

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Flatpak'i kur

# The two answers to that card's question.
installer-flatpak-yes = Evet
installer-flatpak-no = Hayır

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Güvenli Önyükleme açık, bu yüzden hazırda bekletme mümkün değil, ancak takas dosyası bellek azaldığında yine de yardımcı olur. Yalnızca diskte bol yer varsa oluşturulur.

# Title of the page about encrypting the disk.
installer-privacy-title = Disk şifreleme

# Head of the card with the three choices.
installer-privacy-locked = Disk kilidi

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Şifreleme kullanma

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Şifrele, açılışta parola sor

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Şifrele, kilidi TPM yongasıyla aç

# Head of the card about the TPM chip.
installer-privacy-about = TPM yongası

# In the card about the chip, on a computer that has one.
installer-privacy-chip = Bilgisayarda bir TPM yongası var. Kurulumdan sonraki ilk açılışta yonga ayarlanırken parola bir kez sorulur. Bundan sonra diskin kilidini yonga açar. Parolayı saklayın. Yonga değiştirilirse ya da disk başka bir bilgisayara taşınırsa gerekir.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = Bilgisayarda Trindle'ın kullanabileceği bir TPM yongası yok, bu yüzden parola her açılışta sorulur.

# Title of the disk password page.
installer-disk-title = Disk parolası

# Head of the card with the disk password boxes, and the name of the first box.
# SAFETY: needs a human review before it ships
installer-disk-password = Disk parolası

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Parola öbeği öner

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Parola tekrarı

# Red line under the password boxes when the two do not match.
# SAFETY: needs a human review before it ships
installer-mismatch = İki parola eşleşmiyor.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Kâğıt kopya

# Words in that card.
installer-disk-write-down-text = Parolayı kâğıda yazın ve bilgisayardan uzak, güvenli bir yerde saklayın. Onsuz diski hiç kimse açamaz. Geri dönmenin yolu yoktur. Dört sıradan kelimeden oluşan bir parola öbeği yazması kolay, tahmin etmesi zordur.

# Title of the account page.
installer-you-title = Kullanıcı hesabı

# Head of the card with the name boxes.
installer-account = Adlar

# Label and name of the box for the person's name.
installer-your-name = Ad soyad

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = Ahmet Yılmaz
installer-user-name-example = ahmet
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Oturum açma adı

# Label and name of the box for the computer's name.
installer-host-name = Bilgisayar adı

# Head of the card with the password boxes.
installer-your-password = Parola

# Label and name of the first password box.
# SAFETY: needs a human review before it ships
installer-password = Parola

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Parola gücü

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Bir oturum açma adı girin.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Bu ad çok uzun.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = a-z arası bir harfle başlayın.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Yalnızca a-z, 0-9, - ve _ kullanın.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = Bu ad sistem tarafından zaten kullanılıyor.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Bilgisayara bir ad verin.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Yalnızca harf, rakam ve - kullanın.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Hemen tahmin edilir.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] Yaklaşık { $n } dakikada tahmin edilir.
       *[other] Yaklaşık { $n } dakikada tahmin edilir.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] Yaklaşık { $n } saatte tahmin edilir.
       *[other] Yaklaşık { $n } saatte tahmin edilir.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] Yaklaşık { $n } günde tahmin edilir.
       *[other] Yaklaşık { $n } günde tahmin edilir.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] Tahmin edilmesi yaklaşık { $n } yıl sürer.
       *[other] Tahmin edilmesi yaklaşık { $n } yıl sürer.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Tahmin edilmesi kayıtlı tüm tarihten daha uzun sürer.

# Title of the Ready page.
installer-ready-title = Kurulmaya hazır

# Head of the card about security updates.
installer-ready-security = Güvenlik güncellemeleri

# In the card about security updates.
installer-ready-security-text = { $name }, Debian'ın güvenlik düzeltmelerini her gün kurar. Ayarlar, Bilgisayar hakkında bölümünden kapatın.
installer-ready-notice = GNU GPL sürüm 3 altında ücretsiz, açık kaynaklı yazılım; garanti verilmez.

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = { $disk } üzerindeki her şey değiştirilecek.

# Sentence under the title when the install goes beside what is there.
# SAFETY: needs a human review before it ships
installer-ready-kept = { $part } üzerindeki her şey korunur, ancak önce yedekleyin: küçültme sırasında elektrik kesilirse dosyalar kaybolabilir.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Disk seçilmedi

# Name of a row in the list: the whole disk will be used.
installer-ready-whole = { $disk } diskinin tamamı

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = Üzerindeki her şey { $name } ile değiştirilir.

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = { $part } yanında

# Words of that row.
installer-ready-beside-text = { $part } bölümü { $size } boyutuna küçültülür ve { $name } boşalan alana kurulur.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Disk yok

# Words of that row.
installer-ready-no-disk-text = Bir disk seçin.

# Name of a row in the list: the disk will not be encrypted.
# SAFETY: needs a human review before it ships
installer-ready-plain = Şifrelenmemiş

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-plain-text = Diski çıkaran herkes onu okuyabilir.

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Şifreli

# Words of that row when a password is typed at each start.
installer-ready-locked-password = Parola her açılışta yazılır.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = Parola bir kez yazılır, sonra diskin kilidini TPM yongası açar.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Ayrıca { $gb } GB'lık bir takas dosyası.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Trindle'ın kullanabileceği bir TPM yongası gerekir.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = Bilgisayarda şifrelenmiş bir diskin kilidini açabilen bir TPM yongası var.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = Bilgisayarda Trindle'ın kullanabileceği bir TPM yongası yok.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle { $trindle } dilinde, { $keyboard } klavye, { $zone } saati.

# Title of the page shown while the install runs.
installer-installing-title = { $name } kuruluyor

# Head of the card that holds the short tour.
installer-tour = Kısa bir tanıtım

# Title of the last page.
installer-done-title = { $name } kuruldu

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Disk parolası

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = Disk şifreli. İlk açılışta yonga ayarlanırken disk parolası bir kez sorulur, sonra disk kendiliğinden açılır. Parolayı kâğıda yazın ve bilgisayardan uzak, güvenli bir yerde saklayın. Onsuz diski hiç kimse açamaz.

# In that card when the password is typed at each start.
installer-keep-password = Disk şifreli. Henüz yapılmadıysa disk parolasını kâğıda yazın ve bilgisayardan uzak, güvenli bir yerde saklayın. Onsuz diski hiç kimse açamaz.

# Title of the first slide.
installer-slide-ring = Her şey tek bir dairede
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Her şey tek bir menüde

# Words of the first slide.
installer-slide-ring-text = Halkayı açmak için işaretçiyi ekranın kenarına götürüp tıklayın. Programlar dış çevrede, saat ve anahtarlar ortadadır.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Menüyü açmak için çubuğun sol ucundaki düğmeye ya da Super tuşuna basın. Programlar, ses ve parlaklık kaydırıcıları ile yanlarındaki anahtarlar menüdedir.

# Title of the second slide.
installer-slide-snapshots = Kötü bir güncellemeyi geri alın

# Words of the second slide.
installer-slide-snapshots-text = Trindle her yazılım değişikliğinden önce ve sonra sistemin anlık görüntüsünü alır. Sistemi Ayarlar'dan ya da bilgisayar açılmazsa önyükleme menüsünden herhangi bir anlık görüntüye geri döndürün.

# Title of the third slide.
installer-slide-apps = Yolunuza çıkmayan uygulamalar

# Words of the third slide.
installer-slide-apps-text = Flathub uygulamaları, Debian'ın kendi uygulamaları, AppImage'lar ve yazılım kaynakları tek yerde; başka bir bilgisayara taşınabilen yedeklerle.

# Title of the fourth slide.
installer-slide-yours = Kişiselleştirin

# Words of the fourth slide.
installer-slide-yours-text = Açık ya da koyu temayı seçin, sesleri belirleyin ve kopyalananları hatırlayan bir pano kullanın.

# Title of the fifth slide.
installer-slide-small = Küçük ve sessiz

# Words of the fifth slide.
installer-slide-small-text = Masaüstü belleği az kullanır ve birkaç saniyede açılır, böylece eski bir dizüstü bilgisayar yeniden yeni gibi hissettirir.

# Title of the tour slide about the ring.
installer-tour-ring = Halka tüm masaüstüdür

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Halkayı açmak için ekranın kenarına tıklayın

# Note on the ring picture, at the time.
installer-tour-ring-time = Saat ve tarih ortada

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Programlar dış çevrede

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Ses, ekran, tüm uygulamalar, uyanık kalma ve kapatma anahtarları

# Title of the tour slide about Settings.
installer-tour-settings = Ayarlar, sade sözlerle

# Note on the Settings picture, at Network.
installer-tour-settings-network = Ağ bölümünden bir Wi-Fi ağına katılın

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Açık ya da koyu, her an

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Yirmi renk ya da başka bir renk yazın

# Title of the tour slide about Apps.
installer-tour-apps = Geri kalan her şey için Uygulamalar

# Note on the Apps picture, at the list.
installer-tour-apps-many = Flathub ve Debian'dan binlerce ücretsiz program

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Trindle dahil her şey için güncellemeler

# Title of the tour slide about voice control.
installer-tour-voice = Bilgisayarla konuşun

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = Sesli denetim Ayarlar'da, Halka bölümünde
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = Sesli denetim Ayarlar'da, Çubuk bölümünde

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Sesli denetimi ekle düğmesine bir kez basın. İndirme yaklaşık 150 MB'tır ve birkaç dakika sürer

# Note on the voice picture, about what to say.
installer-tour-voice-say = Sonra halkanın ortasına dokunun ve bir uygulamanın adını, “sesi yükselt” ya da “Wi-Fi ayarları” deyin
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Sonra menü düğmesine basılı tutun ve bir uygulamanın adını, “sesi yükselt” ya da “Wi-Fi ayarları” deyin

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = Konuşma bilgisayarda anlaşılır ve başka hiçbir yere gönderilmez

# Title of the tour slide about snapshots.
installer-tour-snapshots = Bir değişiklikten önceki haline dönün

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle her güncellemeden önce bir anlık görüntü alır

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = Bir şey bozulursa önyükleme menüsünden geri dönün

# Name of the picture of the ring, and the head of its card.
installer-live-caption = Halka, her şey içinde
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = Çubuk, menüsüyle birlikte

# Head of the card with the three first things to do.
installer-live-begin = Başlarken

# Name of the first thing to do.
installer-live-open = Halkayı açın
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Menüyü açın

# Name of the second thing to do.
installer-live-speak = Sesli denetimi kullanın

# Name of the third thing to do.
installer-live-tab = Hepsi halkada
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Hepsi menüde

# The choice of the dark look.
installer-live-dark = Koyu

# The choice of the light look.
installer-live-light = Açık

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Açık ya da koyu

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Önce etrafa bakın

# Name of the main button that opens the installer.
installer-live-install = { $name } kur

# Foot of the install page while room is made on the disk.
installer-step-room = Disk bölümleniyor

# Foot of the install page while the disk is prepared.
installer-step-prepare = Disk hazırlanıyor

# Foot of the install page while a place is made beside another system.
installer-step-place = Trindle için bölümler oluşturuluyor

# Foot of the install page while the disk is looked at.
installer-step-check = Diskte zaten ne olduğu denetleniyor

# Foot of the install page while another system is made smaller.
# SAFETY: needs a human review before it ships
installer-step-smaller = Diğer sistem küçültülüyor

# Foot of the install page while the disk is encrypted.
# SAFETY: needs a human review before it ships
installer-step-lock = Disk şifreleniyor

# Foot of the install page while the TPM chip is set up.
installer-step-chip = TPM yongası ayarlanıyor

# Foot of the install page while the system is copied.
installer-step-copy = Trindle diske kopyalanıyor

# Foot of the install page while settings are written.
installer-step-settings = Ayarlar yazılıyor

# Foot of the install page while the person's account is made.
installer-step-account = Hesap oluşturuluyor

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Yalnızca USB bellekte gereken dosyalar kaldırılıyor

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Flatpak ekleniyor

# Foot of the install page while the start-up files are made.
installer-step-startup = Açılış dosyaları oluşturuluyor

# Foot of the install page while the boot menu is set up.
installer-step-boot = Önyükleme menüsü ayarlanıyor

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Anlık görüntüler ayarlanıyor

# Foot of the install page at the very end.
installer-step-finishing = Bitiriliyor

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } başlatılamadı: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } bitmedi. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = { $path } yazılamadı: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } bir disk değil.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } bir disk değil.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = Disk seçilmedi.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindle bu oturum açma adını kullanamaz.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Trindle bu bilgisayar adını kullanamaz.

# Red line at the foot: the language cannot be used.
installer-bad-language = Trindle bu dili kullanamaz.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Trindle bu klavyeyi kullanamaz.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Trindle bu saat dilimini kullanamaz.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = Bu adda Trindle'ın kullanamadığı bir karakter var.

# Red line at the foot: a password has a line break in it.
# SAFETY: needs a human review before it ships
installer-bad-password = Parola satır sonu içeremez.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = Yükleyicinin ikinci bölümünün root olarak çalışması gerekir.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = Diskte paylaşılacak önyükleme bölümü yok, bu yüzden Trindle üzerindekilerin yanına kurulamaz.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Yeni disk bölümü bulunamadı.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = { $part } boyutu okunamadı.

# Red line at the foot: a partition of this kind cannot be made smaller.
# SAFETY: needs a human review before it ships
installer-cannot-shrink = Trindle { $fs } bölümlerini küçültemez.

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
# SAFETY: needs a human review before it ships
installer-cannot-shrink-unknown = Trindle türü bilinmeyen bir bölümü küçültemez.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = Diski şifrelemek için bir parola gerekli.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Yalnızca 4 ile 12 basamaktan oluşan bir parola PIN olarak okunur.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Sistem kopyalanamadı: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = Sistem kopyalanamadı. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = Takas dosyası için yeterli yer yok.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = Alan takas dosyası için çok küçük.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Takas dosyasının diskteki yeri okunamadı.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Yeni bölümler tanımlanamadı.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Saat dilimi ayarlanamadı: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle önyükleme menüsünü kuramadı.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Kurulumu onayla

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Nelerin açık olduğunu görün, panoyu kullanın ve masaüstünü tek düğmeyle gösterin

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev }, Trindle'ın çalıştığı bellektir.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } kullanımda. Onu kullanan her şeyi kapatın, sonra yeniden seçin.

# Said beside how far the install has got, once it has started.
installer-started = Kuruluyor

# The button that ends an install under way.
installer-halt = Durdur

# Beside Stop after its first press.
installer-halt-sure = Kurulum durdurulsun mu? Diskin eski içeriği çoktan gitti.

# While an install is being stopped.
installer-halting = Durduruluyor

# When Stop could not let go of the disk.
installer-halt-stuck = Disk serbest bırakılamadı. Yeniden denemek için bilgisayarı yeniden başlatın.

# The copy is done and the person is still answering.
installer-step-waiting = Kopyalandı. Yanıtlar bekleniyor.

installer-already-running = Başka bir yükleyici zaten çalışıyor.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle en az 1 GB bellek gerektirir ve bilgisayarda daha azı var.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = Disk şifreleme UEFI ile açılış gerektirir ve bilgisayar UEFI kullanmıyor.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = { $part } üzerindeki Windows hazırda bekletilmiş ya da hızlı başlatmayla kapatılmış. Şimdi küçültmek dosyalarının kaybolmasına yol açabilir. Windows'u başlatın, Yeniden başlat'ı seçin, sonra yeniden deneyin.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle kuruldu, ancak anlık görüntüler ayarlanamadı: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle kuruldu, ancak anlık görüntüler önyükleme menüsüne eklenemedi: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Her şey ayarlanamadı

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle parola öbeği oluşturamadı. Elle bir tane yazın.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev }, gösterilen disk değil. Diski yeniden seçin.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = Donanım yazılımı 32 bit olduğu için Trindle diskin tamamına ihtiyaç duyuyor.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } GPT bölüm tablosu kullanmıyor, bu yüzden Trindle, üzerindeki mevcut verilerle birlikte kurulamaz.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = Diskteki önyükleme bölümü paylaşılamayacak kadar küçük, bu yüzden Trindle üzerindekilerin yanına kurulamaz.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle kuruldu ama takas dosyasını oluşturamadı: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle, { $dev } aygıtını ayarladıktan sonra tanımlayamadı.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = { $disk } üzerindeki her şey değiştirilecek ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } bitmeden durdu: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = TPM yongası ayarlanamadı, bu yüzden disk bilgisayar her açıldığında parolasını sorar.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle kuruldu, ancak disk parolası ekranı Amerikan klavyesi kullanıyor olabilir.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle kuruldu, ancak giriş ekranı açılamadı: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle kuruldu, ancak Flatpak eklenemedi: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak eklendi, ancak kapatıldığında parçaları kalacak: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle kuruldu, ancak kendi güncellemelerini henüz almayacak: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle kuruldu, ancak ev klasörünün günlük anlık görüntüleri kapalı. Ayarlar, Anlık görüntüler bölümünden açın.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle kuruldu, ancak kendini bilgisayarın açılış listesine ekleyemedi: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Bellek çubuğunun { $user } hesabı yeni sistemden kaldırılamadı.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Bilgisayarın belleğinden küçük, bu yüzden hazırda bekletilemez.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, hazırda bekletmek için yeterli

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = Takas dosyası boyutu

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle kuruluyor

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle kullanabileceği bir disk bulamadı. 20 GB gerekiyor. Bazı dizüstü bilgisayarlar diski gizler: BIOS depolama modunu AHCI yapın. Diskte Windows varsa önce Windows'u AHCI için ayarlayın, yoksa açılmaz.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = bellekteki Flatpak paketleri okunamıyor

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle kuruldu, ancak bellekteki Flatpak kopyası hâlâ diskte: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Şifrele, kilidi TPM yongası ve PIN ile aç

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = Bilgisayarda bir TPM yongası var. Kurulumdan sonraki ilk açılışta yonga ayarlanırken parola bir kez sorulur. Bundan sonra PIN yazıldığında diskin kilidini yonga açar ve birkaç yanlış PIN'den sonra kendini kilitler. Parolayı saklayın. PIN unutulursa, yonga değiştirilirse ya da disk başka bir bilgisayara taşınırsa gerekir.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = PIN'i yineleyin

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PIN 6 ile 12 basamak arasında olmalı.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = İki PIN eşleşmiyor.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Aynı PIN'i iki kez yazın

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = Yonga için 6 ile 12 basamaklı bir PIN gerekir.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = Parola bir kez yazılır, sonra diskin kilidini TPM yongası PIN ile açar.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = Disk şifreli. İlk açılışta yonga ayarlanırken disk parolası bir kez sorulur, sonra diskin kilidini yonga PIN ile açar. Parolayı kâğıda yazın ve bilgisayardan uzak, güvenli bir yerde saklayın. Onsuz diski hiç kimse açamaz.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Flatpak ile.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Flatpak olmadan.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle beta
# Line under the beta heading.
installer-beta-line = Geri bildirimlerinizi bekleriz.
# Button in the beta note that opens the report window.
installer-beta-send = Sorun bildir veya geri bildirim gönder
installer-privacy-chip-bios = UEFI ile başlatma gerekir.
installer-privacy-chip-32 = 64 bit UEFI ile başlatma gerekir.
installer-chip-needs-64 = TPM çipi 64 bit UEFI ile başlatma gerektirir, bilgisayarda ise bu yok.
