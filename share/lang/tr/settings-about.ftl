
# machine translated (Turkish), not yet reviewed by a person.

# Name of the About page in the Settings side bar and its title.
settings-about-title = Bilgisayar hakkında

# Words the Settings search matches the About page by, in lower case.
settings-about-keywords = ana bilgisayar adı bilgisayar adı ağ adı hakkında sistem sürüm debian trindle bellek ram işlemci cpu disk grafik ekran model çekirdek sürekli sürüm etkinlik çalışan programlar meşgul görev yöneticisi sistem izleyici diskler sürücüler usb alan

# What is shown when a fact about the computer cannot be found.
settings-about-unknown = Bilinmiyor

# The processor line; model is its name and cores how many threads it runs at once.
settings-about-processor =
    { $cores ->
        [one] { $model }, { $cores } iş parçacığı
       *[other] { $model }, { $cores } iş parçacığı
    }

# The graphics line for an Intel graphics chip.
settings-about-gpu-intel = Intel grafik

# The graphics line for an AMD graphics chip.
settings-about-gpu-amd = AMD grafik

# The graphics line for an NVIDIA graphics chip.
settings-about-gpu-nvidia = NVIDIA grafik

# The graphics line inside a virtual machine.
settings-about-gpu-virtual = Sanal makine grafiği

# The graphics line for a graphics chip of a kind Trindle does not name.
settings-about-gpu-other = Diğer grafik

# One screen in use: its size in pixels and how many times a second it redraws.
settings-about-screen = { $width } × { $height }, { $hz } Hz

# Figure on the memory tile: how much memory is in use now; amount is like 5.0 GB.
settings-about-in-use = { $amount } kullanımda

# Figure on the disk tile: how much disk is free; amount is like 290 GB.
settings-about-free = { $amount } boş

# Words under the figure on the memory and disk tiles: the whole size; amount is like 16 GB.
settings-about-of = toplam { $amount }

# The sentence at the top of About; version is Trindle's version and on is how long the computer has been on, like "3 hours".
settings-about-said = Trindle { $version }. { $on } önce açıldı.

# The same sentence at the top of About when the disk is nearly full.
settings-about-said-full = Trindle { $version }. { $on } önce açıldı. Disk neredeyse dolu.

# How long a start took, under a minute, in the list of starts; n is like 9.8.
settings-about-boot-seconds = { $n } saniye

# How long a start took, a minute or more, in the list of starts; n is like 1:05.2.
settings-about-boot-minutes = { $n } dakika

# How long the computer has been switched on, under an hour.
settings-about-up-minutes =
    { $n ->
        [one] { $n } dakika
       *[other] { $n } dakika
    }

# How long the computer has been switched on, under two days.
settings-about-up-hours =
    { $n ->
        [one] { $n } saat
       *[other] { $n } saat
    }

# How long the computer has been switched on, two days or more.
settings-about-up-days =
    { $n ->
        [one] { $n } gün
       *[other] { $n } gün
    }

# Red words under the computer name box when the name is not allowed.
settings-about-name-bad = Yalnızca harf, rakam ve tire kullanın. Tireyle başlamayın ya da bitirmeyin.

# Words under the computer name box while the password window is open.
settings-about-name-waiting = Parola bekleniyor…

# Red words under the computer name box when renaming failed.
settings-about-name-failed = Bilgisayarın adı değiştirilemedi.

# Words under the computer name box after renaming worked.
settings-about-name-done = Açık programlar yeni adı bir sonraki oturum açılışından sonra kullanır.

# Placeholder and spoken name of the typing box for the computer's name.
settings-about-name-entry = Bilgisayar adı

# Tip of the save button beside the computer name box.
settings-about-rename = Bilgisayarı yeniden adlandır

# Bold line of the computer name setting.
settings-about-name = Bilgisayar adı

# Heading of the card with the computer's name.
settings-about-name-group = Ad

# Heading of the card about the computer's hardware.
settings-about-hardware = Bilgisayar

# Heading of the card about the software.
settings-about-software = Yazılım

# Bold line naming Trindle's compositor.
settings-about-sw-compositor = Trindle'ın kendi birleştiricisi

# Bold line saying how many apps are installed; n is the count.
settings-about-sw-apps =
    { $n ->
        [one] { $n } uygulama
       *[other] { $n } uygulama
    }

# Heading of the card with the ways to Activity and Drives.
settings-about-more = Daha fazla ayrıntı

# Bold line of the setting that opens Activity.
settings-about-activity = Çalışan programlar

# Tip of the arrow that opens the Activity program.
settings-about-activity-name = Etkinlik

# Bold line of the setting that opens Drives.
settings-about-drives = Sürücüler ve alan

# Tip of the arrow that opens the Drives program.
settings-about-drives-name = Sürücüler

# Red words under the start-up times line when the file could not be saved.
settings-about-times-failed = Trindle açılış sürelerini İndirilenler klasörüne kaydedemedi.

# First line of the saved start-up times file: the two columns, separated by a comma.
settings-about-times-heading = Tarih ve saat,Saniye

# File name of the saved start-up times, in Downloads.
settings-about-times-file = Trindle başlangıç süreleri.csv

# Words under the start-up times line after the file was saved; file is the file's name.
settings-about-times-saved = İndirilenler klasöründe, { $file } olarak

# Label of the word button that saves every start-up time.
settings-about-times-save = Kaydet

# Spoken name of the Save button for the start-up times.
settings-about-times-save-spoken = Tüm açılış sürelerini İndirilenler klasörüne kaydet

# Bold line of the setting that saves the start-up times.
settings-about-times-keep = Her açılış süresini kaydet

# Heading of the card with the last ten start-up times.
settings-about-times = Son on açılış

# Heading of the memory tile.
settings-about-memory = Bellek

# Heading of the disk tile.
settings-about-disk = Disk

# Heading of the card on About that holds the switch and the optional names for problem reports.
settings-about-reports = Sorun raporları

# Switch: whether Trindle asks about problems and about sharing reports. Name of the switch for the screen reader too.
settings-about-reports-offer = Rapor göndermeyi öner

# Box for the optional Buildmorphic username, also its name for the screen reader. Buildmorphic is a name.
settings-about-reports-name = Buildmorphic kullanıcı adı

# Box for the optional GitHub name, also its name for the screen reader. GitHub is a name.
settings-about-reports-github = GitHub adı

# Name of the round button that opens the Buildmorphic community website, and of its line.
settings-about-reports-community = Topluluk

# Said under the switch when it is turned off and reports that were waiting to be sent were deleted; n is how many.
settings-about-reports-deleted =
    { $n ->
        [one] Kapatıldı. Bekleyen { $n } rapor silindi.
       *[other] Kapatıldı. Bekleyen { $n } rapor silindi.
    }

# Said in red under the switch when it is turned off but some waiting reports could not be deleted; n is how many.
settings-about-reports-kept =
    { $n ->
        [one] Kapatıldı, ama bekleyen { $n } rapor silinemedi.
       *[other] Kapatıldı, ama bekleyen { $n } rapor silinemedi.
    }

# Heading of the card with the switch for looking for updates.
settings-about-updates = Güncellemeler

# Bold line of the switch for looking for updates by itself; also the switch's name for a screen reader.
settings-about-updates-by-itself = Güncellemeleri denetle

# Words under the Check for updates switch while the password window is open.
settings-about-updates-waiting = Parola bekleniyor…

# Bold line of the switch for Debian's security fixes; also the switch's name for a screen reader.
settings-about-security = Güvenlik güncellemeleri

# Warning line under the Security updates switch when it is off.
settings-about-security-off = Güvenlik düzeltmeleri artık kendiliğinden kurulmuyor.

# Said in red under the switch when it is turned off but the Reporting add-on could not delete the reports it keeps; the reason follows.
settings-about-reports-addon-kept = Kapatıldı, ama Reporting eklentisinin bekleyen raporları silinmedi.
