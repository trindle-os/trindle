
# machine translated (Indonesian), not yet reviewed by a person.

# Window title of the window opened for a .deb file.
store-deb-title = Pasang paket

# Words at the top of the window while the package is read.
store-deb-reading = Membaca paket…

# Red words when the file is not a Debian package and may not have finished downloading.
store-deb-not-finished = File bukan paket Debian yang dapat dipasang. Mungkin unduhannya belum selesai.

# Words at the top of the window for a package that can be installed.
store-deb-ready = { $name } siap dipasang di foldernya sendiri.

# Red words at the top of the window for a package made for another kind of computer.
store-deb-elsewhere = Paket untuk komputer { $arch }, jadi tidak dapat dipasang.

# Red words at the top of the window when the package is Trindle itself.
store-deb-trindle = Paketnya adalah Trindle sendiri. Perbarui dari Pembaruan di Aplikasi, bukan dari file.


# Words on the caution card above every package.
store-deb-caution = Paket dari luar Debian dan Trindle dipasang di foldernya sendiri. Di sana paket dibatasi, tetapi tidak sepenuhnya terkurung. Pasang hanya paket dari pembuat tepercaya.

# Words at the top of the window once the package is installed.
store-deb-installed = { $name } terpasang di foldernya sendiri.

# In the card that says where the file came from, while it is checked.
store-deb-checking-origin = Memeriksa asal unduhan…

# Heading in the card that says where the file came from.
store-deb-where = Sumber

# Tip and spoken name of the round button that removes the package and what it saved.
store-deb-remove = Copot pemasangan beserta data

# Word beside the ring while the package goes in.
store-deb-installing = Memasang

# SAFETY: needs a human review before it ships
# Main button that installs the package.
store-deb-install = Pasang

# SAFETY: needs a human review before it ships
# Main button that installs the same version again.
store-deb-reinstall = Pasang ulang

# SAFETY: needs a human review before it ships
# Main button that brings the installed package up to this version.
store-deb-update = Perbarui

# Heading of the card for a package not installed yet.
store-deb-goes-in = Dipasang di folder tersendiri yang dibatasi

# Heading of the card for a package installed at this version.
store-deb-same-version = Versi { $version } terpasang di foldernya sendiri

# Heading of the card for a package installed at another version.
store-deb-other-version = Versi { $version } terpasang di foldernya sendiri

# Facts line: how big the package is once installed.
store-deb-fact-size = Ukuran terpasang

# Facts line: the computer kind it is made for.
store-deb-fact-arch = Dibuat untuk

# Text of the About card when the package has no description.
store-deb-no-description = Tidak ada deskripsi

# Words at the top of the window while the package goes in.
store-deb-installing-note = Memasang di foldernya sendiri. Mengunduh bagian yang dibutuhkannya dapat memakan waktu beberapa menit.


# Red words at the top of the window when parts the package needs could not be found; the parts follow.
store-deb-missing = Terpasang di foldernya sendiri, tetapi ada bagian yang hilang, jadi mungkin tidak dapat dimulai: { $parts }.

# SAFETY: needs a human review before it ships
# Words at the top of the window once the package is removed.
store-deb-removed = Dihapus dari foldernya sendiri, beserta semua yang disimpannya.

# Red words when a file is not a Debian package.
store-boxed-not-deb = File bukan paket Debian yang dapat dipasang.

# Step shown while a package is unpacked.
store-boxed-unpacking = Mengekstrak { $name }

# Step shown while a part a package needs is added.
store-boxed-adding = Menambahkan { $part }

# Red words when a file is not a Debian package.
store-parts-not-deb = { $path } bukan paket Debian yang dapat dipasang.

# Red words when a package could not be unpacked.
store-parts-not-unpacked = { $path } tidak dapat diekstrak.

# Red words when the program is not one kept in a box.
store-loose-not-boxed = Program itu tidak berjalan dalam kotak.

# Name of Trindle's own terminal in the ring.
store-boxed-terminal = Terminal

# Title of the notice when older programs are off.
store-boxed-x-off = Program lama dimatikan

# Body of that notice: where to turn them on.
store-boxed-x-off-where = Pengaturan, Izin

# Title of the notice when too many older programs are open.
store-boxed-x-many = Terlalu banyak program lama

# Body of that notice.
store-boxed-x-many-close = Tutup satu lalu coba lagi

# Body of the notice that a program could not open because its Xwayland would not start.
store-boxed-x-could-not-open = { $app } tidak dapat dibuka

# Body of the notice the first time a terminal opens outside its box.
store-boxed-terminal-told = Terminal dapat menjangkau lebih banyak isi komputer daripada aplikasi lain. Ketik hanya perintah dari orang tepercaya, dan hanya setelah memahaminya.

# Title of the notice when a plugin allowed the local network has none.
store-boxed-home-off = Tanpa jaringan lokal

# Body of that notice: the plugin's name and why.
store-boxed-home-off-why = { $app } tidak memiliki jaringan: { $why }

# Why a plugin allowed the local network has none: Trindle could not find its own program.
store-boxed-home-why-self = program Trindle tidak ditemukan

# The same: the unshare program is missing.
store-boxed-home-why-unshare = unshare belum terpasang

# The same: the pasta program is missing.
store-boxed-home-why-pasta = pasta belum terpasang

# The same: the network room was not made.
store-boxed-home-why-not-made = jaringannya tidak disiapkan

# The same: the room was not a new one, so it was left alone.
store-boxed-home-why-not-new = jaringannya sudah ada

# The same: the filter that keeps a box from making a room of its own could not be made.
store-boxed-home-why-filter = Trindle tidak dapat menyiapkan filter keamanan

# The same: the room's rules would not load.
store-boxed-home-why-rules = aturan jaringannya tidak dapat dimuat

# The same: a program would not start, with its name and the reason.
store-boxed-home-why-would-not-start = { $program } tidak dapat dimulai: { $why }

# The same: pasta refused, with what it said.
store-boxed-home-why-pasta-said = pasta melaporkan: { $why }

# The same: pasta could not join the room and said nothing.
store-boxed-home-why-pasta-no-join = pasta tidak dapat menyambungkannya

# Said when an app can't be installed because its package has a link as a top folder. { $name } is the folder.
store-parts-link = Folder teratas { $name } adalah tautan, jadi paket ini tidak dapat dipakai.

# Said when an app can't be installed in a box because it is a driver or a background service. { $name } is the app.
store-boxed-driver = { $name } adalah driver atau layanan latar belakang. Yang seperti itu tidak dapat berfungsi dari folder sendiri, jadi tidak dipasang.
# Reason a program's own network room could not be set up: the firewall tool is missing.
store-home-nft-missing = Alat firewall nft tidak terpasang.
# Reason a program's own network room could not be set up: nft's input could not be opened.
store-home-nft-took-nothing = Alat firewall nft tidak menerima aturannya.
# Reason a program's own network room could not be set up: nft could not be started. { $why } is the system's reason.
store-home-nft-no-start = Alat firewall nft tidak berjalan: { $why }
# Reason a program's own network room could not be set up: nft gave no reason of its own.
store-home-nft-refused = Alat firewall nft menolak aturannya.
store-deb-devices = Kontroler dan perangkat lain mungkin tidak berfungsi di dalamnya.

# Title of the notice when a program was given a downloaded file and run in a box with no internet.
store-downloaded-opened = Dibuka tanpa internet

# Body of that notice: why, and what the program was given.
store-downloaded-why = Karena diunduh, program hanya dapat membaca satu file itu.

# Title of the notice when the desktop could not be asked for a display for an older program.
store-boxed-x-unasked = Program lama tidak dapat membuka jendela

# Body of that notice: what to do.
store-boxed-x-unasked-why = Keluar lalu masuk lagi, kemudian coba lagi.
