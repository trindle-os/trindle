# machine translated (Hindi), not yet reviewed by a person.

# Heading of the box when the question that came with it was empty.
unlock-title-default = डिस्क पासवर्ड

# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
unlock-title-encryption = डिस्क का पासवर्ड डालें

# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = दिखाएँ

# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = छिपाएँ

# Key hint under the box: F1 restarts the computer.
unlock-restart = फिर चालू करें

# Key hint under the box: F2 turns the computer off.
unlock-turn-off = बंद करें

# Red line inside the card when Enter is pressed with nothing typed.
unlock-type-first = पासवर्ड लिखें, फिर Enter दबाएँ

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = सुरक्षा चिप ने डिस्क नहीं खोली। BIOS अपडेट से ऐसा हो सकता है।

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = दोबारा चालू करने के लिए: सेटिंग्स, हार्डवेयर, चिप फिर इस्तेमाल करें।

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = सुरक्षा चिप नहीं मिली। शायद BIOS में बंद है।

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = पासवर्ड के बिना शुरू करने के लिए इसे BIOS में चालू करें।

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = PIN या डिस्क का पासवर्ड डालें

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN गलत है

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = बहुत ज़्यादा गलत PIN।

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = बहुत ज़्यादा गलत PIN के बाद सुरक्षा चिप लॉक हो गई है।

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = स्टार्ट-अप फ़ाइलें बदल गईं, इसलिए चिप ने डिस्क अनलॉक नहीं की।

# Second line under unlock-start-changed.
unlock-start-changed-fix = अपडेट के बाद यह सामान्य है।

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = पहले फ़ोन पर कोड जाँचें।

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = कोई कोड नहीं: स्टार्ट-अप फ़ाइलें बदल गईं।

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = पासवर्ड तभी लिखें जब Trindle ने पहले बताया हो।

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = नया PIN, 6 से 12 अंक

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = नया PIN दोबारा लिखें

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = लंबा PIN चाहिए। Esc से छोड़ें।
