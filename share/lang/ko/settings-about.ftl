# machine translated (Korean), not yet reviewed by a person.

# The About this computer page of Settings: the computer's name, what it is made of, what runs on it and how long it takes to start.

## About (src/settings/panels/about.rs)

# Name of the About page in the Settings side bar and its title.
settings-about-title = 컴퓨터 정보
# Words the Settings search matches the About page by, in lower case.
settings-about-keywords = 호스트 이름 컴퓨터 이름 네트워크 이름 정보 시스템 버전 hostname debian trindle 메모리 ram 프로세서 cpu 디스크 그래픽 화면 모델 커널 롤링 릴리스 활동 실행 중인 프로그램 작업 관리자 시스템 모니터 드라이브 usb 공간 업데이트 업그레이드 확인 자동 보안 수정
# What is shown when a fact about the computer cannot be found.
settings-about-unknown = 알 수 없음
# The processor line; model is its name and cores how many threads it runs at once.
settings-about-processor =
    { $cores ->
       *[other] { $model }, 스레드 { $cores }개
    }
# The graphics line for an Intel graphics chip.
settings-about-gpu-intel = Intel 그래픽
# The graphics line for an AMD graphics chip.
settings-about-gpu-amd = AMD 그래픽
# The graphics line for an NVIDIA graphics chip.
settings-about-gpu-nvidia = NVIDIA 그래픽
# The graphics line inside a virtual machine.
settings-about-gpu-virtual = 가상 머신 그래픽
# The graphics line for a graphics chip of a kind Trindle does not name.
settings-about-gpu-other = 기타 그래픽
# One screen in use: its size in pixels and how many times a second it redraws.
settings-about-screen = { $width } × { $height }, { $hz } Hz
# Figure on the memory tile: how much memory is in use now; amount is like 5.0 GB.
settings-about-in-use = { $amount } 사용 중
# Figure on the disk tile: how much disk is free; amount is like 290 GB.
settings-about-free = { $amount } 남음
# Words under the figure on the memory and disk tiles: the whole size; amount is like 16 GB.
settings-about-of = 전체 { $amount }
# The sentence at the top of About; version is Trindle's version and on is how long the computer has been on, like "3 hours".
settings-about-said = Trindle { $version }. { $on } 동안 켜져 있어요.
# The same sentence at the top of About when the disk is nearly full.
settings-about-said-full = Trindle { $version }. { $on } 동안 켜져 있어요. 디스크가 거의 가득 찼어요.
# How long a start took, under a minute, in the list of starts; n is like 9.8.
settings-about-boot-seconds = { $n }초
# How long a start took, a minute or more, in the list of starts; n is like 1:05.2.
settings-about-boot-minutes = { $n }분
# How long the computer has been switched on, under an hour.
settings-about-up-minutes =
    { $n ->
       *[other] { $n }분
    }
# How long the computer has been switched on, under two days.
settings-about-up-hours =
    { $n ->
       *[other] { $n }시간
    }
# How long the computer has been switched on, two days or more.
settings-about-up-days =
    { $n ->
       *[other] { $n }일
    }
# Red words under the computer name box when the name is not allowed.
settings-about-name-bad = 문자, 숫자, 하이픈만 쓰세요. 하이픈으로 시작하거나 끝내지 마세요.
# Words under the computer name box while the password window is open.
settings-about-name-waiting = 비밀번호를 기다리는 중…
# Red words under the computer name box when renaming failed.
settings-about-name-failed = 컴퓨터 이름을 바꾸지 못했어요.
# Words under the computer name box after renaming worked.
settings-about-name-done = 열려 있는 프로그램은 다음 로그인 뒤부터 새 이름을 써요.
# Placeholder and spoken name of the typing box for the computer's name.
settings-about-name-entry = 컴퓨터 이름
# Tip of the save button beside the computer name box.
settings-about-rename = 컴퓨터 이름 바꾸기
# Bold line of the computer name setting.
settings-about-name = 컴퓨터 이름
# Heading of the card with the computer's name.
settings-about-name-group = 이름
# Heading of the card about the computer's hardware.
settings-about-hardware = 컴퓨터
# Heading of the card with the switch for looking for updates.
settings-about-updates = 업데이트
# Bold line of the switch for looking for updates by itself; also the switch's name for a screen reader.
settings-about-updates-by-itself = 업데이트 확인
# Words under the Check for updates switch while the password window is open.
settings-about-updates-waiting = 비밀번호를 기다리는 중…
# Bold line of the switch for Debian's security fixes; also the switch's name for a screen reader.
settings-about-security = 보안 업데이트
# Warning line under the Security updates switch when it is off.
settings-about-security-off = 보안 수정이 더 이상 저절로 설치되지 않아요.
# Heading of the card about the software.
settings-about-software = 소프트웨어
# Bold line naming Trindle's compositor.
settings-about-sw-compositor = Trindle 자체 컴포지터
# Bold line saying how many apps are installed; n is the count.
settings-about-sw-apps =
    { $n ->
       *[other] 앱 { $n }개
    }
# Heading of the card with the ways to Activity and Drives.
settings-about-more = 자세히 보기
# Bold line of the setting that opens Activity.
settings-about-activity = 실행 중인 프로그램
# Tip of the arrow that opens the Activity program.
settings-about-activity-name = 활동
# Bold line of the setting that opens Drives.
settings-about-drives = 드라이브와 공간
# Tip of the arrow that opens the Drives program.
settings-about-drives-name = 드라이브
# Red words under the start-up times line when the file could not be saved.
settings-about-times-failed = Trindle이 시작 시간을 다운로드 폴더에 저장하지 못했어요.
# First line of the saved start-up times file: the two columns, separated by a comma.
settings-about-times-heading = 날짜와 시간,초
# File name of the saved start-up times, in Downloads.
settings-about-times-file = Trindle 시작 시간.csv
# Words under the start-up times line after the file was saved; file is the file's name.
settings-about-times-saved = 다운로드 폴더에 { $file } 이름으로 저장했어요
# Label of the word button that saves every start-up time.
settings-about-times-save = 저장
# Spoken name of the Save button for the start-up times.
settings-about-times-save-spoken = 모든 시작 시간을 다운로드 폴더에 저장
# Bold line of the setting that saves the start-up times.
settings-about-times-keep = 시작 시간 저장
# Heading of the card with the last ten start-up times.
settings-about-times = 최근 시작 열 번
# Heading of the memory tile.
settings-about-memory = 메모리
# Heading of the disk tile.
settings-about-disk = 디스크

## Problem reports card (src/settings/panels/report_card.rs)

# Heading of the card on About that holds the switch and the optional names for problem reports.
settings-about-reports = 문제 보고서
# Switch: whether Trindle asks about problems and about sharing reports. Name of the switch for the screen reader too.
settings-about-reports-offer = 보고서 보내기 제안
# Box for the optional Buildmorphic username, also its name for the screen reader. Buildmorphic is a name.
settings-about-reports-name = Buildmorphic 사용자 이름
# Box for the optional GitHub name, also its name for the screen reader. GitHub is a name.
settings-about-reports-github = GitHub 이름
# Name of the round button that opens the Buildmorphic community website, and of its line.
settings-about-reports-community = 커뮤니티
# Said under the switch when it is turned off and reports that were waiting to be sent were deleted; n is how many.
settings-about-reports-deleted =
    { $n ->
       *[other] 꺼졌어요. 대기 중이던 보고서 { $n }개를 삭제했어요.
    }
# Said in red under the switch when it is turned off but some waiting reports could not be deleted; n is how many.
settings-about-reports-kept =
    { $n ->
       *[other] 꺼졌지만 대기 중인 보고서 { $n }개를 삭제하지 못했어요.
    }
# Said in red under the switch when it is turned off but the Reporting add-on could not delete the reports it keeps; the reason follows.
settings-about-reports-addon-kept = 꺼졌지만 보고 추가 기능의 대기 중인 보고서는 삭제되지 않았어요.
