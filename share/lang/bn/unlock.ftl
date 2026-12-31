# machine translated (Bengali), not yet reviewed by a person.

# Heading of the box when the question that came with it was empty.
# SAFETY: needs a human review before it ships
unlock-title-default = ডিস্কের পাসওয়ার্ড

# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
# SAFETY: needs a human review before it ships
unlock-title-encryption = ডিস্কের পাসওয়ার্ড দিন

# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = দেখান

# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = লুকান

# Key hint under the box: F1 restarts the computer.
unlock-restart = রিস্টার্ট

# Key hint under the box: F2 turns the computer off.
unlock-turn-off = বন্ধ করুন

# Red line inside the card when Enter is pressed with nothing typed.
# SAFETY: needs a human review before it ships
unlock-type-first = পাসওয়ার্ড লিখুন, তারপর Enter চাপুন

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = নিরাপত্তা চিপ ডিস্কটি আনলক করেনি। BIOS আপডেটে এমন হতে পারে।

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = আবার চালু করতে যান সেটিংস, হার্ডওয়্যার, চিপ আবার ব্যবহার করুন।

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = নিরাপত্তা চিপ পাওয়া যায়নি। BIOS-এ বন্ধ থাকতে পারে।

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = পাসওয়ার্ড ছাড়া চালু করতে BIOS-এ এটি আবার চালু করুন।

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = PIN বা ডিস্কের পাসওয়ার্ড দিন

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN ভুল

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = অনেক বেশি ভুল PIN।

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = অনেক বেশি ভুল PIN দেওয়ায় নিরাপত্তা চিপ বন্ধ হয়ে গেছে।

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = চালু হওয়ার ফাইল বদলেছে, তাই চিপ ডিস্ক খোলেনি।

# Second line under unlock-start-changed.
unlock-start-changed-fix = আপডেটের পরে এটি স্বাভাবিক।

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = আগে ফোনে কোডটি মিলিয়ে নিন।

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = কোড নেই: চালু হওয়ার ফাইল বদলেছে।

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = কেবল Trindle বলে থাকলেই পাসওয়ার্ড লিখুন।

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = নতুন PIN, 6 থেকে 12 অঙ্ক

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = নতুন PIN আবার লিখুন

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = আরও লম্বা PIN দরকার। Esc চাপলে বাদ যায়।
