# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = 硬件

# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = 硬件 设备 驱动 驱动程序 固件 缺少 问题 芯片 显卡 声音 网络 蓝牙 存储 摄像头 键盘 鼠标 hardware devices drivers driver firmware pci usb graphics sound network bluetooth storage camera keyboard mouse missing problem chip

# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
       *[other] { $n } 个设备均有可用的驱动程序。
    }

# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
       *[other] 有 { $n } 个设备需要处理。
    }

# Card names, one for each kind of device.
settings-hardware-kind-graphics = 显卡

settings-hardware-kind-sound = 声音

settings-hardware-kind-network = 网络

settings-hardware-kind-bluetooth = 蓝牙

settings-hardware-kind-storage = 存储

settings-hardware-kind-input = 键盘和鼠标

settings-hardware-kind-camera = 摄像头

settings-hardware-kind-other = 其他

# Under a device that works; name is the driver's name.
settings-hardware-driver = 正常。驱动程序：{ $name }

# Under a device that works when the driver's name is not known.
settings-hardware-working = 正常

# Under a device that has no driver.
settings-hardware-no-driver = 没有驱动程序

# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = 缺少固件

# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = 未使用驱动程序

# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = 未知设备 { $id }

# Card name.
settings-hardware-chip = 安全芯片

# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = 启动时芯片没有解锁磁盘，所以要求输入密码。常见原因是 BIOS 更新。
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = 磁盘没有芯片密钥，因此会要求输入密码。

# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = 再次使用芯片

# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = 磁盘密码

# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = 取消

# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = 请先输入磁盘密码。

# Beside the line while it works.
settings-hardware-chip-waiting = 正在设置芯片

# Once it worked.
settings-hardware-chip-done = 从下次启动起，芯片会解锁磁盘。

# Card name.
settings-hardware-wl = Wi-Fi 驱动

# The card's line.
settings-hardware-wl-line = Broadcom 的 Wi-Fi 驱动

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = 安装 Wi-Fi 驱动

# Beside the line while it installs.
settings-hardware-wl-working = 正在安装 Wi-Fi 驱动

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = 已安装。如果“网络”中没有显示 Wi-Fi，请重启。

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = Wi-Fi 驱动没有安装。

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = 蓝屏时使用的密码

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = 请按下面的步骤重启以完成。

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = 新 PIN
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = 再次输入 PIN
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = 两次输入的 PIN 不一致。

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = 正在等待磁盘密码。在此之前，芯片照常解锁。
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = 迁移后，每次更新内核或引导加载程序，都会要求输入一次磁盘密码。
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = 下次启动时会要求输入一次磁盘密码。

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = 迁移

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = 忘记密码

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = 新的磁盘密码

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = 再次输入

# Button that sets the new disk password.
settings-hardware-chip-set-password = 设置密码

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = 两次输入的密码不一致。

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = 请输入新的磁盘密码。

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = 已迁移。从下次启动起，芯片将解锁磁盘。

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = 密码已设置。

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = 启动文件在更新之外被更改。
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = 这不是 Trindle 的常规启动。
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = 安全启动密钥已更改。如果没有更新固件，可能有人篡改了电脑。
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = 安全启动已关闭。请在 BIOS 中开启以使用芯片。
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = 固件和安全启动密钥已更改。如果没有更新固件，可能有人篡改了电脑。
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = 批准密钥更改
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = 批准更改
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = 芯片不再打开磁盘。
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = 磁盘头在 Trindle 之外被更改。
settings-hardware-chip-older-left = 旧密钥未移除

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = 手机代码

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = 显示代码
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = 修复启动文件
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = 已修复。请重启电脑。
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = 需要 UEFI 启动。
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = 需要 64 位 UEFI 启动。
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = 固件或某个扩展卡的驱动程序已更改。如果没有更新固件，也没有装新卡，可能有人动过这台计算机。
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = 批准固件更改
