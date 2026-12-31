
# machine translated (German), not yet reviewed by a person.

# Heading of the box when the question that came with it was empty.
# SAFETY: needs a human review before it ships
unlock-title-default = Festplattenpasswort

# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
# SAFETY: needs a human review before it ships
unlock-title-encryption = Datenträger-Passwort eingeben

# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = Anzeigen

# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = Verbergen

# Key hint under the box: F1 restarts the computer.
# SAFETY: needs a human review before it ships
unlock-restart = Neu starten

# Key hint under the box: F2 turns the computer off.
# SAFETY: needs a human review before it ships
unlock-turn-off = Ausschalten

# Red line inside the card when Enter is pressed with nothing typed.
# SAFETY: needs a human review before it ships
unlock-type-first = Gib das Passwort ein und drücke dann die Eingabetaste

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = Der Sicherheitschip hat die Festplatte nicht entsperrt. Ein BIOS-Update kann die Ursache sein.

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = Zum Einschalten: Einstellungen, Hardware, Chip wieder verwenden.

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = Sicherheitschip nicht gefunden. Vielleicht ist er im BIOS aus.

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = Schalte ihn im BIOS wieder ein, um ohne Passwort zu starten.

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = PIN oder Festplattenpasswort eingeben

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = Falsche PIN

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = Zu viele falsche PINs.

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = Der Sicherheitschip ist nach zu vielen falschen PINs gesperrt.

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = Startdateien geändert, daher hat der Chip die Festplatte nicht entsperrt.

# Second line under unlock-start-changed.
unlock-start-changed-fix = Nach einem Update normal.

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = Zuerst den Code auf dem Telefon prüfen.

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = Kein Code: Startdateien geändert.

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = Passwort nur eingeben, wenn Trindle es angekündigt hat.

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = Neue PIN, 6 bis 12 Ziffern

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = Neue PIN wiederholen

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = Längere PIN nötig. Esc überspringt.
