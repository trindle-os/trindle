# machine translated (Hindi), not yet reviewed by a person.

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = हार्डवेयर

# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = हार्डवेयर उपकरण ड्राइवर फ़र्मवेयर ग्राफ़िक्स आवाज़ नेटवर्क ब्लूटूथ स्टोरेज कैमरा कीबोर्ड माउस गायब समस्या चिप hardware devices drivers driver firmware pci usb graphics sound network bluetooth storage camera keyboard mouse missing problem chip

# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
        [one] { $n } उपकरण का ड्राइवर काम कर रहा है।
       *[other] सभी { $n } उपकरणों के ड्राइवर काम कर रहे हैं।
    }

# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
        [one] { $n } उपकरण पर ध्यान देना है।
       *[other] { $n } उपकरणों पर ध्यान देना है।
    }

# Card names, one for each kind of device.
settings-hardware-kind-graphics = ग्राफ़िक्स

settings-hardware-kind-sound = आवाज़

settings-hardware-kind-network = नेटवर्क

settings-hardware-kind-bluetooth = ब्लूटूथ

settings-hardware-kind-storage = स्टोरेज

settings-hardware-kind-input = कीबोर्ड और माउस

settings-hardware-kind-camera = कैमरे

settings-hardware-kind-other = अन्य

# Under a device that works; name is the driver's name.
settings-hardware-driver = चालू है। ड्राइवर: { $name }

# Under a device that works when the driver's name is not known.
settings-hardware-working = चालू है

# Under a device that has no driver.
settings-hardware-no-driver = ड्राइवर नहीं है

# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = फ़र्मवेयर गायब है

# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = कोई ड्राइवर इस्तेमाल में नहीं

# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = अज्ञात उपकरण { $id }

# Card name.
settings-hardware-chip = सुरक्षा चिप

# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = शुरू होते समय चिप ने डिस्क अनलॉक नहीं की, इसलिए पासवर्ड माँगा गया। अक्सर BIOS अपडेट इसकी वजह होता है।
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = डिस्क में चिप की कुंजी नहीं है, इसलिए पासवर्ड माँगा जाता है।

# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = चिप फिर इस्तेमाल करें

# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = डिस्क का पासवर्ड

# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = रद्द करें

# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = पहले डिस्क का पासवर्ड लिखें।

# Beside the line while it works.
settings-hardware-chip-waiting = चिप तैयार की जा रही है

# Once it worked.
settings-hardware-chip-done = अगली बार से चिप डिस्क खोलेगी।

# Card name.
settings-hardware-wl = Wi-Fi ड्राइवर

# The card's line.
settings-hardware-wl-line = Broadcom का Wi-Fi ड्राइवर

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Wi-Fi ड्राइवर इंस्टॉल करें

# Beside the line while it installs.
settings-hardware-wl-working = Wi-Fi ड्राइवर इंस्टॉल हो रहा है

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = इंस्टॉल हो गया। अगर नेटवर्क में Wi-Fi न दिखे, तो रीस्टार्ट करें।

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = Wi-Fi ड्राइवर इंस्टॉल नहीं हुआ।

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = नीली स्क्रीन के लिए पासवर्ड

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = नीचे दिए चरणों के अनुसार रीस्टार्ट करके पूरा करें।

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = नया PIN
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = PIN फिर लिखें
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = दोनों PIN मेल नहीं खाते।

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = डिस्क पासवर्ड का इंतज़ार है। तब तक चिप पहले की तरह अनलॉक करती है।
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = ले जाने के बाद, हर नया कर्नेल या बूट लोडर एक बार डिस्क पासवर्ड पूछेगा।
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = अगली शुरुआत में डिस्क पासवर्ड एक बार पूछा जाएगा।

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = ले जाएँ

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = भूला हुआ पासवर्ड

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = नया डिस्क पासवर्ड

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = दोबारा लिखें

# Button that sets the new disk password.
settings-hardware-chip-set-password = पासवर्ड सेट करें

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = पासवर्ड मेल नहीं खाते।

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = नया डिस्क पासवर्ड लिखें।

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = ले जाया गया। अगली बार चालू होने से चिप डिस्क अनलॉक करेगी।

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = पासवर्ड सेट हो गया।

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = पिन

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = स्टार्ट-अप फ़ाइलें अपडेट के बाहर बदल गईं।
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = यह Trindle की सामान्य शुरुआत नहीं है।
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Secure Boot कुंजियाँ बदल गईं। फ़र्मवेयर अपडेट के बिना, हो सकता है किसी ने कंप्यूटर से छेड़छाड़ की हो।
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot बंद है। चिप इस्तेमाल करने के लिए BIOS में चालू करें।
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = फ़र्मवेयर और Secure Boot कुंजियाँ बदल गईं। फ़र्मवेयर अपडेट के बिना, हो सकता है किसी ने कंप्यूटर से छेड़छाड़ की हो।
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = कुंजी बदलाव स्वीकारें
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = बदलाव स्वीकारें
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = चिप अब डिस्क नहीं खोलती।
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = डिस्क हेडर Trindle के बाहर बदला गया।
settings-hardware-chip-older-left = पुरानी कुंजी नहीं हटाई गई

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = फ़ोन कोड

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = कोड दिखाएँ
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = स्टार्ट-अप फ़ाइलें ठीक करें
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = ठीक हो गया। कंप्यूटर रीस्टार्ट करें।
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = UEFI स्टार्ट-अप चाहिए।
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = 64-बिट UEFI स्टार्ट-अप चाहिए।
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = फ़र्मवेयर या किसी कार्ड का ड्राइवर बदल गया है। अगर फ़र्मवेयर अपडेट नहीं हुआ और कोई नया कार्ड नहीं लगा, तो हो सकता है कि किसी ने कंप्यूटर से छेड़छाड़ की हो।
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = फ़र्मवेयर बदलाव मंज़ूर करें
