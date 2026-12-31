# machine translated (Korean), not yet reviewed by a person.

# Trindle's administrator password question, the box that asks for the
# password when a step needs the administrator (polkit's agent in src/polkit).
#
# Rules for new words: one key for each, a comment above saying where it is
# shown, sentence case, UK English, no em dashes, and never written inline in
# the code. Keys start with the part of Trindle that shows them.

## The password question (src/polkit/mod.rs)

# Heading of the card asking for the administrator's password.
polkit-title = 관리자 비밀번호
# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = { $user }의 비밀번호
# Button that lets the step go ahead once the password is typed.
polkit-allow = 허용
# Button that stops the step and closes the question.
polkit-cancel = 취소
# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = 암호가 올바르지 않습니다. 다시 시도하세요.
# Name a screen reader speaks for the password question window.
polkit-spoken = 비밀번호
# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
       *[other] 요청 { $n }개가 더 기다리고 있어요.
    }

## Why Drives asks (src/polkit/mod.rs)

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Drives가 공간을 만들기 전에 스냅샷을 찍으려면 관리자 비밀번호가 필요해요.
# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Drives가 공간을 만드는 동안 스왑 파일을 끄려면 관리자 비밀번호가 필요해요.
# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Drives가 스왑 파일을 다시 켜려면 관리자 비밀번호가 필요해요.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = 자동 업데이트 켜기

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = 자동 업데이트 끄기

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = 사용자 { $name } 추가
polkit-step-password = { $name }의 비밀번호 변경
polkit-step-admin-on = { $name }을(를) 관리자로 지정
polkit-step-admin-off = { $name }의 관리자 권한 해제
polkit-step-delete = 사용자 { $name }와(과) 그 파일 삭제
polkit-step-face = { $name }의 사진 변경
polkit-step-face-remove = { $name }의 사진 제거
polkit-step-hands-clicker = 로그인할 때 클릭 도우미 켜 두기
polkit-step-hands-plugin = { $name }의 마우스와 키보드 선택 저장
polkit-step-chip-reseal = 칩으로 디스크 잠금 해제 갱신
polkit-step-locale = 언어 { $name } 추가
polkit-step-locale-remove = 언어 { $name } 제거
polkit-step-hostname = 컴퓨터 이름을 { $name }(으)로 변경
polkit-step-apt-refresh = Debian 업데이트 확인
polkit-step-apt-upgrade = Debian 패키지와 Trindle 업데이트
polkit-step-apt-upgrade-named =
    { $count ->
       *[other] Debian 패키지 { $count }개와 Trindle 업데이트: { $names }
    }
polkit-step-apt-upgrade-debian = Debian 패키지 업데이트
polkit-step-apt-upgrade-debian-named =
    { $count ->
       *[other] Debian 패키지 { $count }개 업데이트: { $names }
    }
polkit-step-apt-upgrade-trindle = Trindle 업데이트
polkit-step-source-add = { $name } 설치
polkit-step-source-custom = 소프트웨어 소스 { $name } 추가
polkit-step-source-remove = { $name } 제거
polkit-step-charge-limit-on = 충전을 80%로 제한
polkit-step-charge-limit-off = 100%까지 충전 허용
polkit-step-boot-menu-shown = 부팅 메뉴 표시
polkit-step-boot-menu-hidden = 부팅 메뉴 숨기기
polkit-step-update-checks-on = 업데이트 확인 켜기
polkit-step-update-checks-off = 업데이트 확인 끄기
polkit-step-security-updates-on = 자동 보안 업데이트 켜기
polkit-step-security-updates-off = 자동 보안 업데이트 끄기
polkit-step-radio-wifi = Wi-Fi 켜기
polkit-step-radio-bluetooth = Bluetooth 켜기
polkit-step-bluetooth-off = Bluetooth 끄기
polkit-step-bluetooth-hide = 컴퓨터를 다른 기기에서 숨기기
polkit-step-firewall-sharing-on = 다른 컴퓨터의 공유 폴더 접근 허용
polkit-step-firewall-sharing-off = 다른 컴퓨터의 공유 폴더 접근 차단
polkit-step-firewall-on = 방화벽 켜기
polkit-step-firewall-off = 방화벽 끄기
polkit-step-firewall-plugin = 플러그인 { $name }의 방화벽 포트 열기
polkit-step-firewall-plugin-close = 플러그인 { $name }의 방화벽 포트 닫기
polkit-step-firewall-port-open = 방화벽 포트 { $name } 열기
polkit-step-firewall-port-close = 방화벽 포트 { $name } 닫기
polkit-step-firmware-update = 펌웨어 업데이트
polkit-step-firmware-update-named = { $names }의 펌웨어 업데이트
polkit-step-tailscale-on = Tailscale 켜기
polkit-step-tailscale-off = Tailscale 끄기
polkit-step-remove = { $name } 제거
polkit-step-install = { $name } 설치
polkit-step-flatpak-on = Flatpak 설치
polkit-step-flatpak-off = Flatpak과 그 앱 제거
polkit-step-wifi-driver-install = Wi-Fi 드라이버 설치
polkit-step-dns-on = 비공개 DNS 켜기
polkit-step-dns-off = 비공개 DNS 끄기
polkit-step-dns-allow = { $name } 차단 안 함
polkit-step-dns-block = { $name } 다시 차단
polkit-step-dns-provider = 비공개 DNS에 { $name } 사용
polkit-step-plugin-catalogue-restart = 플러그인 카탈로그 다시 시작
polkit-step-snapshot-create = 스냅샷 찍기
polkit-step-snapshot-delete = 스냅샷 { $name } 삭제
polkit-step-snapshot-restore = 스냅샷 { $name } 복원
polkit-step-snapshot-forget = 복원 후 남은 시스템 삭제
polkit-step-zram-on = 압축 메모리 켜기
polkit-step-zram-off = 압축 메모리 끄기
polkit-step-home-snapshots-on = 홈 폴더 스냅샷 켜기
polkit-step-home-snapshots-off = 홈 폴더 스냅샷 끄기
polkit-step-home-snapshots-keep = 홈 폴더 스냅샷 보관 기간 변경
polkit-step-home-snapshots-clear = 홈 폴더 스냅샷 모두 삭제
polkit-step-split-lock-on = 분할 잠금 지연 켜기
polkit-step-split-lock-off = 분할 잠금 지연 끄기
polkit-step-games-drive = 게임용 드라이브 사용
polkit-step-games-drive-forget = 게임용 드라이브 사용 중지
polkit-step-voice-install = Voice 설치
polkit-step-voice-remove = Voice 제거
polkit-step-voice-tools-remove = Voice 도구 제거
polkit-step-mount = { $name } 공유 마운트
polkit-step-unmount = { $name } 공유 마운트 해제
polkit-step-unmount-all = 모든 공유 마운트 해제
polkit-step-sharing-setup = 폴더 공유 설정
polkit-step-sharing-password = 공유 비밀번호 변경
polkit-step-read-only-on = 시스템 보호 켜기
polkit-step-read-only-off = 시스템 보호 끄기
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = 시스템 설정 변경
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } 외 { $n }개

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = { $name }을(를) 관리자 권한으로 실행
# The live system's installer asking for the password.
polkit-run-installer = Trindle 설치
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = 플러그인 { $name }을(를) 관리자 권한으로 실행
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (요청: { $asker })
# When only the program that asked is known.
polkit-asked-only-by = { $asker }의 관리자 권한

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = { $name } 자동 로그인

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = { $name } 자동 로그인 중지

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = 디스크 잠금 해제를 칩으로 이동

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = 디스크 비밀번호 설정

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = 휴대폰 코드 표시
polkit-step-chip-repair = 시작 파일 복구
polkit-step-smb-new = 이전에 사용한 적 없는 컴퓨터의 공유 폴더 열기
polkit-step-smb-outside = 로컬 네트워크 밖의 공유 폴더 열기
polkit-step-hands-clicker-off = 클릭 도우미 끄기
polkit-step-hands-plugin-drop = { $name }의 마우스와 키보드 선택 제거

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = 소리 내어 읽기 켜기
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = 화면 키보드 켜기
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = { $name }을(를) 실제 키보드나 마우스로 취급
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = { $name } 페어링
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = 키보드 { $name } 페어링
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = 마우스 { $name } 페어링
polkit-ask-forget = { $name } 빼기
polkit-pair-code = 키보드로 입력한 뒤 Enter 누르기
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = 컴퓨터를 다른 기기에 표시
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = { $name }이(가) 키보드, 마우스, 클립보드를 제어하도록 허용
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = { $name }이(가) 다른 컴퓨터와 마우스와 키보드를 공유하도록 허용
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = { $name }을(를) AI 프로그램과 공유
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = 비밀번호
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = 비밀번호를 입력하지 않음
