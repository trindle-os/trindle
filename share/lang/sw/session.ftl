# machine translated (Swahili), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = Weka PIN

# Heading of the card when the password is the way in.
session-lock-locked = Imefungwa

# Button under the PIN card that changes to typing the password.
# SAFETY: needs a human review before it ships
session-lock-use-password = Tumia nenosiri

# Button under the password card that changes to typing a PIN.
# SAFETY: needs a human review before it ships
session-lock-use-pin = Tumia PIN

# Name shown beside the phone button, to unlock with the person's phone.
# SAFETY: needs a human review before it ships
session-lock-use-phone = Tumia simu

# Shown while the typed password or PIN is being checked.
session-lock-checking = Inakagua…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = Muda wa PIN umeisha. Andika nenosiri.

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = PIN nyingi mno zisizo sahihi. Tumia nenosiri.

# Shown after a wrong PIN, with how many tries are left (1 is one try left).
# SAFETY: needs a human review before it ships
session-lock-wrong-pin =
    { $n ->
        [one] PIN si sahihi. Jaribio { $n } limebaki.
       *[other] PIN si sahihi. Majaribio { $n } yamebaki.
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = Inauliza simu…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = Haikuweza kufungua kwa simu. Tumia PIN.

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = Haikuweza kufungua kwa simu. Andika nenosiri.

# Shown when the password typed is not the person's password.
session-lock-wrong-password = Nenosiri si sahihi.

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = Inaanzisha eneo-kazi

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = Picha ni kubwa kuliko skrini na inatumia kumbukumbu ya ziada.

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = Mandhari zinazosogea hutumia kumbukumbu na betri zaidi.
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = Hakuna picha za 3D, kwa hivyo hubaki tuli.

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = kubwa kuliko 4K

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = kubwa kuliko skrini

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = zaidi ya MB 20 (MB 200 ikiwa ni ya mwendo)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = zaidi ya MB 20

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = zaidi ya MB 200

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } au { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
        [one] Trindle iliacha picha { $count } kwa sababu ni { $why }.
       *[other] Trindle iliacha picha { $count } kwa sababu ni { $why }.
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = Ukaguzi ulichukua muda mrefu mno. Jaribu tena.

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = Kuanzisha upya eneo-kazi lote?

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = Kila dirisha lililo wazi litafungwa. Chochote ambacho hakijahifadhiwa kitapotea.

# Tip of the round button that leaves everything as it is.
session-restart-cancel = Ghairi

# Main button that restarts the whole desktop.
session-restart-go = Anzisha upya
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = Inafunga skrini kabla ya kulala

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = Bado inakagua. Jaribu tena baada ya muda mfupi.

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
        [one] Majaribio mengi mno yasiyo sahihi. Jaribu tena baada ya sekunde { $n }.
       *[other] Majaribio mengi mno yasiyo sahihi. Jaribu tena baada ya sekunde { $n }.
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = Au tumia alama ya kidole

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = Alama ya kidole haikutambuliwa.

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = Haikuweza kusoma alama ya kidole. Jaribu tena.

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = Majaribio mengi mno ya alama ya kidole. Tumia nenosiri.
