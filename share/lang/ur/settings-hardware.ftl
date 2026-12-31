# machine translated (Urdu), not yet reviewed by a person.

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = ہارڈ ویئر

# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = ہارڈ ویئر آلات ڈرائیور ڈرائیورز فرم ویئر hardware devices drivers driver firmware pci usb گرافکس آواز نیٹ ورک bluetooth اسٹوریج کیمرا کی بورڈ ماؤس غائب مسئلہ چپ

# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
        [one] { $n } آلے کا ڈرائیور کام کر رہا ہے۔
       *[other] تمام { $n } آلات کے ڈرائیور کام کر رہے ہیں۔
    }

# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
        [one] { $n } آلے پر توجہ چاہیے۔
       *[other] { $n } آلات پر توجہ چاہیے۔
    }

# Card names, one for each kind of device.
settings-hardware-kind-graphics = گرافکس

settings-hardware-kind-sound = آواز

settings-hardware-kind-network = نیٹ ورک

settings-hardware-kind-bluetooth = Bluetooth

settings-hardware-kind-storage = اسٹوریج

settings-hardware-kind-input = کی بورڈ اور ماؤس

settings-hardware-kind-camera = کیمرے

settings-hardware-kind-other = دیگر

# Under a device that works; name is the driver's name.
settings-hardware-driver = کام کر رہا ہے۔ ڈرائیور: { $name }

# Under a device that works when the driver's name is not known.
settings-hardware-working = کام کر رہا ہے

# Under a device that has no driver.
settings-hardware-no-driver = ڈرائیور نہیں ہے

# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = فرم ویئر غائب ہے

# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = کوئی ڈرائیور استعمال میں نہیں

# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = نامعلوم آلہ { $id }

# Card name.
settings-hardware-chip = سیکیورٹی چپ

# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = چپ نے شروع میں ڈسک نہیں کھولی، اس لیے پاس ورڈ مانگا گیا۔ BIOS اپ ڈیٹ اس کی عام وجہ ہے۔
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = ڈسک میں چپ کی کلید نہیں ہے، اس لیے پاس ورڈ مانگا جاتا ہے۔

# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = چپ دوبارہ استعمال کریں

# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = ڈسک کا پاس ورڈ

# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = منسوخ کریں

# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = پہلے ڈسک کا پاس ورڈ لکھیں۔

# Beside the line while it works.
settings-hardware-chip-waiting = چپ سیٹ ہو رہی ہے

# Once it worked.
settings-hardware-chip-done = اگلی بار شروع کرنے سے چپ ڈسک کھولے گی۔

# Card name.
settings-hardware-wl = Wi-Fi ڈرائیور

# The card's line.
settings-hardware-wl-line = Broadcom کا Wi-Fi ڈرائیور

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Wi-Fi ڈرائیور انسٹال کریں

# Beside the line while it installs.
settings-hardware-wl-working = Wi-Fi ڈرائیور انسٹال ہو رہا ہے

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = انسٹال ہو گیا۔ اگر نیٹ ورک میں Wi-Fi نہ دِکھے تو ری اسٹارٹ کریں۔

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = Wi-Fi ڈرائیور انسٹال نہیں ہوا۔

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = نیلی اسکرین کے لیے پاس ورڈ

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = نیچے کے مراحل کے مطابق مکمل کرنے کے لیے ری اسٹارٹ کریں۔

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }۔ { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = نیا PIN
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = PIN دوبارہ لکھیں
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = دونوں PIN مختلف ہیں۔

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = ڈسک کے پاس ورڈ کا انتظار ہے۔ تب تک چپ پہلے کی طرح ان لاک کرتی ہے۔
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = منتقلی کے بعد ہر نیا کرنل یا بوٹ لوڈر ایک بار ڈسک کا پاس ورڈ مانگے گا۔
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = اگلی بار شروع ہونے پر ڈسک کا پاس ورڈ ایک بار مانگا جائے گا۔

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = منتقل کریں

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = بھولا ہوا پاس ورڈ

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = ڈسک کا نیا پاس ورڈ

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = دوبارہ لکھیں

# Button that sets the new disk password.
settings-hardware-chip-set-password = پاس ورڈ مقرر کریں

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = پاس ورڈ مماثل نہیں ہیں۔

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = ڈسک کا نیا پاس ورڈ لکھیں۔

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = منتقل ہو گیا۔ اگلے آغاز سے چپ ڈسک ان لاک کرے گی۔

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = پاس ورڈ مقرر ہو گیا۔

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = پن

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = اسٹارٹ اپ فائلیں اپ ڈیٹ کے علاوہ بدل گئیں۔
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = یہ Trindle کا معمول کا آغاز نہیں۔
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Secure Boot کی کلیدیں بدل گئیں۔ فرم ویئر اپ ڈیٹ کے بغیر، ہو سکتا ہے کسی نے کمپیوٹر سے چھیڑ چھاڑ کی ہو۔
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot بند ہے۔ چپ استعمال کرنے کے لیے BIOS میں آن کریں۔
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = فرم ویئر اور Secure Boot کی کلیدیں بدل گئیں۔ فرم ویئر اپ ڈیٹ کے بغیر، ہو سکتا ہے کسی نے کمپیوٹر سے چھیڑ چھاڑ کی ہو۔
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = کلید کی تبدیلی منظور کریں
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = تبدیلیاں منظور کریں
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = چپ اب ڈسک نہیں کھولتی۔
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = ڈسک ہیڈر Trindle کے باہر تبدیل ہوا۔
settings-hardware-chip-older-left = پرانی کلید نہیں ہٹائی گئی

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = فون کوڈ

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = کوڈ دکھائیں
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = اسٹارٹ اپ فائلیں ٹھیک کریں
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = ٹھیک ہو گیا۔ کمپیوٹر ری اسٹارٹ کریں۔
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = UEFI اسٹارٹ اپ درکار ہے۔
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = 64-بٹ UEFI اسٹارٹ اپ درکار ہے۔
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = فرم ویئر یا کسی کارڈ کا ڈرائیور بدل گیا ہے۔ اگر فرم ویئر اپ ڈیٹ نہیں ہوا اور کوئی نیا کارڈ نہیں لگا، تو ممکن ہے کسی نے کمپیوٹر سے چھیڑ چھاڑ کی ہو۔
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = فرم ویئر کی تبدیلی منظور کریں
