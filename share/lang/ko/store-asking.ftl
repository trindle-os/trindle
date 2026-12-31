# machine translated (Korean), not yet reviewed by a person.

# Apps: the permission window (src/store/asking.rs).

## The permission window (src/store/asking.rs)

# Heading of the permission window, naming the app.
store-ask-title = { $app } 권한
# Under the list of switches in the permission window when all start off.
store-ask-above-off = 아직 허용된 것 없음
# Tip of the button that turns every switch on.
store-ask-allow-all = 모두 허용
# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = 선택 유지
store-first-title = { $app }에 허용된 것
store-first-asks = 먼저 물어봄
store-first-may-record = 사용될 수 있음
store-first-next = 다음에 열 때부터
store-first-close = 닫기
store-mic-asks = { $app }에 마이크 사용을 허용할까요?
store-mic-late = { $app }이(가) 더 이상 기다리지 않습니다. 허용한 후 { $app }에서 다시 시도하세요.
store-mic-never = 항상 거부
store-mic-allow = 허용
store-mic-always = 항상 허용
store-sandbox-did-not-open = { $app }이(가) 샌드박스에서 열리지 않았어요
store-sandbox-off-can = 샌드박스를 끄면, { $app }이(가) 이 계정의 모든 것을 읽고, 바꾸고, 삭제할 수 있고, 다른 앱에 허용된 것도 바꿀 수 있어요.
store-sandbox-on-may-not = 켜 두면 { $app }이(가) 열리지 않을 수 있어요.
store-sandbox-turn-off = 샌드박스를 끌까요?
store-sandbox-flathub-can = Flatpak이 허용할 수 있는 모든 것을 주면, { $app }이(가) 이 계정의 모든 것을 읽고, 바꾸고, 삭제할 수 있고, 다른 앱에 허용된 것도 바꿀 수 있어요. 샌드박스가 없는 것과는 다르며, 충분하지 않을 수 있어요.
store-sandbox-flathub-may-not = 허용하지 않으면 { $app }이(가) 열리지 않을 수 있어요.
store-sandbox-flathub-allow = Flatpak이 허용할 수 있는 모든 것을 허용할까요?
store-sandbox-from-flathub = { $app }, Flathub에서 받음
store-sandbox-no = 아니요
store-sandbox-yes = 예
store-sandbox-not-saved = 저장되지 않음
store-sandbox-from-debian = { $package } { $version }, Debian에서 받음
store-sandbox-from-github = { $package } { $version }, github.com/{ $repo }에서 받음
store-sandbox-from-file = { $package } { $version }, 파일에서 설치
store-sandbox-from-image = { $file }, 파일에서 가져옴
store-sandbox-where = 샌드박스는 설정, 권한에서 끌 수 있어요.
store-sandbox-flathub-where = 설정, 권한에서 더 허용할 수 있어요.
store-boxed-not-there = { $app }이(가) 이 컴퓨터에 없어요
store-boxed-not-there-package = 제거되었는데 실행 아이콘만 남아 있었어요.
store-boxed-not-there-file = 파일이 없어졌어요: { $file }
store-boxed-did-not-open = { $app }이(가) 열리지 않았어요
store-boxed-part-missing = 필요한 항목이 없어요.
store-boxed-older-off = { $app }에는 예전 방식의 창이 필요할 수 있어요
store-boxed-older-off-where = 이 앱에는 꺼져 있어요. 설정, 권한에서 바꿀 수 있어요.
store-boxed-files-refused = { $n ->
       *[other] { $app }에 파일 { $n }개를 전달하지 않았어요
    }
store-boxed-files-refused-why = 링크와 시스템 파일은 앱에 절대 전달하지 않아요.
store-boxed-no-bus = { $app }이(가) 일부 기능 없이 열렸어요
store-boxed-no-bus-why = 파일 선택 창, 트레이 아이콘, 알림이 작동하지 않아요.
store-boxed-launchers-left = 다른 프로그램과 이름이 같거나 상자 안에서 실행할 수 없어서 앱에 추가하지 않았어요: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app }이(가) 링크를 열지 못했어요
store-link-no-browser = 선택된 브라우저가 없어요. 설정, 기본 앱에서 선택할 수 있어요.
store-link-no-mail = 선택된 메일 앱이 없어요. 설정, 기본 앱에서 선택할 수 있어요.
store-link-no-app = { $kind } 링크를 여는 앱이 없어요.
store-link-not-started = { $opener }이(가) 시작되지 않았어요.
store-link-kind = 그런 종류의 링크는 샌드박스에서 열리지 않아요.
store-link-many = 한꺼번에 너무 많은 링크를 열려고 했어요.
store-link-asks = { $app }이(가) { $opener }을(를) 열려고 해요
store-link-open = 열기
