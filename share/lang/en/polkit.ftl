# Trindle's administrator password question, the box that asks for the
# password when a step needs the administrator (polkit's agent in src/polkit).
#
# Rules for new words: one key for each, a comment above saying where it is
# shown, sentence case, UK English, no em dashes, and never written inline in
# the code. Keys start with the part of Trindle that shows them.

## The password question (src/polkit/mod.rs)

# Heading of the card asking for the administrator's password.
polkit-title = Administrator password
# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = Password for { $user }
# Button that lets the step go ahead once the password is typed.
polkit-allow = Allow
# Button that stops the step and closes the question.
polkit-cancel = Cancel
# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = Incorrect password. Try again.
# Name a screen reader speaks for the password question window.
polkit-spoken = Password
# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] Another request is waiting.
       *[other] { $n } more requests are waiting.
    }

## Why Drives asks (src/polkit/mod.rs)

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Drives needs an administrator's password to take a snapshot before freeing up space.
# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Drives needs an administrator's password to switch the swap file off while it frees up space.
# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Drives needs an administrator's password to switch the swap file back on.

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Add person { $name }
polkit-step-password = Change password of { $name }
polkit-step-admin-on = Make { $name } an administrator
polkit-step-admin-off = Remove administrator rights from { $name }
polkit-step-delete = Delete person { $name } and their files
polkit-step-face = Change picture of { $name }
polkit-step-face-remove = Remove picture of { $name }
polkit-step-hands-clicker = Keep the clicking aid on at login
polkit-step-hands-clicker-off = Switch off the clicking aid
polkit-step-hands-plugin = Keep the mouse and keyboard choice for { $name }
polkit-step-hands-plugin-drop = Remove the mouse and keyboard choice for { $name }
polkit-step-chip-reseal = Renew disk unlock by chip
polkit-step-locale = Add language { $name }
polkit-step-locale-remove = Remove language { $name }
polkit-step-hostname = Rename computer to { $name }
polkit-step-apt-refresh = Check for Debian updates
polkit-step-apt-upgrade = Update Debian packages and Trindle
polkit-step-apt-upgrade-named =
    { $count ->
        [one] Update Debian package { $names } and Trindle
       *[other] Update { $count } Debian packages and Trindle: { $names }
    }
polkit-step-apt-upgrade-debian = Update Debian packages
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Update Debian package { $names }
       *[other] Update { $count } Debian packages: { $names }
    }
polkit-step-apt-upgrade-trindle = Update Trindle
polkit-step-source-add = Install { $name }
polkit-step-source-custom = Add software source { $name }
polkit-step-source-remove = Remove { $name }
polkit-step-charge-limit-on = Limit charging to 80%
polkit-step-charge-limit-off = Allow charging to 100%
polkit-step-boot-menu-shown = Show boot menu
polkit-step-boot-menu-hidden = Hide boot menu
polkit-step-update-checks-on = Switch update checks on
polkit-step-update-checks-off = Switch update checks off
polkit-step-security-updates-on = Switch automatic security updates on
polkit-step-security-updates-off = Switch automatic security updates off
polkit-step-auto-update-on = Switch auto update on
polkit-step-auto-update-off = Switch auto update off
polkit-step-radio-wifi = Switch Wi-Fi on
polkit-step-radio-bluetooth = Switch Bluetooth on
# Title of the password box before Bluetooth is switched off (Settings, Bluetooth; the ring).
polkit-step-bluetooth-off = Switch Bluetooth off
# Title of the password box before the computer stops being visible to Bluetooth devices nearby.
polkit-step-bluetooth-hide = Hide the computer from other devices
polkit-step-firewall-sharing-on = Allow other computers to reach shared folders
polkit-step-firewall-sharing-off = Block other computers from reaching shared folders
polkit-step-firewall-on = Switch firewall on
polkit-step-firewall-off = Switch firewall off
polkit-step-firewall-plugin = Open firewall ports for plugin { $name }
polkit-step-firewall-plugin-close = Close firewall ports of plugin { $name }
polkit-step-firewall-port-open = Open firewall port { $name }
polkit-step-firewall-port-close = Close firewall port { $name }
polkit-step-firmware-update = Update firmware
polkit-step-firmware-update-named = Update firmware of { $names }
polkit-step-tailscale-on = Switch Tailscale on
polkit-step-tailscale-off = Switch Tailscale off
polkit-step-remove = Remove { $name }
polkit-step-install = Install { $name }
polkit-step-flatpak-on = Install Flatpak
polkit-step-flatpak-off = Remove Flatpak and its apps
polkit-step-wifi-driver-install = Install Wi-Fi driver
polkit-step-dns-on = Switch private DNS on
polkit-step-dns-off = Switch private DNS off
polkit-step-dns-allow = Never block { $name }
polkit-step-dns-block = Block { $name } again
polkit-step-dns-provider = Use { $name } for private DNS
polkit-step-plugin-catalogue-restart = Restart plugin catalogue
polkit-step-snapshot-create = Take snapshot
polkit-step-snapshot-delete = Delete snapshot { $name }
polkit-step-snapshot-restore = Restore snapshot { $name }
polkit-step-snapshot-forget = Delete system kept after restore
polkit-step-zram-on = Switch compressed memory on
polkit-step-zram-off = Switch compressed memory off
polkit-step-home-snapshots-on = Switch home folder snapshots on
polkit-step-home-snapshots-off = Switch home folder snapshots off
polkit-step-home-snapshots-keep = Change how long home folder snapshots are kept
polkit-step-home-snapshots-clear = Delete all home folder snapshots
polkit-step-split-lock-on = Switch split lock slowing on
polkit-step-split-lock-off = Switch split lock slowing off
polkit-step-games-drive = Use drive for games
polkit-step-games-drive-forget = Stop using drive for games
polkit-step-voice-install = Install Voice
polkit-step-voice-remove = Remove Voice
polkit-step-voice-tools-remove = Remove Voice tools
polkit-step-mount = Mount { $name } share
polkit-step-unmount = Unmount { $name } share
polkit-step-unmount-all = Unmount all shares
polkit-step-sharing-setup = Set up folder sharing
polkit-step-sharing-password = Change sharing password
polkit-step-read-only-on = Switch system protection on
polkit-step-read-only-off = Switch system protection off
# Folders opening a shared folder on a computer not opened from before, asked by the root helper itself.
polkit-step-smb-new = Open a shared folder on a computer not used before
# Folders opening a shared folder on a computer outside the local network, asked by the root helper itself.
polkit-step-smb-outside = Open a shared folder outside the local network
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Change system settings
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } and { $n } more

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = Run { $name } as administrator
# The live system's installer asking for the password.
polkit-run-installer = Install Trindle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Run plugin { $name } as administrator
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (asked by { $asker })
# When only the program that asked is known.
polkit-asked-only-by = Administrator access for { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = Switch on automatic login for { $name }

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = Switch off automatic login for { $name }

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Move disk unlock to the chip

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Set disk password

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Show phone code
# What the password box says it is for: start-up files made again from the installed packages.
polkit-step-chip-repair = Repair start-up files

## The password asked before a switch that hands a program the person's standing (src/common/password_ask.rs)

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
polkit-ask-screen-reader = Switch on read aloud
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
polkit-ask-keyboard = Switch on the on-screen keyboard
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's maker and model, then its name in brackets.
polkit-ask-made-input = Treat { $name } as a real keyboard or mouse
# Title of the password box before a Bluetooth device is paired. $name is the device's address, then its name in brackets.
polkit-ask-pair = Pair { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Pair keyboard { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Pair mouse { $name }
# Title of the password box before a Bluetooth device is removed. $name is the device's address, then its name in brackets.
polkit-ask-forget = Remove { $name }
# Under the code shown over everything while a Bluetooth keyboard pairs: the code is typed on that keyboard.
polkit-pair-code = Type on the keyboard, then press Enter
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
polkit-ask-visible = Make the computer visible to other devices
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
polkit-ask-control = Let { $name } control the keyboard, mouse and clipboard
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
polkit-ask-capture = Let { $name } share the mouse and keyboard with another computer
# Title of the password box before a folder is shared with AI programs. $name is the folder.
polkit-ask-ai-share = Share { $name } with AI programs
# Over the password field of that box, when it is the person's own password.
polkit-ask-password = Password
# In red under the control when the password box was closed: the act was not done.
polkit-ask-not-given = Password not given
