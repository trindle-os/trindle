# machine translated (Korean), not yet reviewed by a person.

## The disk-password screen (src/unlock): shown while the computer starts, before any desktop. Its words are built into that small program on their own.

# Heading of the box when the question that came with it was empty.
unlock-title-default = 디스크 비밀번호
# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
unlock-title-encryption = 디스크 비밀번호 입력
# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = 표시
# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = 숨기기
# Key hint under the box: F1 restarts the computer.
unlock-restart = 다시 시작
# Key hint under the box: F2 turns the computer off.
unlock-turn-off = 끄기
# Red line inside the card when Enter is pressed with nothing typed.
unlock-type-first = 비밀번호를 입력한 다음 Enter를 누르세요
# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = 보안 칩이 디스크를 열지 못했어요. BIOS 업데이트 때문일 수 있어요.
# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = 다시 켜려면 설정, 하드웨어, 칩 다시 사용으로 가세요.
# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = 보안 칩을 찾지 못했어요. BIOS에서 꺼져 있을 수 있어요.
# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = 비밀번호 없이 시작하려면 BIOS에서 다시 켜세요.

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = PIN 또는 디스크 비밀번호 입력

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PIN이 맞지 않아요

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = PIN을 너무 많이 틀렸어요.

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = PIN을 너무 많이 틀려서 보안 칩이 잠겼어요.

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = 시작 파일이 바뀌어 칩이 디스크를 잠금 해제하지 않았습니다.

# Second line under unlock-start-changed.
unlock-start-changed-fix = 업데이트 후에는 정상입니다.

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = 먼저 휴대폰에서 코드를 확인합니다.

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = 코드 없음: 시작 파일이 바뀌었습니다.

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = Trindle이 미리 알린 경우에만 비밀번호를 입력합니다.

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = 새 PIN, 6~12자리

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = 새 PIN 다시 입력

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = 더 긴 PIN이 필요합니다. Esc로 건너뛰기.
