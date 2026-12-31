
# machine translated (Spanish), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Iniciar llavero

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Desbloquear llavero

# SAFETY: needs a human review before it ships
# Heading over the password box, and the tip shown in the box while it is empty.
keyring-password = Contraseña

# SAFETY: needs a human review before it ships
# Main button at the bottom of the password window that checks the password.
keyring-unlock = Desbloquear

# SAFETY: needs a human review before it ships
# Button at the bottom of the password window that closes it without unlocking.
keyring-cancel = Cancelar


# Shown under the password box while the password is being checked.
keyring-checking = Comprobando…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = Un programa quiere guardar una contraseña de forma segura. Escribe la contraseña de inicio de sesión para iniciar el llavero. Después se abre solo al iniciar sesión.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = La contraseña de inicio de sesión no es la que se usó para crear el llavero. Escribe la antigua una vez. Después, el llavero se abre solo al iniciar sesión.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = No se escribió ninguna contraseña al iniciar sesión (huella digital o inicio de sesión automático), así que el llavero no pudo abrirse solo. Escribe la contraseña de inicio de sesión.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = Un programa quiere una contraseña guardada. Escribe la contraseña de inicio de sesión para desbloquear el llavero.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = El llavero se ha detenido

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Contraseña del llavero incorrecta

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = El archivo del llavero está dañado, así que Trindle no lo ha modificado

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Contraseña de inicio de sesión incorrecta

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Contraseña incorrecta.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = El llavero antiguo no se detuvo.

# Said when the keyring is locked and cannot be used.
keyring-error-locked = El llavero está bloqueado

# SAFETY: needs a human review before it ships
# Said when the password given does not open the keyring.
keyring-error-wrong-password = Contraseña del llavero incorrecta

# Said when the collection or item asked for is not there.
keyring-error-no-such = Ese elemento no existe

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = El archivo del llavero está dañado



# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = Solicitado por { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = El llavero se está iniciando. Inténtalo de nuevo.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = un programa que se llama a sí mismo { $name }

# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = El llavero no puede usar algunas de las letras de esa contraseña.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = Un Trindle más nuevo creó el llavero, así que no se cambió

# Said when the keyring could not be written because the disk is full.
keyring-error-full = El disco está lleno, así que el llavero no se cambió

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = No se puede escribir en la carpeta personal, así que el llavero no se cambió

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = No se pudo escribir el llavero, así que sigue como estaba
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = El llavero no tiene una carpeta donde guardarse
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = No se pudo bloquear el llavero, así que sigue como estaba

# Said when another program was writing the keyring for too long.
keyring-error-busy = Otro programa está escribiendo el llavero. Inténtalo de nuevo.
