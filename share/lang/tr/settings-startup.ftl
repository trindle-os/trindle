# machine translated (Turkish), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Oturum açılırken başlat

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay otomatik başlat açılış başlangıç oturum gecikme
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] Oturum açılırken hiçbir uygulama başlamaz.
        [one] { $name } oturum açılırken başlar.
       *[many]
            { $count ->
                [one] { $count } uygulama oturum açılırken başlar.
               *[other] { $count } uygulama oturum açılırken başlar.
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }Bir tane daha kapalı.
       *[other] { " " }{ $off } tane daha kapalı.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Hemen

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Bir dakika sonra

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = 2 dakika sonra

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] { $n } saniye sonra
       *[other] { $n } saniye sonra
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = { $name } için gecikme

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Oturum açılırken başlat

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Kaldır

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle bunu kaldıramadı, bu yüzden oturum açılırken hâlâ başlıyor.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Sistemle birlikte gelir: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = Son oturum açılışında başlamadı: { $code } hatasıyla hemen kapandı.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = Son oturum açılışında başlamadı: hemen durduruldu.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = Son oturum açılışında başlamadı: programı bulunamadı.

# Red words under the add card when something could not be added.
settings-startup-not-added = Eklenemedi.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Uygulama ara

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Başlangıca ekle

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Uygulama artık kurulu olmadığı için Trindle bunu ekleyemedi.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Bir program seç

# Heading of the line for adding a command.
settings-startup-command = Komut

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Bir komut yazın ya da bir program seçin.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Program seç

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Hiçbir şey başlamıyor

# Title of the card listing what starts at login.
settings-startup-list-title = Oturum açılırken başlayanlar

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } şunu çalıştırır: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Kurulu uygulama seç

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Bir komut yazın ya da bir program seçin

# Heading of the line for adding an installed app.
settings-startup-app-heading = Kurulu bir uygulama

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Komut ya da program

# Title of the card for adding an app.
settings-startup-add-title = Uygulama ekle
