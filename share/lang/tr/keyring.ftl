
# machine translated (Turkish), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Anahtarlığı başlat

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Anahtarlığın kilidini aç

# Heading over the password box, and the tip shown in the box while it is empty.
# SAFETY: needs a human review before it ships
keyring-password = Parola

# Main button at the bottom of the password window that checks the password.
# SAFETY: needs a human review before it ships
keyring-unlock = Kilidi aç

# Button at the bottom of the password window that closes it without unlocking.
# SAFETY: needs a human review before it ships
keyring-cancel = İptal


# Shown under the password box while the password is being checked.
keyring-checking = Denetleniyor…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = Bir program bir parolayı güvende tutmak istiyor. Anahtarlığı başlatmak için oturum açma parolasını yazın. Sonra oturum açılışında kendiliğinden açılır.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = Oturum açma parolası, anahtarlığın oluşturulduğu parola değil. Eskisini bir kez yazın. Anahtarlık sonra oturum açılışında kendiliğinden açılır.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = Oturum açarken parola yazılmadı (parmak izi ya da otomatik oturum açma), bu yüzden anahtarlık kendiliğinden açılamadı. Oturum açma parolasını yazın.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = Bir program kayıtlı bir parola istiyor. Anahtarlığın kilidini açmak için oturum açma parolasını yazın.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = Anahtarlık durdu

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Yanlış anahtarlık parolası

# Shown under the box when the keyring file is damaged and has been left as it is.
# SAFETY: needs a human review before it ships
keyring-damaged-left = Anahtarlık dosyası bozuk, bu yüzden Trindle onu değiştirmedi

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Yanlış oturum açma parolası

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Yanlış parola.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = Eski anahtarlık durmadı.

# Said when the keyring is locked and cannot be used.
# SAFETY: needs a human review before it ships
keyring-error-locked = Anahtarlık kilitli

# Said when the password given does not open the keyring.
# SAFETY: needs a human review before it ships
keyring-error-wrong-password = Anahtarlık parolası yanlış

# Said when the collection or item asked for is not there.
keyring-error-no-such = Bu öğe yok

# Said when the keyring file cannot be read as a keyring.
# SAFETY: needs a human review before it ships
keyring-error-damaged = Anahtarlık dosyası bozuk



# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = İsteyen: { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = Anahtarlık başlıyor. Yeniden deneyin.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = kendine { $name } diyen bir program
# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = Anahtarlık bu paroladaki bazı harfleri kullanamıyor.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = Anahtarlığı daha yeni bir Trindle yaptı, bu yüzden değiştirilmedi

# Said when the keyring could not be written because the disk is full.
keyring-error-full = Disk dolu, bu yüzden anahtarlık değiştirilmedi

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = Ana klasöre yazılamıyor, bu yüzden anahtarlık değiştirilmedi

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = Anahtarlık yazılamadı, bu yüzden eskisi gibi duruyor
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = Anahtarlığın saklanacağı bir klasör yok
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = Anahtarlık kilitlenemedi, bu yüzden eskisi gibi duruyor

# Said when another program was writing the keyring for too long.
keyring-error-busy = Başka bir program anahtarlığa yazıyor. Yeniden deneyin.
