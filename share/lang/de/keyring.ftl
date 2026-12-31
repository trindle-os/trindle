
# machine translated (German), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Schlüsselbund starten

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Schlüsselbund entsperren

# Heading over the password box, and the tip shown in the box while it is empty.
# SAFETY: needs a human review before it ships
keyring-password = Passwort

# Main button at the bottom of the password window that checks the password.
# SAFETY: needs a human review before it ships
keyring-unlock = Entsperren

# Button at the bottom of the password window that closes it without unlocking.
# SAFETY: needs a human review before it ships
keyring-cancel = Abbrechen


# Shown under the password box while the password is being checked.
keyring-checking = Wird geprüft …

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = Ein Programm möchte ein Passwort sicher aufbewahren. Anmeldepasswort eingeben, um den Schlüsselbund zu starten. Danach öffnet er sich bei der Anmeldung von selbst.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = Das Anmeldepasswort ist nicht das, mit dem der Schlüsselbund angelegt wurde. Einmal das alte eingeben. Danach öffnet sich der Schlüsselbund bei der Anmeldung von selbst.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = Bei der Anmeldung wurde kein Passwort eingegeben (Fingerabdruck oder automatische Anmeldung), daher konnte sich der Schlüsselbund nicht von selbst öffnen. Anmeldepasswort eingeben.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = Ein Programm möchte ein gespeichertes Passwort. Anmeldepasswort eingeben, um den Schlüsselbund zu entsperren.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = Der Schlüsselbund wurde angehalten

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Falsches Schlüsselbund-Passwort

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = Die Schlüsselbund-Datei ist beschädigt, deshalb hat Trindle sie nicht verändert

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Falsches Anmeldepasswort

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Falsches Passwort.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = Der alte Schlüsselbund ließ sich nicht beenden.

# Said when the keyring is locked and cannot be used.
# SAFETY: needs a human review before it ships
keyring-error-locked = Der Schlüsselbund ist gesperrt

# Said when the password given does not open the keyring.
# SAFETY: needs a human review before it ships
keyring-error-wrong-password = Falsches Schlüsselbund-Passwort

# Said when the collection or item asked for is not there.
keyring-error-no-such = Das Element gibt es nicht

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = Die Schlüsselbund-Datei ist beschädigt


# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = Angefragt von { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = Der Schlüsselbund startet. Versuche es noch einmal.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = ein Programm, das sich { $name } nennt

# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = Der Schlüsselbund kann einige Zeichen in diesem Passwort nicht verwenden.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = Ein neueres Trindle hat den Schlüsselbund erstellt, daher wurde er nicht geändert

# Said when the keyring could not be written because the disk is full.
keyring-error-full = Der Datenträger ist voll, darum wurde der Schlüsselbund nicht geändert

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = In den Home-Ordner kann nicht geschrieben werden, daher wurde der Schlüsselbund nicht geändert

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = Der Schlüsselbund ließ sich nicht schreiben, darum ist er, wie er war
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = Für den Schlüsselbund gibt es keinen Ordner zum Aufbewahren
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = Der Schlüsselbund ließ sich nicht sperren, darum ist er, wie er war

# Said when another program was writing the keyring for too long.
keyring-error-busy = Etwas anderes schreibt gerade den Schlüsselbund. Versuche es noch einmal.
