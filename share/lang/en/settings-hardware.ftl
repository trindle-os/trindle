# Settings, Hardware page: the computer's devices by kind and which ones have no working driver.

## The page (src/settings/panels/hardware.rs)

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = Hardware
# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = hardware devices drivers driver firmware pci usb graphics sound network bluetooth storage camera keyboard mouse missing problem chip
# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
        [one] { $n } device has a working driver.
       *[other] All { $n } devices have working drivers.
    }
# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
        [one] { $n } device needs attention.
       *[other] { $n } devices need attention.
    }
# Card names, one for each kind of device.
settings-hardware-kind-graphics = Graphics
settings-hardware-kind-sound = Sound
settings-hardware-kind-network = Network
settings-hardware-kind-bluetooth = Bluetooth
settings-hardware-kind-storage = Storage
settings-hardware-kind-input = Keyboards and mice
settings-hardware-kind-camera = Cameras
settings-hardware-kind-other = Other
# Under a device that works; name is the driver's name.
settings-hardware-driver = Working. Driver: { $name }
# Under a device that works when the driver's name is not known.
settings-hardware-working = Working
# Under a device that has no driver.
settings-hardware-no-driver = No driver
# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = Missing firmware
# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = No driver in use
# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = Unknown device { $id }

## The security chip card: moving the disk to the new chip lock, using the chip again after a refusal or a change, the phone code

# Card name.
settings-hardware-chip = Security chip
# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = The chip didn't unlock the disk at start, so it asked for the password. A BIOS update is a common cause.
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = The disk has no chip key, so it asks for the password.
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = Needs UEFI start-up.
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = Needs 64-bit UEFI start-up.
# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = Use the chip again
# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = Disk password
# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = New PIN
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = Repeat PIN
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = The PINs do not match.
# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = Cancel
# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = Type the disk password first.
# Beside the line while it works.
settings-hardware-chip-waiting = Setting up the chip
# Once it worked.
settings-hardware-chip-done = The chip will unlock the disk from the next start.

## The Wi-Fi driver card, shown when a Broadcom Wi-Fi chip needs Broadcom's driver and its copy is on this computer (src/settings/panels/hardware/wifi_driver.rs)

# Card name.
settings-hardware-wl = Wi-Fi driver
# The card's line.
settings-hardware-wl-line = Broadcom's Wi-Fi driver
# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Install Wi-Fi driver
# Beside the line while it installs.
settings-hardware-wl-working = Installing Wi-Fi driver
# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = Installed. If Wi-Fi doesn't show in Network, restart.
# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = The Wi-Fi driver wasn't installed.
# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = Password for the blue screen
# Beside the line while the driver's key is made ready for the blue screen.
# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = Restart to finish, following the steps below.
# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = Waiting for the disk password. Until then, the chip unlocks as before.
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = After the move, each new kernel or start-up loader asks for the disk password once.
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = The next start asks for the disk password once.

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = Move

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = Forgotten password

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = New disk password

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = Repeat

# Button that sets the new disk password.
settings-hardware-chip-set-password = Set password

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = The passwords do not match.

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = Type a new disk password.

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = Moved. The chip unlocks the disk from the next start.

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = Password set.

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = Start-up files changed outside an update.
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = This start isn't Trindle's usual one.
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Secure Boot's keys changed. Without a firmware update, someone may have tampered with the computer.
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot is off. Turn it on in the BIOS to use the chip.
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = Firmware and Secure Boot's keys changed. Without a firmware update, someone may have tampered with the computer.
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = Approve key change
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = Approve changes
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = The chip no longer opens the disk.
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = Firmware or a card's driver changed. Without a firmware update or a new card, someone may have tampered with the computer.
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = Approve firmware change
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = Repair start-up files
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = Repaired. Restart the computer.
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = Disk header changed outside Trindle.
settings-hardware-chip-older-left = Older key not removed

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = Phone code

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = Show code
