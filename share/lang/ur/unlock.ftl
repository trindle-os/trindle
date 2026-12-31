
# machine translated (Urdu), not yet reviewed by a person.

# SAFETY: needs a human review before it ships
# Heading of the box when the question that came with it was empty.
unlock-title-default = ڈسک کا پاس ورڈ

# SAFETY: needs a human review before it ships
# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
unlock-title-encryption = ڈسک کا پاس ورڈ درج کریں

# SAFETY: needs a human review before it ships
# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = دکھائیں

# SAFETY: needs a human review before it ships
# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = چھپائیں

# Key hint under the box: F1 restarts the computer.
unlock-restart = دوبارہ شروع کریں

# Key hint under the box: F2 turns the computer off.
unlock-turn-off = بند کریں

# SAFETY: needs a human review before it ships
# Red line inside the card when Enter is pressed with nothing typed.
unlock-type-first = پاس ورڈ لکھیں، پھر Enter دبائیں

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = سیکیورٹی چپ نے ڈسک نہیں کھولی۔ BIOS اپ ڈیٹ سے ایسا ہو سکتا ہے۔

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = سیٹنگز، ہارڈ ویئر میں "چپ دوبارہ استعمال کریں" دبائیں۔

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = سیکیورٹی چپ نہیں ملی۔ ہو سکتا ہے BIOS میں بند ہو۔

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = پاس ورڈ کے بغیر شروع کرنے کے لیے اسے BIOS میں دوبارہ آن کریں۔

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = PIN یا ڈسک کا پاس ورڈ درج کریں

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN غلط ہے

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = بہت زیادہ غلط PIN۔

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = بہت زیادہ غلط PIN کے بعد سیکیورٹی چپ لاک ہو گئی ہے۔

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = اسٹارٹ اپ فائلیں بدل گئیں، اس لیے چپ نے ڈسک نہیں کھولی۔

# Second line under unlock-start-changed.
unlock-start-changed-fix = اپ ڈیٹ کے بعد یہ معمول ہے۔

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = پہلے فون پر کوڈ کی تصدیق کریں۔

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = کوڈ نہیں: اسٹارٹ اپ فائلیں بدل گئیں۔

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = پاس ورڈ صرف تب لکھیں جب Trindle نے پہلے بتایا ہو۔

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = نیا PIN، 6 سے 12 ہندسے

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = نیا PIN دوبارہ لکھیں

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = لمبا PIN درکار ہے۔ Esc سے چھوڑیں۔
