
# machine translated (Bengali), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = লগইনের সময় চালু

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay স্বয়ংক্রিয় চালু লগইন দেরি
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] লগইনের সময় কোনো অ্যাপ চালু হয় না।
        [one] { $name } লগইনের সময় চালু হয়।
       *[many]
            { $count ->
                [one] { $count }টি অ্যাপ লগইনের সময় চালু হয়।
               *[other] { $count }টি অ্যাপ লগইনের সময় চালু হয়।
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }আরও একটি বন্ধ রাখা আছে।
       *[other] { " " }আরও { $off }টি বন্ধ রাখা আছে।
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = সঙ্গে সঙ্গে

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = এক মিনিট পরে

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = ২ মিনিট পরে

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] { $n } সেকেন্ড পরে
       *[other] { $n } সেকেন্ড পরে
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = { $name }-এর দেরি

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = লগইনের সময় চালু

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = সরান

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle এটি সরাতে পারেনি, তাই লগইনের সময় এখনও চালু হবে।

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = সিস্টেমের সঙ্গে আসে: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = গত লগইনে চালু হয়নি: ত্রুটি { $code } দিয়ে সঙ্গে সঙ্গে বন্ধ হয়ে গেছে।

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = গত লগইনে চালু হয়নি: সঙ্গে সঙ্গে থামিয়ে দেওয়া হয়েছে।

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = গত লগইনে চালু হয়নি: এর প্রোগ্রাম পাওয়া যায়নি।

# Red words under the add card when something could not be added.
settings-startup-not-added = এটি যোগ করা যায়নি।

# Placeholder of the search box above the list of installed apps.
settings-startup-find = অ্যাপ খুঁজুন

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = স্টার্টআপে যোগ করুন

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle এটি যোগ করতে পারেনি, কারণ অ্যাপটি আর ইনস্টল করা নেই।

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = একটি প্রোগ্রাম বেছে নিন

# Heading of the line for adding a command.
settings-startup-command = কমান্ড

# Red words under the command line when nothing was typed.
settings-startup-command-empty = একটি কমান্ড লিখুন, অথবা একটি প্রোগ্রাম বেছে নিন।

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = প্রোগ্রাম বেছে নিন

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = কিছুই চালু হয় না

# Title of the card listing what starts at login.
settings-startup-list-title = লগইনের সময় চালু হয়

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } চালায়: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = ইনস্টল করা অ্যাপ বেছে নিন

# Name of the button that opens the box for typing a command.
settings-startup-open-command = একটি কমান্ড লিখুন, অথবা একটি প্রোগ্রাম বেছে নিন

# Heading of the line for adding an installed app.
settings-startup-app-heading = ইনস্টল করা একটি অ্যাপ

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = কমান্ড বা প্রোগ্রাম

# Title of the card for adding an app.
settings-startup-add-title = অ্যাপ যোগ করুন
