# machine translated (Korean), not yet reviewed by a person.

# Settings: the AI programs page (src/settings/panels/ai_programs.rs).

## The AI programs page (src/settings/panels/ai_programs.rs)

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = AI 프로그램
# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ai 프로그램 claude codex cursor gemini aider 에이전트 울타리 샌드박스 비공개 폴더 공유 ssh 키 토큰 sudo
# Headline of the AI programs page.
settings-ai-note = 울타리는 AI 프로그램이 개인 파일에 닿지 못하게 막아요. 예를 들어 속임수에 넘어간 프로그램이 은행 내역을 모아서 밖으로 보내지 못하게 해요. 보호에는 한계가 있고 보장은 아니에요. 프로그램이 끈질기게 시도하거나, 컴퓨터 소프트웨어에 결함이 있거나, 요청을 승인하거나 폴더를 공유하면 뚫릴 수도 있어요.
# Red words when a change to the fence could not be made.
settings-ai-not-changed = 설정을 바꾸지 못했어요. 다시 시도하세요.
# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = 저장됨
# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = 공유할 폴더 선택
# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = 키를 만들지 못했어요. 다시 시도하세요.
# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = 목록의 사이트만
# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = 사이트 빼기
# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com
# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = 사이트 추가
# Heading of the line for adding a site.
settings-ai-add-site = 사이트 추가
# Heading of the card that limits the network of AI programs.
settings-ai-network = 네트워크
# Help text of the Network card (the information button).
settings-ai-network-about = 꺼져 있으면 AI 프로그램이 평소처럼 네트워크를 써요. 켜져 있으면 아래 사이트에만 https로 접속하고, 울타리에는 자체 네트워크가 없어요. 프로그램의 도구는 받은 프록시 설정을 써야 해요. AI 서비스의 사이트와 설치에 필요한 패키지 소스를 추가하세요.
# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = 울타리 안에 두기
# Under the fence switch when it is off.
settings-ai-fence-off = 울타리가 꺼져 있어요. 이제 AI 프로그램이 사용자가 볼 수 있는 모든 것을 볼 수 있어요.
# Heading of the card with the fence switch.
settings-ai-the-fence = 울타리
# Help text of The fence card (the information button).
settings-ai-fence-about = AI 프로그램은 여전히 시스템을 쓸 수 있어요. 홈 폴더 대신 비어 있는 비공개 폴더를 받고, 그 폴더는 실행 사이에 유지돼요. 공유한 폴더만 그 안에 나타나요. 다른 프로그램, 세션, 키, 비밀번호는 볼 수 없어요. 목록의 이름이 아닌 다른 방법으로 시작한 프로그램은 울타리에 들어가지 않아요.
# Label of the switch that fences one AI program: its name is { $name }.
settings-ai-fence-name = { $name } 울타리 안에 두기
# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = { $name } 빼기
# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = { $name }에 기존 폴더 사용
# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = 기존 폴더 사용
# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude
# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = 프로그램 추가
# Help text of the AI programs card (the information button).
settings-ai-programs-about = 프로그램은 울타리 안에서 시작해요. 기존 폴더 사용이 꺼져 있으면 프로그램은 새 비공개 폴더로 시작해요. 각 프로그램은 울타리 안에서 따로 로그인해요.
# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = 공유하는 것이 없어요
# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = 읽기 전용
# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = 폴더 빼기
# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = 읽기 전용
# Tip of the button that shares a folder, and heading of its line.
settings-ai-share-folder = 폴더 추가
# Heading of the card listing folders shared with AI programs.
settings-ai-shared = 공유 폴더
# Help text of the shared folders card (the information button).
settings-ai-shared-about = 홈 폴더의 다른 폴더는 비공개로 남아요. 숨김 폴더와 키, 비밀번호, 메일이 있는 폴더는 절대 공유할 수 없어요. 공유한 폴더는 프로그램을 다음에 시작할 때 쓸 수 있어요.
# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = 컴퓨터 빼기
# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local
# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = 컴퓨터 추가
# Heading of the line for adding a computer.
settings-ai-add-computer = 컴퓨터 추가
# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = 각 컴퓨터에 키를 넣으세요: { $key }
# Tip of the button that makes a key for AI programs.
settings-ai-make-key = 키 만들기
# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = 키 만들기
# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = 컴퓨터(ssh)
# Help text of the ssh card (the information button).
settings-ai-ssh-about = 울타리 안에서 ssh는 Trindle을 거쳐 연결되고, Trindle 자체 키를 써서 목록의 컴퓨터에만 연결돼요. AI 프로그램은 개인 키를 절대 볼 수 없어요.
# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = 키 빼기
# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = NAME=value
# Tip of the button that gives AI programs a key.
settings-ai-give-key = 키 추가
# Heading of the line for adding a key.
settings-ai-add-key = 키 추가
# Heading of the card listing keys given to AI programs.
settings-ai-keys = 키
# Help text of the keys card (the information button).
settings-ai-keys-about = AI 프로그램은 세션의 키와 토큰을 절대 받지 못하고, 목록에 추가한 키만 받아요.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = 설치된 AI 프로그램 없음
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = 프로그램이 설치되어 있지 않아요. 이름을 확인하세요.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Claude 사본

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Claude의 폴더와 설정, 그리고 추가한 프로젝트 폴더를 Claude 백업 폴더에 날짜가 붙은 파일 하나로 저장해요. 로그인 정보는 빠져요. Claude가 실행 중이면 안 돼요. 바뀌게 될 파일은 새 파일 옆에 보관돼요.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = 사본 저장

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = 최신 사본 복원

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = 프로젝트 폴더 추가

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = 빼기

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = 프로젝트 폴더 선택

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = 작업 중

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = 끝내지 못했어요. 다시 시도하세요.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = 완료했어요. 파일 { $count }개는 포함되지 않았어요.

# Red words when Claude is running.
settings-ai-backup-running = Claude가 실행 중이에요. 닫은 뒤 다시 시도하세요.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = 다른 사본을 저장하거나 되돌리는 중이에요. 나중에 다시 시도하세요.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = 저장하거나 복원할 것 없음

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = 그 사본은 쓸 수 없어요. 아무것도 바뀌지 않았어요.

# Red words when there is too much to save.
settings-ai-backup-too-much = 저장할 양이 너무 많아요. 프로젝트 폴더를 일부 제거한 다음 다시 시도하세요.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = 폴더를 추가하지 못했어요. 다른 폴더를 고르세요.
