# machine translated (Arabic), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = المستخدمون

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = accounts people password picture photo administrator حسابات أشخاص كلمة المرور صورة مسؤول fingerprint finger reader بصمة قارئ البصمة

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = بانتظار كلمة المرور…

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = لا أحد مسؤول، لذا لا يستطيع أحد تثبيت شيء أو تغييره للجميع.

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = شخص واحد يستخدم الحاسوب، وهو مسؤول.

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = شخص واحد يستخدم الحاسوب.

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
        [zero] { $n } شخص يستخدمون الحاسوب. المستخدم الحالي مسؤول.
        [one] شخص واحد يستخدم الحاسوب، وهو مسؤول.
        [two] شخصان يستخدمان الحاسوب. المستخدم الحالي مسؤول.
        [few] { $n } أشخاص يستخدمون الحاسوب. المستخدم الحالي مسؤول.
        [many] { $n } شخصًا يستخدمون الحاسوب. المستخدم الحالي مسؤول.
       *[other] { $n } شخص يستخدمون الحاسوب. المستخدم الحالي مسؤول.
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
        [zero] { $n } شخص يستخدمون الحاسوب. أحدهم مسؤول.
        [one] شخص واحد يستخدم الحاسوب، وهو مسؤول.
        [two] شخصان يستخدمان الحاسوب. أحدهما مسؤول.
        [few] { $n } أشخاص يستخدمون الحاسوب. أحدهم مسؤول.
        [many] { $n } شخصًا يستخدمون الحاسوب. أحدهم مسؤول.
       *[other] { $n } شخص يستخدمون الحاسوب. أحدهم مسؤول.
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
        [zero] { $n } شخص يستخدمون الحاسوب. { $a } منهم مسؤولون.
        [one] شخص واحد يستخدم الحاسوب. { $a } منهم مسؤولون.
        [two] شخصان يستخدمان الحاسوب. { $a } منهما مسؤولون.
        [few] { $n } أشخاص يستخدمون الحاسوب. { $a } منهم مسؤولون.
        [many] { $n } شخصًا يستخدمون الحاسوب. { $a } منهم مسؤولون.
       *[other] { $n } شخص يستخدمون الحاسوب. { $a } منهم مسؤولون.
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = مسجّل الدخول الآن

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = اسم الدخول

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = اختر صورة

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = الصور

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = غيّر كلمة المرور

# Tip of the round button on a person's card that deletes them and their files.
# SAFETY: needs a human review before it ships
settings-users-delete = احذف الحساب والملفات

# Said beside a person once they are deleted.
# SAFETY: needs a human review before it ships
settings-users-deleted = تم الحذف

# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
# SAFETY: needs a human review before it ships
settings-users-administrator = مسؤول

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = لا يمكن إزالة صلاحيات المسؤول من الحساب المستخدَم.

# Said beside a person after they are made an administrator.
settings-users-admin-now = أصبح مسؤولًا

# Said beside a person after they stop being an administrator.
# SAFETY: needs a human review before it ships
settings-users-admin-no-longer = لم يعد مسؤولًا

# Typing box in the change password form, for your own current password.
# SAFETY: needs a human review before it ships
settings-users-current-password = كلمة المرور الحالية

# Typing box in the change password form for the new password.
# SAFETY: needs a human review before it ships
settings-users-new-password = كلمة المرور الجديدة

# Typing box in the change password form where the new password is typed again.
settings-users-again = تكرار كلمة المرور

# Button in the change password form that saves the new password.
settings-users-save = حفظ

# Spoken name of the Save button in the change password form.
settings-users-save-new = احفظ كلمة المرور

# Tip of the button that closes a form on the Users page without saving.
# SAFETY: needs a human review before it ships
settings-users-cancel = إلغاء

# Red words in the change password form when your current password was left empty.
settings-users-need-current = أدخل كلمة المرور الحالية أيضًا، حتى تبقى تسجيلات الدخول المحفوظة تعمل.

# Red words in the change password form when the new password is too short.
# SAFETY: needs a human review before it ships
settings-users-at-least-8 = استخدم 8 أحرف على الأقل.

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = كلمتا المرور غير متطابقتين.

# Said beside a person once their password is changed.
# SAFETY: needs a human review before it ships
settings-users-password-changed = تم تغيير كلمة المرور

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = تم تغيير كلمة المرور، لكن تسجيلات الدخول المحفوظة ما زالت تستخدم القديمة.

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = اختر صورة PNG أو JPG أو WebP.

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = تعذّر تغيير الصورة. أعد المحاولة.

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = تظهر الصورة في شاشة تسجيل الدخول، لكن تعذّر على Trindle مشاركتها مع البرامج الأخرى.

# Heading of the form for adding a person.
settings-users-add-someone = أضف شخصًا

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = حساب جديد

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = الاسم الكامل

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = اسم الدخول، بأحرف صغيرة

# Typing box in the Add someone form for the first password.
# SAFETY: needs a human review before it ships
settings-users-password = كلمة المرور

# Tip of the button that adds the new person.
settings-users-add-this = أضف شخصًا

# Red words when the login name typed is not allowed.
settings-users-login-rules = أسماء الدخول أحرف إنجليزية صغيرة وأرقام، وتبدأ بحرف.

# Red words when the new person's password is too short.
# SAFETY: needs a human review before it ships
settings-users-password-8 = تحتاج كلمة المرور إلى 8 أحرف على الأقل.

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } موجود بالفعل.

# Heading of the Saved logins card.
# SAFETY: needs a human review before it ships
settings-users-saved-logins = تسجيلات الدخول المحفوظة

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = في حلقة مفاتيح Trindle

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = في حلقة مفاتيح GNOME

# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = تعذّر على Trindle نقلها عند تسجيل الدخول.

# Tip of the button that moves saved logins to Trindle's keyring.
# SAFETY: needs a human review before it ships
settings-users-move-keyring = انقل إلى حلقة مفاتيح Trindle

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = كلمة مرور الدخول

# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = انقل الآن

# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
# SAFETY: needs a human review before it ships
settings-users-password-for = كلمة مرور { $name }

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = اكتب كلمة مرور الدخول.

# Said beside the Saved logins line while they are copied.
settings-users-copying = جارٍ نسخ تسجيلات الدخول المحفوظة…

# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = تم نسخ { $n }

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
# SAFETY: needs a human review before it ships
settings-users-nothing-moved =
    { $n ->
        [zero] لم يُنقل شيء بعد.
        [one] لم يُنقل شيء بعد. اكتب كلمة المرور لـ { $names }.
        [two] لم يُنقل شيء بعد. اكتب كلمتي المرور لـ { $names }.
        [few] لم يُنقل شيء بعد. اكتب كلمات المرور لـ { $names }.
        [many] لم يُنقل شيء بعد. اكتب كلمات المرور لـ { $names }.
       *[other] لم يُنقل شيء بعد. اكتب كلمات المرور لـ { $names }.
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = تعذّر الإنهاء. أعد المحاولة.

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = جارٍ فحص الحسابات…

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = الأشخاص

# Under the Administrator line of the placeholder card.
# SAFETY: needs a human review before it ships
settings-users-looking = جارٍ التحميل…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = البصمات

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = إضافة بصمة

# Name of the list for choosing which finger to add.
settings-users-fingers-which = الإصبع

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = إضافة الإصبع

# Name of the button that stops adding a finger.
settings-users-fingers-stop = إيقاف

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = إزالة البصمة

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $done } من { $all } لمسات

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $done } من { $all } تمريرات

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = المس القارئ، ارفع، كرّر

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = مرّر إصبعًا على القارئ

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = تعذّرت قراءتها على القارئ. المسه مرة أخرى.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = تعذّرت قراءتها على القارئ. مرّر مرة أخرى.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = في انتظار كلمة المرور. لا تلمس القارئ بعد.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = في انتظار الهاتف ثم كلمة المرور. لا تلمس القارئ بعد.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = تعذّرت القراءة. المس مرة أخرى، مع ضغط أقوى قليلًا وإبقاء الإصبع ثابتًا.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = التمرير قصير جدًا. مرّر مرة أخرى على طول القارئ.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = الإصبع ليس في المنتصف. المس مرة أخرى والإصبع في الوسط.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = ارفع إصبعك، ثم المس مرة أخرى.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = هذا الإصبع محفوظ بالفعل في القارئ، ربما من نظام آخر، ولا يمكن عرضه هنا. جرّب إصبعًا آخر.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = تم بلوغ الحد الأقصى لعدد البصمات.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = فُصل القارئ.

# Red words when another program is using the reader.
settings-users-fingers-busy = برنامج آخر يستخدم القارئ. حاول مرة أخرى بعد قليل.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = لم يُضف شيء. لم تُعطَ كلمة المرور.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = لم يُكتشف أي لمس لبعض الوقت، لذلك توقفت الإضافة. حاول مرة أخرى.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = تعذّرت إضافة البصمة. حاول مرة أخرى.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = تعذّرت قراءة البصمات المحفوظة. حاول مرة أخرى.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = تعذّرت إزالة البصمة، لذلك ما زالت تفتح قفل الشاشة. حاول مرة أخرى.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = البصمة ما زالت محفوظة. لم تُعطَ كلمة المرور.

# The names of the fingers.
settings-users-finger-right-index = سبابة اليد اليمنى

settings-users-finger-left-index = سبابة اليد اليسرى

settings-users-finger-right-thumb = إبهام اليد اليمنى

settings-users-finger-left-thumb = إبهام اليد اليسرى

settings-users-finger-right-middle = وسطى اليد اليمنى

settings-users-finger-left-middle = وسطى اليد اليسرى

settings-users-finger-right-ring = بنصر اليد اليمنى

settings-users-finger-left-ring = بنصر اليد اليسرى

settings-users-finger-right-little = خنصر اليد اليمنى

settings-users-finger-left-little = خنصر اليد اليسرى

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = تسجيل الدخول تلقائيًا

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = حلقة المفاتيح تبقى مقفلة

# Said beside a person after automatic login is turned on.
settings-users-auto-now = يسجّل الدخول تلقائيًا

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = يطلب كلمة المرور
