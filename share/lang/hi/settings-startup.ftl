
# machine translated (Hindi), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = लॉगिन पर शुरू

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay ऑटोस्टार्ट स्टार्टअप शुरू लॉगिन अपने-आप देरी
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] लॉगिन पर कोई ऐप शुरू नहीं होता।
        [one] { $name } लॉगिन पर शुरू होता है।
       *[many]
            { $count ->
                [one] { $count } ऐप लॉगिन पर शुरू होता है।
               *[other] { $count } ऐप लॉगिन पर शुरू होते हैं।
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }एक और बंद है।
       *[other] { " " }{ $off } और बंद हैं।
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = तुरंत

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = एक मिनट बाद

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = 2 मिनट बाद

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] { $n } सेकंड बाद
       *[other] { $n } सेकंड बाद
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = { $name } के लिए देरी

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = लॉगिन पर शुरू करें

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = हटाएँ

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle इसे हटा नहीं सका, इसलिए यह अब भी लॉगिन पर शुरू होता है।

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = सिस्टम के साथ आता है: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = पिछले लॉगिन पर शुरू नहीं हुआ: यह तुरंत त्रुटि { $code } के साथ बंद हो गया।

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = पिछले लॉगिन पर शुरू नहीं हुआ: इसे तुरंत रोक दिया गया।

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = पिछले लॉगिन पर शुरू नहीं हुआ: इसका प्रोग्राम नहीं मिला।

# Red words under the add card when something could not be added.
settings-startup-not-added = इसे जोड़ा नहीं जा सका।

# Placeholder of the search box above the list of installed apps.
settings-startup-find = ऐप खोजें

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = स्टार्टअप में जोड़ें

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle इसे जोड़ नहीं सका, क्योंकि ऐप अब इंस्टॉल नहीं है।

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = कोई प्रोग्राम चुनें

# Heading of the line for adding a command.
settings-startup-command = कमांड

# Red words under the command line when nothing was typed.
settings-startup-command-empty = कोई कमांड लिखें, या कोई प्रोग्राम चुनें।

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = प्रोग्राम चुनें

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = कुछ भी शुरू नहीं होता

# Title of the card listing what starts at login.
settings-startup-list-title = लॉगिन पर शुरू होते हैं

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } यह चलाता है: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = इंस्टॉल किया हुआ ऐप चुनें

# Name of the button that opens the box for typing a command.
settings-startup-open-command = कोई कमांड लिखें, या कोई प्रोग्राम चुनें

# Heading of the line for adding an installed app.
settings-startup-app-heading = इंस्टॉल किया हुआ ऐप

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = कमांड या प्रोग्राम

# Title of the card for adding an app.
settings-startup-add-title = ऐप जोड़ें
