## The installer (src/installer): puts Trindle on a disk, and the welcome shown when it runs from a stick

## Window and steps along the top (src/installer/mod.rs)

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = Install { $name }
# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Welcome
# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Disk
# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Privacy
# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Password
# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Account
# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Ready
# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Installing
# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Done
# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Getting ready
# Red line at the foot when the installer's helper could not be started.
installer-no-start = Couldn't start the installer: { $why }
# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Couldn't read the plan.
# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Couldn't read the plan: { $why }
# Red line at the foot when the helper stopped without saying why.
installer-stopped = The installation stopped. Nothing more has been written.

## Foot of every page

# Name of the round button at the foot that goes back a page.
installer-back = Back
# Name of the main button at the foot that goes to the next page.
installer-next = Next
# Name of the main button at the foot of the Ready page that starts the install.
installer-install = Install
# Name of that button after one press, when a second press goes ahead.
installer-sure = Confirm install
# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Restart now
# Beside the keyboard test box on the first page.
installer-try-keyboard = Try the keyboard
# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Type to try keyboard
# Note beside Install after one press, when the second press writes beside another system.
installer-arm = Click again to install
# Note beside Install after one press, when the second press erases a whole disk.
installer-arm-erase = Click again to erase and install
# Note beside Next on the first page while no language is chosen.
installer-missing-language = Choose a language
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Choose Trindle's language
# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Choose a keyboard
# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Set time zone
# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Choose a disk
# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Reading the drives again
# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Type the same disk password twice
# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Enter a login name
# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Enter a computer name
# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Type the password twice
# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Choose Ring or Bar
# Warning in the foot of the account page when No is chosen for Flatpak: the Welcome installs browsers with Flatpak.
installer-flatpak-no-browser = No web browser will be installed

## First page: language, keyboard and time

# Title of the first page.
installer-welcome-title = Welcome to { $name }
# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Language
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Trindle's language
# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Keyboard
# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Time
# Under a card's head while nothing has been chosen in its list.
installer-select = Select

## Disk page

# Title of the disk page.
installer-disks-title = Disk for { $name }
# Sentence under the title of the disk page.
installer-disks-help = Replaces everything on the chosen disk, unless installing beside what is already there is chosen.
# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle found no disk it can use. It needs 20 GB. Some laptops hide the disk: set the BIOS storage mode to AHCI. If Windows is on it, set Windows up for AHCI first, or it won't start.
# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle couldn't find a disk that is big enough. It needs 20 GB.
# Name and words of the choice to erase a whole disk.
installer-disks-whole = Erase the whole disk
# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Share disk with { $what }
# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } is kept for the existing contents, and { $mine } is for Trindle
# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }
# Name of a partition with nothing on it.
installer-empty-space = Empty space
# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } and { $last }
# Under a disk's name: what is on it.
installer-disk-has = Has { $list } on it
# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Has { $list } on it, encrypted
# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = Has an encrypted system on it
# Under a disk's name: there is nothing on it.
installer-disk-empty = Empty
# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Has files on it, but no system Trindle recognises
# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Swap file, { $gb } GB
# Name of the switch that makes a swap file.
installer-swap-switch = Make swap file
# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Install Flatpak
# The two answers to that card's question.
installer-flatpak-yes = Yes
installer-flatpak-no = No
# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }
# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Secure Boot is on, so hibernating isn't possible, but a swap file still helps when memory runs short. It is made only if the disk has plenty of space.
# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = The space is too small for a swap file.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Smaller than the computer's memory, so it can't hibernate.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, enough to hibernate

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = Swap file size

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle is being installed

## Privacy page

# Title of the page about encrypting the disk.
installer-privacy-title = Disk encryption
# Head of the card with the three choices.
installer-privacy-locked = Disk lock
# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Don't encrypt
# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Encrypt, ask for password at start-up
# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Encrypt, unlock with TPM chip
# Head of the card about the TPM chip.
installer-privacy-about = TPM chip
# In the card about the chip, on a computer that has one.
installer-privacy-chip = The computer has a TPM chip. The first start after installing asks for the password once while the chip is set up. After that the chip unlocks the disk. Keep the password. It is needed if the chip is replaced or the disk is moved to another computer.
# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = The computer has no TPM chip that Trindle can use, so the password is asked for at every start.

## Disk password page

# Title of the disk password page.
installer-disk-title = Disk password
# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = Disk password
# Name of the round button that makes up a passphrase.
installer-disk-suggest = Suggest passphrase
# Label and name of the second box of a password, where it is typed again.
installer-same-again = Repeat password
# Red line under the password boxes when the two do not match.
installer-mismatch = The two passwords don't match.
# Head of the card that tells the person to write the password down.
installer-disk-write-down = Paper copy
# Words in that card.
installer-disk-write-down-text = Write the password down on paper and keep it somewhere safe, away from the computer. Without it, nobody can ever open the disk, and it cannot be recovered. A passphrase of four ordinary words is easy to type and hard to guess.

## Account page

# Title of the account page.
installer-you-title = User account
# Head of the card with the name boxes.
installer-account = Names
# Label and name of the box for the person's name.
installer-your-name = Full name
# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = John Smith
installer-user-name-example = john
installer-host-name-example = laptop
# Label and name of the box for the sign-in name.
installer-user-name = Login name
# Label and name of the box for the computer's name.
installer-host-name = Computer name
# Head of the card with the password boxes.
installer-your-password = Password
# Label and name of the first password box.
installer-password = Password
# Label of the strength meter and the name a screen reader gives it.
installer-strength = Password strength
# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Enter a login name.
# Red line under the account boxes: a name is too long.
installer-name-too-long = That name is too long.
# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Start with a letter a-z.
# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Use only a-z, 0-9, - and _.
# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = The system already uses that name.
# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Name the computer.
# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Use only letters, digits and -.
# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Guessed straight away.
# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] Guessed in about { $n } minute.
       *[other] Guessed in about { $n } minutes.
    }
# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] Guessed in about { $n } hour.
       *[other] Guessed in about { $n } hours.
    }
# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] Guessed in about { $n } day.
       *[other] Guessed in about { $n } days.
    }
# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] Would take about { $n } year to guess.
       *[other] Would take about { $n } years to guess.
    }
# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Would take longer than all of recorded history to guess.

## Ready page

# Title of the Ready page.
installer-ready-title = Ready to install
# Head of the card about security updates.
installer-ready-security = Security updates
# In the card about security updates.
installer-ready-security-text = { $name } installs Debian's security fixes every day. Switch off in Settings, About the computer.
# One line above Install: the software is free and open source, comes with no warranty, and installing accepts that.
installer-ready-notice = Free, open source software under the GNU GPL version 3, with no warranty.
# Sentence under the title when a whole disk will be replaced.
installer-ready-replaced = Everything on { $disk } will be replaced.
# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Everything on { $part } is kept, but back it up first. A power cut while it shrinks can lose files.
# Sentence under the title when no disk has been chosen.
installer-ready-none = No disk chosen
# Name of a row in the list: the whole disk will be used.
installer-ready-whole = The whole of { $disk }
# Words of that row.
installer-ready-whole-text = Everything on it is replaced by { $name }.
# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = Beside { $part }
# Words of that row.
installer-ready-beside-text = { $part } shrinks to { $size }, and { $name } is installed in the space that is freed.
# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = No disk
# Words of that row.
installer-ready-no-disk-text = Choose a disk.
# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = Not encrypted
# Words of that row.
installer-ready-plain-text = Anyone who takes the disk out can read it.
# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Encrypted
# Words of that row when a password is typed at each start.
installer-ready-locked-password = The password is typed at every start.
# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = The password is typed once, then the TPM chip unlocks the disk.
# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Plus a { $gb } GB swap file.
# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Needs a TPM chip that Trindle can use.
# Under the choices to let the TPM chip unlock the disk, on a computer that started the old BIOS way: the chip can never unlock the disk there.
installer-privacy-chip-bios = Needs UEFI start-up.
# Under the choices to let the TPM chip unlock the disk, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
installer-privacy-chip-32 = Needs 64-bit UEFI start-up.
# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = The computer has a TPM chip, which can unlock an encrypted disk.
# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = The computer has no TPM chip that Trindle can use.
# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle in { $trindle }, { $keyboard } keyboard, { $zone } time.

## Install page

# Title of the page shown while the install runs.
installer-installing-title = Installing { $name }
# Head of the card that holds the short tour.
installer-tour = A short tour

## Done page

# Title of the last page.
installer-done-title = { $name } installed
# Head of the card that repeats the warning about the disk password.
installer-done-keep = Disk password
# In that card when the TPM chip unlocks the disk.
installer-keep-chip = The disk is encrypted. The first start asks for the disk password once while the chip is set up, then the disk opens automatically. Write the password down on paper and keep it somewhere safe, away from the computer. Without it, nobody can ever open the disk.
# In that card when the password is typed at each start.
installer-keep-password = The disk is encrypted. If not done already, write the disk password down on paper and keep it somewhere safe, away from the computer. Without it, nobody can ever open the disk.

## Slides shown while the disk is written (src/installer/brand.rs)

# Title of the first slide.
installer-slide-ring = Everything in one circle
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Everything in one menu
# Words of the first slide.
installer-slide-ring-text = Move the pointer to the edge of the screen and click to open the ring. Programs are around the outside, and the time and the switches are in the middle.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Press the button at the left end of the bar, or the Super key, to open the menu. Programs are in the menu, with the sound and brightness sliders and the switches beside them.
# Title of the second slide.
installer-slide-snapshots = Undo a bad update
# Words of the second slide.
installer-slide-snapshots-text = Trindle takes a snapshot of the system before and after every software change. Restore the system to any of them in Settings, or from the boot menu if the computer won't start.
# Title of the third slide.
installer-slide-apps = Apps and backups
# Words of the third slide.
installer-slide-apps-text = Flathub apps, Debian's own apps, AppImages and software sources are all in one place, with backups that can be carried to another computer.
# Title of the fourth slide.
installer-slide-yours = Make it personal
# Words of the fourth slide.
installer-slide-yours-text = Choose light or dark, choose sounds, and use a clipboard with a history of what was copied.
# Title of the fifth slide.
installer-slide-small = Small and quiet
# Words of the fifth slide.
installer-slide-small-text = The desktop uses little memory and starts in a few seconds, so an older laptop performs well.

## The tour with pictures (src/installer/tour.rs)

# Title of the tour slide about the ring.
installer-tour-ring = The ring is the whole desktop
# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Click at the edge of the screen to open the ring
# Note on the ring picture, at the time.
installer-tour-ring-time = The time and date are in the middle
# Note on the ring picture, at the programs.
installer-tour-ring-programs = Programs are around the outside
# Note on the ring picture, at the switches.
installer-tour-ring-switches = Switches for sound, the screen, all apps, staying awake and switching off
# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = See what is open, use the clipboard, and show the desktop with one button
# Title of the tour slide about Settings.
installer-tour-settings = Settings, in plain words
# Note on the Settings picture, at Network.
installer-tour-settings-network = Join a Wi-Fi network in Network
# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Light or dark, at any time
# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Twenty colours, or type another
# Title of the tour slide about Apps.
installer-tour-apps = Apps, for everything else
# Note on the Apps picture, at the list.
installer-tour-apps-many = Thousands of free programs, from Flathub and Debian
# Note on the Apps picture, at updates.
installer-tour-apps-updates = Updates for everything, including Trindle itself
# Title of the tour slide about voice control.
installer-tour-voice = Talk to the computer
# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = Voice control is in Settings, then Ring
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = Voice control is in Settings, then Bar
# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Press Add voice control once. The download is about 150 MB and takes a few minutes
# Note on the voice picture, about what to say.
installer-tour-voice-say = Then tap the middle of the ring and say an app's name, “louder” or “Wi-Fi settings”
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Then press and hold the menu button and say an app's name, “louder” or “Wi-Fi settings”
# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = Speech is understood on the computer and never sent anywhere else
# Title of the tour slide about snapshots.
installer-tour-snapshots = Restore an earlier state
# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle takes a snapshot before every update
# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = If a problem occurs, restore from the boot menu

## The welcome shown when running from a stick (src/installer/welcome.rs)

# Name of the picture of the ring, and the head of its card.
installer-live-caption = The ring, with everything in it
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = The bar, with its menu
# Head of the card with the three first things to do.
installer-live-begin = Getting started
# Name of the first thing to do.
installer-live-open = Open the ring
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Open the menu
# Name of the second thing to do.
installer-live-speak = Use voice control
# Name of the third thing to do.
installer-live-tab = All in the ring
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = All in the menu
# The choice of the dark look.
installer-live-dark = Dark
# The choice of the light look.
installer-live-light = Light
# Name the screen reader gives to the choice between dark and light.
installer-live-look = Light or dark
# Words on the button, beside Install, that closes this window and, with the ring, opens it.
installer-live-around = Look around first
# Name of the main button that opens the installer.
installer-live-install = Install { $name }

## Words the root half sends to the window (src/installer/steps.rs)

# Foot of the install page while room is made on the disk.
installer-step-room = Partitioning the disk
# Foot of the install page while the disk is prepared.
installer-step-prepare = Preparing the disk
# Foot of the install page while a place is made beside another system.
installer-step-place = Creating partitions for Trindle
# Foot of the install page while the disk is looked at.
installer-step-check = Checking what is already on the disk
# Foot of the install page while another system is made smaller.
installer-step-smaller = Making the other system smaller
# Foot of the install page while the disk is encrypted.
installer-step-lock = Encrypting disk
# Foot of the install page while the TPM chip is set up.
installer-step-chip = Setting up the TPM chip
# Foot of the install page while the system is copied.
installer-step-copy = Copying Trindle onto the disk
# Foot of the install page while settings are written.
installer-step-settings = Writing the settings
# Foot of the install page while the person's account is made.
installer-step-account = Making the account
# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Removing files only needed on the USB stick
# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Adding Flatpak
# Foot of the install page while the start-up files are made.
installer-step-startup = Making the start-up files
# Foot of the install page while the boot menu is set up.
installer-step-boot = Setting up the boot menu
# Foot of the install page while snapshots are set up.
installer-step-snapshots = Setting up snapshots
# Foot of the install page at the very end.
installer-step-finishing = Finishing
# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } couldn't start: { $why }
# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } didn't finish. { $why }
# Red line at the foot: a file could not be written.
installer-write-failed = Couldn't write { $path }: { $why }
# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } is not a disk.
# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } is not a disk.
# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } is the stick Trindle is running from.
# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } is in use. Close whatever is using it, then choose it again.
# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = No disk was chosen.
# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindle can't use that login name.
# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Trindle can't use that computer name.
# Red line at the foot: the language cannot be used.
installer-bad-language = Trindle can't use that language.
# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Trindle can't use that keyboard.
# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Trindle can't use that time zone.
# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = That name has a character Trindle can't use.
# Red line at the foot: a password has a line break in it.
installer-bad-password = A password can't have a line break.
# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = The second part of the installer needs to run as root.
installer-already-running = Another installer is already running.
# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = The disk has no boot partition to share, so Trindle can't be installed alongside what is already on it.
# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle couldn't find the new partition.
# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = Couldn't read the size of { $part }.
# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle can't make { $fs } partitions smaller.
# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle can't make a partition of an unknown type smaller.
# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = A password is needed to encrypt the disk.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = A password of 4 to 12 digits would be read as the PIN.
# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Couldn't copy the system: { $why }
# Red line at the foot: the copy of the system failed.
installer-copy-failed = Couldn't copy the system. { $why }
# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = There isn't enough disk space for a swap file.
# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle couldn't read where the swap file is on the disk.
# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle couldn't identify the new partitions.
# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Couldn't set the time zone: { $why }
# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle couldn't install the boot menu.
# Said beside how far the install has got, once it has started.
installer-started = Installing
# The button that ends an install under way.
installer-halt = Stop
# Beside Stop after its first press.
installer-halt-sure = Stop installing? The disk's old contents have already been erased.
# While an install is being stopped.
installer-halting = Stopping
# When Stop could not let go of the disk.
installer-halt-stuck = Trindle couldn't release the disk. Restart the computer to try again.
# The copy is done and the person is still answering.
installer-step-waiting = Copied. Waiting for the remaining settings.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle needs at least 1 GB of memory, and the computer has less.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = Disk encryption needs UEFI start-up, which the computer doesn't use.
# Beside the disabled Next button on the privacy page, and as the reason the install will not start, when the TPM chip is chosen on a computer whose UEFI firmware is 32-bit.
installer-chip-needs-64 = The TPM chip needs 64-bit UEFI start-up, which the computer doesn't have.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = Windows on { $part } was hibernated or shut down with fast start-up. Making it smaller now could lose its files. Start Windows, choose Restart, then try again.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle is installed, but it couldn't set up snapshots: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle is installed, but it couldn't add the snapshots to the boot menu: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Not everything was set up
# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle couldn't make a passphrase. Type one instead.
# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } is not the disk that was shown. Choose the disk again.
# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = The firmware is 32-bit, so Trindle needs the whole disk.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } does not use a GPT partition table, so Trindle can't be installed alongside what is already on it.
# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = The boot partition on the disk is too small to share, so Trindle can't be installed alongside what is already on it.
# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle is installed, but it couldn't make the swap file: { $why }
# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle couldn't identify { $dev } after setting it up.
# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Everything on { $disk } will be replaced ({ $holds }).
# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }
# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } stopped before it finished: { $why }
# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = The TPM chip couldn't be set up, so the disk asks for its password each time the computer starts.
# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle is installed, but the disk password screen may use an American keyboard.
# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle is installed, but it couldn't switch on the login screen: { $why }
# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle is installed, but Flatpak couldn't be added: { $why }
# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak is added, but its parts will stay when it is switched off: { $why }
# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = the packages for Flatpak on the stick can't be read
# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle is installed, but the stick's copy of Flatpak is still on the disk: { $why }
# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle is installed, but it won't install its own updates yet: { $why }
# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle is installed, but daily snapshots of the home folder are off. Switch them on in Settings, Snapshots.
# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle is installed, but it couldn't add itself to the computer's start-up list: { $why }
# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Couldn't remove the stick's account { $user } from the new system.

## Chip and PIN, and the desktop row of the last page

# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Encrypt, unlock with TPM chip and PIN
# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = The computer has a TPM chip. The first start after installing asks for the password once while the chip is set up. After that the chip unlocks the disk when the PIN is typed, and locks itself after a few incorrect PINs. Keep the password. It is needed if the PIN is lost, the chip is replaced or the disk is moved to another computer.
# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN
# Label and name of the second box, where the PIN is typed again.
installer-pin-again = Repeat PIN
# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = The PIN must be 6 to 12 digits.
# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = The two PINs don't match.
# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Type the same PIN twice
# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = A PIN of 6 to 12 digits is needed for the chip.
# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = The password is typed once, then the TPM chip unlocks the disk with the PIN.
# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = The disk is encrypted. The first start asks for the disk password once while the chip is set up, then the chip unlocks the disk with the PIN. Write the password down on paper and keep it somewhere safe, away from the computer. Without it, nobody can ever open the disk.
# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = With Flatpak.
# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Without Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle beta
# Line under the beta heading.
installer-beta-line = Feedback is welcome.
# Button in the beta note that opens the report window.
installer-beta-send = Report a problem or give feedback
