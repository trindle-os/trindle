
# machine translated (Indonesian), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = Pasang { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Selamat datang

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Disk

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Privasi

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Kata sandi

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Akun

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Siap

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Memasang

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Selesai

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Bersiap

# Red line at the foot when the installer's helper could not be started.
installer-no-start = Tidak dapat memulai pemasang: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Tidak dapat membaca rencana.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Tidak dapat membaca rencana: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = Pemasangan berhenti. Tidak ada lagi yang ditulis.

# Name of the round button at the foot that goes back a page.
installer-back = Kembali

# Name of the main button at the foot that goes to the next page.
installer-next = Lanjut

# Name of the main button at the foot of the Ready page that starts the install.
installer-install = Pasang

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Mulai ulang sekarang

# Beside the keyboard test box on the first page.
installer-try-keyboard = Coba papan ketik

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Ketik untuk mencoba papan ketik

# Note beside Install after one press, when the second press writes beside another system.
# SAFETY: needs a human review before it ships
installer-arm = Klik lagi untuk memasang

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = Klik lagi untuk menghapus dan memasang

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Pilih bahasa
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Pilih bahasa Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Pilih papan ketik

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Atur zona waktu

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Pilih disk

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Membaca ulang drive

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Ketik kata sandi disk yang sama dua kali

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Isi nama masuk

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Masukkan nama komputer

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Ketik kata sandi dua kali

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Pilih ring atau bilah

installer-flatpak-no-browser = Tidak ada peramban web yang akan dipasang

# Title of the first page.
installer-welcome-title = Selamat datang di { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Bahasa
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Bahasa Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Papan ketik

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Waktu

# Under a card's head while nothing has been chosen in its list.
installer-select = Pilih

# Title of the disk page.
installer-disks-title = Disk untuk { $name }

# Sentence under the title of the disk page.
installer-disks-help = Mengganti semua isi disk yang dipilih, kecuali memasang di samping isi yang sudah ada dipilih.

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle tidak menemukan disk yang cukup besar. Ukuran yang diperlukan 20 GB.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Hapus seluruh disk

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Bagi disk dengan { $what }

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } disisakan untuk isi yang ada sekarang, dan { $mine } untuk Trindle

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Ruang kosong

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } dan { $last }

# Under a disk's name: what is on it.
installer-disk-has = Berisi { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Berisi { $list }, terenkripsi

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = Berisi sistem terenkripsi

# Under a disk's name: there is nothing on it.
installer-disk-empty = Kosong

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Berisi file, tetapi tidak ada sistem yang dikenali Trindle

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = File swap, { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = Buat file swap

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Pasang Flatpak

# The two answers to that card's question.
installer-flatpak-yes = Ya
installer-flatpak-no = Tidak

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Secure Boot aktif, jadi hibernasi tidak dapat dilakukan, tetapi file swap tetap membantu saat memori hampir habis. File swap hanya dibuat jika disk punya banyak ruang.

# Title of the page about encrypting the disk.
installer-privacy-title = Enkripsi disk

# Head of the card with the three choices.
installer-privacy-locked = Kunci disk

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Jangan enkripsi

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Enkripsi, minta kata sandi saat menyala

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Enkripsi, buka dengan chip TPM

# Head of the card about the TPM chip.
installer-privacy-about = Chip TPM

# In the card about the chip, on a computer that has one.
installer-privacy-chip = Komputer punya chip TPM. Saat pertama kali menyala setelah pemasangan, kata sandi diminta satu kali sementara chip disiapkan. Setelah itu chip membuka disk. Simpan kata sandinya. Kata sandi diperlukan jika chip diganti atau disk dipindah ke komputer lain.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = Komputer tidak punya chip TPM yang dapat dipakai Trindle, jadi kata sandi diminta setiap kali menyala.

# Title of the disk password page.
installer-disk-title = Kata sandi disk

# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = Kata sandi disk

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Sarankan frasa sandi

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Ulangi kata sandi

# Red line under the password boxes when the two do not match.
installer-mismatch = Kedua kata sandi tidak sama.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Salinan kertas

# Words in that card.
installer-disk-write-down-text = Tulis kata sandi di kertas dan simpan di tempat aman, jauh dari komputer. Tanpa kata sandi itu, tidak seorang pun dapat membuka disk. Tidak ada jalan masuk lain. Frasa sandi dari empat kata biasa mudah diketik dan sulit ditebak.

# Title of the account page.
installer-you-title = Akun pengguna

# Head of the card with the name boxes.
installer-account = Nama

# Label and name of the box for the person's name.
installer-your-name = Nama lengkap

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = Budi Santoso
installer-user-name-example = budi
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Nama masuk

# Label and name of the box for the computer's name.
installer-host-name = Nama komputer

# Head of the card with the password boxes.
installer-your-password = Kata sandi

# Label and name of the first password box.
installer-password = Kata sandi

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Kekuatan kata sandi

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Isi nama masuk.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Nama itu terlalu panjang.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Mulai dengan huruf a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Hanya a-z, 0-9, - dan _.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = Sistem sudah memakai nama itu.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Beri nama komputer.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Hanya huruf, angka, dan -.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Langsung tertebak.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
       *[other] Tertebak dalam sekitar { $n } menit.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
       *[other] Tertebak dalam sekitar { $n } jam.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
       *[other] Tertebak dalam sekitar { $n } hari.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
       *[other] Butuh sekitar { $n } tahun untuk menebak.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Butuh waktu lebih lama dari seluruh sejarah tercatat untuk menebak.

# Title of the Ready page.
installer-ready-title = Siap dipasang

# Head of the card about security updates.
installer-ready-security = Pembaruan keamanan

# In the card about security updates.
installer-ready-security-text = { $name } memasang perbaikan keamanan Debian setiap hari. Matikan di Pengaturan, Tentang komputer.
installer-ready-notice = Perangkat lunak sumber terbuka yang gratis di bawah GNU GPL versi 3, tanpa jaminan.

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = Semua isi { $disk } akan diganti.

# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Semua isi { $part } dipertahankan, tetapi cadangkan dulu. Listrik padam saat memperkecil dapat menghilangkan file.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Belum ada disk yang dipilih

# Name of a row in the list: the whole disk will be used.
installer-ready-whole = Seluruh { $disk }

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = Semua isinya diganti oleh { $name }.

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = Di samping { $part }

# Words of that row.
installer-ready-beside-text = { $part } diperkecil menjadi { $size }, dan { $name } dipasang di ruang yang dikosongkan.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Tanpa disk

# Words of that row.
installer-ready-no-disk-text = Pilih disk.

# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = Tidak terenkripsi

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-plain-text = Siapa pun yang mencabut disk ini dapat membacanya.

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Terenkripsi

# Words of that row when a password is typed at each start.
installer-ready-locked-password = Kata sandi diketik setiap kali menyala.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = Kata sandi diketik satu kali, lalu chip TPM membuka disk.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Ditambah file swap { $gb } GB.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Perlu chip TPM yang dapat dipakai Trindle.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = Komputer punya chip TPM, yang dapat membuka disk terenkripsi.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = Komputer tidak punya chip TPM yang dapat dipakai Trindle.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle dalam { $trindle }, papan ketik { $keyboard }, waktu { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = Memasang { $name }

# Head of the card that holds the short tour.
installer-tour = Tur singkat

# Title of the last page.
installer-done-title = { $name } terpasang

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Kata sandi disk

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = Disk terenkripsi. Saat pertama kali menyala, kata sandi disk diminta satu kali sementara chip disiapkan, lalu disk terbuka sendiri. Tulis kata sandi itu di kertas dan simpan di tempat aman, jauh dari komputer. Tanpa kata sandi itu, tidak seorang pun dapat membuka disk.

# In that card when the password is typed at each start.
installer-keep-password = Disk terenkripsi. Jika belum, tulis kata sandi disk di kertas dan simpan di tempat aman, jauh dari komputer. Tanpa kata sandi itu, tidak seorang pun dapat membuka disk.

# Title of the first slide.
installer-slide-ring = Semuanya dalam satu lingkaran
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Semuanya dalam satu menu

# Words of the first slide.
installer-slide-ring-text = Gerakkan penunjuk ke tepi layar lalu klik untuk membuka ring. Program ada di sekelilingnya, sedangkan waktu dan sakelar ada di tengah.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Tekan tombol di ujung kiri bilah, atau tombol Super, untuk membuka menu. Program ada di menu, bersama penggeser suara dan kecerahan serta sakelar di sampingnya.

# Title of the second slide.
installer-slide-snapshots = Batalkan pembaruan yang bermasalah

# Words of the second slide.
installer-slide-snapshots-text = Trindle membuat snapshot sistem sebelum dan sesudah setiap perubahan perangkat lunak. Kembalikan sistem ke salah satunya di Pengaturan, atau dari menu boot jika komputer tidak mau menyala.

# Title of the third slide.
installer-slide-apps = Aplikasi yang tidak mengganggu

# Words of the third slide.
installer-slide-apps-text = Aplikasi Flathub, aplikasi Debian sendiri, AppImage, dan sumber perangkat lunak semuanya ada di satu tempat, dengan cadangan yang dapat dibawa ke komputer lain.

# Title of the fourth slide.
installer-slide-yours = Sesuaikan sendiri

# Words of the fourth slide.
installer-slide-yours-text = Pilih terang atau gelap, pilih suara, dan pakai papan klip yang mengingat apa yang disalin.

# Title of the fifth slide.
installer-slide-small = Kecil dan tenang

# Words of the fifth slide.
installer-slide-small-text = Desktop hemat memori dan menyala dalam beberapa detik, sehingga laptop lama terasa baru lagi.

# Title of the tour slide about the ring.
installer-tour-ring = Ring adalah seluruh desktop

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Klik di tepi layar untuk membuka ring

# Note on the ring picture, at the time.
installer-tour-ring-time = Waktu dan tanggal ada di tengah

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Program ada di sekelilingnya

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Sakelar untuk suara, layar, semua aplikasi, tetap menyala, dan mematikan

# Title of the tour slide about Settings.
installer-tour-settings = Pengaturan, dengan kata sederhana

# Note on the Settings picture, at Network.
installer-tour-settings-network = Bergabung ke jaringan Wi-Fi di Jaringan

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Terang atau gelap, kapan saja

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Dua puluh warna, atau ketik warna lain

# Title of the tour slide about Apps.
installer-tour-apps = Aplikasi, untuk yang lainnya

# Note on the Apps picture, at the list.
installer-tour-apps-many = Ribuan program gratis dari Flathub dan Debian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Pembaruan untuk semuanya, termasuk Trindle sendiri

# Title of the tour slide about voice control.
installer-tour-voice = Bicara ke komputer

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = Kendali suara ada di Pengaturan, lalu Ring
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = Kendali suara ada di Pengaturan, lalu Bilah

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Tekan Tambahkan kontrol suara sekali. Unduhannya sekitar 150 MB dan butuh beberapa menit

# Note on the voice picture, about what to say.
installer-tour-voice-say = Lalu ketuk bagian tengah ring dan ucapkan nama aplikasi, “lebih keras” atau “pengaturan Wi-Fi”
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Lalu tekan dan tahan tombol menu dan ucapkan nama aplikasi, “lebih keras” atau “pengaturan Wi-Fi”

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = Ucapan dipahami di komputer dan tidak pernah dikirim ke tempat lain

# Title of the tour slide about snapshots.
installer-tour-snapshots = Kembali ke keadaan sebelum perubahan

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle membuat snapshot sebelum setiap pembaruan

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = Jika ada yang rusak, kembali lewat menu boot

# Name of the picture of the ring, and the head of its card.
installer-live-caption = Ring, dengan semuanya di dalamnya
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = Bilah, dengan menunya

# Head of the card with the three first things to do.
installer-live-begin = Memulai

# Name of the first thing to do.
installer-live-open = Buka ring
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Buka menu

# Name of the second thing to do.
installer-live-speak = Pakai kontrol suara

# Name of the third thing to do.
installer-live-tab = Semua ada di ring
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Semua ada di menu

# The choice of the dark look.
installer-live-dark = Gelap

# The choice of the light look.
installer-live-light = Terang

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Terang atau gelap

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Lihat-lihat dulu

# Name of the main button that opens the installer.
installer-live-install = Pasang { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = Mempartisi disk

# Foot of the install page while the disk is prepared.
installer-step-prepare = Menyiapkan disk

# Foot of the install page while a place is made beside another system.
installer-step-place = Membuat partisi untuk Trindle

# Foot of the install page while the disk is looked at.
installer-step-check = Memeriksa isi disk saat ini

# Foot of the install page while another system is made smaller.
installer-step-smaller = Memperkecil sistem lain

# Foot of the install page while the disk is encrypted.
installer-step-lock = Mengenkripsi disk

# Foot of the install page while the TPM chip is set up.
installer-step-chip = Menyiapkan chip TPM

# Foot of the install page while the system is copied.
installer-step-copy = Menyalin Trindle ke disk

# Foot of the install page while settings are written.
installer-step-settings = Menulis pengaturan

# Foot of the install page while the person's account is made.
installer-step-account = Membuat akun

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Membuang file yang hanya diperlukan di USB

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Menambahkan Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = Membuat file awal

# Foot of the install page while the boot menu is set up.
installer-step-boot = Menyiapkan menu boot

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Menyiapkan cuplikan

# Foot of the install page at the very end.
installer-step-finishing = Menyelesaikan

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } tidak dapat dimulai: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } tidak selesai. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = Tidak dapat menulis { $path }: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } bukan disk.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } bukan disk.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = Belum ada disk yang dipilih.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Nama masuk itu tidak dapat dipakai Trindle.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Nama komputer itu tidak dapat dipakai Trindle.

# Red line at the foot: the language cannot be used.
installer-bad-language = Bahasa itu tidak dapat dipakai Trindle.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Papan ketik itu tidak dapat dipakai Trindle.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Zona waktu itu tidak dapat dipakai Trindle.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = Nama itu berisi karakter yang tidak dapat dipakai Trindle.

# Red line at the foot: a password has a line break in it.
installer-bad-password = Kata sandi tidak boleh berisi baris baru.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = Bagian kedua pemasang harus dijalankan sebagai root.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = Disk tidak punya partisi boot untuk dibagi, jadi Trindle tidak dapat dipasang di samping isi yang sudah ada.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle tidak menemukan partisi baru.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = Tidak dapat membaca ukuran { $part }.

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle tidak dapat memperkecil partisi { $fs }.

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle tidak dapat memperkecil partisi dengan jenis yang tidak dikenal.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = Kata sandi diperlukan untuk mengenkripsi disk.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Kata sandi berisi 4 sampai 12 angka saja akan dibaca sebagai PIN.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Tidak dapat menyalin sistem: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = Tidak dapat menyalin sistem. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = Tidak ada cukup ruang untuk file swap.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = Ruang terlalu kecil untuk file swap.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle tidak dapat membaca lokasi file swap di disk.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle tidak dapat mengidentifikasi partisi baru.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Tidak dapat mengatur zona waktu: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle tidak dapat memasang menu boot.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Konfirmasi pemasangan

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Lihat yang sedang terbuka, pakai papan klip, dan tampilkan desktop dengan satu tombol

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } adalah stik tempat Trindle sedang berjalan.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } sedang dipakai. Tutup apa pun yang memakainya, lalu pilih disk itu lagi.

# Said beside how far the install has got, once it has started.
installer-started = Memasang

# The button that ends an install under way.
installer-halt = Berhenti

# Beside Stop after its first press.
installer-halt-sure = Hentikan pemasangan? Isi lama disk sudah hilang.

# While an install is being stopped.
installer-halting = Menghentikan

# When Stop could not let go of the disk.
installer-halt-stuck = Trindle tidak dapat melepas disk. Mulai ulang komputer untuk mencoba lagi.

# The copy is done and the person is still answering.
installer-step-waiting = Tersalin. Menunggu jawaban.

installer-already-running = Penginstal lain sudah berjalan.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle membutuhkan memori minimal 1 GB, dan komputer memiliki kurang dari itu.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = Enkripsi disk memerlukan start-up UEFI, yang tidak dipakai komputer.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = Windows di { $part } dalam keadaan hibernasi atau dimatikan dengan fast start-up. Memperkecilnya sekarang dapat menghilangkan filenya. Jalankan Windows, pilih Restart, lalu coba lagi.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle sudah terpasang, tetapi tidak dapat menyiapkan snapshot: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle sudah terpasang, tetapi tidak dapat menambahkan snapshot ke menu boot: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Tidak semuanya berhasil disiapkan

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle tidak dapat membuat frasa sandi. Ketik sendiri.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } bukan disk yang ditampilkan tadi. Pilih disk lagi.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = Firmware-nya 32-bit, jadi Trindle memerlukan seluruh disk.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } tidak memakai tabel partisi GPT, sehingga Trindle tidak dapat dipasang berdampingan dengan yang sudah ada di dalamnya.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = Partisi boot di disk terlalu kecil untuk dibagi, jadi Trindle tidak dapat dipasang di samping isi yang sudah ada.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle sudah terpasang, tetapi tidak dapat membuat file swap: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle tidak dapat mengenali { $dev } setelah menyiapkannya.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Semua isi { $disk } akan diganti ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } berhenti sebelum selesai: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = Chip TPM tidak dapat disiapkan, jadi disk meminta kata sandinya setiap kali komputer menyala.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle sudah terpasang, tetapi layar kata sandi disk mungkin memakai keyboard Amerika.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle sudah terpasang, tetapi layar masuk tidak dapat diaktifkan: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle sudah terpasang, tetapi Flatpak tidak dapat ditambahkan: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak sudah ditambahkan, tetapi bagiannya akan tetap ada saat Flatpak dimatikan: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle sudah terpasang, tetapi belum akan menerima pembaruannya sendiri: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle sudah terpasang, tetapi snapshot harian folder beranda mati. Nyalakan di Pengaturan, Snapshot.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle sudah terpasang, tetapi tidak dapat menambahkan dirinya ke daftar mulai komputer: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Akun stik { $user } tidak dapat dihapus dari sistem baru.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Lebih kecil dari memori komputer, jadi tidak dapat hibernasi.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, cukup untuk hibernasi

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = Ukuran file swap

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle sedang dipasang

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle tidak menemukan disk yang dapat dipakai. Trindle membutuhkan 20 GB. Beberapa laptop menyembunyikan disk: setel mode penyimpanan BIOS ke AHCI. Jika ada Windows di sana, siapkan Windows untuk AHCI dulu, atau Windows tidak akan menyala.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = paket Flatpak di flash disk tidak dapat dibaca

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle sudah terpasang, tetapi salinan Flatpak dari flash disk masih ada di disk: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Enkripsi, buka dengan chip TPM dan PIN

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = Komputer punya chip TPM. Saat pertama kali menyala setelah pemasangan, kata sandi diminta satu kali sementara chip disiapkan. Setelah itu chip membuka disk saat PIN diketik, dan mengunci dirinya setelah beberapa PIN salah. Simpan kata sandinya. Kata sandi diperlukan jika PIN lupa, chip diganti, atau disk dipindah ke komputer lain.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = Ulangi PIN

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PIN harus 6 sampai 12 angka.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = Kedua PIN tidak sama.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Ketik PIN yang sama dua kali

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = PIN 6 sampai 12 angka diperlukan untuk chip.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = Kata sandi diketik satu kali, lalu chip TPM membuka disk dengan PIN.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = Disk terenkripsi. Saat pertama kali menyala, kata sandi disk diminta satu kali sementara chip disiapkan, lalu chip membuka disk dengan PIN. Tulis kata sandi itu di kertas dan simpan di tempat aman, jauh dari komputer. Tanpa kata sandi itu, tidak seorang pun dapat membuka disk.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Dengan Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Tanpa Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle beta
# Line under the beta heading.
installer-beta-line = Masukan Anda sangat kami harapkan.
# Button in the beta note that opens the report window.
installer-beta-send = Laporkan masalah atau beri masukan
installer-privacy-chip-bios = Perlu mulai UEFI.
installer-privacy-chip-32 = Perlu mulai UEFI 64-bit.
installer-chip-needs-64 = Chip TPM perlu mulai UEFI 64-bit, yang tidak dimiliki komputer ini.
