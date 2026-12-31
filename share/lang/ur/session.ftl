
# machine translated (Urdu), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = PIN لکھیں

# Heading of the card when the password is the way in.
session-lock-locked = مقفل

# Button under the PIN card that changes to typing the password.
# SAFETY: needs a human review before it ships
session-lock-use-password = پاس ورڈ استعمال کریں

# Button under the password card that changes to typing a PIN.
# SAFETY: needs a human review before it ships
session-lock-use-pin = PIN استعمال کریں

# Name shown beside the phone button, to unlock with the person's phone.
session-lock-use-phone = فون استعمال کریں

# Shown while the typed password or PIN is being checked.
session-lock-checking = جانچ ہو رہی ہے…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = PIN کا وقت ختم ہو گیا۔ پاس ورڈ لکھیں۔

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = بہت زیادہ غلط PIN۔ پاس ورڈ استعمال کریں۔

# Shown after a wrong PIN, with how many tries are left (1 is one try left).
# SAFETY: needs a human review before it ships
session-lock-wrong-pin =
    { $n ->
        [one] غلط PIN۔ { $n } کوشش باقی ہے۔
       *[other] غلط PIN۔ { $n } کوششیں باقی ہیں۔
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = فون سے پوچھا جا رہا ہے…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = فون سے نہیں کھل سکا۔ PIN استعمال کریں۔

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = فون سے نہیں کھل سکا۔ پاس ورڈ لکھیں۔

# Shown when the password typed is not the person's password.
session-lock-wrong-password = پاس ورڈ غلط ہے۔

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = ڈیسک ٹاپ شروع ہو رہا ہے

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = تصویر اسکرین سے بڑی ہے اور اضافی میموری لیتی ہے۔

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = چلنے والے وال پیپر زیادہ میموری اور بیٹری لیتے ہیں۔
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = تھری ڈی گرافکس نہیں ہیں، اس لیے یہ ساکن رہتا ہے۔

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = 4K سے بڑی

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = اسکرین سے بڑی

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = 20 MB سے زیادہ (متحرک ہو تو 200 MB سے زیادہ)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = 20 MB سے زیادہ

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = 200 MB سے زیادہ

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } یا { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
        [one] Trindle نے { $count } تصویر چھوڑ دی کیونکہ وہ { $why } ہے۔
       *[other] Trindle نے { $count } تصویریں چھوڑ دیں کیونکہ وہ { $why } ہیں۔
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = جانچ میں بہت وقت لگ گیا۔ دوبارہ کوشش کریں۔

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = پورا ڈیسک ٹاپ دوبارہ شروع کریں؟

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = ہر کھلی ونڈو بند ہو جائے گی۔ جو کچھ محفوظ نہیں وہ ضائع ہو جائے گا۔

# Tip of the round button that leaves everything as it is.
session-restart-cancel = منسوخ کریں

# Main button that restarts the whole desktop.
session-restart-go = دوبارہ شروع کریں
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = سلیپ سے پہلے اسکرین لاک ہو رہی ہے

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = جانچ ابھی جاری ہے۔ ذرا دیر میں دوبارہ کوشش کریں۔

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait = 
    { $n ->
        [one] بہت زیادہ غلط کوششیں۔ { $n } سیکنڈ بعد دوبارہ کوشش کریں۔
       *[other] بہت زیادہ غلط کوششیں۔ { $n } سیکنڈ بعد دوبارہ کوشش کریں۔
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = یا فنگر پرنٹ استعمال کریں

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = فنگر پرنٹ پہچانا نہیں گیا۔

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = فنگر پرنٹ پڑھا نہیں جا سکا۔ دوبارہ کوشش کریں۔

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = فنگر پرنٹ کی بہت کوششیں ہو گئیں۔ پاس ورڈ استعمال کریں۔
