# machine translated (Korean), not yet reviewed by a person.

# The ring's own words (src/ring): the circle opened from the top of the screen, its pages, the notification circles, the tray and the small notices.
# Keys are ring-<page>-<thing>. Words shared by several pages are ring-<word>.

## Words shared by the ring's pages

# Tip and name of the round button that closes or puts away a ring panel, a notice or a battery card.
ring-close = 닫기
# Tip and name of a button that opens what is shown (a notification's drive, a notification's program).
ring-open = 열기
# Said in the middle of the ring when Close is chosen on a plugin's icon and none of its windows are open.
ring-plugin-not-open = 닫을 창이 없어요
# Name of the line or button that opens Settings from the ring (plugin menus, the ring's own tools).
ring-settings = 설정


# Line of a plugin's tray icon menu that shows its floating button again after it was closed.
ring-float-show = 버튼 보이기

# Button of the small window a plugin's menu line opens to ask for words: runs the line with the words typed.
ring-float-ask-save = 저장

# Button of the same window: shuts it and runs nothing.
# SAFETY: needs a human review before it ships
ring-float-ask-cancel = 취소

## Command line (src/ring/mod.rs)

# First line of the ring's --help, printed in a terminal.
ring-cli-usage = 사용법:
# Second line of the ring's --help, printed in a terminal: the command and where options go; the command's name is filled in.
ring-cli-command = { $program } [OPTION…]
# Line of the ring's --help, printed in a terminal, above the list of options.
ring-cli-options = 옵션:
# Help for the ring's --say option, printed in a terminal.
ring-cli-say = 마이크 없이 글로 음성 명령을 실행합니다
# Help for the ring's --background option, printed in a terminal.
ring-cli-background = 눈에 보이지 않게 시작해서, 처음 열 때 바로 열리게 합니다
# Help for the ring's --show-desktop option, printed in a terminal.
ring-cli-show-desktop = 모든 창을 숨겨 바탕화면을 보이거나, 창을 다시 불러옵니다 (Super+D)
# Help for the ring's --listen option, printed in a terminal.
ring-cli-listen = 키보드 단축키처럼, 음성 명령을 듣는 상태로 링을 엽니다
# Help for the ring's --listen option, printed in a terminal.
# Shown instead of ring-cli-listen when the desktop has the bar.
ring-cli-listen-bar = 키보드 단축키처럼, 음성 명령을 듣는 상태로 바의 메뉴를 엽니다
# Help for the ring's --all option, printed in a terminal.
ring-cli-all = 모든 앱이 둘러선 상태로 링을 엽니다
# Help for the ring's --all option, printed in a terminal.
# Shown instead of ring-cli-all when the desktop has the bar.
ring-cli-all-bar = 모든 앱을 보여 주는 상태로 바의 메뉴를 엽니다
# Help for the ring's --power option, printed in a terminal.
ring-cli-power = 링의 전원 옵션(로그아웃, 다시 시작, 종료)을 엽니다
# Help for the ring's --power option, printed in a terminal.
# Shown instead of ring-cli-power when the desktop has the bar.
ring-cli-power-bar = 바의 전원 옵션(로그아웃, 다시 시작, 종료)을 엽니다
# Help for the ring's --favourites option, printed in a terminal.
ring-cli-favourites = 설정의 즐겨찾기 페이지를 엽니다
# Help for the ring's --restyle option, printed in a terminal.
ring-cli-restyle = 설정에서 고른 새 모양(밝게 또는 어둡게, 새 강조색)을 바로 적용합니다
# Help for the ring's --corners option, printed in a terminal.
ring-cli-corners = 위쪽 모서리의 터치 영역을 다시 설정합니다
# Help for the ring's --notes option, printed in a terminal.
ring-cli-notes = 키보드 조작을 화면의 알림으로 옮깁니다 (Super+N)

# Help for the ring's --float option, printed in a terminal.
ring-cli-float = 키보드 조작을 플러그인의 떠 있는 버튼으로, 다시 하면 다음 버튼으로 옮깁니다 (Super+B)
# Help for the option that opens the shortcut list, or closes it when it is showing.
ring-cli-shortcuts = 키보드 단축키 목록을 보이거나 숨깁니다 (설정에서 바꾸지 않았다면 Super와 K)
# Error printed in a terminal when the ring is given an option it does not know.
ring-cli-unknown = 알 수 없는 옵션 { $option }
# Error printed in a terminal when --say is given no words.
ring-cli-missing-say = --say에 필요한 인수가 없습니다
# Error printed in a terminal when --say or --listen is run other than by a keyboard shortcut.
ring-cli-key-only = --say와 --listen은 키보드 단축키에서만 작동합니다

## The ring itself (src/ring/view/)

# Tip of the round button on an app's menu that removes the app.
ring-uninstall = 제거
# Line that replaces the uninstall button while the app is being removed.
ring-uninstalling = 제거하는 중
# Line that replaces the uninstall button once the app is removed.
ring-uninstalled = 제거됨
# Tip on the app menu's red button when removing the app did not work.
ring-uninstall-failed = 제거하지 못했어요.
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
ring-take-off = 링에서 빼기
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
# Shown instead of ring-take-off when the desktop has the bar.
ring-take-off-bar = 바에서 빼기
# Line that replaces that button while the app is being taken off the ring.
ring-taking-off = 빼는 중
# Line that replaces that button once the app is off the ring.
ring-taken-off = 뺐어요
# Name of the ring's round button that opens Apps.
ring-tool-apps = 앱
# Name of the ring's round button that opens Activity.
ring-tool-activity = 활동
# Name of the ring's round button that opens Drives.
ring-tool-drives = 드라이브
# Name of the ring's round button that takes a screenshot.
ring-tool-screenshot = 스크린샷
# Name of the ring's round button that opens the clipboard page.
ring-tool-clipboard = 클립보드
# Name of the ring's round button that opens the notifications page.
ring-tool-notifications = 알림
# Name of the ring's round button that starts the magnifier.
ring-tool-magnifier = 돋보기
# Name of the ring's round button that picks a colour from the screen.
ring-tool-eye-dropper = 색 추출
# Name of the ring's round button that opens the report a problem window.
ring-tool-report = 문제 보고 또는 의견 보내기
# Line in the ring when the item that was pressed is not there any more.
ring-gone = 더 이상 없어요.
# Line in the ring when nothing could open the item that was pressed.
ring-could-not-open = Trindle이 그것을 열 수 없어요.
# Shorter name of the Sound and video piece of All apps, for when the full name does not fit along it.
ring-category-media-short = 소리
# Line in the ring when a spoken command, such as turning the sound down, did not work.
ring-voice-failed = 그 명령을 실행하지 못했어요.
# Line in the ring while it listens to a spoken command.
ring-listening = 듣는 중… 명령을 말하세요.
# Line in the ring while it works out what was said.
ring-working-out = 처리 중…
# Answer to the spoken command to close windows when none are open.
ring-nothing-to-close = 닫을 것이 없어요
# Answer to the spoken question what the time is: the time as 24 hour clock, then the weekday, day and month.
ring-voice-time = { $date } { $time }입니다
# Answer to the spoken command to change brightness when the screen has no brightness control.
ring-brightness-fixed = 링에서는 밝기를 바꿀 수 없어요
# Answer to the spoken command to change brightness when the screen has no brightness control.
# Shown instead of ring-brightness-fixed when the desktop has the bar.
ring-brightness-fixed-bar = 바에서는 밝기를 바꿀 수 없어요
# Answer to the spoken command for the on-screen keyboard when it is not installed.
ring-keyboard-missing = 화상 키보드가 설치되어 있지 않아요
# Screen reader name of the ring of open windows.
ring-open-windows = 열린 창
# Tip of the button on a window's menu that brings a minimised window back.
ring-window-restore = 복원
# Tip of the button on a window's menu that minimises it.
ring-window-minimise = 최소화
# Tip of the button on a window's menu that brings a maximised window back to its size.
ring-window-restore-size = 원래 크기로
# Tip of the button on a window's menu that maximises it.
ring-window-maximise = 최대화
# Tip of the button on a window's menu that moves the window to another desktop; { $n } is that desktop's number.
ring-window-move-desktop = 데스크톱 { $n }번으로 옮기기
# Tip of the marked button on a window's menu for the desktop the window is on; { $n } is its number.
ring-window-on-desktop = 데스크톱 { $n }번에 있음
# Tip of the ring's desktops button; { $n } is the desktop showing and { $count } how many there are.
ring-desktops = 데스크톱 { $n }번 (전체 { $count }개)
# Tip of a button in the ring's card of desktops that goes to that desktop; { $n } is its number.
ring-desktop-go = 데스크톱 { $n }번으로 이동
# Tip of the button on a window's menu that stops a program that does not answer.
ring-window-force-close = 강제 종료
# Name and screen reader name of the button in the ring that shows every app.
ring-all-apps = 모든 앱
ring-bar-letters = 첫 글자별 앱
# Name of the ring's round button that opens the power page.
ring-power = 전원
# Screen reader description of the ring's power button.
ring-power-spoken = 로그아웃, 다시 시작 또는 종료
# Screen reader name of the ring's results while something is typed.
ring-finding = { $typed } 찾는 중
# Screen reader name of the time and date in the middle of the ring; pressing it opens Settings, Date and time.
ring-date-time = 날짜와 시간
# Tip of the button on an app's menu that opens another window of an app already running.
ring-new-window = 새 창
# Tip of the button on an app's menu that closes its windows.
ring-close-window =
    { $n ->
       *[other] 창 { $n }개 모두 닫기
    }
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
ring-star-unpin = 링에서 고정 해제
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
# Shown instead of ring-star-unpin when the desktop has the bar.
ring-star-unpin-bar = 바에서 고정 해제
# Tip of the star on the menu of a favourite app: removes it from the favourites.
ring-star-remove = 즐겨찾기에서 빼기
# Tip of the star on the menu of an app: adds it to the favourites.
ring-star-add = 즐겨찾기에 추가

ring-startup-add = 로그인할 때 시작

ring-startup-remove = 로그인할 때 시작하지 않기
# Screen reader name of the red button that shows why an uninstall failed.
ring-not-done = 이유 보기
# Note on an app's menu when the middle of the ring has no room for another favourite; the number is how many it holds.
ring-middle-full = 즐겨찾기 최대 { $n }개에 도달했습니다
# Choice on the ring's power page: lock the screen.
ring-power-lock = 잠금
# Choice on the ring's power page: start the screensaver.
ring-power-screensaver = 화면 보호기
# Choice on the ring's power page: put the computer to sleep.
ring-power-suspend = 절전
# Choice on the ring's power page: hibernate.
ring-power-hibernate = 최대 절전
# Choice on the ring's power page: log out.
ring-power-log-out = 로그아웃
# Choice on the ring's power page: restart the computer.
ring-power-restart = 다시 시작
# Choice on the ring's power page: turn the computer off.
ring-power-shut-down = 종료
# Line in the ring when a spoken or typed power choice needs a click to confirm.
ring-power-only-click = 클릭해서 확인하세요.
# Line in the ring when something other than the person tried to shut the computer down.
ring-power-only-own = 컴퓨터 자체의 마우스나 키보드로 종료하세요.
# Line in the ring when the power page closed because a program pressed a key.
ring-power-closed = 프로그램이 키를 눌러서 전원 페이지가 닫혔어요.

# Said under the ring when sleep, log out, restart or shut down is pressed while Trindle is being installed.
ring-power-installing = Trindle을 설치하는 중이에요. 끝날 때까지 기다려 주세요.

# Help for the option that moves the keyboard onto the bar.
ring-cli-bar = 바를 쓸 때 키보드 조작을 바로 옮깁니다 (Super+T)

# Screen reader name of the bar.
ring-bar = 바

# Choice on the right click of a tool in the bar's tools list: take it out of the list.
ring-bar-hide = 숨기기

# Tip and screen reader name of the bar button with a spanner, which opens the list of tools; also the list's name.
ring-bar-tools = 도구
# Choice on the right click of a hidden tool in the bar's tools list: list it again.
ring-bar-unhide = 숨기기 해제
# Tip of the eye at the top of the bar's tools list, which shows the hidden tools too, greyed; and while they show.
ring-bar-eye-on = 숨긴 항목 보기
ring-bar-eye-off = 숨긴 항목 숨기기
# Said by the screen reader after the name of a hidden tool in the bar's tools list.
ring-bar-hidden-said = 숨김

# Tip and screen reader name of the bar button with a star and a list, which opens the list of every favourite; also the list's name.
ring-bar-favourites = 즐겨찾기
# Tip of the button at the head of a favourite's menu with the bar: keep it on the bar as an icon, or take it off (it stays a favourite).
ring-bar-keep = 막대에 두기
ring-bar-take-off = 막대에서 빼기
# Said by the screen reader after the name of a favourite kept on the bar, in the favourites list.
ring-bar-kept-said = 막대에 있음
# Red line above the bar when a tool was hidden or put back but the choice could not be saved, so the strip is as it was.
ring-bar-tools-not-kept = 저장되지 않았어요. 바는 원래대로예요.

# Choice on the menu of a tray icon the bar does not show: put it back on the bar.
ring-bar-add = 숨기기 해제

# Said by the screen reader after a window's title on the bar, parted by commas: the window is in front, put away, or asking to be looked at.
ring-bar-window-front = 맨 앞

ring-bar-window-minimised = 최소화됨

ring-bar-window-attention = 확인 필요

# Tip of the button at the end of the bar's windows when they do not all fit; it opens the rest.
ring-bar-more-windows =
    { $count ->
       *[other] 창 { $count }개 더
    }

# Screen reader name of the clock on the bar: the time, then the date.
ring-bar-clock = { $time }, { $date }

# Screen reader name of the bar's menu of apps.
ring-bar-menu = 앱

# Tip of the app menu button that starts the app on the second graphics card; shown only on a computer with two.
ring-other-gpu = 다른 그래픽 카드 사용
ring-layout = 배열: { $name }
