
# machine translated (Arabic), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = بدء سلسلة المفاتيح

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = فتح سلسلة المفاتيح

# SAFETY: needs a human review before it ships
# Heading over the password box, and the tip shown in the box while it is empty.
keyring-password = كلمة المرور

# SAFETY: needs a human review before it ships
# Main button at the bottom of the password window that checks the password.
keyring-unlock = فتح القفل

# SAFETY: needs a human review before it ships
# Button at the bottom of the password window that closes it without unlocking.
keyring-cancel = إلغاء


# Shown under the password box while the password is being checked.
keyring-checking = جارٍ التحقق…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = يريد برنامج حفظ كلمة مرور بأمان. اكتب كلمة مرور تسجيل الدخول لبدء سلسلة المفاتيح. بعد ذلك تُفتح تلقائيًا عند تسجيل الدخول.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = كلمة مرور تسجيل الدخول ليست التي أُنشئت بها سلسلة المفاتيح. اكتب القديمة مرة واحدة. بعد ذلك تُفتح سلسلة المفاتيح تلقائيًا عند تسجيل الدخول.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = لم تُكتب كلمة مرور عند تسجيل الدخول (بصمة الإصبع أو تسجيل الدخول التلقائي)، لذلك لم تُفتح سلسلة المفاتيح تلقائيًا. اكتب كلمة مرور تسجيل الدخول.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = يطلب برنامج كلمة مرور محفوظة. اكتب كلمة مرور تسجيل الدخول لفتح سلسلة المفاتيح.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = توقفت سلسلة المفاتيح

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = كلمة مرور سلسلة المفاتيح خاطئة

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = ملف سلسلة المفاتيح تالف، لذلك لم يغيّره Trindle

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = كلمة مرور تسجيل الدخول خاطئة

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = كلمة المرور خاطئة.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = لم تتوقف سلسلة المفاتيح القديمة.

# Said when the keyring is locked and cannot be used.
keyring-error-locked = سلسلة المفاتيح مقفلة

# SAFETY: needs a human review before it ships
# Said when the password given does not open the keyring.
keyring-error-wrong-password = كلمة مرور سلسلة المفاتيح غير صحيحة

# Said when the collection or item asked for is not there.
keyring-error-no-such = هذا العنصر غير موجود

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = ملف سلسلة المفاتيح تالف


# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = بطلب من { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = سلسلة المفاتيح تبدأ. حاول مرة أخرى.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = برنامج يسمّي نفسه { $name }

# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = لا تستطيع سلسلة المفاتيح استخدام بعض الأحرف في كلمة المرور هذه.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = أنشأ إصدار أحدث من Trindle سلسلة المفاتيح، لذلك لم تُغيَّر

# Said when the keyring could not be written because the disk is full.
keyring-error-full = القرص ممتلئ، لذلك لم تتغير سلسلة المفاتيح

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = لا يمكن الكتابة في المجلد الرئيسي، لذلك لم تُغيَّر سلسلة المفاتيح

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = تعذّرت كتابة سلسلة المفاتيح، لذلك بقيت كما كانت
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = لا يوجد مجلد لحفظ سلسلة المفاتيح فيه
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = تعذّر قفل سلسلة المفاتيح، لذلك بقيت كما كانت

# Said when another program was writing the keyring for too long.
keyring-error-busy = برنامج آخر يكتب سلسلة المفاتيح. حاول مرة أخرى.
