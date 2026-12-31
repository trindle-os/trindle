# machine translated (Indonesian), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Kata sandi administrator

# Under the heading: whose password the box is for; the person's name comes in.
# SAFETY: needs a human review before it ships
polkit-password-for = Kata sandi untuk { $user }

# Button that lets the step go ahead once the password is typed.
# SAFETY: needs a human review before it ships
polkit-allow = Izinkan

# Button that stops the step and closes the question.
# SAFETY: needs a human review before it ships
polkit-cancel = Batal

# Said when the password typed is not accepted, and the question is asked again.
# SAFETY: needs a human review before it ships
polkit-not-accepted = Kata sandi salah. Coba lagi.

# Name a screen reader speaks for the password question window.
polkit-spoken = Kata sandi

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
       *[other] { $n } permintaan lain sedang menunggu.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Drive memerlukan kata sandi administrator untuk membuat snapshot sebelum memberi ruang.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Drive memerlukan kata sandi administrator untuk mematikan file swap saat memberi ruang.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Drive memerlukan kata sandi administrator untuk menyalakan kembali file swap.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Aktifkan pembaruan otomatis

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Matikan pembaruan otomatis

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Tambah orang { $name }

polkit-step-password = Ubah kata sandi { $name }

polkit-step-admin-on = Jadikan { $name } administrator

polkit-step-admin-off = Hentikan { $name } sebagai administrator

polkit-step-delete = Hapus orang { $name } dan berkasnya

polkit-step-face = Ubah gambar { $name }

polkit-step-face-remove = Hapus gambar { $name }
polkit-step-hands-clicker = Biarkan alat bantu klik aktif saat masuk
polkit-step-hands-plugin = Simpan pilihan mouse dan keyboard untuk { $name }

polkit-step-chip-reseal = Perbarui pembukaan disk dengan chip

polkit-step-locale = Tambah bahasa { $name }

polkit-step-locale-remove = Hapus bahasa { $name }

polkit-step-hostname = Ganti nama komputer menjadi { $name }

polkit-step-apt-refresh = Periksa pembaruan Debian

polkit-step-apt-upgrade = Perbarui paket Debian dan Trindle

polkit-step-apt-upgrade-named =
    { $count ->
       *[other] Perbarui { $count } paket Debian dan Trindle: { $names }
    }

polkit-step-apt-upgrade-debian = Perbarui paket Debian

polkit-step-apt-upgrade-debian-named =
    { $count ->
       *[other] Perbarui { $count } paket Debian: { $names }
    }

polkit-step-apt-upgrade-trindle = Perbarui Trindle

polkit-step-source-add = Pasang { $name }

polkit-step-source-custom = Tambah sumber perangkat lunak { $name }

polkit-step-source-remove = Hapus { $name }

polkit-step-charge-limit-on = Batasi pengisian daya hingga 80%

polkit-step-charge-limit-off = Izinkan pengisian daya hingga 100%

polkit-step-boot-menu-shown = Tampilkan menu boot

polkit-step-boot-menu-hidden = Sembunyikan menu boot

polkit-step-update-checks-on = Aktifkan pemeriksaan pembaruan

polkit-step-update-checks-off = Matikan pemeriksaan pembaruan

polkit-step-security-updates-on = Aktifkan pembaruan keamanan otomatis

polkit-step-security-updates-off = Matikan pembaruan keamanan otomatis

polkit-step-radio-wifi = Aktifkan Wi-Fi

polkit-step-radio-bluetooth = Aktifkan Bluetooth
polkit-step-bluetooth-off = Matikan Bluetooth
polkit-step-bluetooth-hide = Sembunyikan komputer dari perangkat lain

polkit-step-firewall-sharing-on = Izinkan komputer lain mengakses folder bersama

polkit-step-firewall-sharing-off = Cegah komputer lain mengakses folder bersama

polkit-step-firewall-on = Aktifkan firewall

polkit-step-firewall-off = Matikan firewall

polkit-step-firewall-plugin = Buka port firewall untuk plugin { $name }

polkit-step-firewall-plugin-close = Tutup port firewall plugin { $name }

polkit-step-firewall-port-open = Buka port firewall { $name }

polkit-step-firewall-port-close = Tutup port firewall { $name }

polkit-step-firmware-update = Perbarui firmware

polkit-step-firmware-update-named = Perbarui firmware { $names }

polkit-step-tailscale-on = Aktifkan Tailscale

polkit-step-tailscale-off = Matikan Tailscale

polkit-step-remove = Hapus { $name }

polkit-step-install = Pasang { $name }

polkit-step-flatpak-on = Pasang Flatpak

polkit-step-flatpak-off = Hapus Flatpak dan aplikasinya

polkit-step-wifi-driver-install = Pasang driver Wi-Fi


polkit-step-dns-on = Aktifkan DNS pribadi

polkit-step-dns-off = Matikan DNS pribadi

polkit-step-dns-allow = Jangan pernah blokir { $name }

polkit-step-dns-block = Blokir { $name } lagi

polkit-step-dns-provider = Gunakan { $name } untuk DNS pribadi

polkit-step-plugin-catalogue-restart = Mulai ulang katalog plugin

polkit-step-snapshot-create = Buat snapshot

polkit-step-snapshot-delete = Hapus snapshot { $name }

polkit-step-snapshot-restore = Pulihkan snapshot { $name }

polkit-step-snapshot-forget = Hapus sistem yang disimpan setelah pemulihan

polkit-step-zram-on = Aktifkan memori terkompresi

polkit-step-zram-off = Matikan memori terkompresi

polkit-step-home-snapshots-on = Aktifkan snapshot folder home

polkit-step-home-snapshots-off = Matikan snapshot folder home

polkit-step-home-snapshots-keep = Ubah lama penyimpanan snapshot folder home

polkit-step-home-snapshots-clear = Hapus semua snapshot folder home

polkit-step-split-lock-on = Aktifkan perlambatan split lock

polkit-step-split-lock-off = Matikan perlambatan split lock

polkit-step-games-drive = Gunakan drive untuk game

polkit-step-games-drive-forget = Berhenti menggunakan drive untuk game

polkit-step-voice-install = Pasang Voice

polkit-step-voice-remove = Hapus Voice

polkit-step-voice-tools-remove = Hapus alat Voice

polkit-step-mount = Kaitkan share { $name }

polkit-step-unmount = Lepaskan share { $name }

polkit-step-unmount-all = Lepaskan semua share

polkit-step-sharing-setup = Siapkan berbagi folder

polkit-step-sharing-password = Ubah kata sandi berbagi

polkit-step-read-only-on = Aktifkan perlindungan sistem

polkit-step-read-only-off = Matikan perlindungan sistem

# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Ubah pengaturan sistem

# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } dan { $n } lainnya

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = Jalankan { $name } sebagai administrator

# The live system's installer asking for the password.
polkit-run-installer = Pasang Trindle

# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Jalankan plugin { $name } sebagai administrator

# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (diminta oleh { $asker })

# When only the program that asked is known.
polkit-asked-only-by = Akses administrator untuk { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = Masukkan { $name } secara otomatis

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = Berhenti memasukkan { $name } secara otomatis

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Pindahkan pembukaan disk ke chip

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Atur kata sandi disk

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Tampilkan kode ponsel
polkit-step-chip-repair = Perbaiki berkas mulai
polkit-step-smb-new = Buka folder bersama di komputer yang belum pernah dipakai
polkit-step-smb-outside = Buka folder bersama di luar jaringan lokal
polkit-step-hands-clicker-off = Matikan alat bantu klik
polkit-step-hands-plugin-drop = Hapus pilihan mouse dan keyboard untuk { $name }

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Nyalakan bacakan
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Nyalakan keyboard layar
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = Anggap { $name } sebagai keyboard atau mouse asli
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = Pasangkan { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Pasangkan keyboard { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Pasangkan mouse { $name }
polkit-ask-forget = Lepas { $name }
polkit-pair-code = Ketik di keyboard, lalu tekan Enter
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Buat komputer terlihat oleh perangkat lain
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = Izinkan { $name } mengendalikan keyboard, mouse, dan papan klip
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = Izinkan { $name } berbagi mouse dan keyboard dengan komputer lain
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = Bagikan { $name } dengan program AI
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Kata sandi
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = Kata sandi tidak dimasukkan
