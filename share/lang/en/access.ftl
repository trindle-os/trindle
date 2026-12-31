## What an app can be allowed to do. Each permission has a name (said after
## "asks for", as in "Weather asks for the internet and sound"), a title, and
## for some a warning.

access-network-name = the internet
access-sound-name = sound
access-microphone-name = the microphone
access-camera-name = the camera
access-sound-and-microphone-name = sound and the microphone
access-files-name = the Documents, Downloads, Pictures, Music, Videos and Desktop folders
access-home-name = everything in the home folder, including hidden settings files
access-devices-name = the camera and other plugged-in devices
access-bluetooth-name = Bluetooth devices such as headphones
access-notifications-name = notifications
access-background-name = starting at login
access-screen-name = pictures of the screen, what is copied, and typing as if it were the keyboard
access-x11-name = drawing its windows the older way, which lets it watch other older apps and what's typed in them
access-computer-name = working outside its box, with everything the account can reach
access-control-name = control of the keyboard, mouse and clipboard
access-capture-name = sharing the mouse and keyboard with another computer
access-copied-name = the files that are copied
access-summon-name = opening the ring over a full-screen window, as if the key were pressed
# Shown instead of access-summon-name when the desktop has the bar.
access-summon-name-bar = opening the bar's menu over a full-screen window, as if the key were pressed
access-listen-name = being reached by other computers on the local network
access-home-network-name = devices on the local network only
access-usb-devices-name = scanners and USB devices
access-expand-name = expanding short codes as they are typed
access-accessibility-name = reading every window aloud
access-float-name = keeping a button on the screen, above the windows
access-type-name = typing its words into the window in use and copying them, after its button or shortcut is pressed
access-selection-name = reading the words highlighted once, just after its shortcut or button is pressed
access-unnamed-name = something unnamed

access-flathub-everything-name = everything Flatpak can allow
access-flathub-everything-warning = Given everything Flatpak can allow, it can read, change and delete everything in this account, and change what other apps are allowed. It is not the same as no sandbox.
access-sandbox-off-name = opening with its sandbox off
access-sandbox-off-warning = With the sandbox off, it can read, change and delete everything in this account, and change what other apps are allowed. Its settings are then kept in the home folder, not in its sandbox.
access-control-warning = Types, clicks and reads what is copied as if the person were at the keyboard. Allow only for a trusted plugin.
# Said under control in the permission window for a plugin with a part that runs from login.
access-control-background = Its background part can move the mouse and type at any time.
access-capture-warning = While the pointer is on the other computer, everything typed and clicked is sent to the plugin. Allow only for a trusted plugin.
access-copied-warning = Reads exactly the files that are copied while allowed, and nothing else. Allow only for a trusted plugin.
access-summon-warning = Puts the ring, which takes everything typed, over a game or a film without a key being touched. Allow only for a trusted plugin.
# Shown instead of access-summon-warning when the desktop has the bar.
access-summon-warning-bar = Puts the bar's menu, which takes everything typed, over a game or a film without a key being touched. Allow only for a trusted plugin.
access-home-network-warning = Talks to every device on the local network, the router included, but not to the internet. Allow only for a trusted plugin.
access-usb-devices-warning = Uses the scanners and image devices that are plugged in at start, and no other USB device. Allow only for a trusted plugin.
access-expand-warning = Trindle watches what is typed for the plugin's codes and types its words in place. The plugin never sees what is typed. Allow only for a trusted plugin.
access-accessibility-warning = Reads everything on the screen. As with any screen reader, buttons can be pressed and text typed in other windows, though there is no keyboard or mouse of its own. Allow only for a trusted plugin.
access-type-warning = For ten minutes after its button or shortcut is pressed, types into the window in use and replaces what is copied. Never sees what is typed or copied. Allow only for a trusted plugin.
access-selection-warning = Reads the words highlighted in any window, which may be private, once each time its button or shortcut is pressed, within five seconds. Cannot change them. Allow only for a trusted plugin.

## Titles (for a tooltip) and the line under a switch, which says what switching it off means.
access-network-title = The internet
access-sound-title = Play sound
access-microphone-title = The microphone
access-camera-title = The camera
access-sound-and-microphone-title = Play sound and use the microphone
access-files-title = The Documents, Downloads, Pictures, Music, Videos and Desktop folders
access-home-title = Everything in the home folder, including hidden settings files
access-devices-title = Camera and other devices
access-bluetooth-title = Bluetooth devices
access-notifications-title = Show notifications
access-background-title = Start at login
access-screen-title = Take pictures of the screen, read what is copied and type as if it were the keyboard
access-x11-title = Draw its windows the older way, which lets it watch other older apps and what is typed in them
access-computer-title = Work outside its box, with everything the account can reach
access-sandbox-off-title = Open with its sandbox off
access-flathub-everything-title = Everything Flatpak can allow
access-control-title = Control the keyboard, mouse and clipboard
access-capture-title = Share mouse and keyboard
access-copied-title = Read copied files
access-summon-title = Open the ring over a full-screen window, as if the key were pressed
# Shown instead of access-summon-title when the desktop has the bar.
access-summon-title-bar = Open the bar's menu over a full-screen window, as if the key were pressed
access-listen-title = Reachable on local network
access-home-network-title = Reach local network
access-usb-devices-title = Use scanners and USB devices
access-expand-title = Expand short codes
access-accessibility-title = Read windows aloud
access-float-title = Keep a button on the screen
access-type-title = Type words into the window in use and copy them
access-selection-title = Read the words highlighted
access-unnamed-title = Unnamed access

## The few words on a plugin's row of the Permissions page.
access-note-acts-as-you = acts as the person at the keyboard
access-note-home-network = reaches every device on the local network
access-note-usb-devices = uses scanners and image devices
access-note-expand = types into windows
# On an app's own row in Permissions, as a sentence of its own.
access-note-sandbox-off = Sandbox off
access-note-flathub-everything = Everything Flatpak can allow
access-note-selection = reads highlighted words
access-note-accessibility = reads everything on the screen

access-listen-detail = { $ports }, from computers on the local network only. Needs internet access too.

## A request that is unusual for the kind of app that makes it.
access-unusual = Unusual for { $kind }. Only allow if the app's source can be trusted.
access-kind-terminal = a terminal
access-kind-calculator = a calculator
access-kind-photo = a photo app
access-kind-text-editor = a text editor
access-kind-browser = a web browser
access-kind-office = an office app
access-kind-graphics = a graphics app
access-kind-game = a game
access-kind-sound-video = a sound and video app
access-kind-programming = a programming tool
access-kind-utility = a utility
access-kind-other = an app like that
