# machine translated (German), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = PIN eingeben

# Heading of the card when the password is the way in.
session-lock-locked = Gesperrt

# Button under the PIN card that changes to typing the password.
# SAFETY: needs a human review before it ships
session-lock-use-password = Passwort verwenden

# Button under the password card that changes to typing a PIN.
# SAFETY: needs a human review before it ships
session-lock-use-pin = PIN verwenden

# Name shown beside the phone button, to unlock with the person's phone.
session-lock-use-phone = Handy verwenden

# Shown while the typed password or PIN is being checked.
session-lock-checking = Wird geprüft…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = Die PIN ist abgelaufen. Passwort eingeben.

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = Zu viele falsche PINs. Passwort verwenden.

# Shown after a wrong PIN, with how many tries are left (1 is one try left).
# SAFETY: needs a human review before it ships
session-lock-wrong-pin =
    { $n ->
        [one] Falsche PIN. { $n } Versuch übrig.
       *[other] Falsche PIN. { $n } Versuche übrig.
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = Handy wird gefragt…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = Entsperren mit dem Handy fehlgeschlagen. PIN verwenden.

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = Entsperren mit dem Handy fehlgeschlagen. Passwort eingeben.

# Shown when the password typed is not the person's password.
session-lock-wrong-password = Falsches Passwort.

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = Desktop wird gestartet

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = Das Bild ist größer als der Bildschirm und braucht zusätzlichen Speicher.

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = Bewegte Hintergründe brauchen mehr Speicher und Akku.
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = Keine 3D-Grafik, daher bleibt es stehen.

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = größer als 4K

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = größer als der Bildschirm

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = über 20 MB (200 MB animiert)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = über 20 MB

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = über 200 MB

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } oder { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
        [one] Trindle hat { $count } Bild ausgelassen, weil es { $why } ist.
       *[other] Trindle hat { $count } Bilder ausgelassen, weil sie { $why } sind.
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = Die Prüfung hat zu lange gedauert. Erneut versuchen.

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = Die ganze Arbeitsoberfläche neu starten?

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = Alle offenen Fenster werden geschlossen. Nicht Gespeichertes geht verloren.

# Tip of the round button that leaves everything as it is.
session-restart-cancel = Abbrechen

# Main button that restarts the whole desktop.
session-restart-go = Neu starten
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = Bildschirm wird vor dem Ruhezustand gesperrt

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = Wird noch geprüft. Gleich noch einmal versuchen.

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
        [one] Zu viele falsche Versuche. Versuche es in { $n } Sekunde noch einmal.
       *[other] Zu viele falsche Versuche. Versuche es in { $n } Sekunden noch einmal.
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = Oder Fingerabdruck nutzen

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = Fingerabdruck nicht erkannt.

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = Fingerabdruck konnte nicht gelesen werden. Erneut versuchen.

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = Zu viele Versuche mit dem Fingerabdruck. Passwort verwenden.
