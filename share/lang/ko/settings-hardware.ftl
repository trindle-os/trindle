# machine translated (Korean), not yet reviewed by a person.

# Settings, Hardware page: the computer's devices by kind and which ones have no working driver.

## The page (src/settings/panels/hardware.rs)

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = 하드웨어
# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = 하드웨어 장치 기기 드라이버 펌웨어 pci usb 그래픽 소리 네트워크 bluetooth 저장소 카메라 키보드 마우스 없음 문제 칩 hardware devices drivers driver firmware graphics sound network storage camera keyboard mouse missing problem chip
# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
       *[other] 장치 { $n }개 모두 드라이버가 잘 작동해요.
    }
# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
       *[other] 장치 { $n }개를 확인해야 해요.
    }
# Card names, one for each kind of device.
settings-hardware-kind-graphics = 그래픽
settings-hardware-kind-sound = 소리
settings-hardware-kind-network = 네트워크
settings-hardware-kind-bluetooth = Bluetooth
settings-hardware-kind-storage = 저장소
settings-hardware-kind-input = 키보드와 마우스
settings-hardware-kind-camera = 카메라
settings-hardware-kind-other = 기타
# Under a device that works; name is the driver's name.
settings-hardware-driver = 정상 작동. 드라이버: { $name }
# Under a device that works when the driver's name is not known.
settings-hardware-working = 정상 작동
# Under a device that has no driver.
settings-hardware-no-driver = 드라이버 없음
# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = 펌웨어 없음
# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = 사용 중인 드라이버 없음
# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = 알 수 없는 장치 { $id }

## The security chip card, shown only after the TPM chip did not unlock the encrypted disk at start

# Card name.
settings-hardware-chip = 보안 칩
# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = 시작할 때 칩이 디스크 잠금을 풀지 못해서 암호를 물었어요. BIOS 업데이트가 흔한 원인이에요.
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = 디스크에 칩 키가 없어서 암호를 물어요.
# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = 칩 다시 사용
# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = 디스크 암호
# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = 취소
# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = 먼저 디스크 암호를 입력하세요.
# Beside the line while it works.
settings-hardware-chip-waiting = 칩을 설정하는 중
# Once it worked.
settings-hardware-chip-done = 다음 시작부터 칩이 디스크 잠금을 풀어요.

# Card name.
settings-hardware-wl = Wi-Fi 드라이버

# The card's line.
settings-hardware-wl-line = Broadcom Wi-Fi 드라이버

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Wi-Fi 드라이버 설치

# Beside the line while it installs.
settings-hardware-wl-working = Wi-Fi 드라이버를 설치하는 중

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = 설치했어요. 네트워크에 Wi-Fi가 보이지 않으면 다시 시작하세요.

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = Wi-Fi 드라이버를 설치하지 못했어요.

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = 파란 화면용 비밀번호

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = 아래 단계를 따라 다시 시작해서 마무리하세요.

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = 새 PIN
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = PIN 다시 입력
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = 두 PIN이 서로 달라요.

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = 디스크 비밀번호를 기다리는 중입니다. 그때까지 칩은 이전처럼 잠금을 해제합니다.
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = 이동한 뒤에는 새 커널이나 부트 로더가 설치될 때마다 디스크 암호를 한 번 묻습니다.
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = 다음 시작 시 디스크 암호를 한 번 묻습니다.

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = 이동

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = 비밀번호를 잊은 경우

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = 새 디스크 비밀번호

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = 다시 입력

# Button that sets the new disk password.
settings-hardware-chip-set-password = 비밀번호 설정

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = 비밀번호가 일치하지 않습니다.

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = 새 디스크 비밀번호를 입력하세요.

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = 이동했습니다. 다음 시작부터 칩이 디스크 잠금을 해제합니다.

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = 비밀번호를 설정했습니다.

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = 업데이트가 아닌 방식으로 시작 파일이 바뀌었습니다.
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = Trindle의 평소 시작이 아닙니다.
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Secure Boot 키가 바뀌었습니다. 펌웨어 업데이트가 없었다면 누군가 컴퓨터를 조작했을 수 있습니다.
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot가 꺼져 있습니다. 칩을 쓰려면 BIOS에서 켜세요.
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = 펌웨어와 Secure Boot 키가 바뀌었습니다. 펌웨어 업데이트가 없었다면 누군가 컴퓨터를 조작했을 수 있습니다.
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = 키 변경 승인
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = 변경 승인
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = 칩이 더 이상 디스크를 열지 않습니다.
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = Trindle 외부에서 디스크 헤더가 변경되었습니다.
settings-hardware-chip-older-left = 이전 키를 제거하지 못함

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = 휴대폰 코드

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = 코드 표시
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = 시작 파일 복구
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = 복구했어요. 컴퓨터를 다시 시작하세요.
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = UEFI 시작이 필요해요.
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = 64비트 UEFI 시작이 필요해요.
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = 펌웨어나 카드의 드라이버가 바뀌었어요. 펌웨어를 업데이트하거나 새 카드를 끼운 적이 없다면 누군가 컴퓨터에 손을 댔을 수 있어요.
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = 펌웨어 변경 승인
