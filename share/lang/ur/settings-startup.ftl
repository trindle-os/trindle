
# machine translated (Urdu), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = لاگ ان پر شروع

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay شروع لاگ ان خودکار تاخیر
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] کوئی ایپ لاگ ان پر شروع نہیں ہوتی۔
        [one] { $name } لاگ ان پر شروع ہوتی ہے۔
       *[many]
            { $count ->
                [one] { $count } ایپ لاگ ان پر شروع ہوتی ہے۔
               *[other] { $count } ایپس لاگ ان پر شروع ہوتی ہیں۔
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }ایک اور بند ہے۔
       *[other] { " " }{ $off } مزید بند ہیں۔
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = فوراً

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = ایک منٹ بعد

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = 2 منٹ بعد

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] { $n } سیکنڈ بعد
       *[other] { $n } سیکنڈ بعد
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = { $name } کے لیے تاخیر

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = لاگ ان پر شروع کریں

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = ہٹائیں

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = اسے ہٹایا نہیں جا سکا، اس لیے یہ اب بھی لاگ ان پر شروع ہوتی ہے۔

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = نظام کے ساتھ آتا ہے: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = پچھلے لاگ ان پر شروع نہیں ہوئی: فوراً غلطی { $code } کے ساتھ بند ہو گئی۔

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = پچھلے لاگ ان پر شروع نہیں ہوئی: اسے فوراً روک دیا گیا۔

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = پچھلے لاگ ان پر شروع نہیں ہوئی: اس کا پروگرام نہیں ملا۔

# Red words under the add card when something could not be added.
settings-startup-not-added = اسے شامل نہیں کیا جا سکا۔

# Placeholder of the search box above the list of installed apps.
settings-startup-find = ایپس تلاش کریں

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = اسٹارٹ اپ میں شامل کریں

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = اسے شامل نہیں کیا جا سکا، کیونکہ ایپ اب انسٹال نہیں ہے۔

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = کوئی پروگرام چنیں

# Heading of the line for adding a command.
settings-startup-command = کمانڈ

# Red words under the command line when nothing was typed.
settings-startup-command-empty = کمانڈ لکھیں، یا پروگرام چنیں۔

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = پروگرام چنیں

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = کچھ شروع نہیں ہوتا

# Title of the card listing what starts at login.
settings-startup-list-title = لاگ ان پر شروع ہوتی ہیں

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } یہ چلاتی ہے: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = انسٹال شدہ ایپ چنیں

# Name of the button that opens the box for typing a command.
settings-startup-open-command = کمانڈ لکھیں، یا پروگرام چنیں

# Heading of the line for adding an installed app.
settings-startup-app-heading = انسٹال شدہ ایپ

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = کمانڈ یا پروگرام

# Title of the card for adding an app.
settings-startup-add-title = ایپ شامل کریں
