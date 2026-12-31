
# machine translated (Indonesian), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = Izin untuk { $app }

# Under the list of switches in the permission window when all start off.
store-ask-above-off = Belum ada yang diizinkan

# SAFETY: needs a human review before it ships
# Tip of the button that turns every switch on.
store-ask-allow-all = Izinkan semua

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Simpan pilihan
store-first-title = { $app } diizinkan
store-first-asks = Bertanya dulu
store-first-may-record = Mungkin digunakan
store-first-next = Mulai pembukaan berikutnya
store-first-close = Tutup
store-mic-asks = Izinkan { $app } memakai mikrofon?
store-mic-late = { $app } berhenti menunggu. Setelah diizinkan, coba lagi di { $app }.
store-mic-never = Jangan pernah izinkan
store-mic-allow = Izinkan
store-mic-always = Selalu izinkan
store-sandbox-did-not-open = { $app } tidak terbuka di sandbox-nya
store-sandbox-off-can = Dengan sandbox dimatikan, { $app } dapat membaca, mengubah, dan menghapus semua yang ada di akun ini, serta mengubah apa yang diizinkan untuk aplikasi lain.
store-sandbox-on-may-not = Jika sandbox aktif, { $app } mungkin tidak terbuka.
store-sandbox-turn-off = Matikan sandbox?
store-sandbox-flathub-can = Jika diberi semua yang dapat diizinkan Flatpak, { $app } dapat membaca, mengubah, dan menghapus semua yang ada di akun ini, serta mengubah apa yang diizinkan untuk aplikasi lain. Ini tidak sama dengan tanpa sandbox, dan mungkin tidak cukup.
store-sandbox-flathub-may-not = Tanpa itu, { $app } mungkin tidak terbuka.
store-sandbox-flathub-allow = Izinkan semua yang dapat diizinkan Flatpak?
store-sandbox-from-flathub = { $app }, dari Flathub
store-sandbox-no = Tidak
store-sandbox-yes = Ya
store-sandbox-not-saved = Tidak tersimpan
store-sandbox-from-debian = { $package } { $version }, dari Debian
store-sandbox-from-github = { $package } { $version }, dari github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }, dari berkas
store-sandbox-from-image = { $file }, dari berkas
store-sandbox-where = Sandbox-nya dapat dimatikan di Pengaturan, Izin.
store-sandbox-flathub-where = Lebih banyak dapat diizinkan di Pengaturan, Izin.
store-boxed-not-there = { $app } tidak ada di komputer ini
store-boxed-not-there-package = Pemasangannya telah dicopot, tetapi peluncurnya tertinggal.
store-boxed-not-there-file = Berkasnya sudah tidak ada: { $file }
store-boxed-did-not-open = { $app } tidak terbuka
store-boxed-part-missing = Ada yang dibutuhkan tetapi tidak ada.
store-boxed-older-off = { $app } mungkin memerlukan jendela lamanya
store-boxed-older-off-where = Jendela lama dimatikan untuk aplikasi ini di Pengaturan, Izin.
store-boxed-files-refused = { $n ->
       *[other] { $app } tidak diberi { $n } berkas
    }
store-boxed-files-refused-why = Tautan dan berkas sistem tidak pernah diserahkan kepadanya.
store-boxed-no-bus = { $app } terbuka dengan bagian yang kurang
store-boxed-no-bus-why = Jendela berkas, ikon baki, dan notifikasinya tidak akan berfungsi.
store-boxed-launchers-left = Tidak ditambahkan ke aplikasi, karena program lain memakai nama yang sama atau tidak dapat berjalan di dalam kotak: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } tidak dapat membuka tautan
store-link-no-browser = Belum ada peramban yang dipilih. Peramban dapat dipilih di Pengaturan, Aplikasi bawaan.
store-link-no-mail = Belum ada aplikasi email yang dipilih. Aplikasi dapat dipilih di Pengaturan, Aplikasi bawaan.
store-link-no-app = Tidak ada aplikasi yang membuka tautan { $kind }.
store-link-not-started = { $opener } tidak berjalan.
store-link-kind = Tautan jenis itu tidak dapat dibuka dari sandbox.
store-link-many = Terlalu banyak tautan sekaligus.
store-link-asks = { $app } ingin membuka { $opener }
store-link-open = Buka
