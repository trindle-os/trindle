# machine translated (Russian), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Запуск связки ключей

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Разблокировка связки ключей

# Heading over the password box, and the tip shown in the box while it is empty.
# SAFETY: needs a human review before it ships
keyring-password = Пароль

# Main button at the bottom of the password window that checks the password.
# SAFETY: needs a human review before it ships
keyring-unlock = Разблокировать

# Button at the bottom of the password window that closes it without unlocking.
# SAFETY: needs a human review before it ships
keyring-cancel = Отмена


# Shown under the password box while the password is being checked.
keyring-checking = Проверка…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = Программа хочет надёжно сохранить пароль. Введите пароль входа, чтобы запустить связку ключей. Дальше она будет открываться сама при входе.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = Пароль входа не тот, с которым создана связка ключей. Один раз введите старый пароль. Дальше связка будет открываться сама при входе.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = Пароль при входе не вводился (отпечаток пальца или автоматический вход), поэтому связка ключей не открылась сама. Введите пароль входа.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = Программа запрашивает сохранённый пароль. Введите пароль входа, чтобы разблокировать связку ключей.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = Связка ключей остановилась

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Неверный пароль связки ключей

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = Файл связки ключей повреждён, поэтому Trindle его не изменила

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Неверный пароль входа

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Неверный пароль.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = Старая связка ключей не остановилась.

# Said when the keyring is locked and cannot be used.
# SAFETY: needs a human review before it ships
keyring-error-locked = Связка ключей заблокирована

# Said when the password given does not open the keyring.
# SAFETY: needs a human review before it ships
keyring-error-wrong-password = Неверный пароль связки ключей

# Said when the collection or item asked for is not there.
keyring-error-no-such = Такой записи нет

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = Файл связки ключей повреждён


# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = Запрошено программой { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = Связка ключей запускается. Попробуйте ещё раз.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = программа, которая называет себя { $name }

# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = Связка ключей не может использовать некоторые символы этого пароля.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = Связку ключей создала более новая версия Trindle, поэтому она не изменена

# Said when the keyring could not be written because the disk is full.
keyring-error-full = Диск заполнен, поэтому связка ключей не изменена

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = В домашнюю папку нельзя записывать, поэтому связка ключей не изменена

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = Не удалось записать связку ключей, поэтому она осталась прежней
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = Для связки ключей нет папки, где её можно хранить
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = Не удалось заблокировать связку ключей, поэтому она осталась прежней

# Said when another program was writing the keyring for too long.
keyring-error-busy = Другая программа записывает связку ключей. Повторите попытку.
