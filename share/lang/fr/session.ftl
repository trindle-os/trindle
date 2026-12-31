
# machine translated (French), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = Saisir le code PIN

# Heading of the card when the password is the way in.
session-lock-locked = Verrouillé

# Button under the PIN card that changes to typing the password.
session-lock-use-password = Utiliser le mot de passe

# Button under the password card that changes to typing a PIN.
session-lock-use-pin = Utiliser le code PIN

# Name shown beside the phone button, to unlock with the person's phone.
session-lock-use-phone = Utiliser le téléphone

# Shown while the typed password or PIN is being checked.
session-lock-checking = Vérification…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = Le code PIN a expiré. Saisir le mot de passe.

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = Trop de codes PIN erronés. Utiliser le mot de passe.

# SAFETY: needs a human review before it ships
# Shown after a wrong PIN, with how many tries are left (1 is one try left).
session-lock-wrong-pin =
    { $n ->
        [one] Code PIN erroné. { $n } essai restant.
        [many] Code PIN erroné. { $n } essais restants.
       *[other] Code PIN erroné. { $n } essais restants.
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = Demande au téléphone…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = Déverrouillage par le téléphone impossible. Utiliser le code PIN.

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = Déverrouillage par le téléphone impossible. Saisir le mot de passe.

# Shown when the password typed is not the person's password.
session-lock-wrong-password = Mot de passe incorrect.

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = Démarrage du bureau

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = L'image est plus grande que l'écran et utilise de la mémoire en plus.

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = Les fonds d'écran animés utilisent plus de mémoire et de batterie.
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = Pas de graphismes 3D, donc il reste fixe.

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = plus grande que la 4K

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = plus grande que l'écran

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = plus de 20 Mo (200 Mo si animée)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = plus de 20 Mo

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = plus de 200 Mo

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } ou { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
        [one] Trindle a ignoré { $count } image : { $why }.
       *[other] Trindle a ignoré { $count } images : { $why }.
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = La vérification a pris trop de temps. Réessayer.

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = Redémarrer tout le bureau ?

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = Toutes les fenêtres ouvertes vont se fermer. Tout ce qui n'est pas enregistré sera perdu.

# Tip of the round button that leaves everything as it is.
session-restart-cancel = Annuler

# Main button that restarts the whole desktop.
session-restart-go = Redémarrer
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = Verrouillage de l'écran avant la mise en veille

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = Vérification en cours. Réessayer dans un instant.

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
        [one] Trop d'essais incorrects. Réessayez dans { $n } seconde.
       *[other] Trop d'essais incorrects. Réessayez dans { $n } secondes.
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = Ou utiliser l'empreinte digitale

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = Empreinte digitale non reconnue.

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = Lecture de l'empreinte digitale impossible. Réessayer.

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = Trop d'essais d'empreinte digitale. Utiliser le mot de passe.
