# machine translated (Korean), not yet reviewed by a person.

# Settings, Games page: what helps Steam games run well that Steam itself does not set.

## Games page (src/settings/panels/games.rs, src/common/games.rs)

# The page's name in the side bar.
settings-games-title = 게임
# Words a search finds the page by.
settings-games-keywords = 게임 steam proton 지직거림 끊김 소리 버퍼 드라이브 라이브러리 분할 잠금 컨트롤러 게임패드 조이스틱 패드 버튼 키 변경 재배치 교체 스틱 트리거 방향키 xbox playstation nintendo
# Shown beside a switch while the person is asked for the password.
settings-games-waiting = 비밀번호를 기다리는 중…
# The card holding the sound and split-lock switches.
settings-games-smooth = 더 부드러운 게임
# The sound switch.
settings-games-sound = 더 큰 소리 버퍼
# After the sound switch is turned on.
settings-games-sound-done-on = 큰 버퍼 켜짐
# After the sound switch is turned on, when the sound system could not be told at once.
settings-games-sound-next-login = 다음 로그인부터 켜져요
# After the sound switch is turned off.
settings-games-sound-done-off = 큰 버퍼 꺼짐
# The split-lock switch.
settings-games-split = 오래된 게임 끊김 해결
# After the split-lock switch is turned on.
settings-games-split-done-on = 끊김 해결 켜짐
# After the split-lock switch is turned off.
settings-games-split-done-off = 끊김 해결 꺼짐
# The games drive card.
settings-games-drive-title = 게임 드라이브
# A drive with no name of its own.
settings-games-drive-unnamed = 드라이브
# One drive in the list: its name, size and kind of filesystem.
settings-games-drive-name = { $name }, { $size }, { $fs }
# The button that makes a drive the games drive.
settings-games-drive-use = 게임용으로 사용
# Under the drive in use for games.
settings-games-drive-in-use = { $place }의 게임 드라이브
# The button that stops using a drive for games.
settings-games-drive-stop = 드라이브 빼기
# After a drive is made the games drive.
settings-games-drive-done = 게임 드라이브 준비됨
# After a drive is no longer the games drive.
settings-games-drive-forgotten = 더 이상 게임용이 아니에요
# When there is no second drive.
settings-games-drive-none = 두 번째 드라이브 없음
# When the drives could not be listed.
settings-games-drive-unread = 드라이브 목록을 볼 수 없었어요
# When Steam could not be let reach the games drive.
settings-games-drive-steam-failed = Steam에 드라이브 접근 권한을 주지 못했어요
# Why a Windows-formatted drive cannot be used.
settings-games-drive-windows = 드라이브가 Windows용으로 포맷되어 있어서 게임에 적합하지 않아요. Linux용으로 포맷하세요.
# Why a locked drive cannot be used.
settings-games-drive-locked = 먼저 드라이브에서 잠금을 푸세요.
# Why a part that holds no files cannot be used.
settings-games-drive-not-files = 파일용이 아니에요
# Why an unknown kind of drive cannot be used.
settings-games-drive-unknown = 여기서는 게임을 실행할 수 없어요

## Steam games (src/settings/panels/games/steam.rs)

# The card listing the person's Steam games.
settings-games-steam-title = Steam 게임

# The one line on the Steam games card when Flatpak is not installed, which Steam needs.
settings-games-steam-needs-flatpak = Steam에는 Flatpak이 필요해요

# Tooltip of the round button beside that line; it opens Apps at the Flatpak switch.
settings-games-steam-flatpak-open = Flatpak 스위치 열기

# Shown, and beside every control, while Steam is open.
settings-games-steam-open = Steam이 열려 있어요
# Under that.
settings-games-steam-open-sub = 바꾸려면 Steam을 닫으세요.
# Beside a game's controls while the game runs.
settings-games-game-running = 게임이 실행 중이에요
# Under a game's name.
settings-games-game-sub = 새로 시작하면 설정과 로컬 저장 파일이 휴지통으로 이동해요.
# The switch for a game: use the stronger graphics chip.
settings-games-stronger = 더 빠른 그래픽
# After that switch is turned on.
settings-games-stronger-on = 빠른 그래픽 켜짐
# After that switch is turned off.
settings-games-stronger-off = 빠른 그래픽 꺼짐
# The switch for a game: use the community Proton build.
settings-games-proton-one = 커뮤니티 Proton 사용
# The switch for all games.
settings-games-proton-all = 모든 게임에 커뮤니티 Proton
# While the community Proton build is being installed.
settings-games-proton-installing = 커뮤니티 Proton 설치 중…
# After a game or all games are given community Proton.
settings-games-proton-on = 커뮤니티 Proton을 선택했어요
# After the choice is given back to Steam.
settings-games-proton-off = Steam의 선택 사용
# When community Proton was not found after installing.
settings-games-proton-missing = 커뮤니티 Proton을 찾을 수 없었어요.
# The button that gives a game a fresh start.
settings-games-fresh = 새로 시작
# After a fresh start.
settings-games-fresh-done = 설정이 휴지통에 있어요. 게임을 다음에 시작하면 Steam이 새로 만들어요.
# When the game had no Windows setup to move.
settings-games-fresh-none = 옮길 것이 없어요
# When no Steam games are installed.
settings-games-none = Steam 게임이 없어요
# Red words when community Proton could not be installed.
settings-games-proton-not-installed = Trindle이 커뮤니티 Proton을 설치할 수 없었어요.
# Red words when Steam's settings could not be changed for a game.
settings-games-proton-not-changed = Trindle이 Steam 설정을 바꿀 수 없었어요.
