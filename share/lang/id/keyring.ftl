# machine translated (Indonesian), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Mulai keyring

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Buka kunci keyring

# Heading over the password box, and the tip shown in the box while it is empty.
# SAFETY: needs a human review before it ships
keyring-password = Kata sandi

# Main button at the bottom of the password window that checks the password.
# SAFETY: needs a human review before it ships
keyring-unlock = Buka kunci

# Button at the bottom of the password window that closes it without unlocking.
# SAFETY: needs a human review before it ships
keyring-cancel = Batal


# Shown under the password box while the password is being checked.
keyring-checking = Memeriksa…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = Sebuah program ingin menyimpan kata sandi dengan aman. Ketik kata sandi login untuk memulai keyring. Setelah itu keyring terbuka sendiri saat login.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = Kata sandi login bukan yang dipakai untuk membuat keyring. Ketik yang lama satu kali. Setelah itu keyring terbuka sendiri saat login.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = Tidak ada kata sandi yang diketik saat login (sidik jari atau login otomatis), jadi keyring tidak dapat terbuka sendiri. Ketik kata sandi login.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = Sebuah program meminta kata sandi tersimpan. Ketik kata sandi login untuk membuka kunci keyring.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = Keyring telah berhenti

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Kata sandi keyring salah

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = File keyring rusak, jadi Trindle tidak mengubahnya

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Kata sandi login salah

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Kata sandi salah.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = Keyring lama tidak berhenti.

# Said when the keyring is locked and cannot be used.
keyring-error-locked = Keyring terkunci

# Said when the password given does not open the keyring.
# SAFETY: needs a human review before it ships
keyring-error-wrong-password = Kata sandi keyring salah

# Said when the collection or item asked for is not there.
keyring-error-no-such = Item itu tidak ada

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = File keyring rusak



# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = Diminta oleh { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = Keyring sedang dimulai. Coba lagi.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = program yang menamakan dirinya { $name }


# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = Gantungan kunci tidak dapat memakai sebagian huruf dalam kata sandi itu.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = Keyring dibuat Trindle yang lebih baru, jadi tidak diubah

# Said when the keyring could not be written because the disk is full.
keyring-error-full = Disk penuh, jadi keyring tidak diubah

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = Folder Home tidak dapat ditulisi, jadi keyring tidak diubah

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = Keyring tidak dapat ditulis, jadi tetap seperti semula
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = Keyring tidak punya folder untuk menyimpannya
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = Keyring tidak dapat dikunci, jadi tetap seperti semula

# Said when another program was writing the keyring for too long.
keyring-error-busy = Program lain sedang menulis keyring. Coba lagi.
