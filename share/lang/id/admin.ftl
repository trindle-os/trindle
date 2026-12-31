
# machine translated (Indonesian), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = Nama login itu tidak dapat dipakai.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = Nama login itu terlalu panjang.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = Tidak ada orang bernama { $name }.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } adalah akun sistem, jadi Trindle tidak mengubahnya.

# Red words in Settings when no password reached the helper that sets it.
# SAFETY: needs a human review before it ships
admin-password-none = Kata sandi tidak diberikan.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
# SAFETY: needs a human review before it ships
admin-password-short =
    { $n ->
       *[other] Kata sandi minimal { $n } karakter.
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = Kata sandi tidak boleh berisi baris baru.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } sudah ada.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-only-admin = { $name } adalah satu-satunya administrator, jadi harus tetap menjadi administrator.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = Akun yang sedang masuk tidak dapat dihapus.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-delete-picture-kept = Trindle menghapus akun { $name }, tetapi tidak dapat menghapus gambar layar login-nya: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = Gambar itu terlalu besar.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = Itu bukan gambar buatan Trindle.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle tidak dapat memberi layar login akses ke folder gambar: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = Itu bukan nama bahasa.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle tidak dapat membaca daftar bahasa Debian: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian tidak mengenal bahasa { $code }.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = Nama komputer hanya boleh berisi huruf, angka, dan tanda hubung. Panjangnya hingga 63 karakter dan tidak boleh diawali atau diakhiri tanda hubung.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = Batas pengisian daya aktif untuk saat ini, tetapi hilang saat komputer dimatikan: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = Pengisian daya penuh aktif untuk saat ini, tetapi batas kembali saat komputer dinyalakan berikutnya: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
admin-sharing-still-on = Komputer lain masih dapat terhubung, karena Trindle tidak dapat mematikan berbagi: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = Itu bukan ID plugin.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = Orang itu tidak ada.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = Folder orang itu tidak ada.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle tidak dapat menyimpan daftar plugin yang diizinkan: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = Plugin itu tidak ada.

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = Tidak ada yang diperbarui. Trindle tidak dapat mengetahui versi dirinya yang terpasang, jadi tidak dapat mengecualikan pembaruannya sendiri.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = Memasang pembaruan

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = Menunggu beberapa menit setelah pembaruan terakhir

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = Merapikan

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Memasang Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = Itu bukan nama paket.

# Red words when the package to remove is not installed.
admin-package-not-installed = Paket itu tidak terpasang.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = Itu bukan perangkat yang dikenal fwupd.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle tidak tahu siapa yang meminta Tailscale dinyalakan.

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = Pemblokiran tidak mulai tepat waktu.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = Pemblokiran belum sepenuhnya mati: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle tidak dapat mengembalikan { $path }: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = Itu bukan nama situs.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = Server itu tidak ada.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } berhenti sebelum mendapat semua yang dibutuhkan, jadi pekerjaannya belum selesai: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } gagal.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-file-not-removed = Trindle tidak dapat menghapus { $path }: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = Tidak ada yang diubah, karena Trindle tidak dapat membaca { $path }: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle juga tidak dapat mengembalikan keadaan semula: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = Lama waktu itu tidak termasuk pilihan.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle tidak dapat menemukan snapshot folder beranda.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = Ada file di tempat folder untuk snapshot folder beranda seharusnya berada.

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle tidak tahu siapa yang meminta.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = Hanya berjalan lewat pkexec.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = Itu bukan nama komputer.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = Itu bukan nama folder bersama.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = Itu bukan alamat komputer.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = Itu bukan path folder bersama.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = Hanya folder bersama milik sendiri yang dapat ditutup di sini.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = Tidak ada folder bersama yang terbuka di sana.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Ada yang mengubah { $path } sejak Trindle menyiapkannya, jadi tidak ada yang tersambung di sana.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } tidak seperti saat Trindle menyiapkannya.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = Terlalu banyak folder bersama yang terbuka.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } belum terpasang. Program ini ada di paket Debian { $package }.

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle tidak dapat membaca data login.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle tidak dapat membaca apa yang terpasang: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = Sebuah program masih memakai sesuatu di folder. Tutup program itu, lalu coba lagi.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = Komputer itu tidak menjawab. Folder bersama ditutup saat keluar.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = Kata sandi administrator diperlukan untuk komputer di luar jaringan lokal.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = Itu bukan ID pengguna.

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle tidak dapat membuat grup sambashare.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Mengunduh Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = Menyiapkan berbagi

# Red words in Settings when a sharing password is set before sharing is set up.
# SAFETY: needs a human review before it ships
admin-sharing-not-set-up = Berbagi belum disiapkan. Bagikan sebuah folder dulu.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = Komputer masih terlihat di jaringan: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = Itu bukan nomor snapshot.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = Dibuat di Pengaturan

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle tidak dapat mengetahui sistem berada di disk yang mana.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = Sistem tidak berada di subvolume Btrfs tersendiri, jadi Trindle tidak dapat menukarnya dengan snapshot.

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle tidak dapat mengunduh kunci penandatanganan dari { $url }.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = Alamat itu tidak mengirim kembali kunci penandatanganan.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = Kunci tanda tangan dari { $url } tidak cocok dengan kunci yang dikenal. Tidak ada yang ditambahkan.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = Tidak ada yang diubah, karena Trindle tidak dapat membaca { $path }: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = Mengunduh kunci penandatanganannya

# Second line of the progress while a source is added.
admin-step-adding-source = Menambahkannya dan membaca daftarnya

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle tidak dapat memakai sumber itu. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle tidak dapat menggunakan sumber itu, jadi menghapusnya lagi. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-tailscale-operator = { $user } belum dapat menyalakan atau mematikannya: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle tidak dapat memulainya untuk { $user }: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-claude-kvm = Trindle tidak dapat mengizinkan { $user } memakai mesin virtual, yang dibutuhkan Cowork: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-docker = Trindle tidak dapat mengizinkan { $user } memakainya tanpa kata sandi: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } sudah terpasang, tetapi Trindle tidak dapat menyelesaikan penyiapannya: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = Memasangnya

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = Itu bukan salah satu sumber siap pakai.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } tidak dibuat untuk jenis komputer itu ({ $arch }).

# Last line of the progress while a program is installed.
admin-step-setting-up = Menyiapkannya

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = Setiap alamat harus berupa alamat web biasa yang diawali https://.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = Suite dan komponen harus berupa kata biasa.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = Itu bukan nama paket.

# First line of the progress while a source and its program are taken away.
admin-step-removing = Menghapusnya

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = Membaca daftar lagi

# Red words in Apps when the source to remove was not added by Trindle.
# SAFETY: needs a human review before it ships
admin-source-not-ours = Hanya sumber yang ditambahkan Trindle yang dapat dihapus di sini.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = Sumber itu masih ada: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = Snapshot { $n } tidak ada di disk.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
admin-restore-not-ready = Tidak ada yang diubah, karena Trindle tidak dapat menyiapkan snapshot. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
admin-restore-aside = Trindle tidak dapat menyisihkan sistem saat ini: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
admin-restore-stranded = Sistem saat ini sekarang bernama { $aside }, bukan { $sub }, dan komputer tidak akan menyala sampai diberi nama { $sub } lagi: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = Trindle tidak dapat memindahkan snapshot: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
admin-restore-in-place = Trindle tidak dapat memasang snapshot di tempatnya: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle tidak dapat memperbarui daftar sistem yang disisihkan: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
# SAFETY: needs a human review before it ships
admin-restore-not-removed = Trindle tidak dapat menghapus { $names }.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = Dihapus, tidak dibutuhkan lagi: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = Tidak semua pembaruan terpasang. Ditahan: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = { $feature } mati karena drivernya ({ $driver }, DKMS) belum bisa dibangun untuk kernel Linux yang baru.

admin-driver-off = Driver ({ $driver }, DKMS) belum bisa dibangun untuk kernel Linux yang baru. Fitur yang membutuhkannya mati.

# Said once after the drivers that are off.
admin-driver-off-rest = Kernel dan sisa pembaruan sudah terpasang.

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = kamera virtual

admin-language-in-use = { $code } adalah bahasa saat komputer menyala, jadi tidak dapat dihapus.

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = Tidak ada pelambatan split-lock yang bisa dimatikan.

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle tidak dapat menemukan drive itu, atau itu adalah drive sistem.

# The drive could not be closed where it was open.
admin-games-drive-busy = Drive sedang dipakai. Tutup berkas atau program apa pun yang terbuka di sana, lalu coba lagi: { $why }

# Another software change has the read-only system open.
admin-system-busy = Perubahan perangkat lunak lain sedang berjalan. Coba lagi setelah selesai.

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = Tidak ada yang diubah, karena Trindle tidak dapat membuka kunci sistem: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle tidak dapat mengunci sistem kembali. Sistem dikunci saat start berikutnya: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle tidak dapat membiarkan /usr/local tetap bisa ditulis: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = Hanya root yang dapat menjalankannya, dan bukan lewat pkexec.

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Perlu Btrfs.

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = Snapshot sudah terpasang, dan komputer menyala darinya. Trindle tidak dapat menyelesaikan pembersihan sistem lama dan mencoba lagi saat komputer menyala berikutnya: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = Paling banyak { $most } port dapat dibuka.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle tidak dapat menyimpan daftar port yang terbuka: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = Firewall masih menyala: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = Plugin kini meminta port jaringan lain dari yang diizinkan. Izinkan lagi untuk membukanya.

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = Program hanya dapat ditambahkan untuk orang yang memintanya.

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = Pemulihan lain memakai nama yang sama beberapa saat lalu. Tunggu beberapa detik, lalu coba lagi.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle tidak dapat memutus { $path }: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
       *[other] { $n } folder bersama tidak merespons, jadi masih terhubung. Folder itu diputus saat komputer dimatikan.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle tidak dapat mematikan file swap { $path }: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle tidak dapat menyalakan lagi file swap { $path }: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } bukan file swap sistem.

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle tidak memakai file swap { $path }, karena orang lain bisa mengubah atau membaca { $why }.

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle tidak dapat menemukan letak file swap sekarang. Bangun dari hibernasi mungkin gagal.

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = Hibernasi berfungsi lagi setelah mulai ulang.

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = Chip sedang disiapkan. Tunggu sampai selesai.

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = Kata sandi disk salah.

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = Terlalu banyak kata sandi salah. Tunggu semenit, lalu coba lagi.

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = Chip membuka disk saat mulai terakhir, jadi tidak ada yang perlu dilakukan.

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = Disk berubah sejak komputer mulai. Mulai ulang, lalu coba lagi.

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = Chip keamanan tidak ditemukan. Nyalakan di BIOS, lalu coba lagi.

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = Alat penyiap chip, clevis, belum terpasang.

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = Disk tidak punya ruang untuk kunci lain.

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = Chip tidak bisa disiapkan. Disk tetap terbuka dengan kata sandinya.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = Berkas awal mulai berubah di luar pembaruan, jadi chip tidak disiapkan.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = Mulai kali ini tidak memakai berkas awal mulai yang sekarang. Mulai ulang, lalu coba lagi.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS memuat driver atau program dari disk sebelum Trindle, jadi chip tidak disiapkan. Matikan itu di BIOS, lalu mulai ulang.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = Ini bukan mulai Trindle yang biasa, jadi chip tidak disiapkan. Disk tetap terbuka dengan kata sandinya.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Secure Boot mati, jadi chip tidak disiapkan. Nyalakan di BIOS, lalu mulai ulang.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Kunci Secure Boot berubah, jadi chip tidak disiapkan.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = Chip tidak lagi membuka disk, jadi kata sandi yang terlupa tidak bisa diganti.


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = Menu boot tidak dapat diubah saat komputer berjalan dari snapshot. Mulai ulang secara normal dulu.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = Tidak ada menu boot yang dapat diubah Trindle.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = Menu boot sedang diubah. Coba lagi sebentar lagi.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle tidak dapat menyimpan pilihan menu boot: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = Membuat menu boot terlalu lama, jadi dibiarkan seperti semula.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle tidak dapat membuat menu boot: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = Tidak dipasang, karena akan menghapus { $list }.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = Itu bukan salah satu ekstra.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = Tidak dihapus, karena juga akan menghapus { $list }.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = Tidak dapat menghapus { $place }: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = Folder rumah { $name } bukan milik akun itu sendiri, jadi data Flatpak di dalamnya dibiarkan.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = Folder rumah { $name } tidak dapat dibuka, jadi data Flatpak di dalamnya dibiarkan: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = Salinan driver Wi-Fi tidak ada di komputer.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = Tidak dipasang, karena { $path } mungkin sudah diubah.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = Tidak dipasang, karena salinan driver Wi-Fi rusak.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = Tidak dipasang, karena juga membutuhkan { $list } dari internet.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Salinan driver Wi-Fi untuk kernel Linux lain. Sambungkan kabel, atau ponsel lewat USB, lalu buka Selengkapnya.

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Driver Wi-Fi tidak dapat dibangun untuk kernel saat ini, jadi dilepas lagi.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = Dengan Secure Boot aktif, driver hanya berfungsi setelah Trindle terpasang. Pasang Trindle, lalu pasang driver di sana.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = Gunakan hanya huruf dan angka, maksimal 64.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = Kunci driver tidak ada di komputer. Pasang driver dulu.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = Tidak ada memori terkompresi yang dapat diubah Trindle.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = Memori terkompresi tidak dapat diaktifkan: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = Memori terkompresi tidak dapat dimatikan: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = Pembaruan keamanan masih dipasang setelah { $seconds } detik, jadi komputer dimatikan tanpa menunggu lebih lama.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Aplikasi Flatpak sedang terbuka: { $list }. Tutup dulu, lalu matikan Flatpak.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Paket ini tidak ada di komputer sebelum Flatpak dipasang, dan masih ada: { $list }.

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Tidak dapat membaca daftar paket yang disimpan dari sebelum Flatpak dipasang, jadi sisa paket tidak diperiksa: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = ada drive atau berbagi jaringan yang dipasang di dalamnya

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = Tidak ada yang diperbarui. Sumber pembaruan tidak dapat dibaca.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN harus 6 sampai 12 angka.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } tidak dapat masuk, jadi Trindle tidak mengubah apa pun.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = Masuk otomatis tidak dapat diatur. Pengaturan layar masuk tidak ditemukan.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = Masuk otomatis sudah diatur dengan cara lain, jadi Trindle tidak mengubah apa pun.

admin-cache-changed = File di { $path } berubah saat disalin, jadi tidak ada yang dipindahkan.
admin-cache-kept = { $path } dipertahankan: tidak semua isinya ada di folder baru.
admin-cache-refused = { $path } dibiarkan apa adanya: berupa tautan, titik pemasangan, atau bukan folder milik orang itu sendiri.
admin-cache-failed = Cache { $name } tidak dijadikan subvolume: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = PIN salah.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = Kata sandi baru berfungsi. Yang lama tidak dapat dihapus.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = Berkas mulai tidak cocok dengan paket yang terpasang, jadi tidak ada yang diperbaiki.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = Folder mulai cadangan berisi pemuat milik sistem lain, jadi tidak ada yang diperbaiki.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS memulai sesuatu selain Trindle lebih dulu, jadi tidak ada yang diperbaiki.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS memuat driver atau program dari disk sebelum Trindle, jadi tidak ada yang diperbaiki.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = Berkas mulai tidak bisa diperbaiki dari snapshot. Mulai ulang secara normal dulu.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = Kata sandi administrator diperlukan untuk komputer yang belum pernah dipakai.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = Perangkat berubah sejak ditampilkan. Tidak ada yang dipasangkan.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = Satu-satunya keyboard yang terhubung. Hubungkan keyboard lain terlebih dahulu.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = Masukkan perangkat ke mode pemasangan terlebih dahulu. Tidak ada yang dihapus.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = Tidak ada layar untuk menampilkan kode pemasangan. Tidak ada yang dihapus.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = Bluetooth terbuka untuk program lain. Tidak ada yang dipasangkan.
