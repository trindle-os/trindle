# machine translated (Simplified Chinese), not yet reviewed by a person.

# Heading of the card when the PIN is the way in.
session-lock-enter-pin = 输入 PIN 码

# Heading of the card when the password is the way in.
session-lock-locked = 已锁定

# SAFETY: needs a human review before it ships
# Button under the PIN card that changes to typing the password.
session-lock-use-password = 使用密码

# SAFETY: needs a human review before it ships
# Button under the password card that changes to typing a PIN.
session-lock-use-pin = 使用 PIN 码

# SAFETY: needs a human review before it ships
# Name shown beside the phone button, to unlock with the person's phone.
session-lock-use-phone = 使用手机

# Shown while the typed password or PIN is being checked.
session-lock-checking = 正在检查……

# Shown when the PIN has run out of time and the password is asked for instead.
session-lock-pin-timed-out = PIN 码已超时。输入密码。

# Shown after too many wrong PINs, and the password is asked for instead.
session-lock-too-many-pins = PIN 码错误次数过多。改用密码。

# SAFETY: needs a human review before it ships
# Shown after a wrong PIN, with how many tries are left (1 is one try left).
session-lock-wrong-pin =
    { $n ->
       *[other] PIN 码不对。还剩 { $n } 次机会。
    }

# Shown while the phone is asked to unlock the screen.
session-lock-asking-phone = 正在询问手机…

# Shown when the phone did not unlock the screen and the PIN may be typed.
session-lock-phone-no-pin = 无法用手机解锁。改用 PIN 码。

# Shown when the phone did not unlock the screen and the password must be typed.
session-lock-phone-no-password = 无法用手机解锁。输入密码。

# Shown when the password typed is not the person's password.
session-lock-wrong-password = 密码错误。

# The card shown while the desktop comes up, with a ring turning.
session-one-moment = 正在启动桌面

# Said beside a picture bigger than the screen, which uses more memory than it needs.
session-wallpaper-bigger-than-screen = 图片比屏幕大，会多占用内存。

# Said beside a moving wallpaper, which uses more memory and battery than a still one.
session-wallpaper-moving-costs = 动态壁纸会占用更多内存和电量。
# Said beside a moving wallpaper that holds still on its first frame because the processor draws everything, with no 3D.
session-wallpaper-moving-still = 没有 3D 图形，因此保持静止。

# A reason a wallpaper was left out: the picture is larger than 4K.
session-wallpaper-larger-4k = 大于 4K

# A reason a wallpaper was left out: the film is bigger than the screen.
session-wallpaper-larger-screen = 大于屏幕

# A reason a wallpaper was left out: its file is over 20 MB, or over 200 MB if it moves.
session-wallpaper-over-20-or-200 = 超过 20 MB（动态壁纸超过 200 MB）

# A reason a wallpaper was left out: its file is over 20 MB.
session-wallpaper-over-20 = 超过 20 MB

# A reason a wallpaper was left out: its file is over 200 MB.
session-wallpaper-over-200 = 超过 200 MB

# Two reasons joined, as in "larger than 4K or over 20 MB"; the two come in.
session-wallpaper-reasons-or = { $first }或{ $second }

# The line that says how many wallpapers were left out and why; the count and the reasons come in.
session-wallpaper-left-out =
    { $count ->
       *[other] Trindle 略过了 { $count } 张图片，因为它们{ $why }。
    }

# Under the lock screen when a phone or password check was given up on.
session-lock-check-abandoned = 检查耗时过长。再试一次。

# Heading of the question asked by Ctrl+Alt+Shift+Esc and by the Restart everything button in Settings.
session-restart-question = 重启整个桌面吗？

# Under the heading: what restarting everything does to the open windows.
session-restart-windows = 所有打开的窗口都将关闭。未保存的内容将丢失。

# Tip of the round button that leaves everything as it is.
session-restart-cancel = 取消

# Main button that restarts the whole desktop.
session-restart-go = 重启
# The reason shown by the system while the screen locks before sleep.
session-sleep-lock-reason = 睡眠前锁定屏幕

# Under the lock screen when Enter is pressed while the last try, given up on, is still being checked.
session-lock-still-checking = 仍在检查。稍后再试。

# Under the lock screen after several wrong tries, with how many seconds to wait (1 is one second).
session-lock-wait =
    { $n ->
       *[other] 错误次数过多。请在 { $n } 秒后重试。
    }

# Shown under the clock while the fingerprint reader waits for a finger.
session-lock-finger-ready = 或使用指纹

# Shown when the finger on the reader is not one that was added.
session-lock-finger-no-match = 无法识别指纹。

# Shown when the reader could not read the finger well enough.
session-lock-finger-not-read = 无法读取指纹。再试一次。

# Shown when too many fingers were refused: only the password or PIN unlocks now.
session-lock-finger-too-many = 指纹尝试次数过多。改用密码。
