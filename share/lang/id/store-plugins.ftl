# machine translated (Indonesian), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = Buka pengaturan

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = Tidak dapat memulai lagi: { $why }

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = Pembaruan memerlukan izin baru, jadi menunggu diizinkan.

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = { $new } siap. { $mine } terpasang.

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = Versi { $mine } terpasang. Versi { $new } memerlukan lebih banyak izin: { $more }. { $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = Tombol kembali setelah selesai.

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = Mencari plugin…

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = Belum ada plugin yang terpasang atau tersedia

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
        [1] Belum ada plugin yang terpasang. 1 siap dipasang.
       *[other] Belum ada plugin yang terpasang. { $n } siap dipasang.
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
       *[other] { $n } plugin terpasang
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
       *[other] { $n } punya pembaruan
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
       *[other] { $n } pembaruan ditahan
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }. { $held }.

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }.

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }, semuanya terbaru.

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed }, dan { $have }.

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed }, dan { $have }. { $held }.

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = Tidak meminta apa pun

# On a plugin's card: what it asks for.
store-plugins-asks = Meminta: { $list }

# Title of the Plugins page.
store-plugins-title = Plugin

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = Versi { $mine } terpasang. Versi { $new } siap.

# On a plugin's card: its installed version.
store-plugins-version-installed = Versi { $version } terpasang

# On a plugin's card: the version on offer.
store-plugins-version-offered = Versi { $version }

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }.

# Tip of the round button that installs a plugin.
# SAFETY: needs a human review before it ships
store-plugins-install = Pasang { $name }

# Tip of the round button that releases a plugin whose updates are held back.
# SAFETY: needs a human review before it ships
store-plugins-release = Izinkan pembaruan untuk { $name }

# Tip of the round button that updates a plugin to a version.
# SAFETY: needs a human review before it ships
store-plugins-update-to = Perbarui ke { $version }

# Heading of the card that says where plugins come from.
store-plugins-where = Sumber plugin

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = Terpasang, tetapi bagian yang berjalan di latar belakang tidak berjalan: { $why }

# Red words under a plugin that could not be removed; the reason follows.
# SAFETY: needs a human review before it ships
store-plugins-not-removed = Tidak dapat dihapus: { $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = Ekstra opsional

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = Koneksi asisten

# The line under the assistant connection's name.
store-extras-mcp-about = Memungkinkan asisten AI di komputer melihat cara komputer diatur, dan mengubahnya setelah diberi izin.

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = Pasang { $name }

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = Copot pemasangan { $name }
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = Plugin tidak ditemukan
