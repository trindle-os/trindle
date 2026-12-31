# machine translated (Turkish), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = Ayarları aç

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = Yeniden başlatılamadı: { $why }

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = Güncelleme yeni bir izin gerektiriyor, bu yüzden izin verilmesini bekliyor.

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = { $new } hazır. { $mine } kurulu.

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = { $mine } sürümü kurulu. { $new } sürümü daha fazla izin gerektiriyor: { $more }. { $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = Düğmeler iş bitince geri gelir.

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = Eklentiler aranıyor…

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = Henüz kurulu ya da kullanılabilir eklenti yok

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
        [one] Henüz kurulu eklenti yok. 1 tanesi kurulmaya hazır.
       *[other] Henüz kurulu eklenti yok. { $n } tanesi kurulmaya hazır.
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
        [one] 1 eklenti kurulu
       *[other] { $n } eklenti kurulu
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
        [one] 1 tanesinin güncellemesi var
       *[other] { $n } tanesinin güncellemesi var
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
        [one] 1 güncelleme bekletiliyor
       *[other] { $n } güncelleme bekletiliyor
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }. { $held }.

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }.

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }, hepsi güncel.

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed } ve { $have }.

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed } ve { $have }. { $held }.

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = Hiçbir şey istemiyor

# On a plugin's card: what it asks for.
store-plugins-asks = İstedikleri: { $list }

# Title of the Plugins page.
store-plugins-title = Eklentiler

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = Sürüm { $mine } kurulu. Sürüm { $new } hazır.

# On a plugin's card: its installed version.
store-plugins-version-installed = { $version } sürümü kurulu

# On a plugin's card: the version on offer.
store-plugins-version-offered = { $version } sürümü

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }.

# SAFETY: needs a human review before it ships
# Tip of the round button that installs a plugin.
store-plugins-install = { $name } eklentisini kur

# SAFETY: needs a human review before it ships
# Tip of the round button that releases a plugin whose updates are held back.
store-plugins-release = { $name } için güncellemelere izin ver

# SAFETY: needs a human review before it ships
# Tip of the round button that updates a plugin to a version.
store-plugins-update-to = { $version } sürümüne güncelle

# Heading of the card that says where plugins come from.
store-plugins-where = Eklenti kaynakları

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = Kurulu, ancak arka planda çalışan parçası çalışmıyor: { $why }

# Red words under a plugin that could not be removed; the reason follows.
store-plugins-not-removed = Kaldırılamadı: { $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = İsteğe bağlı eklentiler

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = Asistan bağlantısı

# The line under the assistant connection's name.
store-extras-mcp-about = Bilgisayardaki bir yapay zekâ asistanının bilgisayarın ayarlarını okumasını ve izin verilince değiştirmesini sağlar.

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = { $name } kur

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = { $name } yüklemesini kaldır
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = Eklenti bulunamadı
