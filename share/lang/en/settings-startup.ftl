# Settings page "Start at login": apps that open by themselves when someone logs in.

## Page (src/settings/panels/startup.rs)

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Start at login
# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay

## Top sentence

# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] No apps start at login.
        [one] { $name } starts at login.
       *[many]
            { $count ->
                [one] { $count } app starts at login.
               *[other] { $count } apps start at login.
            }
    }{ $off ->
        [0] { "" }
        [one] { " " }One more is switched off.
       *[other] { " " }{ $off } more are switched off.
    }

## Delays

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Immediately
# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = After a minute
# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = After 2 minutes
# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
        [one] After { $n } second
       *[other] After { $n } seconds
    }

## Each app's line

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Delay for { $name }
# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Start at login
# Name of the minus button on an app's line that stops it starting at login.
settings-startup-stop = Remove
# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle couldn't remove it, so it still starts at login.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Included with the system: { $command }

## Did not start

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = Did not start at the last login: it ended immediately with error { $code }.
# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = Did not start at the last login: it was stopped immediately.
# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = Did not start at the last login: its program was not found.

## Adding

# Red words under the add card when something could not be added.
settings-startup-not-added = Couldn't add it.
# Placeholder of the search box above the list of installed apps.
settings-startup-find = Search apps
# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Add to startup
# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle couldn't add it, because the app is no longer installed.
# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser
# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Choose a program
# Heading of the line for adding a command.
settings-startup-command = Command
# Red words under the command line when nothing was typed.
settings-startup-command-empty = Type a command, or choose a program.
# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Choose program

## Cards

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Nothing starts
# Title of the card listing what starts at login.
settings-startup-list-title = Starts at login
# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } runs: { $command }
# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Choose installed app
# Name of the button that opens the box for typing a command.
settings-startup-open-command = Type a command, or choose a program
# Heading of the line for adding an installed app.
settings-startup-app-heading = An installed app
# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Command or program
# Title of the card for adding an app.
settings-startup-add-title = Add an app
