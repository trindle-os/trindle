store-driver-head = { $name } berisi driver atau layanan latar belakang, jadi tidak dapat berjalan di sandbox.
store-driver-install = Pasang
store-driver-ask = Pasang { $name } untuk seluruh komputer?
store-driver-warning-driver = Paket ini berisi driver, jadi tidak dapat berjalan di sandbox. Isinya menjadi bagian dari sistem serta dapat membaca, mengubah, dan menghapus semua yang ada di komputer ini. Driver yang rusak dapat membuat komputer tidak bisa menyala.
store-driver-warning-service = Paket ini berisi layanan latar belakang, jadi tidak dapat berjalan di sandbox. Isinya menjadi bagian dari sistem serta dapat membaca, mengubah, dan menghapus semua yang ada di komputer ini.
store-driver-warning-both = Paket ini berisi driver dan layanan latar belakang, jadi tidak dapat berjalan di sandbox. Isinya menjadi bagian dari sistem serta dapat membaca, mengubah, dan menghapus semua yang ada di komputer ini. Driver yang rusak dapat membuat komputer tidak bisa menyala.
store-driver-row-file = Berkas
store-driver-row-holds = Berisi
store-driver-row-also = Juga memasang
store-driver-row-removes = Menghapus
store-driver-row-snapshot = Snapshot
store-driver-row-updates = Pembaruan
store-driver-updates-none = Tidak ada
store-driver-updates-source = Dari sumbernya sendiri
store-driver-also =
    { $count ->
        [0] Tidak ada
       *[other] { $count } paket dari Debian
    }
store-driver-nothing = Tidak ada
store-driver-snapshot-made = Dibuat lebih dulu
store-driver-snapshot-none = Tidak tersedia
store-driver-holds-driver = Driver
store-driver-holds-service = Layanan latar belakang
store-driver-holds-startup = Skrip saat memulai
store-driver-holds-kernel = Bagian kernel
store-driver-holds-source = Sumber perangkat lunak
store-driver-holds-key = Kunci penandatanganan
store-driver-holds-setuid = Program administrator: { $file }
store-driver-holds-sudo = Aturan sudo: { $file }
store-driver-holds-polkit = Aturan izin: { $file }
store-driver-holds-cron = Tugas terjadwal: { $file }
store-driver-holds-more = { $count } lagi
store-driver-cancel = Batal
store-driver-go = Pasang
store-driver-reading = Membaca paket…
store-driver-installing = Memasang
store-driver-installed = { $name } terpasang untuk seluruh komputer.
store-driver-restart = Mulai ulang untuk menyelesaikan.
store-driver-secure-key = Dengan Secure Boot aktif, driver ini tidak akan dimuat sampai kunci driver komputer ini disetujui.
store-driver-secure-module = Dengan Secure Boot aktif, driver ini mungkin tidak dimuat.
store-driver-no-snapshot = Snapshot gagal dibuat. Pasang tanpa snapshot?
store-driver-changed = Pemasangannya berubah. Periksa lagi.
store-driver-row-driver = Driver, untuk seluruh komputer
store-driver-row-service = Layanan, untuk seluruh komputer
store-driver-row-both = Driver dan layanan, untuk seluruh komputer
store-driver-row-half = Belum selesai
store-driver-uninstall = Copot pemasangan
store-driver-stays = Tetap ada: { $what }
store-driver-stays-headers = Header Linux
store-driver-removed = Dihapus: { $what }
store-driver-un-ask = Copot pemasangan { $name }?
store-driver-un-driver =
    { $count ->
        [0] Driver dihapus. Setelah itu komputer perlu dimulai ulang.
       *[other] Driver dan { $count } paket yang dipasang bersamanya dihapus. Setelah itu komputer perlu dimulai ulang.
    }
store-driver-un-both =
    { $count ->
        [0] Driver dan layanan latar belakangnya dihapus. Setelah itu komputer perlu dimulai ulang.
       *[other] Driver, layanan latar belakangnya, dan { $count } paket yang dipasang bersamanya dihapus. Setelah itu komputer perlu dimulai ulang.
    }
store-driver-un-service =
    { $count ->
        [0] Layanan latar belakang dihapus.
       *[other] Layanan latar belakang dan { $count } paket yang dipasang bersamanya dihapus.
    }
store-driver-not-offered = Berkas ini tidak berisi driver atau layanan latar belakang.
store-driver-unreadable = Paket tidak dapat dibaca.
store-driver-bad-path = Paket berisi jalur berkas yang mengarah ke luar tempatnya.
store-driver-arch = Paket ini untuk komputer { $arch }.
store-driver-trindle = Paket ini bagian dari Trindle.
store-driver-essential = Paket ini menyatakan dirinya esensial.
store-driver-debian-name = Debian punya paket bernama { $name }.
store-driver-no-lists = Daftar paket Debian tidak ada. Periksa pembaruan lebih dulu.
store-driver-removes-needed = Ini akan menghapus { $name }, yang dibutuhkan komputer.
store-driver-changes-needed = Perlu { $name } yang lebih baru. Perbarui komputer lebih dulu.
store-driver-replaces = Paket ini menggantikan { $name }.
store-driver-downgrade = Ini akan memasang versi paket yang lebih lama.
store-driver-elsewhere = Perlu { $name }, yang bukan dari Debian.
store-driver-overwrites = Ini akan menimpa { $file }.
store-driver-diverts = Paket ini menyingkirkan berkas milik paket lain.
store-driver-apt = Tidak dapat dipasang: { $why }
store-driver-not-regular = Berkas tidak dapat diserahkan.
store-driver-too-big = Paket terlalu besar.
store-driver-not-same = Berkas ini bukan berkas yang ditampilkan.
store-driver-snapshot-failed = Snapshot gagal dibuat.
store-driver-failed = { $name } tidak terpasang, dan sudah dihapus lagi.
store-driver-build = Driver tidak dapat dibangun untuk komputer ini, jadi sudah dihapus lagi.
store-driver-stuck = { $name } hanya terpasang sebagian. Copot pemasangannya dari Terpasang.
store-driver-diverted = { $name } menyingkirkan berkas sistem, jadi sudah dihapus lagi.
store-driver-not-listed = Itu tidak dipasang dari berkas.
store-driver-other-version = Versi yang terpasang sudah berubah, jadi tidak dihapus.
store-driver-takes-more = Menghapusnya juga akan menghapus { $name }.
store-driver-left = Langkah penghapusan miliknya sendiri gagal dan dilewati. Sebagian berkasnya mungkin tertinggal.
polkit-step-driver-take = Membaca paket driver
polkit-step-driver-install = Pasang { $name } untuk seluruh komputer dari { $file } ({ $code })
polkit-step-driver-remove = Copot pemasangan { $name } dari seluruh komputer
store-driver-snapshot-name = Sebelum memasang { $name }
