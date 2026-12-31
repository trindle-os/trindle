# machine translated (Korean), not yet reviewed by a person.

# Apps: the fence AI programs run in, and the window that asks the person (src/store/fence.rs, fence_window.rs).

## The fence's settings (src/store/fence.rs)

# Red words under the box that names a program for the fence when the name cannot be used.
store-fence-bad-name = Trindle이 쓸 수 있는 프로그램 이름이 아니에요.
# Red words when a fence setting could not be written to its file.
store-fence-not-saved = 저장되지 않았어요.
# Red words when the folder chosen to share does not exist.
store-fence-no-folder = 있는 폴더를 고르세요.
# Red words when the whole home folder is chosen to share.
store-fence-whole-home = 홈 폴더 전체는 비공개로 유지돼요.
# Red words when a folder that holds the home folder is chosen to share.
store-fence-holds-home = 홈 폴더가 들어 있는 폴더라서 비공개로 유지돼요.
# Red words when a folder outside the home folder is chosen to share.
store-fence-outside-home = 홈 폴더 안의 폴더만 공유할 수 있어요.
# Red words when a hidden folder is chosen to share.
store-fence-hidden = 숨김 폴더는 항상 비공개로 유지돼요.
# Red words when a folder that keeps passwords or mail is chosen to share.
store-fence-passwords = 비밀번호나 메일이 있는 폴더라서 비공개로 유지돼요.
# Red words when a program has no folder of settings of its own to use.
store-fence-no-settings = 그 프로그램에는 쓸 설정 폴더가 없어요.
# Red words under the box that names a site AI programs may reach, when the name is not one.
store-fence-bad-site = 사이트 이름을 입력하세요. 예: api.example.com, 또는 *.example.com은 그 이름 아래의 모든 사이트예요.
# Red words under the box that names a computer AI programs may reach by ssh, when the name is not one.
store-fence-bad-computer = 컴퓨터 이름을 입력하세요. 예: nas.local.
# Red words under the box of settings for AI programs, when a line is not NAME=value.
store-fence-bad-env = 각각 NAME=value 형식으로 쓰세요.
# Red words under the box of settings for AI programs, when a name has no capitals.
store-fence-bad-env-capitals = 각각 대문자로 NAME=value 형식으로 쓰세요.

## The window that asks about an AI program (src/store/fence_window.rs)

# Words above the question when an AI program asks to use a folder.
store-fence-ask-share = AI 프로그램이 폴더를 쓰게 해 달라고 요청해요. 지금은 폴더가 보이지 않아요.
# Words above the question when an AI program asks to run something as the administrator.
store-fence-ask-admin = AI 프로그램이 명령을 관리자로 실행하게 해 달라고 요청해요. 실행되면 울타리 밖에서 동작하고, 계정이 볼 수 있는 모든 것을 볼 수 있어요.
# Small heading of the window that asks about an AI program.
store-fence-ai-program = AI 프로그램
# Words beside the switch that lets an AI program only read a folder, and the switch's spoken name.
store-fence-read-only = 읽기 전용
# Note under the question about a folder.
store-fence-sees-next = 프로그램을 다음에 시작할 때부터 폴더가 보여요.
# Tip of the round button that refuses a folder.
store-fence-no = 취소
# Tip of the round button that shares a folder until the session ends.
store-fence-share-session = 세션 동안 공유
# Main button that shares a folder for good.
store-fence-share-always = 항상 공유
# Tip of the round button that refuses to run something as the administrator.
store-fence-dont-allow = 허용 안 함
# Main button that lets something run as the administrator.
store-fence-allow = 허용

# Said to an AI program: the command it asked to run as administrator is too long to show in full.
store-fence-ask-too-long = 그 명령은 너무 길어서 전체를 보여 줄 수 없어서 Trindle이 실행하지 않았어요.

# Said to an AI program: another request is waiting for the person to answer.
store-fence-ask-busy = 답을 기다리는 다른 요청이 있어요.

# Said to an AI program: the person did not allow its command.
store-fence-ask-refused = 요청이 허용되지 않았어요.

# Said to an AI program that asked for a program the fence does not offer. { $name } is its name.
store-fence-not-here = { $name }은(는) 울타리 안에서 쓸 수 없어요.

# Said to an AI program: the command it asked for could not be started outside the fence.
store-fence-not-started = Trindle이 울타리 밖에서 시작하지 못했어요.

# Said to an AI program that asked to share a folder without giving its full path.
store-fence-share-path = 폴더의 전체 경로를 알려 주세요.

# Said to an AI program: the person did not share the folder it asked for.
store-fence-share-refused = 폴더가 공유되지 않았어요.

# Said to an AI program: the folder it asked for is shared.
store-fence-shared = 공유했어요. 프로그램을 다음에 시작할 때부터 폴더가 보여요.

# Said to an AI program that asked for ssh without naming a computer.
store-fence-ssh-name = 연결할 컴퓨터의 이름을 알려 주세요.

# Said to an AI program that asked for ssh to a name that is not a computer ssh may reach from the fence.
store-fence-ssh-bad = 울타리 안의 AI 프로그램은 그 컴퓨터에 ssh로 연결할 수 없어요.

# Said to an AI program: the ssh key for AI programs could not be made. { $why } is the reason.
store-fence-key-failed = Trindle이 AI 프로그램용 키를 만들지 못했어요: { $why }

# Said to an AI program that asked to run something as administrator without naming a command.
store-fence-sudo-name = 실행할 명령을 알려 주세요.

# Printed by a stand-in command inside the fence when the fence cannot reach the outside. { $name } is the command.
store-fence-stand-in-gone = { $name }을(를) 쓸 수 없어요.

# Printed by a stand-in command inside the fence for a command it does not offer. { $name } is the command.
store-fence-stand-in-outside = { $name }은(는) 울타리 안에서 쓸 수 없어요. 울타리 밖에서 실행해 달라고 요청하세요.

# Printed by a stand-in command inside the fence when its line to the outside is missing. { $name } is the command.
store-fence-stand-in-line = { $name }: Trindle이 요청을 보내려고 울타리에 연결하지 못했어요.

# Printed by a stand-in command inside the fence when its request could not be sent. { $name } is the command.
store-fence-stand-in-unsent = { $name }: 요청을 보내지 못했어요.

# Printed when the kernel refused the fence's file limits. { $why } is the kernel's reason.
store-fence-landlock = 울타리가 폴더를 잠그지 못했어요: { $why }

# Printed when the fence could not start. { $why } is the reason.
store-fence-start-sockets = 울타리가 시작되지 않았어요: { $why }.

# Printed when the fence could not make a private home. { $path } is the folder, { $why } the reason.
store-fence-start-home = 울타리가 시작되지 않았어요: { $path }: { $why }

# Printed when an AI program starts in a folder it cannot see.
store-fence-private = 폴더는 AI 프로그램에게 비공개예요. 프로그램이 폴더에서 작업하게 하려면 설정의 AI 프로그램에서 폴더를 공유하세요.

# Printed when the fence could not start because its system call filter could not be made.
store-fence-start-filter = Trindle이 안전 필터를 만들 수 없어서 울타리가 시작되지 않았어요.

# Printed when the fence could not start because its network limit could not be set up.
store-fence-start-net = 울타리가 시작되지 않았어요: 네트워크 제한을 설정할 수 없었어요.

# Printed when the fence could not start because bubblewrap would not run. { $why } is the reason.
store-fence-start-bwrap = bubblewrap이 실행되지 않아서 울타리가 시작되지 않았어요: { $why }

# Printed when the program asked for is not found outside the fence. { $name } is its name.
store-fence-not-found = 울타리 밖의 컴퓨터에 { $name }이(가) 없어요.
# Printed when the fence could not start because the kernel is too old.
store-fence-kernel-old = 커널이 Linux 6.12보다 오래되었어요
# Reply to an AI program whose request header is too long.
store-fence-head-long = 요청 헤더가 너무 길어요.
# Reply to an AI program that asks for anything but a secure connection.
store-fence-https-only = 울타리는 목록에 있는 호스트로의 보안(https) 연결만 허용해요.
# Reply to an AI program whose host and port cannot be read.
store-fence-bad-target = 호스트와 포트가 올바르지 않아요.
# Reply to an AI program asking for a host that is not on the list. { $host } is the host.
store-fence-host-refused = { $host }은(는) 허용된 호스트 목록에 없어요. 설정의 AI 프로그램에서 추가하세요.
# Reply to an AI program when a listed host cannot be reached. { $host } is the host.
store-fence-host-unreachable = Trindle이 { $host }에 연결하지 못했어요.
# Reply to an AI program using an ssh option the fence does not allow. { $name } is the option.
store-fence-ssh-option = ssh 옵션 { $name }은(는) 울타리 안에서 허용되지 않아요.
# Reply to an AI program using an ssh flag with no value. { $flag } is the letter.
store-fence-ssh-needs-value = ssh 플래그 -{ $flag }에는 값이 필요해요.
# Reply to an AI program using an ssh flag with a value that is not allowed.
store-fence-ssh-flag-value = ssh 플래그 -{ $flag } { $value }은(는) 울타리 안에서 허용되지 않아요.
# Reply to an AI program using an ssh flag that is not allowed. { $flag } is the letter.
store-fence-ssh-flag = ssh 플래그 -{ $flag }은(는) 울타리 안에서 허용되지 않아요.
# Reply to an AI program asking ssh to reach a computer that is not on the list.
store-fence-ssh-host-refused = { $host }은(는) 허용된 컴퓨터 목록에 없어요. 설정의 AI 프로그램에서 추가하세요.
# Reply to an AI program using a sudo option the fence does not allow. { $kind } is the command, { $option } the option.
store-fence-sudo-option = { $kind } { $option }은(는) 울타리 안에서 쓸 수 없어요.

# Printed once for each shared folder that is gone, or has a link on the way, when an AI program starts.
store-fence-share-left-out = 공유 폴더를 안전하게 열 수 없어서 제외했어요.
