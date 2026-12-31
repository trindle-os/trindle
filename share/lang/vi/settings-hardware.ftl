# machine translated (Vietnamese), not yet reviewed by a person.

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = Phần cứng

# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = phần cứng thiết bị trình điều khiển driver firmware pci usb đồ họa âm thanh mạng bluetooth lưu trữ camera bàn phím chuột thiếu sự cố chip

# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
       *[other] Tất cả { $n } thiết bị đều có trình điều khiển hoạt động.
    }

# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
       *[other] { $n } thiết bị cần chú ý.
    }

# Card names, one for each kind of device.
settings-hardware-kind-graphics = Đồ họa

settings-hardware-kind-sound = Âm thanh

settings-hardware-kind-network = Mạng

settings-hardware-kind-bluetooth = Bluetooth

settings-hardware-kind-storage = Lưu trữ

settings-hardware-kind-input = Bàn phím và chuột

settings-hardware-kind-camera = Camera

settings-hardware-kind-other = Khác

# Under a device that works; name is the driver's name.
settings-hardware-driver = Đang hoạt động. Trình điều khiển: { $name }

# Under a device that works when the driver's name is not known.
settings-hardware-working = Đang hoạt động

# Under a device that has no driver.
settings-hardware-no-driver = Chưa có trình điều khiển

# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = Thiếu firmware

# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = Không dùng trình điều khiển

# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = Thiết bị không rõ { $id }

# Card name.
settings-hardware-chip = Chip bảo mật

# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = Chip không mở khóa ổ đĩa khi khởi động, nên máy hỏi mật khẩu. Nguyên nhân thường gặp là cập nhật BIOS.
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = Ổ đĩa không có khóa chip nên sẽ hỏi mật khẩu.

# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = Dùng lại chip

# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = Mật khẩu ổ đĩa

# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = Hủy

# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = Hãy nhập mật khẩu ổ đĩa trước.

# Beside the line while it works.
settings-hardware-chip-waiting = Đang thiết lập chip

# Once it worked.
settings-hardware-chip-done = Chip sẽ mở khóa ổ đĩa từ lần khởi động sau.

# Card name.
settings-hardware-wl = Trình điều khiển Wi-Fi

# The card's line.
settings-hardware-wl-line = Trình điều khiển Wi-Fi của Broadcom

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Cài trình điều khiển Wi-Fi

# Beside the line while it installs.
settings-hardware-wl-working = Đang cài trình điều khiển Wi-Fi

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = Đã cài. Nếu Wi-Fi không hiện trong Mạng, hãy khởi động lại.

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = Chưa cài được trình điều khiển Wi-Fi.

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = Mật khẩu cho màn hình xanh

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = Hãy khởi động lại để hoàn tất, làm theo các bước bên dưới.

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = PIN mới
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = Nhập lại PIN
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = Hai PIN không khớp nhau.

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = Đang chờ mật khẩu ổ đĩa. Cho đến lúc đó, chip mở khóa như trước.
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = Sau khi chuyển, mỗi nhân hoặc trình khởi động mới sẽ hỏi mật khẩu ổ đĩa một lần.
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = Lần khởi động tới sẽ hỏi mật khẩu ổ đĩa một lần.

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = Chuyển

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = Quên mật khẩu

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = Mật khẩu ổ đĩa mới

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = Nhập lại

# Button that sets the new disk password.
settings-hardware-chip-set-password = Đặt mật khẩu

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = Hai mật khẩu không khớp.

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = Nhập mật khẩu ổ đĩa mới.

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = Đã chuyển. Từ lần khởi động sau, chip sẽ mở khóa ổ đĩa.

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = Đã đặt mật khẩu.

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = Tệp khởi động đã thay đổi ngoài một bản cập nhật.
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = Đây không phải lần khởi động thường lệ của Trindle.
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Khóa Secure Boot đã thay đổi. Nếu không cập nhật firmware, có thể ai đó đã can thiệp vào máy tính.
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot đang tắt. Bật trong BIOS để dùng chip.
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = Firmware và khóa Secure Boot đã thay đổi. Nếu không cập nhật firmware, có thể ai đó đã can thiệp vào máy tính.
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = Duyệt thay đổi khóa
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = Duyệt các thay đổi
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = Chip không còn mở ổ đĩa nữa.
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = Tiêu đề ổ đĩa đã bị thay đổi bên ngoài Trindle.
settings-hardware-chip-older-left = Chưa xóa khóa cũ

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = Mã cho điện thoại

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = Hiện mã
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = Sửa tệp khởi động
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = Đã sửa. Hãy khởi động lại máy.
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = Cần khởi động UEFI.
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = Cần khởi động UEFI 64 bit.
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = Phần sụn hoặc trình điều khiển của một card đã thay đổi. Nếu không cập nhật phần sụn hay lắp card mới, có thể ai đó đã can thiệp vào máy tính.
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = Chấp thuận thay đổi phần sụn
