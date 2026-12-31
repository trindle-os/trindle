# machine translated (Arabic), not yet reviewed by a person.

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = الأجهزة

# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = أجهزة عتاد برنامج تشغيل برامج تشغيل برنامج ثابت pci usb رسوميات صوت شبكة بلوتوث تخزين كاميرا لوحة مفاتيح فأرة ناقص مشكلة شريحة

# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
        [zero] كل الأجهزة ({ $n }) لها برامج تشغيل تعمل.
        [one] { $n } جهاز له برنامج تشغيل يعمل.
        [two] كلا الجهازين ({ $n }) لهما برنامج تشغيل يعمل.
        [few] كل الأجهزة الـ { $n } لها برامج تشغيل تعمل.
        [many] كل الأجهزة الـ { $n } لها برامج تشغيل تعمل.
       *[other] كل الأجهزة الـ { $n } لها برامج تشغيل تعمل.
    }

# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
        [zero] لا جهاز يحتاج إلى انتباه.
        [one] جهاز واحد يحتاج إلى انتباه.
        [two] جهازان يحتاجان إلى انتباه.
        [few] { $n } أجهزة تحتاج إلى انتباه.
        [many] { $n } جهازًا تحتاج إلى انتباه.
       *[other] { $n } جهاز تحتاج إلى انتباه.
    }

# Card names, one for each kind of device.
settings-hardware-kind-graphics = الرسوميات

settings-hardware-kind-sound = الصوت

settings-hardware-kind-network = الشبكة

settings-hardware-kind-bluetooth = Bluetooth

settings-hardware-kind-storage = التخزين

settings-hardware-kind-input = لوحات المفاتيح والفأرات

settings-hardware-kind-camera = الكاميرات

settings-hardware-kind-other = أخرى

# Under a device that works; name is the driver's name.
settings-hardware-driver = يعمل. برنامج التشغيل: { $name }

# Under a device that works when the driver's name is not known.
settings-hardware-working = يعمل

# Under a device that has no driver.
settings-hardware-no-driver = بلا برنامج تشغيل

# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = البرنامج الثابت ناقص

# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = لا برنامج تشغيل قيد الاستخدام

# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = جهاز غير معروف { $id }

# Card name.
settings-hardware-chip = شريحة الأمان

# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = لم تفتح الشريحة القرص عند التشغيل، فطُلبت كلمة المرور. تحديث BIOS سبب شائع لذلك.
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = لا يحتوي القرص على مفتاح الشريحة، لذا تُطلب كلمة المرور.

# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = استخدم الشريحة مرة أخرى

# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = كلمة مرور القرص

# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = إلغاء

# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = اكتب كلمة مرور القرص أولاً.

# Beside the line while it works.
settings-hardware-chip-waiting = جارٍ إعداد الشريحة

# Once it worked.
settings-hardware-chip-done = ستفتح الشريحة القرص من التشغيل التالي.

# Card name.
settings-hardware-wl = برنامج تشغيل Wi-Fi

# The card's line.
settings-hardware-wl-line = برنامج تشغيل Wi-Fi من Broadcom

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = تثبيت برنامج تشغيل Wi-Fi

# Beside the line while it installs.
settings-hardware-wl-working = جارٍ تثبيت برنامج تشغيل Wi-Fi

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = تم التثبيت. إذا لم يظهر Wi-Fi في الشبكة، فأعد التشغيل.

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = لم يُثبَّت برنامج تشغيل Wi-Fi.

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = كلمة المرور للشاشة الزرقاء

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = أعد التشغيل للإنهاء، واتبع الخطوات أدناه.

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = رمز PIN جديد
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = أعد كتابة رمز PIN
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = رمزا PIN غير متطابقين.

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = في انتظار كلمة مرور القرص. إلى حينها تفتح الشريحة القرص كما كانت.
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = بعد النقل، كل نواة جديدة أو محمّل إقلاع جديد يطلب كلمة مرور القرص مرة واحدة.
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = سيطلب التشغيل التالي كلمة مرور القرص مرة واحدة.

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = نقل

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = كلمة مرور منسية

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = كلمة مرور القرص الجديدة

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = أعد الكتابة

# Button that sets the new disk password.
settings-hardware-chip-set-password = تعيين كلمة المرور

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = كلمتا المرور غير متطابقتين.

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = اكتب كلمة مرور جديدة للقرص.

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = تم النقل. ستفتح الشريحة القرص من التشغيل التالي.

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = تم تعيين كلمة المرور.

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = تغيّرت ملفات بدء التشغيل خارج أي تحديث.
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = هذا ليس تشغيل Trindle المعتاد.
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = تغيّرت مفاتيح Secure Boot. إن لم يُحدَّث البرنامج الثابت، فربما عبث أحد بالحاسوب.
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot متوقف. شغّله من BIOS لاستخدام الشريحة.
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = تغيّر البرنامج الثابت ومفاتيح Secure Boot. إن لم يُحدَّث البرنامج الثابت، فربما عبث أحد بالحاسوب.
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = اعتماد تغيير المفاتيح
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = اعتماد التغييرات
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = لم تعد الشريحة تفتح القرص.
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = تغيّر رأس القرص خارج Trindle.
settings-hardware-chip-older-left = لم يُحذف المفتاح الأقدم

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = رمز الهاتف

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = عرض الرمز
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = إصلاح ملفات بدء التشغيل
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = تم الإصلاح. أعد تشغيل الحاسوب.
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = يتطلب بدء تشغيل UEFI.
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = يتطلب بدء تشغيل UEFI بإصدار 64 بت.
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = تغيّر البرنامج الثابت أو برنامج تشغيل إحدى البطاقات. إذا لم يحدث تحديث للبرنامج الثابت ولم تُركَّب بطاقة جديدة، فربما عبث أحد بالحاسوب.
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = الموافقة على تغيير البرنامج الثابت
