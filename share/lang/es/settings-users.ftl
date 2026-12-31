
# machine translated (Spanish), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = Usuarios

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = cuentas personas contraseña imagen foto administrador huella dactilar lector

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = Esperando la contraseña…

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = Nadie es administrador, así que nadie puede instalar ni cambiar nada para todos.

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = Una persona usa el equipo, y es administrador.

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = Una persona usa el equipo.

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
        [one] { $n } persona usa el equipo, y es administrador.
       *[other] { $n } personas usan el equipo. Quien ha iniciado sesión es administrador.
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
        [one] { $n } persona usa el equipo, y es administrador.
       *[other] { $n } personas usan el equipo. Una es administrador.
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
        [one] { $n } persona usa el equipo. { $a } son administradores.
       *[other] { $n } personas usan el equipo. { $a } son administradores.
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = Con la sesión iniciada

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = Nombre de inicio de sesión

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = Elegir una imagen

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = Imágenes

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = Cambiar contraseña

# Tip of the round button on a person's card that deletes them and their files.
# SAFETY: needs a human review before it ships
settings-users-delete = Eliminar cuenta y archivos

# Said beside a person once they are deleted.
# SAFETY: needs a human review before it ships
settings-users-deleted = Eliminado

# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
# SAFETY: needs a human review before it ships
settings-users-administrator = Administrador

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = No se pueden quitar los derechos de administrador a la cuenta en uso.

# Said beside a person after they are made an administrator.
settings-users-admin-now = Ahora es administrador

# Said beside a person after they stop being an administrator.
# SAFETY: needs a human review before it ships
settings-users-admin-no-longer = Ya no es administrador

# Typing box in the change password form, for your own current password.
# SAFETY: needs a human review before it ships
settings-users-current-password = Contraseña actual

# Typing box in the change password form for the new password.
# SAFETY: needs a human review before it ships
settings-users-new-password = Contraseña nueva

# Typing box in the change password form where the new password is typed again.
settings-users-again = Repetir contraseña

# Button in the change password form that saves the new password.
settings-users-save = Guardar

# Spoken name of the Save button in the change password form.
settings-users-save-new = Guardar contraseña

# Tip of the button that closes a form on the Users page without saving.
# SAFETY: needs a human review before it ships
settings-users-cancel = Cancelar

# Red words in the change password form when your current password was left empty.
settings-users-need-current = Escribe también la contraseña actual, para que los inicios de sesión guardados sigan funcionando.

# Red words in the change password form when the new password is too short.
settings-users-at-least-8 = Usa al menos 8 caracteres.

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = Las contraseñas no coinciden.

# Said beside a person once their password is changed.
settings-users-password-changed = Contraseña cambiada

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = Contraseña cambiada, pero los inicios de sesión guardados siguen usando la anterior.

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = Elige una imagen PNG, JPG o WebP.

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = No se pudo cambiar la imagen. Inténtalo de nuevo.

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = La imagen aparece en la pantalla de inicio de sesión, pero Trindle no pudo compartirla con otros programas.

# Heading of the form for adding a person.
settings-users-add-someone = Añadir a alguien

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = Cuenta nueva

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = Nombre completo

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = Nombre de inicio de sesión, en minúsculas

# Typing box in the Add someone form for the first password.
# SAFETY: needs a human review before it ships
settings-users-password = Contraseña

# Tip of the button that adds the new person.
settings-users-add-this = Añadir persona

# Red words when the login name typed is not allowed.
settings-users-login-rules = Un nombre de inicio de sesión usa letras minúsculas y números, y empieza por una letra.

# Red words when the new person's password is too short.
settings-users-password-8 = La contraseña necesita al menos 8 caracteres.

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } ya existe.

# Heading of the Saved logins card.
settings-users-saved-logins = Inicios de sesión guardados

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = En el llavero de Trindle

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = En el llavero de GNOME

# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = Trindle no pudo pasarlos al iniciar sesión.

# Tip of the button that moves saved logins to Trindle's keyring.
# SAFETY: needs a human review before it ships
settings-users-move-keyring = Mover al llavero de Trindle

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = Contraseña de la sesión

# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = Mover ahora

# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
# SAFETY: needs a human review before it ships
settings-users-password-for = Contraseña de { $name }

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = Escribe la contraseña de la sesión.

# Said beside the Saved logins line while they are copied.
settings-users-copying = Copiando los inicios de sesión guardados…

# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = { $n } copiados

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
settings-users-nothing-moved =
    { $n ->
        [one] Todavía no se ha movido nada. Escribe la contraseña de { $names }.
       *[other] Todavía no se ha movido nada. Escribe las contraseñas de { $names }.
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = No se pudo terminar. Inténtalo de nuevo.

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = Comprobando las cuentas…

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = Personas

# Under the Administrator line of the placeholder card.
settings-users-looking = Cargando…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = Huellas

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = Añadir huella

# Name of the list for choosing which finger to add.
settings-users-fingers-which = Dedo

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = Añadir dedo

# Name of the button that stops adding a finger.
settings-users-fingers-stop = Detener

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = Quitar huella

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $done } de { $all } toques

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $done } de { $all } deslizamientos

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = Toca, levanta, repite

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = Desliza un dedo por el lector

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = El lector no pudo leerlo. Tócalo otra vez.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = El lector no pudo leerlo. Desliza otra vez.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = Esperando la contraseña. No toques el lector todavía.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = Esperando al teléfono y después la contraseña. No toques el lector todavía.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = No se pudo leer. Vuelve a tocar, apretando un poco más y sin mover el dedo.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = Pasada demasiado corta. Pasa el dedo otra vez, de lado a lado.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = El dedo no está centrado. Vuelve a tocar con el dedo en el centro.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = Levanta el dedo y vuelve a tocar.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = Ese dedo ya está guardado en el lector, quizá por otro sistema, y no se puede mostrar aquí. Prueba con otro dedo.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = Número máximo de huellas alcanzado.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = Se desconectó el lector.

# Red words when another program is using the reader.
settings-users-fingers-busy = Otro programa está usando el lector. Inténtalo de nuevo en un momento.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = No se añadió nada. No se dio la contraseña.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = No se detectó ningún toque durante un rato, así que se detuvo. Inténtalo de nuevo.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = No se pudo añadir la huella. Inténtalo de nuevo.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = No se pudieron leer las huellas guardadas. Inténtalo de nuevo.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = No se pudo quitar la huella, así que sigue desbloqueando la pantalla. Inténtalo de nuevo.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = La huella sigue guardada. No se dio la contraseña.

# The names of the fingers.
settings-users-finger-right-index = Índice derecho

settings-users-finger-left-index = Índice izquierdo

settings-users-finger-right-thumb = Pulgar derecho

settings-users-finger-left-thumb = Pulgar izquierdo

settings-users-finger-right-middle = Corazón derecho

settings-users-finger-left-middle = Corazón izquierdo

settings-users-finger-right-ring = Anular derecho

settings-users-finger-left-ring = Anular izquierdo

settings-users-finger-right-little = Meñique derecho

settings-users-finger-left-little = Meñique izquierdo

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = Iniciar sesión automáticamente

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = El llavero sigue bloqueado

# Said beside a person after automatic login is turned on.
settings-users-auto-now = Inicia sesión automáticamente

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = Pide la contraseña
