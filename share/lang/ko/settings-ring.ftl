# machine translated (Korean), not yet reviewed by a person.

# Settings page "Ring": how the ring opens, notifications, the clipboard and voice control.

## Page (src/settings/panels/ring.rs)

# Name of the Settings page about the ring, in the list and as its heading, while the desktop has the ring.
settings-ring-title = 링
# Words a person might type into the Settings search to find the ring page; separate them with spaces.
settings-ring-keywords = 링 바 아래쪽 작업 표시줄 패널 메뉴 favourites favorites launcher edge click hot corner voice speech windows open windows clipboard copy paste history forget notifications 즐겨찾기 런처 가장자리 클릭 음성 창 클립보드 복사 붙여넣기 기록 알림 데스크톱 워크스페이스 가상
## Opening the ring

# Line saying how many favourites the ring has; { $n } is the number.
settings-ring-favourites =
    { $n ->
       *[other] 즐겨찾기 { $n }개
    }
# Title of the card about opening the ring.
settings-ring-opening = 링 열기
## Notifications

# Heading of the switch line, and the spoken name of the switch, for showing notifications as they arrive.
settings-ring-notify-show = 도착하면 표시
# Heading of the list line, and the name of the list, for how long a notification stays.
settings-ring-notify-long = 표시 시간
# Heading of the list line, and the name of the list, for which corner notifications appear in.
settings-ring-notify-where = 위치
# Title of the card about notifications.
settings-ring-notify-title = 알림
## Clipboard

# Heading of the list line, and the name of the list, for when copied lines are forgotten.
settings-ring-clip-forget = 복사한 내용 빼기
# Heading of the line saying how many lines the clipboard holds now.
settings-ring-clip-now = 지금 복사된 것
# Small words under that line; { $n } is how many lines are kept and { $pinned } how many of them are pinned.
settings-ring-clip-count =
    { $n ->
       *[other] { $n }줄, 고정 { $pinned }줄
    }
# Title of the card about desktops.
settings-ring-desktops-title = 데스크톱
# Heading of the line, and the name of the list, for how many desktops there are.
settings-ring-desktops-count = 데스크톱 개수
# Title of the card about the clipboard.
settings-ring-clip-title = 클립보드
## Voice

# Small words under the voice line while voice is being added.
settings-ring-voice-adding = 음성 추가 중
# Small words under the voice line while its build tools are being removed.
settings-ring-voice-removing-tools = 빌드 도구 제거 중
# Small words under the voice line while voice is being removed.
settings-ring-voice-removing = 음성 제거 중
# Heading of the voice line, and the spoken name of its switch.
settings-ring-voice-control = 음성 제어
# Heading of the line, and the name of its button, that removes voice.
settings-ring-voice-remove = 음성 빼기
# Words on the line offering to remove the build tools that stayed after voice was added.
settings-ring-voice-tools-left = 준비됐어요. 빌드 도구는 아직 설치되어 있어요.
# Name of the button that removes the build tools voice left behind.
settings-ring-voice-tools-remove = 빌드 도구 빼기
# Name of the button that adds voice control to the computer.
settings-ring-voice-add = 음성 제어 추가
# Title of the card about voice.
settings-ring-voice-title = 음성
# Words beside the round progress dial while voice is being added.
settings-ring-voice-working-add = 음성 추가 중
# Words beside the round progress dial while voice build tools are being removed.
settings-ring-voice-working-tools = 빌드 도구 제거 중
# Words beside the round progress dial while voice is being removed.
settings-ring-voice-working-remove = 음성 제거 중

## Clipboard history choices (src/common/clipboard.rs)

# Choice in the list of when copied lines are forgotten: every time the computer restarts.
settings-ring-forget-reboot = 컴퓨터를 다시 시작할 때마다
# Choice in the list of when copied lines are forgotten: after a day.
settings-ring-forget-day = 하루 뒤
# Choice in the list of when copied lines are forgotten: after a week.
settings-ring-forget-week = 일주일 뒤
# Choice in the list of when copied lines are forgotten: after two weeks.
settings-ring-forget-fortnight = 2주 뒤
# Choice in the list of when copied lines are forgotten: never.
settings-ring-forget-never = 지우지 않음

# Heading of the switch line, and the spoken name of the switch, for showing a window's title under its picture when pointing at it in the ring.
settings-ring-names = 가리키면 제목 표시
# Red words when voice could not be added.
settings-ring-voice-not-added = Trindle이 음성을 추가하지 못했어요.
# Red words when voice could not be removed.
settings-ring-voice-not-removed = Trindle이 음성을 제거하지 못했어요.
# Red words when the build tools left after adding voice could not be removed.
settings-ring-voice-tools-not-removed = Trindle이 빌드 도구를 제거하지 못했어요.

# Heading of the card that chooses between the ring and the bar.
settings-ring-where-title = 링 또는 바

# Name of the choice between the ring and the bar.
settings-ring-where = 열리는 방식

# A choice in the list of Opens as: the round ring.
settings-ring-where-ring = 링

# A choice in the list of Opens as: the bar.
settings-ring-where-bar = 바

# Heading of the switch line, and the spoken name of the switch, for showing window titles beside the icons on the bar.
settings-ring-bar-names = 바에 제목 표시

# Heading of the line, and the spoken name of its list, that chooses which screens have the bar; shown only with more than one screen.
settings-ring-bar-screens = 바가 있는 화면

# A choice in the list of Show the bar on: a bar along the foot of every screen.
settings-ring-bar-screens-every = 모든 화면

# A choice in the list of Show the bar on: one bar, on the main screen (Settings, Display). The other choices are the other screens by name.
settings-ring-bar-screens-main = 주 화면만
