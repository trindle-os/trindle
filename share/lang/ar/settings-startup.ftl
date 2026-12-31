# machine translated (Arabic), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = البدء عند تسجيل الدخول

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay بدء تلقائي تسجيل الدخول إقلاع تشغيل تأخير
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] لا يبدأ أي تطبيق عند تسجيل الدخول.
        [one] يبدأ { $name } عند تسجيل الدخول.
       *[many]
            { $count ->
                [zero] يبدأ { $count } تطبيق عند تسجيل الدخول.
                [one] يبدأ تطبيق واحد عند تسجيل الدخول.
                [two] يبدأ تطبيقان عند تسجيل الدخول.
                [few] تبدأ { $count } تطبيقات عند تسجيل الدخول.
                [many] يبدأ { $count } تطبيقًا عند تسجيل الدخول.
               *[other] يبدأ { $count } تطبيق عند تسجيل الدخول.
            }
    }{ $off ->
        [0] { "" }
        [zero] { "" }
        [one] { " " }وتطبيق آخر معطّل.
        [two] { " " }وتطبيقان آخران معطّلان.
        [few] { " " }و{ $off } تطبيقات أخرى معطّلة.
        [many] { " " }و{ $off } تطبيقًا آخر معطّل.
       *[other] { " " }و{ $off } تطبيق آخر معطّل.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = فورًا

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = بعد دقيقة

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = بعد دقيقتين

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [zero] فورًا
        [one] بعد ثانية واحدة
        [two] بعد ثانيتين
        [few] بعد { $n } ثوانٍ
        [many] بعد { $n } ثانية
       *[other] بعد { $n } ثانية
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = تأخير { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = البدء عند تسجيل الدخول

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = إزالة

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = تعذّر على Trindle إزالته، لذا لا يزال يبدأ عند تسجيل الدخول.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = يأتي مع النظام: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = لم يبدأ عند آخر تسجيل دخول: انتهى فورًا بالخطأ { $code }.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = لم يبدأ عند آخر تسجيل دخول: أُوقف فورًا.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = لم يبدأ عند آخر تسجيل دخول: لم يُعثر على برنامجه.

# Red words under the add card when something could not be added.
settings-startup-not-added = تعذّرت إضافته.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = ابحث في التطبيقات

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = أضف إلى بدء التشغيل

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = تعذّر على Trindle إضافته لأن التطبيق لم يعد مثبتًا.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = اختر برنامجًا

# Heading of the line for adding a command.
settings-startup-command = أمر

# Red words under the command line when nothing was typed.
settings-startup-command-empty = اكتب أمرًا، أو اختر برنامجًا.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = اختر برنامجًا

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = لا شيء يبدأ

# Title of the card listing what starts at login.
settings-startup-list-title = يبدأ عند تسجيل الدخول

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = يشغّل { $name }: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = اختر تطبيقًا مثبّتًا

# Name of the button that opens the box for typing a command.
settings-startup-open-command = اكتب أمرًا، أو اختر برنامجًا

# Heading of the line for adding an installed app.
settings-startup-app-heading = تطبيق مثبت

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = أمر أو برنامج

# Title of the card for adding an app.
settings-startup-add-title = أضف تطبيقًا
