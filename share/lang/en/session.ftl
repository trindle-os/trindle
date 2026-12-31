# Trindle's session: the lock screen's words (the password and PIN card, the
# phone check and what it says when it fails), the "One moment, please" card
# shown while the desktop comes up, and the note on wallpapers that cost
# more memory than they need.
#
# Rules for new words: one key for each, a comment above saying where it is
# shown, sentence case, UK English, no em dashes, and never written inline in
# the code. Keys start with the part of Trindle that shows them.

## The lock screen (src/session/lock.rs)

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = Enter PIN
# Heading of the card when the password is the way in.
session-lock-locked = Locked
# Button under the PIN card that changes to typing the password.
session-lock-use-password = Use password
# Button under the password card that changes to typing a PIN.
session-lock-use-pin = Use PIN
# Name shown beside the phone button, to unlock with the person's phone.
session-lock-use-phone = Use phone
# Shown while the typed password or PIN is being checked.
session-lock-checking = Checking…
# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = The PIN has timed out. Type the password.
# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = Too many incorrect PINs. Use the password.
# Shown after a wrong PIN, with how many tries are left (1 is one try left).
session-lock-wrong-pin =
    { $n ->
        [one] Incorrect PIN. { $n } try left.
       *[other] Incorrect PIN. { $n } tries left.
    }
# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = Asking the phone…
# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = Couldn't unlock with the phone. Use the PIN.
# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = Couldn't unlock with the phone. Type the password.
# Shown when the password typed is not the person's password.
session-lock-wrong-password = Incorrect password.
# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = Or use the fingerprint
# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = Fingerprint not recognised.
# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = Couldn't read the fingerprint. Try again.
# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = Too many fingerprint tries. Use the password.

## One moment, please (src/session/starting.rs)

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = Starting the desktop

## Wallpapers that cost more than they need (src/session/wallpaper_limits.rs)

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = The picture is bigger than the screen and uses extra memory.
# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = Moving wallpapers use more memory and battery.
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = No 3D graphics, so it does not move.
# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = larger than 4K
# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = larger than the screen
# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = over 20 MB (200 MB animated)
# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = over 20 MB
# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = over 200 MB
# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } or { $second }
# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
        [one] Trindle omitted { $count } picture because it's { $why }.
       *[other] Trindle omitted { $count } pictures because they're { $why }.
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = The check took too long. Try again.
# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = Still checking. Try again shortly.
# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
        [one] Too many incorrect attempts. Try again in { $n } second.
       *[other] Too many incorrect attempts. Try again in { $n } seconds.
    }

## The question before everything is restarted (src/session/restart_ask.rs)

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = Restart the whole desktop?
# Under the heading: what restarting everything does to the open windows.
session-restart-windows = Every open window will close. Anything unsaved will be lost.
# Tip of the round button that leaves everything as it is.
session-restart-cancel = Cancel
# Main button that restarts the whole desktop.
session-restart-go = Restart

# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = Locking the screen before sleep
