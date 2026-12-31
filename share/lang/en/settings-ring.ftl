# Settings page "Ring", named "Bar" where the bar is chosen: how the ring opens, notifications, the clipboard and voice control.

## Page (src/settings/panels/ring.rs)

# Name of the Settings page about the ring, in the list and as its heading, while the desktop has the ring.
settings-ring-title = Ring
# Words a person might type into the Settings search to find the ring page; separate them with spaces.
settings-ring-keywords = ring bar bottom taskbar panel menu favourites favorites launcher edge click hot corner voice speech windows open windows clipboard copy paste history forget notifications desktops workspaces virtual
## Opening the ring

# Line saying how many favourites the ring has; { $n } is the number.
settings-ring-favourites =
    { $n ->
        [one] { $n } favourite
       *[other] { $n } favourites
    }
# Title of the card about opening the ring.
settings-ring-opening = Opening the ring
## Notifications

# Heading of the switch line, and the spoken name of the switch, for showing notifications as they arrive.
settings-ring-notify-show = Show on arrival
# Heading of the list line, and the name of the list, for how long a notification stays.
settings-ring-notify-long = Time shown
# Heading of the list line, and the name of the list, for which corner notifications appear in.
settings-ring-notify-where = Location
# Title of the card about notifications.
settings-ring-notify-title = Notifications
## Clipboard

# Heading of the list line, and the name of the list, for when copied lines are forgotten.
settings-ring-clip-forget = Remove copied
# Heading of the line saying how many lines the clipboard holds now.
settings-ring-clip-now = Copied now
# Small words under that line; { $n } is how many lines are kept and { $pinned } how many of them are pinned.
settings-ring-clip-count =
    { $n ->
        [one] { $n } line, { $pinned } pinned
       *[other] { $n } lines, { $pinned } pinned
    }
# Title of the card about desktops.
settings-ring-desktops-title = Desktops
# Heading of the line, and the name of the list, for how many desktops there are.
settings-ring-desktops-count = Number of desktops
# Title of the card about the clipboard.
settings-ring-clip-title = Clipboard
## Voice

# Small words under the voice line while voice is being added.
settings-ring-voice-adding = Adding voice
# Small words under the voice line while its build tools are being removed.
settings-ring-voice-removing-tools = Removing build tools
# Small words under the voice line while voice is being removed.
settings-ring-voice-removing = Removing voice
# Heading of the voice line, and the spoken name of its switch.
settings-ring-voice-control = Voice control
# Heading of the line, and the name of its button, that removes voice.
settings-ring-voice-remove = Remove voice
# Words on the line offering to remove the build tools that stayed after voice was added.
settings-ring-voice-tools-left = Ready. Build tools are still installed.
# Name of the button that removes the build tools voice left behind.
settings-ring-voice-tools-remove = Remove build tools
# Name of the button that adds voice control to the computer.
settings-ring-voice-add = Add voice control
# Title of the card about voice.
settings-ring-voice-title = Voice
# Words beside the round progress dial while voice is being added.
settings-ring-voice-working-add = Adding voice
# Words beside the round progress dial while voice build tools are being removed.
settings-ring-voice-working-tools = Removing build tools
# Words beside the round progress dial while voice is being removed.
settings-ring-voice-working-remove = Removing voice

## Clipboard history choices (src/common/clipboard.rs)

# Choice in the list of when copied lines are forgotten: every time the computer restarts.
settings-ring-forget-reboot = Each time the computer restarts
# Choice in the list of when copied lines are forgotten: after a day.
settings-ring-forget-day = After a day
# Choice in the list of when copied lines are forgotten: after a week.
settings-ring-forget-week = After a week
# Choice in the list of when copied lines are forgotten: after two weeks.
settings-ring-forget-fortnight = After two weeks
# Choice in the list of when copied lines are forgotten: never.
settings-ring-forget-never = Never

# Heading of the switch line, and the spoken name of the switch, for showing a window's title under its picture when pointing at it in the ring.
settings-ring-names = Titles on hover
# Red words when voice could not be added.
settings-ring-voice-not-added = Trindle couldn't add voice.
# Red words when voice could not be removed.
settings-ring-voice-not-removed = Trindle couldn't remove voice.
# Red words when the build tools left after adding voice could not be removed.
settings-ring-voice-tools-not-removed = Trindle couldn't remove the build tools.

# Heading of the card that chooses between the ring and the bar.
settings-ring-where-title = Ring or bar
# Name of the choice between the ring and the bar.
settings-ring-where = Opens as
# A choice in the list of Opens as: the round ring.
settings-ring-where-ring = Ring
# A choice in the list of Opens as: the bar.
settings-ring-where-bar = Bar
# Heading of the switch line, and the spoken name of the switch, for showing window titles beside the icons on the bar.
settings-ring-bar-names = Titles on bar
# Heading of the line, and the spoken name of its list, that chooses which screens have the bar; shown only with more than one screen.
settings-ring-bar-screens = Screens with bar
# A choice in the list of Show the bar on: a bar along the foot of every screen.
settings-ring-bar-screens-every = Every screen
# A choice in the list of Show the bar on: one bar, on the main screen (Settings, Display). The other choices are the other screens by name.
settings-ring-bar-screens-main = Main screen only
