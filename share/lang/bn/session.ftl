# machine translated (Bengali), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = পিন লিখুন

# Heading of the card when the password is the way in.
session-lock-locked = তালাবদ্ধ

# Button under the PIN card that changes to typing the password.
# SAFETY: needs a human review before it ships
session-lock-use-password = পাসওয়ার্ড ব্যবহার করুন

# Button under the password card that changes to typing a PIN.
# SAFETY: needs a human review before it ships
session-lock-use-pin = পিন ব্যবহার করুন

# Name shown beside the phone button, to unlock with the person's phone.
session-lock-use-phone = ফোন ব্যবহার করুন

# Shown while the typed password or PIN is being checked.
session-lock-checking = যাচাই হচ্ছে…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = পিনের সময় শেষ। পাসওয়ার্ড লিখুন।

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = অনেকবার ভুল পিন। পাসওয়ার্ড ব্যবহার করুন।

# Shown after a wrong PIN, with how many tries are left (1 is one try left).
# SAFETY: needs a human review before it ships
session-lock-wrong-pin =
    { $n ->
        [one] পিন ভুল। আর { $n } বার চেষ্টা বাকি।
       *[other] পিন ভুল। আর { $n } বার চেষ্টা বাকি।
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = ফোনকে জিজ্ঞাসা করা হচ্ছে…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = ফোন দিয়ে খোলা যায়নি। পিন ব্যবহার করুন।

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = ফোন দিয়ে খোলা যায়নি। পাসওয়ার্ড লিখুন।

# Shown when the password typed is not the person's password.
session-lock-wrong-password = পাসওয়ার্ড ভুল।

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = ডেস্কটপ চালু হচ্ছে

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = ছবিটি পর্দার চেয়ে বড় এবং বাড়তি মেমরি নেয়।

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = চলমান ওয়ালপেপার বেশি মেমরি ও ব্যাটারি খরচ করে।
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = থ্রিডি গ্রাফিক্স নেই, তাই স্থির থাকে।

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = 4K-এর চেয়ে বড়

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = পর্দার চেয়ে বড়

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = ২০ MB-এর বেশি (অ্যানিমেটেড হলে ২০০ MB)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = ২০ MB-এর বেশি

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = ২০০ MB-এর বেশি

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } বা { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
        [one] Trindle { $count }টি ছবি বাদ দিয়েছে, কারণ সেটি { $why }।
       *[other] Trindle { $count }টি ছবি বাদ দিয়েছে, কারণ সেগুলো { $why }।
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = যাচাইয়ে অনেক সময় লেগেছে। আবার চেষ্টা করুন।

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = পুরো ডেস্কটপ আবার চালু করবেন?

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = খোলা সব উইন্ডো বন্ধ হবে। সংরক্ষণ না করা সবকিছু হারিয়ে যাবে।

# Tip of the round button that leaves everything as it is.
session-restart-cancel = বাতিল করুন

# Main button that restarts the whole desktop.
session-restart-go = আবার চালু করুন
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = ঘুমের আগে পর্দা লক করা হচ্ছে

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = এখনও যাচাই হচ্ছে। একটু পরে আবার চেষ্টা করুন।

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
        [one] অনেকবার ভুল হয়েছে। { $n } সেকেন্ড পরে আবার চেষ্টা করুন।
       *[other] অনেকবার ভুল হয়েছে। { $n } সেকেন্ড পরে আবার চেষ্টা করুন।
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = অথবা আঙুলের ছাপ ব্যবহার করুন

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = আঙুলের ছাপ চেনা যায়নি।

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = আঙুলের ছাপ পড়া যায়নি। আবার চেষ্টা করুন।

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = আঙুলের ছাপে অনেকবার চেষ্টা হয়েছে। পাসওয়ার্ড ব্যবহার করুন।
