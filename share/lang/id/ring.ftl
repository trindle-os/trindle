
# machine translated (Indonesian), not yet reviewed by a person.

# Tip and name of the round button that closes or puts away a ring panel, a notice or a battery card.
ring-close = Tutup

# Tip and name of a button that opens what is shown (a notification's drive, a notification's program).
ring-open = Buka

# Said in the middle of the ring when Close is chosen on a plugin's icon and none of its windows are open.
ring-plugin-not-open = Tidak ada yang terbuka untuk ditutup

# Name of the line or button that opens Settings from the ring (plugin menus, the ring's own tools).
ring-settings = Pengaturan


# Line of a plugin's tray icon menu that shows its floating button again after it was closed.
ring-float-show = Tampilkan tombol

# Button of the small window a plugin's menu line opens to ask for words: runs the line with the words typed.
ring-float-ask-save = Simpan

# Button of the same window: shuts it and runs nothing.
# SAFETY: needs a human review before it ships
ring-float-ask-cancel = Batal

# First line of the ring's --help, printed in a terminal.
ring-cli-usage = Penggunaan:

# Second line of the ring's --help, printed in a terminal: the command and where options go; the command's name is filled in.
ring-cli-command = { $program } [OPSI…]

# Line of the ring's --help, printed in a terminal, above the list of options.
ring-cli-options = Opsi:

# Help for the ring's --say option, printed in a terminal.
ring-cli-say = Jalankan perintah suara dari teks tanpa mikrofon

# Help for the ring's --background option, printed in a terminal.
ring-cli-background = Mulai tanpa tampil, agar pembukaan pertama langsung terjadi

# Help for the ring's --show-desktop option, printed in a terminal.
ring-cli-show-desktop = Sembunyikan semua jendela untuk menampilkan desktop, atau tampilkan kembali (Super+D)

# Help for the ring's --listen option, printed in a terminal.
ring-cli-listen = Buka ring yang sudah mendengarkan perintah suara, seperti yang dilakukan pintasan keyboard
# Help for the ring's --listen option, printed in a terminal.
# Shown instead of ring-cli-listen when the desktop has the bar.
ring-cli-listen-bar = Buka menu Bilah yang sudah mendengarkan perintah suara, seperti yang dilakukan pintasan keyboard

# Help for the ring's --all option, printed in a terminal.
ring-cli-all = Buka ring dengan semua aplikasi ditampilkan di sekelilingnya
# Help for the ring's --all option, printed in a terminal.
# Shown instead of ring-cli-all when the desktop has the bar.
ring-cli-all-bar = Buka menu Bilah dengan semua aplikasi ditampilkan

# Help for the ring's --power option, printed in a terminal.
ring-cli-power = Buka pilihan daya ring: keluar, mulai ulang, dan matikan
# Help for the ring's --power option, printed in a terminal.
# Shown instead of ring-cli-power when the desktop has the bar.
ring-cli-power-bar = Buka pilihan daya Bilah: keluar, mulai ulang, dan matikan

# Help for the ring's --favourites option, printed in a terminal.
ring-cli-favourites = Buka halaman favorit di Pengaturan

# Help for the ring's --restyle option, printed in a terminal.
ring-cli-restyle = Terapkan tampilan baru dari Pengaturan sekarang juga (terang atau gelap, atau warna aksen baru)

# Help for the ring's --corners option, printed in a terminal.
ring-cli-corners = Siapkan lagi titik sentuh di sudut atas

# Help for the ring's --notes option, printed in a terminal.
ring-cli-notes = Pindahkan kendali keyboard ke notifikasi di layar (Super+N)

# Help for the ring's --float option, printed in a terminal.
ring-cli-float = Pindahkan kendali keyboard ke tombol mengambang sebuah plugin, lalu ke yang berikutnya (Super+B)

# Error printed in a terminal when the ring is given an option it does not know.
ring-cli-unknown = opsi tidak dikenal { $option }

# Error printed in a terminal when --say is given no words.
ring-cli-missing-say = argumen untuk --say tidak ada
# Error printed in a terminal when --say or --listen is run other than by a keyboard shortcut.
ring-cli-key-only = --say dan --listen hanya berfungsi dari pintasan papan ketik

# Tip of the round button on an app's menu that removes the app.
# SAFETY: needs a human review before it ships
ring-uninstall = Copot pemasangan

# Line that replaces the uninstall button while the app is being removed.
# SAFETY: needs a human review before it ships
ring-uninstalling = Mencopot pemasangan

# Line that replaces the uninstall button once the app is removed.
# SAFETY: needs a human review before it ships
ring-uninstalled = Sudah dicopot

# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
ring-take-off = Lepas dari ring
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
# Shown instead of ring-take-off when the desktop has the bar.
ring-take-off-bar = Lepas dari bilah

# Line that replaces that button while the app is being taken off the ring.
ring-taking-off = Melepas

# Line that replaces that button once the app is off the ring.
ring-taken-off = Sudah dilepas

# Name of the ring's round button that opens Apps.
ring-tool-apps = Aplikasi

# Name of the ring's round button that opens Activity.
ring-tool-activity = Aktivitas

# Name of the ring's round button that opens Drives.
ring-tool-drives = Drive

# Name of the ring's round button that takes a screenshot.
ring-tool-screenshot = Tangkapan layar

# Name of the ring's round button that opens the clipboard page.
ring-tool-clipboard = Papan klip

# Name of the ring's round button that opens the notifications page.
ring-tool-notifications = Notifikasi

# Name of the ring's round button that starts the magnifier.
ring-tool-magnifier = Kaca pembesar

# Name of the ring's round button that picks a colour from the screen.
ring-tool-eye-dropper = Pipet warna

# Name of the ring's round button that opens the report a problem window.
ring-tool-report = Laporkan masalah atau beri masukan

# Line in the ring when the item that was pressed is not there any more.
ring-gone = Itu sudah tidak ada lagi.

# Line in the ring when nothing could open the item that was pressed.
ring-could-not-open = Trindle tidak dapat membukanya.

# Line in the ring while it listens to a spoken command.
ring-listening = Mendengarkan… Ucapkan perintah.

# Line in the ring while it works out what was said.
ring-working-out = Memproses…

# Answer to the spoken command to close windows when none are open.
ring-nothing-to-close = Tidak ada yang ditutup

# Answer to the spoken question what the time is: the time as 24 hour clock, then the weekday, day and month.
ring-voice-time = Sekarang { $time } pada { $date }

# Answer to the spoken command to change brightness when the screen has no brightness control.
ring-brightness-fixed = Kecerahan tidak dapat diubah dari ring
# Answer to the spoken command to change brightness when the screen has no brightness control.
# Shown instead of ring-brightness-fixed when the desktop has the bar.
ring-brightness-fixed-bar = Kecerahan tidak dapat diubah dari Bilah

# Answer to the spoken command for the on-screen keyboard when it is not installed.
ring-keyboard-missing = Keyboard di layar belum terpasang

# Screen reader name of the ring of open windows.
ring-open-windows = Jendela terbuka

# Tip of the button on a window's menu that brings a minimised window back.
ring-window-restore = Pulihkan

# Tip of the button on a window's menu that minimises it.
ring-window-minimise = Minimalkan

# Tip of the button on a window's menu that brings a maximised window back to its size.
ring-window-restore-size = Pulihkan ukuran

# Tip of the button on a window's menu that maximises it.
ring-window-maximise = Maksimalkan

# Tip of the button on a window's menu that moves the window to another desktop; { $n } is that desktop's number.
ring-window-move-desktop = Pindahkan ke desktop { $n }
# Tip of the marked button on a window's menu for the desktop the window is on; { $n } is its number.
ring-window-on-desktop = Di desktop { $n }
# Tip of the ring's desktops button; { $n } is the desktop showing and { $count } how many there are.
ring-desktops = Desktop { $n } dari { $count }
# Tip of a button in the ring's card of desktops that goes to that desktop; { $n } is its number.
ring-desktop-go = Buka desktop { $n }
# Tip of the button on a window's menu that stops a program that does not answer.
# SAFETY: needs a human review before it ships
ring-window-force-close = Paksa tutup

# Name and screen reader name of the button in the ring that shows every app.
ring-all-apps = Semua aplikasi
ring-bar-letters = Aplikasi menurut huruf pertama

# Name of the ring's round button that opens the power page.
ring-power = Daya

# Screen reader description of the ring's power button.
ring-power-spoken = Keluar, mulai ulang atau matikan

# Screen reader name of the ring's results while something is typed.
ring-finding = Mencari { $typed }

# Screen reader name of the time and date in the middle of the ring; pressing it opens Settings, Date and time.
ring-date-time = Tanggal dan waktu

# Tip of the button on an app's menu that opens another window of an app already running.
ring-new-window = Jendela baru

# Tip of the button on an app's menu that closes its windows.
ring-close-window =
    { $n ->
       *[other] Tutup semua { $n } jendela
    }

# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
ring-star-unpin = Lepas sematan dari ring
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
# Shown instead of ring-star-unpin when the desktop has the bar.
ring-star-unpin-bar = Lepas sematan dari bilah

# Tip of the star on the menu of a favourite app: removes it from the favourites.
# SAFETY: needs a human review before it ships
ring-star-remove = Lepas dari favorit

# Tip of the star on the menu of an app: adds it to the favourites.
ring-star-add = Tambahkan ke favorit

# Screen reader name of the red button that shows why an uninstall failed.
ring-not-done = Tampilkan alasan

# Note on an app's menu when the middle of the ring has no room for another favourite; the number is how many it holds.
ring-middle-full = Maksimum { $n } favorit tercapai

# Choice on the ring's power page: lock the screen.
ring-power-lock = Kunci

# Choice on the ring's power page: start the screensaver.
ring-power-screensaver = Screensaver

# Choice on the ring's power page: put the computer to sleep.
ring-power-suspend = Tidur

# Choice on the ring's power page: hibernate.
ring-power-hibernate = Hibernasi

# Choice on the ring's power page: log out.
# SAFETY: needs a human review before it ships
ring-power-log-out = Keluar

# Choice on the ring's power page: restart the computer.
# SAFETY: needs a human review before it ships
ring-power-restart = Mulai ulang

# Choice on the ring's power page: turn the computer off.
# SAFETY: needs a human review before it ships
ring-power-shut-down = Matikan

# Line in the ring when a spoken or typed power choice needs a click to confirm.
# SAFETY: needs a human review before it ships
ring-power-only-click = Klik untuk mengonfirmasi.

# Line in the ring when something other than the person tried to shut the computer down.
ring-power-only-own = Matikan dengan mouse atau papan ketik komputer itu sendiri.

# Line in the ring when the power page closed because a program pressed a key.
# SAFETY: needs a human review before it ships
ring-power-closed = Halaman daya tertutup karena sebuah program mengirim penekanan tombol.

ring-startup-add = Mulai saat masuk

ring-startup-remove = Berhenti mulai saat masuk

# Help for the option that opens the shortcut list, or closes it when it is showing.
ring-cli-shortcuts = Tampilkan atau sembunyikan daftar pintasan keyboard (Super dan K, kecuali diubah di Pengaturan)

# Tip on the app menu's red button when removing the app did not work.
ring-uninstall-failed = Tidak dapat mencopot pemasangannya.

# Shorter name of the Sound and video piece of All apps, for when the full name does not fit along it.
ring-category-media-short = Suara

# Line in the ring when a spoken command, such as turning the sound down, did not work.
ring-voice-failed = Tidak dapat menjalankan perintah itu.

# Said under the ring when sleep, log out, restart or shut down is pressed while Trindle is being installed.
ring-power-installing = Trindle sedang dipasang. Tunggu sampai selesai.

# Help for the option that moves the keyboard onto the bar.
ring-cli-bar = Pindahkan kendali keyboard ke bilah, saat dipakai (Super+T)

# Screen reader name of the bar.
ring-bar = Bilah

# Choice on the right click of a tool in the bar's tools list: take it out of the list.
ring-bar-hide = Sembunyikan

# Tip and screen reader name of the bar button with a spanner, which opens the list of tools; also the list's name.
ring-bar-tools = Alat
# Choice on the right click of a hidden tool in the bar's tools list: list it again.
ring-bar-unhide = Tampilkan
# Tip of the eye at the top of the bar's tools list, which shows the hidden tools too, greyed; and while they show.
ring-bar-eye-on = Tampilkan yang tersembunyi
ring-bar-eye-off = Sembunyikan yang tersembunyi
# Said by the screen reader after the name of a hidden tool in the bar's tools list.
ring-bar-hidden-said = tersembunyi

# Tip and screen reader name of the bar button with a star and a list, which opens the list of every favourite; also the list's name.
ring-bar-favourites = Favorit
# Tip of the button at the head of a favourite's menu with the bar: keep it on the bar as an icon, or take it off (it stays a favourite).
ring-bar-keep = Simpan di bilah
ring-bar-take-off = Lepas dari bilah
# Said by the screen reader after the name of a favourite kept on the bar, in the favourites list.
ring-bar-kept-said = di bilah
# Red line above the bar when a tool was hidden or put back but the choice could not be saved, so the strip is as it was.
ring-bar-tools-not-kept = Tidak tersimpan. Bilah tetap seperti semula.

# Choice on the menu of a tray icon the bar does not show: put it back on the bar.
ring-bar-add = Tampilkan

# Said by the screen reader after a window's title on the bar, parted by commas: the window is in front, put away, or asking to be looked at.
ring-bar-window-front = di depan

ring-bar-window-minimised = diminimalkan

ring-bar-window-attention = butuh perhatian

# Tip of the button at the end of the bar's windows when they do not all fit; it opens the rest.
ring-bar-more-windows =
    { $count ->
       *[other] { $count } jendela lagi
    }

# Screen reader name of the clock on the bar: the time, then the date.
ring-bar-clock = { $time }, { $date }

# Screen reader name of the bar's menu of apps.
ring-bar-menu = Aplikasi

# Tip of the app menu button that starts the app on the second graphics card; shown only on a computer with two.
ring-other-gpu = Pakai kartu grafis lainnya
ring-layout = Tata letak: { $name }
