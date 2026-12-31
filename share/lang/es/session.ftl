
# machine translated (Spanish), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = Introducir PIN

# Heading of the card when the password is the way in.
session-lock-locked = Bloqueado

# SAFETY: needs a human review before it ships
# Button under the PIN card that changes to typing the password.
session-lock-use-password = Usar contraseña

# SAFETY: needs a human review before it ships
# Button under the password card that changes to typing a PIN.
session-lock-use-pin = Usar PIN

# Name shown beside the phone button, to unlock with the person's phone.
session-lock-use-phone = Usar el teléfono

# Shown while the typed password or PIN is being checked.
session-lock-checking = Comprobando…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = El PIN ha caducado. Escribe la contraseña.

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = Demasiados PIN incorrectos. Usa la contraseña.

# SAFETY: needs a human review before it ships
# Shown after a wrong PIN, with how many tries are left (1 is one try left).
session-lock-wrong-pin =
    { $n ->
        [one] PIN incorrecto. Te queda { $n } intento.
        [many] PIN incorrecto. Te quedan { $n } de intentos.
       *[other] PIN incorrecto. Te quedan { $n } intentos.
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = Consultando al teléfono…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = No se pudo desbloquear con el teléfono. Usa el PIN.

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = No se pudo desbloquear con el teléfono. Escribe la contraseña.

# Shown when the password typed is not the person's password.
session-lock-wrong-password = Contraseña incorrecta.

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = Iniciando el escritorio

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = La imagen es más grande que la pantalla y usa memoria adicional.

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = Los fondos animados usan más memoria y batería.
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = Sin gráficos 3D, así que se queda quieto.

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = mayor que 4K

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = mayor que la pantalla

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = más de 20 MB (200 MB si es animado)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = más de 20 MB

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = más de 200 MB

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } o { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
        [one] Trindle omitió { $count } imagen: { $why }.
       *[other] Trindle omitió { $count } imágenes: { $why }.
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = La comprobación tardó demasiado. Inténtalo de nuevo.

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = ¿Reiniciar todo el escritorio?

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = Se cerrarán todas las ventanas abiertas. Se perderá lo que no esté guardado.

# Tip of the round button that leaves everything as it is.
session-restart-cancel = Cancelar

# Main button that restarts the whole desktop.
session-restart-go = Reiniciar
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = Bloqueando la pantalla antes de suspender

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = Aún se está comprobando. Inténtalo de nuevo en un momento.

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
        [one] Demasiados intentos fallidos. Inténtalo de nuevo en { $n } segundo.
       *[other] Demasiados intentos fallidos. Inténtalo de nuevo en { $n } segundos.
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = O usa la huella

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = Huella no reconocida.

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = No se pudo leer la huella. Inténtalo de nuevo.

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = Demasiados intentos con la huella. Usa la contraseña.
