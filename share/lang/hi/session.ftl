# SAFETY: needs a human review before it ships
# machine translated (Hindi), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = PIN डालें

# Heading of the card when the password is the way in.
session-lock-locked = लॉक है

# SAFETY: needs a human review before it ships
# Button under the PIN card that changes to typing the password.
session-lock-use-password = पासवर्ड इस्तेमाल करें

# SAFETY: needs a human review before it ships
# Button under the password card that changes to typing a PIN.
session-lock-use-pin = PIN इस्तेमाल करें

# SAFETY: needs a human review before it ships
# Name shown beside the phone button, to unlock with the person's phone.
session-lock-use-phone = फ़ोन इस्तेमाल करें

# Shown while the typed password or PIN is being checked.
session-lock-checking = जाँच हो रही है…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = PIN का समय खत्म हो गया है। पासवर्ड लिखें।

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = बहुत ज़्यादा गलत PIN। पासवर्ड इस्तेमाल करें।

# SAFETY: needs a human review before it ships
# Shown after a wrong PIN, with how many tries are left (1 is one try left).
session-lock-wrong-pin =
    { $n ->
        [one] गलत PIN। { $n} कोशिश बची है।
       *[other] गलत PIN। { $n } कोशिशें बची हैं।
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = फ़ोन से पूछा जा रहा है…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = फ़ोन से अनलॉक नहीं हो सका। PIN इस्तेमाल करें।

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = फ़ोन से अनलॉक नहीं हो सका। पासवर्ड लिखें।

# Shown when the password typed is not the person's password.
session-lock-wrong-password = पासवर्ड गलत है।

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = डेस्कटॉप शुरू हो रहा है

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = तस्वीर स्क्रीन से बड़ी है और अतिरिक्त मेमोरी लेती है।

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = चलते वॉलपेपर ज़्यादा मेमोरी और बैटरी लेते हैं।
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = 3D ग्राफ़िक्स नहीं है, इसलिए यह स्थिर रहता है।

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = 4K से बड़ी

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = स्क्रीन से बड़ी

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = 20 MB से ऊपर (एनिमेटेड हो तो 200 MB से ऊपर)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = 20 MB से ऊपर

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = 200 MB से ऊपर

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } या { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
        [one] Trindle ने { $count } तस्वीर छोड़ दी क्योंकि वह { $why } है।
       *[other] Trindle ने { $count } तस्वीरें छोड़ दीं क्योंकि वे { $why } हैं।
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = जाँच में बहुत समय लगा। फिर कोशिश करें।

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = पूरा डेस्कटॉप रीस्टार्ट करें?

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = हर खुली विंडो बंद हो जाएगी। जो सहेजा नहीं गया, वह खो जाएगा।

# Tip of the round button that leaves everything as it is.
session-restart-cancel = रद्द करें

# Main button that restarts the whole desktop.
session-restart-go = रीस्टार्ट करें
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = स्लीप से पहले स्क्रीन लॉक हो रही है

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = जाँच अभी चल रही है। थोड़ी देर में फिर कोशिश करें।

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
        [one] बहुत गलत कोशिशें हो गईं। { $n } सेकंड बाद फिर कोशिश करें।
       *[other] बहुत गलत कोशिशें हो गईं। { $n } सेकंड बाद फिर कोशिश करें।
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = या फ़िंगरप्रिंट इस्तेमाल करें

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = फ़िंगरप्रिंट पहचाना नहीं गया।

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = फ़िंगरप्रिंट पढ़ा नहीं जा सका। फिर कोशिश करें।

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = फ़िंगरप्रिंट की बहुत ज़्यादा कोशिशें। पासवर्ड इस्तेमाल करें।
