## The disk-password screen (src/unlock): shown while the computer starts, before any desktop. Its words are built into that small program on their own.

# Heading of the box when the question that came with it was empty.
unlock-title-default = Disk password
# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
unlock-title-encryption = Enter disk password
# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = Show
# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = Hide
# Key hint under the box: F1 restarts the computer.
unlock-restart = Restart
# Key hint under the box: F2 turns the computer off.
unlock-turn-off = Switch off
# Red line inside the card when Enter is pressed with nothing typed.
unlock-type-first = Type the password, then press Enter
# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = The security chip didn't unlock the disk. A BIOS update can cause that.
# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = To switch it on again, open Settings, Hardware, Use the chip again.
# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = The security chip wasn't found. It may be switched off in the BIOS.
# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = Switch it back on in the BIOS to start without the password.
# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = Enter PIN or disk password
# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = Incorrect PIN
# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = Too many incorrect PINs.
# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = The security chip is locked after too many incorrect PINs.

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = Start-up files changed, so the chip did not unlock the disk.

# Second line under unlock-start-changed.
unlock-start-changed-fix = Normal after an update.

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = Check the code on the phone first.

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = No code: start-up files changed.

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = Type the password only if Trindle said so.

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = New PIN, 6 to 12 digits

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = Repeat new PIN

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = Longer PIN needed. Esc skips.
