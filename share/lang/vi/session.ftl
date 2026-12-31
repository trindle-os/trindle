
# machine translated (Vietnamese), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = Nhập mã PIN

# Heading of the card when the password is the way in.
session-lock-locked = Đã khóa

# Button under the PIN card that changes to typing the password.
# SAFETY: needs a human review before it ships
session-lock-use-password = Dùng mật khẩu

# Button under the password card that changes to typing a PIN.
# SAFETY: needs a human review before it ships
session-lock-use-pin = Dùng mã PIN

# Name shown beside the phone button, to unlock with the person's phone.
# SAFETY: needs a human review before it ships
session-lock-use-phone = Dùng điện thoại

# Shown while the typed password or PIN is being checked.
session-lock-checking = Đang kiểm tra…

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = Mã PIN đã hết hạn. Nhập mật khẩu.

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = Sai mã PIN quá nhiều lần. Dùng mật khẩu.

# Shown after a wrong PIN, with how many tries are left (1 is one try left).
# SAFETY: needs a human review before it ships
session-lock-wrong-pin =
    { $n ->
       *[other] Sai mã PIN. Còn { $n } lần thử.
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = Đang hỏi điện thoại…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = Không mở khóa được bằng điện thoại. Dùng mã PIN.

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = Không mở khóa được bằng điện thoại. Nhập mật khẩu.

# Shown when the password typed is not the person's password.
session-lock-wrong-password = Sai mật khẩu.

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = Đang khởi động màn hình nền

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = Ảnh lớn hơn màn hình và dùng thêm bộ nhớ.

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = Hình nền động dùng nhiều bộ nhớ và pin hơn.
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = Không có đồ họa 3D nên hình nền đứng yên.

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = lớn hơn 4K

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = lớn hơn màn hình

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = trên 20 MB (200 MB nếu là hình động)

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = trên 20 MB

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = trên 200 MB

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first } hoặc { $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
       *[other] Trindle đã bỏ qua { $count } ảnh vì chúng { $why }.
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = Việc kiểm tra mất quá nhiều thời gian. Thử lại.

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = Khởi động lại toàn bộ màn hình nền?

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = Mọi cửa sổ đang mở sẽ đóng. Những gì chưa lưu sẽ bị mất.

# Tip of the round button that leaves everything as it is.
session-restart-cancel = Huỷ

# Main button that restarts the whole desktop.
session-restart-go = Khởi động lại
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = Đang khóa màn hình trước khi ngủ

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = Vẫn đang kiểm tra. Thử lại sau giây lát.

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
       *[other] Sai quá nhiều lần. Hãy thử lại sau { $n } giây.
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = Hoặc dùng vân tay

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = Không nhận ra vân tay.

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = Không đọc được vân tay. Thử lại.

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = Thử vân tay quá nhiều lần. Dùng mật khẩu.
