# Settings: the Permissions page (src/settings/panels/permissions.rs).

## The Permissions page (src/settings/panels/permissions.rs)

# Name of the Permissions page, in the page list and as its heading.
settings-permissions-title = Permissions
# Words people may search for to find the Permissions page, separated by spaces.
settings-permissions-keywords = permissions allow privacy flatpak flathub sandbox internet network files sound microphone camera bluetooth notifications plugins deb x11 xwayland older programs steam wine java screen terminal computer thunderbolt usb4 dock devices outside notice downloads downloaded
# Red words when a permission could not be changed and nothing more is known.
settings-permissions-not-changed = Couldn't change the permission. Try again.
# Words beside a plugin when its change was saved but the plugin could not be started again.
settings-permissions-plugin-not-restarted = Saved, but Trindle couldn't restart the plugin. The change takes effect the next time it starts.
# Said beside an app, plugin or switch once a permission change is saved.
settings-permissions-saved = Saved
# On an app's row while its sandbox is off: its version, and that it is.
settings-permissions-version-and-note = { $version }. { $note }
# After the sandbox was turned on or off.
settings-permissions-next-opening = Saved. Counts from the next opening.
# A permission's name and what is true with it off, one after another in a card's help text: { $title } is the permission, { $words } what it means.
settings-permissions-title-and-words = { $title }: { $words }
# Under the Allow older programs switch.
settings-permissions-older-why = Each runs separately. If off, they won't open.
# Heading of the card with the switch for older programs.
settings-permissions-older = Older programs
# Label and tip of the switch that lets older programs open.
settings-permissions-allow-older = Open older programs
# Help text on the Thunderbolt and USB4 card when the ports only carry screens.
settings-permissions-lets-in-screens = The ports are only for screens, so no device can reach the computer's memory. Nothing to ask.
# Help text on the Thunderbolt and USB4 card when the ports only carry USB and screens.
settings-permissions-lets-in-usb = The ports are only for USB and screens, so no device can reach the computer's memory. Nothing to ask.
# Help text on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-lets-in-all = The ports let every device connect, so there is nothing to ask. The computer's firmware decides.
# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry screens.
settings-permissions-short-screens = Only screens use the ports.
# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry USB and screens.
settings-permissions-short-usb = Only USB and screens use the ports.
# Under Nothing to ask on the Thunderbolt and USB4 card, when the firmware lets every device in.
settings-permissions-short-firmware = The firmware lets every device connect.
# Under a package's name: its version number is { $v }.
settings-permissions-version = Version { $v }
# Under a plugin's name when it asks for nothing: its version number is { $v }.
settings-permissions-version-asks-nothing = Version { $v }. It asks for nothing.
# Under a plugin's name, with no full stop, since more may follow: its version number is { $v }, and { $notes } lists what it may do that matters most, such as "it can act as you and it can type into your windows".
settings-permissions-version-notes = Version { $v }: { $notes }
# Under a plugin's name: the words so far are { $sub }, then the ports it listens on in { $detail }.
settings-permissions-sub-listen = { $sub }. { $detail }
# Red words when a Thunderbolt or USB4 device could not be forgotten.
settings-permissions-not-forgotten = Couldn't remove the device. Try again.
# Heading of the Thunderbolt and USB4 card.
settings-permissions-thunder = Thunderbolt and USB4
# Help text of the Thunderbolt and USB4 card: { $about } is a further sentence, or nothing.
settings-permissions-thunder-about = Allowed Thunderbolt and USB4 devices always connect without asking. Remove a device to be asked again. { $about }
# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-ports = Ports
# Under The ports while the Thunderbolt and USB4 card is read.
settings-permissions-reading-ports = Checking the ports…
# Heading of a line on the Thunderbolt and USB4 card.
settings-permissions-devices-allowed = Devices allowed
# Under a line of the Thunderbolt and USB4 card while it is read.
settings-permissions-reading = Loading…
# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-memory-apart = Memory protection
# Heading of the line on the Thunderbolt and USB4 card when the computer has no such ports.
settings-permissions-no-ports = No Thunderbolt or USB4 ports
# Under Devices allowed when the computer has no Thunderbolt or USB4 ports.
settings-permissions-none-plug = No devices connect that way.
# Heading of the line on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-nothing-ask = Nothing to ask
# Under Devices allowed when the ports let every device in themselves.
settings-permissions-every-one = All of them. The ports decide.
# Help text of the Thunderbolt and USB4 card when the computer keeps devices away from memory.
settings-permissions-iommu = The computer also stops devices reaching other memory, so the risk is smaller. A removed device stays connected until unplugged.
# Help text of the Thunderbolt and USB4 card when the computer does not keep devices away from memory.
settings-permissions-no-iommu = A removed device stays connected until unplugged. Plugging it in again asks the question again.
# Heading of the line on the Thunderbolt and USB4 card that lists the devices.
settings-permissions-asked-before = Asked about new devices
# Red words when the list of allowed Thunderbolt devices could not be read: the reason is { $why }.
settings-permissions-devices-not-read = Trindle couldn't read the list of allowed devices: { $why }
# Shown when no Thunderbolt or USB4 device has been allowed always.
settings-permissions-no-device = No devices allowed yet
# Tip of the button that forgets an allowed Thunderbolt or USB4 device.
settings-permissions-forget-device = Remove device
# Name given to a Thunderbolt or USB4 device that has none.
settings-permissions-a-device = A Thunderbolt device
# Under an allowed device's name when its maker is not known.
settings-permissions-may-always = May always connect
# Under an allowed device's name: the maker is { $vendor }.
settings-permissions-made-by = Made by { $vendor }. May always connect.
# Headline while the list of apps is being read.
settings-permissions-reading-apps = Checking what apps may use…
# Headline while Flatpak is still answering: how many apps are listed.
settings-permissions-reading-each =
    { $n ->
        [one] Checking what { $n } app may use…
       *[other] Checking what { $n } apps may use…
    }
# Headline when no app or plugin is kept in a box of its own.
settings-permissions-no-apps = No apps or plugins in their own box
# Headline when exactly one app is kept in a box of its own.
settings-permissions-one-app = One app runs in its own box and can only use what Permissions allows.
# Headline: how many apps and plugins are kept in a box of their own.
settings-permissions-many-apps =
    { $n ->
        [one] { $n } app or plugin runs in its own box and can only use what Permissions allows.
       *[other] { $n } apps and plugins each run in their own box and can only use what Permissions allows.
    }
# Heading of the card for apps from Flathub.
settings-permissions-flathub-apps = Flathub apps
# Heading of the card for programs installed in their own folder.
settings-permissions-own-folder = Programs
# Heading of the card for plugins.
settings-permissions-plugins = Plugins
# Heading of the card for AppImages.
settings-permissions-appimages = AppImages
# Heading of the card for programs started from Folders.
settings-permissions-from-folders = Started from Folders
settings-permissions-other = Other settings
# Under a kind of app on the Permissions page when none is installed.
settings-permissions-none-installed = None installed
# Under a kind of app on the Permissions page when none has been run.
settings-permissions-none-run = None yet
settings-permissions-kind-tip = Kind of app
# Help text of the Plugins card (the information button).
settings-permissions-plugins-about = Plugins start with limits, and only what a plugin asks for can be allowed. A background plugin restarts straight away after a change.
# Typing codes card: every short code Trindle swaps for words as words are typed.
settings-permissions-codes = Typing codes
settings-permissions-codes-about = Short codes that Trindle replaces with words while typing. Each shows the plugin it comes from.
settings-permissions-codes-none = No active codes
# Line on the typing codes card when the plugins folder could not be read: the list may be missing codes.
settings-permissions-codes-unread-line = Couldn't read the plugins folder
# Red words under that line.
settings-permissions-codes-unread = Trindle couldn't read the plugins folder, so some codes may be missing.
# Button on a plugin's row: stops that plugin's codes.
settings-permissions-codes-off = Switch off { $name }'s codes
settings-permissions-codes-count =
    { $n ->
        [one] One code, { $id }
       *[other] { $n } codes, { $id }
    }
# A code's second line: what it types and who owns it.
settings-permissions-code-types = Types "{ $words }" for { $name }
settings-permissions-codes-more =
    { $n ->
        [one] One more code is active
       *[other] { $n } more codes are active
    }

## Programs outside a box, and downloaded files (src/settings/panels/outside_card.rs)

# Heading of the card for programs that are not in a box.
settings-outside-heading = Outside a box
# Help text of that card (the information button): what Trindle can and cannot do for them.
settings-outside-about = Trindle checks every few seconds and reports what it finds. It can't stop such programs, and may miss one that runs only briefly. Programs in a box can only use what the box allows.
# Label of the switch for the notice about the network.
settings-outside-network = Notify on network use
# Label of the switch for the notice about the person's files.
settings-outside-files = Notify on file access
# Tip of the round button that makes a program be said again; { $name } is the program.
settings-outside-forget = Remove { $name }
# Under a program marked fine for the network.
settings-outside-fine-network = Using the network is not reported.
# Under a program marked fine for the person's files.
settings-outside-fine-files = Having files open is not reported.
# The line in the card when no program is marked fine.
settings-outside-no-fine = No programs ignored
# Heading of the card for downloaded files.
settings-downloads-heading = Downloaded files
# Help text of that card (the information button).
settings-downloads-about = Files in Downloads, and files the browser marked as downloaded, open in a box. The program that opens one gets only that file, read-only, with no internet or folders. A browser's own Open button isn't covered, as it starts the program itself.
# Label of the switch that opens downloaded files in a box.
settings-downloads-box = Open in a box
# Tip of the switch that opens one type of downloaded file as normal; { $kind } is the type, such as pdf.
settings-downloads-normal = Open { $kind } files as normal
# Name of a file type in the list; { $kind } is the ending, such as pdf.
settings-downloads-type = { $kind } files
# The line in the card when no downloaded file has been opened in a box yet.
settings-downloads-none = No file types yet
# Behind the i beside a box's folders switch (AppImages and programs started from Folders); "this" and "it" are that switch.
settings-permissions-files-off-about = With this off, the app has access only to the file opened with it. Saving anywhere else needs it on.
