
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Heading of the box when the question that came with it was empty.
# SAFETY: needs a human review before it ships
unlock-title-default = 磁盘密码

# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
# SAFETY: needs a human review before it ships
unlock-title-encryption = 输入磁盘密码

# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = 显示

# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = 隐藏

# Key hint under the box: F1 restarts the computer.
unlock-restart = 重启

# Key hint under the box: F2 turns the computer off.
unlock-turn-off = 关机

# Red line inside the card when Enter is pressed with nothing typed.
# SAFETY: needs a human review before it ships
unlock-type-first = 请先输入密码，再按回车键

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = 安全芯片没有解锁磁盘。BIOS 更新可能导致这种情况。

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = 要重新启用，请打开“设置”，进入“硬件”，点“再次使用芯片”。

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = 没有找到安全芯片。可能在 BIOS 中被关闭了。

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = 在 BIOS 中重新打开它，就不用输入密码即可启动。

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = 输入 PIN 或磁盘密码

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN 不对

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = PIN 输入错误次数过多。

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = PIN 输入错误次数过多，安全芯片已锁定。

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = 启动文件已更改，因此芯片未解锁磁盘。

# Second line under unlock-start-changed.
unlock-start-changed-fix = 更新后属正常情况。

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = 先在手机上核对代码。

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = 无代码：启动文件已更改。

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = 仅在 Trindle 事先告知时输入密码。

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = 新 PIN，6 到 12 位数字

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = 再次输入新 PIN

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = 需要更长的 PIN。按 Esc 跳过。
