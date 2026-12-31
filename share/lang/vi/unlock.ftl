# machine translated (Vietnamese), not yet reviewed by a person.

# Heading of the box when the question that came with it was empty.
# SAFETY: needs a human review before it ships
unlock-title-default = Mật khẩu ổ đĩa

# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
# SAFETY: needs a human review before it ships
unlock-title-encryption = Nhập mật khẩu ổ đĩa

# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = Hiện

# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = Ẩn

# Key hint under the box: F1 restarts the computer.
unlock-restart = Khởi động lại

# Key hint under the box: F2 turns the computer off.
unlock-turn-off = Tắt máy

# Red line inside the card when Enter is pressed with nothing typed.
# SAFETY: needs a human review before it ships
unlock-type-first = Hãy nhập mật khẩu, rồi nhấn Enter

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = Chip bảo mật không mở khóa ổ đĩa. Cập nhật BIOS có thể gây ra điều đó.

# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = Để bật lại: Cài đặt, Phần cứng, Dùng lại chip.

# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = Không tìm thấy chip bảo mật. Có thể nó bị tắt trong BIOS.

# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = Hãy bật lại trong BIOS để khởi động không cần mật khẩu.

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = Nhập PIN hoặc mật khẩu ổ đĩa

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN không đúng

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = Nhập PIN không đúng quá nhiều lần.

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = Chip bảo mật đã bị khóa vì nhập PIN không đúng quá nhiều lần.

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = Tệp khởi động đã thay đổi nên chip không mở khóa ổ đĩa.

# Second line under unlock-start-changed.
unlock-start-changed-fix = Bình thường sau khi cập nhật.

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = Kiểm tra mã trên điện thoại trước.

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = Không có mã: tệp khởi động đã thay đổi.

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = Chỉ nhập mật khẩu nếu Trindle đã báo trước.

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = Mã PIN mới, 6 đến 12 chữ số

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = Nhập lại mã PIN mới

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = Cần mã PIN dài hơn. Esc để bỏ qua.
