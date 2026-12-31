
# machine translated (Vietnamese), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Khởi tạo chùm khóa

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Mở khóa chùm khóa

# Heading over the password box, and the tip shown in the box while it is empty.
# SAFETY: needs a human review before it ships
keyring-password = Mật khẩu

# Main button at the bottom of the password window that checks the password.
# SAFETY: needs a human review before it ships
keyring-unlock = Mở khóa

# Button at the bottom of the password window that closes it without unlocking.
# SAFETY: needs a human review before it ships
keyring-cancel = Hủy


# Shown under the password box while the password is being checked.
keyring-checking = Đang kiểm tra…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = Một chương trình muốn lưu giữ an toàn một mật khẩu. Nhập mật khẩu đăng nhập để khởi tạo chùm khóa. Sau đó chùm khóa tự mở khi đăng nhập.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = Mật khẩu đăng nhập không phải mật khẩu đã dùng để tạo chùm khóa. Nhập mật khẩu cũ một lần. Sau đó chùm khóa tự mở khi đăng nhập.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = Không có mật khẩu nào được nhập khi đăng nhập (vân tay hoặc đăng nhập tự động), nên chùm khóa không thể tự mở. Nhập mật khẩu đăng nhập.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = Một chương trình cần một mật khẩu đã lưu. Nhập mật khẩu đăng nhập để mở khóa chùm khóa.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = Chùm khóa đã dừng

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Sai mật khẩu chùm khóa

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = Tệp chùm khóa bị hỏng, nên Trindle đã không thay đổi gì

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Sai mật khẩu đăng nhập

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Sai mật khẩu.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = Chùm khóa cũ đã không dừng lại.

# Said when the keyring is locked and cannot be used.
keyring-error-locked = Chùm khóa đang bị khóa

# Said when the password given does not open the keyring.
# SAFETY: needs a human review before it ships
keyring-error-wrong-password = Mật khẩu chùm khóa không đúng

# Said when the collection or item asked for is not there.
keyring-error-no-such = Mục đó không tồn tại

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = Tệp chùm khóa bị hỏng



# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = Do { $program } yêu cầu

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = Chùm khóa đang khởi động. Hãy thử lại.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = một chương trình tự gọi mình là { $name }

# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = Chùm khóa không dùng được một số ký tự trong mật khẩu đó.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = Một bản Trindle mới hơn đã tạo chùm khóa, nên chùm khóa không được thay đổi

# Said when the keyring could not be written because the disk is full.
keyring-error-full = Ổ đĩa đã đầy, nên chùm khóa không được thay đổi

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = Không ghi được vào thư mục cá nhân, nên chùm khóa không được thay đổi

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = Không ghi được chùm khóa, nên nó vẫn như cũ
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = Chùm khóa không có thư mục để lưu
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = Không khóa được chùm khóa, nên nó vẫn như cũ

# Said when another program was writing the keyring for too long.
keyring-error-busy = Chương trình khác đang ghi chùm khóa. Hãy thử lại.
