# Apps: the permission window (src/store/asking.rs).

## The permission window (src/store/asking.rs)

# Heading of the permission window, naming the app.
store-ask-title = Permissions for { $app }
# Under the list of switches in the permission window when all start off.
store-ask-above-off = Nothing allowed yet
# Tip of the button that turns every switch on.
store-ask-allow-all = Allow all
# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Keep choices

## What an app is allowed, the first time it opens (src/store/first_opening.rs)

# Heading over the list. $app is the app's name.
store-first-title = { $app } is allowed
# Beside a permission in place of a switch: the app has to ask while it runs.
store-first-asks = Asks first
# Beside the microphone in place of a switch: a Flathub app that can record by a way Flatpak has no switch for.
store-first-may-record = May be used
# Under a switch that was just changed.
store-first-next = From the next opening
store-first-close = Close

## The question when an app wants to record (src/store/mic_ask.rs)

# The question itself, over four buttons. $app is the app's name.
store-mic-asks = Allow { $app } to use the microphone?
# Under it once the app has stopped waiting: an answer then counts for its next try.
store-mic-late = { $app } stopped waiting. Once allowed, try again in { $app }.
store-mic-never = Never allow
# Until the app is closed.
store-mic-allow = Allow
store-mic-always = Always allow

## The question when an app did not open in its sandbox (src/store/sandbox_ask.rs)

# Heading. $app is the app's name.
store-sandbox-did-not-open = { $app } did not open in its sandbox
# What turning the sandbox off lets the app do. True, and as serious as it sounds.
store-sandbox-off-can = With the sandbox off, { $app } can read, change and delete everything in this account, and change what other apps are allowed.
# "May": it is not certain.
store-sandbox-on-may-not = With it on, { $app } may not open.
# The question itself, over the buttons No and Yes.
store-sandbox-turn-off = Turn the sandbox off?
# The same for an app from Flathub, which Flatpak never runs without a sandbox.
store-sandbox-flathub-can = Given everything Flatpak can allow, { $app } can read, change and delete everything in this account, and change what other apps are allowed. It is not the same as no sandbox, and may not be enough.
store-sandbox-flathub-may-not = Without it, { $app } may not open.
store-sandbox-flathub-allow = Allow everything Flatpak can?
store-sandbox-from-flathub = { $app }, from Flathub
store-sandbox-no = No
store-sandbox-yes = Yes
# Red, when Yes could not be saved; the sandbox is then still on.
store-sandbox-not-saved = Not saved
# Under the app's name: the package, its version and where it came from.
store-sandbox-from-debian = { $package } { $version }, from Debian
store-sandbox-from-github = { $package } { $version }, from github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }, from a file
store-sandbox-from-image = { $file }, from a file
# Notice, when an app that nobody pressed did not open. The title is store-sandbox-did-not-open.
store-sandbox-where = Its sandbox can be turned off in Settings, Permissions.
store-sandbox-flathub-where = More can be allowed in Settings, Permissions.

## Said by a notice when an app in a box lacks something

# Title: its launcher was pressed and the app is gone.
store-boxed-not-there = { $app } is not on this computer
store-boxed-not-there-package = It was uninstalled and its launcher was left behind.
store-boxed-not-there-file = Its file is gone: { $file }
# Title and words: an app ended at once because a part of it, or of the computer, is not there.
store-boxed-did-not-open = { $app } did not open
store-boxed-part-missing = Something it needs is missing.
# Title: an app that draws its windows the older way ended at once, and that is switched off for it.
store-boxed-older-off = { $app } may need its older windows
store-boxed-older-off-where = They are off for it in Settings, Permissions.
# Title: files were opened with an app and some were kept from it.
store-boxed-files-refused = { $n ->
        [one] { $app } was not given { $n } file
       *[other] { $app } was not given { $n } files
    }
store-boxed-files-refused-why = Links and system files are never handed to it.
# Title: the session's message bus could not be reached for the app.
store-boxed-no-bus = { $app } opened with parts missing
store-boxed-no-bus-why = Its file window, tray icon and notifications will not work.
# After an install: launchers that were not added. { $names } is a list of file names.
store-boxed-launchers-left = Not added to the apps, as another program has the same name or it cannot run in a box: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

# Notice, when a link pressed in an app did not open. The line under it is one of those below.
store-link-failed = { $app } could not open a link
store-link-no-browser = No browser is chosen. One can be chosen in Settings, Default apps.
store-link-no-mail = No mail app is chosen. One can be chosen in Settings, Default apps.
# $kind is what the link begins with, such as zoommtg.
store-link-no-app = No app opens { $kind } links.
# $opener is the program that opens the link.
store-link-not-started = { $opener } did not start.
# The link was of a kind that is never opened from an app's sandbox, such as a file.
store-link-kind = Links of that kind do not open from a sandbox.
store-link-many = Too many links at once.
# Question over an app's window, when a link in it would open another program. $app has the link, $opener opens it.
store-link-asks = { $app } wants to open { $opener }
# Button under store-link-asks. The other is store-sandbox-no.
store-link-open = Open
