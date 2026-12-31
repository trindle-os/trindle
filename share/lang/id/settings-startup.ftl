
# machine translated (Indonesian), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Mulai saat masuk

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay mulai masuk otomatis jeda tunda
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] Tidak ada aplikasi yang dimulai saat masuk.
        [one] { $name } dimulai saat masuk.
       *[many]
            { $count ->
               *[other] { $count } aplikasi dimulai saat masuk.
            }
    }{ $off ->
        [0] { "" }
       *[other] { " " }{ $off } lainnya dimatikan.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Langsung

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Setelah semenit

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = Setelah 2 menit

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
       *[other] Setelah { $n } detik
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Jeda untuk { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Mulai saat masuk

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Lepas

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle tidak bisa menghapusnya, jadi aplikasi ini masih mulai saat masuk.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Bawaan sistem: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = Tidak berjalan saat masuk terakhir: langsung berakhir dengan galat { $code }.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = Tidak berjalan saat masuk terakhir: langsung dihentikan.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = Tidak berjalan saat masuk terakhir: programnya tidak ditemukan.

# Red words under the add card when something could not be added.
settings-startup-not-added = Tidak bisa menambahkannya.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Cari aplikasi

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Tambahkan ke mulai otomatis

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle tidak bisa menambahkannya, karena aplikasi tidak lagi terpasang.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Pilih program

# Heading of the line for adding a command.
settings-startup-command = Perintah

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Ketik perintah, atau pilih program.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Pilih program

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Tidak ada yang dimulai

# Title of the card listing what starts at login.
settings-startup-list-title = Mulai saat masuk

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } menjalankan: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Pilih aplikasi terpasang

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Ketik perintah, atau pilih program

# Heading of the line for adding an installed app.
settings-startup-app-heading = Aplikasi terpasang

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Perintah atau program

# Title of the card for adding an app.
settings-startup-add-title = Tambah aplikasi
