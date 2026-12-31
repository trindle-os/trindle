# The About this computer page of Settings: the computer's name, what it is made of, what runs on it and how long it takes to start.

## About (src/settings/panels/about.rs)

# Name of the About page in the Settings side bar and its title.
settings-about-title = About the computer
# Words the Settings search matches the About page by, in lower case.
settings-about-keywords = hostname computer name network name about system version debian trindle memory ram processor cpu disk graphics screen model kernel rolling release activity running programs busy task manager system monitor disks drives usb space updates upgrade check automatic automatically security fixes
# What is shown when a fact about the computer cannot be found.
settings-about-unknown = Unknown
# The processor line; model is its name and cores how many threads it runs at once.
settings-about-processor =
    { $cores ->
        [one] { $model }, { $cores } thread
       *[other] { $model }, { $cores } threads
    }
# The graphics line for an Intel graphics chip.
settings-about-gpu-intel = Intel graphics
# The graphics line for an AMD graphics chip.
settings-about-gpu-amd = AMD graphics
# The graphics line for an NVIDIA graphics chip.
settings-about-gpu-nvidia = NVIDIA graphics
# The graphics line inside a virtual machine.
settings-about-gpu-virtual = Virtual machine graphics
# The graphics line for a graphics chip of a kind Trindle does not name.
settings-about-gpu-other = Other graphics
# One screen in use: its size in pixels and how many times a second it redraws.
settings-about-screen = { $width } × { $height } at { $hz } Hz
# Figure on the memory tile: how much memory is in use now; amount is like 5.0 GB.
settings-about-in-use = { $amount } in use
# Figure on the disk tile: how much disk is free; amount is like 290 GB.
settings-about-free = { $amount } free
# Words under the figure on the memory and disk tiles: the whole size; amount is like 16 GB.
settings-about-of = of { $amount }
# The sentence at the top of About; version is Trindle's version and on is how long the computer has been on, like "3 hours".
settings-about-said = Trindle { $version }. Switched on for { $on }.
# The same sentence at the top of About when the disk is nearly full.
settings-about-said-full = Trindle { $version }. Switched on for { $on }. The disk is nearly full.
# How long a start took, under a minute, in the list of starts; n is like 9.8.
settings-about-boot-seconds = { $n } seconds
# How long a start took, a minute or more, in the list of starts; n is like 1:05.2.
settings-about-boot-minutes = { $n } minutes
# How long the computer has been switched on, under an hour.
settings-about-up-minutes =
    { $n ->
        [one] { $n } minute
       *[other] { $n } minutes
    }
# How long the computer has been switched on, under two days.
settings-about-up-hours =
    { $n ->
        [one] { $n } hour
       *[other] { $n } hours
    }
# How long the computer has been switched on, two days or more.
settings-about-up-days =
    { $n ->
        [one] { $n } day
       *[other] { $n } days
    }
# Red words under the computer name box when the name is not allowed.
settings-about-name-bad = Use letters, numbers and hyphens only. Don't start or end with a hyphen.
# Words under the computer name box while the password window is open.
settings-about-name-waiting = Waiting for the password…
# Red words under the computer name box when renaming failed.
settings-about-name-failed = Couldn't rename the computer.
# Words under the computer name box after renaming worked.
settings-about-name-done = Open programs use the new name after the next login.
# Placeholder and spoken name of the typing box for the computer's name.
settings-about-name-entry = Computer name
# Tip of the save button beside the computer name box.
settings-about-rename = Rename computer
# Bold line of the computer name setting.
settings-about-name = Computer name
# Heading of the card with the computer's name.
settings-about-name-group = Name
# Heading of the card about the computer's hardware.
settings-about-hardware = Computer
# Heading of the card with the switch for looking for updates.
settings-about-updates = Updates
# Bold line of the switch for looking for updates by itself; also the switch's name for a screen reader.
settings-about-updates-by-itself = Check for updates
# Words under the Check for updates switch while the password window is open.
settings-about-updates-waiting = Waiting for the password…
# Bold line of the switch for Debian's security fixes; also the switch's name for a screen reader.
settings-about-security = Security updates
# Warning line under the Security updates switch when it is off.
settings-about-security-off = Security fixes are no longer installed automatically.
# Heading of the card about the software.
settings-about-software = Software
# Bold line naming Trindle's compositor.
settings-about-sw-compositor = Trindle's own compositor
# Bold line saying how many apps are installed; n is the count.
settings-about-sw-apps =
    { $n ->
        [one] { $n } app
       *[other] { $n } apps
    }
# Heading of the card with the ways to Activity and Drives.
settings-about-more = More detail
# Bold line of the setting that opens Activity.
settings-about-activity = Running programs
# Tip of the arrow that opens the Activity program.
settings-about-activity-name = Activity
# Bold line of the setting that opens Drives.
settings-about-drives = Drives and space
# Tip of the arrow that opens the Drives program.
settings-about-drives-name = Drives
# Red words under the start-up times line when the file could not be saved.
settings-about-times-failed = Trindle couldn't save the start-up times to Downloads.
# First line of the saved start-up times file: the two columns, separated by a comma.
settings-about-times-heading = Date and time,Seconds
# File name of the saved start-up times, in Downloads.
settings-about-times-file = Trindle start-up times.csv
# Words under the start-up times line after the file was saved; file is the file's name.
settings-about-times-saved = In Downloads, as { $file }
# Label of the word button that saves every start-up time.
settings-about-times-save = Save
# Spoken name of the Save button for the start-up times.
settings-about-times-save-spoken = Save every start-up time to Downloads
# Bold line of the setting that saves the start-up times.
settings-about-times-keep = Save each start time
# Heading of the card with the last ten start-up times.
settings-about-times = Last ten start-ups
# Heading of the memory tile.
settings-about-memory = Memory
# Heading of the disk tile.
settings-about-disk = Disk

## Problem reports card (src/settings/panels/report_card.rs)

# Heading of the card on About that holds the switch and the optional names for problem reports.
settings-about-reports = Problem reports
# Switch: whether Trindle asks about problems and about sharing reports. Name of the switch for the screen reader too.
settings-about-reports-offer = Offer to send reports
# Box for the optional Buildmorphic username, also its name for the screen reader. Buildmorphic is a name.
settings-about-reports-name = Buildmorphic username
# Box for the optional GitHub name, also its name for the screen reader. GitHub is a name.
settings-about-reports-github = GitHub name
# Name of the round button that opens the Buildmorphic community website, and of its line.
settings-about-reports-community = Community
# Said under the switch when it is turned off and reports that were waiting to be sent were deleted; n is how many.
settings-about-reports-deleted =
    { $n ->
        [one] Switched off. { $n } waiting report was deleted.
       *[other] Switched off. { $n } waiting reports were deleted.
    }
# Said in red under the switch when it is turned off but some waiting reports could not be deleted; n is how many.
settings-about-reports-kept =
    { $n ->
        [one] Switched off, but { $n } waiting report couldn't be deleted.
       *[other] Switched off, but { $n } waiting reports couldn't be deleted.
    }
# Said in red under the switch when it is turned off but the Reporting add-on could not delete the reports it keeps; the reason follows.
settings-about-reports-addon-kept = Switched off, but the Reporting add-on's waiting reports weren't deleted.
