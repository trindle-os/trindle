# machine translated (Simplified Chinese), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = 启动密钥环

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = 解锁密钥环

# SAFETY: needs a human review before it ships
# Heading over the password box, and the tip shown in the box while it is empty.
keyring-password = 密码

# SAFETY: needs a human review before it ships
# Main button at the bottom of the password window that checks the password.
keyring-unlock = 解锁

# SAFETY: needs a human review before it ships
# Button at the bottom of the password window that closes it without unlocking.
keyring-cancel = 取消


# Shown under the password box while the password is being checked.
keyring-checking = 正在检查…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = 有程序想要安全地保存密码。输入登录密码以启动密钥环。之后登录时它会自动打开。

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = 登录密码与创建密钥环时用的密码不同。输入一次旧密码。之后密钥环会在登录时自动打开。

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = 登录时没有输入密码（使用了指纹或自动登录），所以密钥环无法自动打开。输入登录密码。

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = 有程序想要使用已保存的密码。输入登录密码以解锁密钥环。

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = 密钥环已停止

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = 密钥环密码错误

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = 密钥环文件已损坏，因此 Trindle 没有改动它

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = 登录密码错误

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = 密码错误。

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = 旧的密钥环没有停止。

# Said when the keyring is locked and cannot be used.
keyring-error-locked = 密钥环已锁定

# SAFETY: needs a human review before it ships
# Said when the password given does not open the keyring.
keyring-error-wrong-password = 密钥环密码不正确

# Said when the collection or item asked for is not there.
keyring-error-no-such = 没有这个项目

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = 密钥环文件已损坏


# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = 由 { $program } 请求

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = 密钥环正在启动。请重试。

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = 一个自称 { $name } 的程序


# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = 密钥环无法使用该密码中的某些字符。

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = 密钥环由更新版本的 Trindle 创建，所以未作更改

# Said when the keyring could not be written because the disk is full.
keyring-error-full = 磁盘已满，所以密钥环没有更改

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = 主文件夹无法写入，所以密钥环未作更改

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = 无法写入密钥环，所以它保持原样
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = 密钥环没有可保存它的文件夹
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = 无法锁定密钥环，所以它保持原样

# Said when another program was writing the keyring for too long.
keyring-error-busy = 其他程序正在写入密钥环。请再试一次。
