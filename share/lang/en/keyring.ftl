# Trindle's keyring: the password window it opens, and the words it gives
# back to the person who typed the password. The keyring's own error names
# and the faults sent back to the program that asked are not here.
#
# Rules for new words: one key for each, a comment above saying where it is
# shown, sentence case, UK English, no em dashes, and never written inline in
# the code. Keys start with the part of Trindle that shows them.

## The password window (src/keyring/prompt.rs)

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Start keyring
# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Unlock keyring
# Heading over the password box, and the tip shown in the box while it is empty.
keyring-password = Password
# Main button at the bottom of the password window that checks the password.
keyring-unlock = Unlock
# Button at the bottom of the password window that closes it without unlocking.
keyring-cancel = Cancel
# Shown under the password box while the password is being checked.
keyring-checking = Checking…

## Why the password window is up (src/keyring/service.rs, why)

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = A program wants to keep a password safe. Type the login password to start the keyring. It then opens automatically at login.
# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = The login password differs from the one the keyring was made with. Type the old one once. The keyring then opens automatically at login.
# Under the title when no password was typed at login, for example with a fingerprint or automatic login.
keyring-why-no-login = No password was typed at login (fingerprint or automatic login), so the keyring couldn't open automatically. Type the login password.
# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = A program wants a saved password. Type the login password to unlock the keyring.

# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = Requested by { $program }
# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = The keyring is starting. Try again.
# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = a program that identifies itself as { $name }

## Words under the password box after a check (src/keyring/service.rs)

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = The keyring has stopped
# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Incorrect keyring password
# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = The keyring file is damaged, so Trindle hasn't changed it
# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Incorrect login password
# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = The keyring can't use some of the letters in that password.

## Moving the keyring from Settings (src/keyring/migrate.rs)

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Incorrect password.
# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = The old keyring didn't stop.

## Words the keyring gives when it is asked (src/keyring/store.rs, Error)

# Said when the keyring is locked and cannot be used.
keyring-error-locked = The keyring is locked
# Said when the password given does not open the keyring.
keyring-error-wrong-password = Incorrect keyring password
# Said when the collection or item asked for is not there.
keyring-error-no-such = That item doesn't exist
# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = The keyring file is damaged
# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = A newer Trindle made the keyring, so it wasn't changed
# Said when the keyring could not be written because the disk is full.
keyring-error-full = The disk is full, so the keyring wasn't changed
# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = The home folder can't be written to, so the keyring wasn't changed
# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = The keyring couldn't be written, so it is unchanged
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = The keyring has no folder to be kept in
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = The keyring couldn't be locked, so it is unchanged
# Said when another program was writing the keyring for too long.
keyring-error-busy = Something else is writing the keyring. Try again.
