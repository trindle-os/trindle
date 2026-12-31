
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Red words under the box that names a program for the fence when the name cannot be used.
store-fence-bad-name = 这不是 Trindle 可以使用的程序名称。

# Red words when a fence setting could not be written to its file.
store-fence-not-saved = 没有保存成功。

# Red words when the folder chosen to share does not exist.
store-fence-no-folder = 请选择一个存在的文件夹。

# Red words when the whole home folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-whole-home = 整个主目录保持私有。

# Red words when a folder that holds the home folder is chosen to share.
store-fence-holds-home = 该文件夹包含主文件夹，所以保持私有。

# Red words when a folder outside the home folder is chosen to share.
store-fence-outside-home = 只能共享主文件夹内的文件夹。

# Red words when a hidden folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-hidden = 隐藏文件夹始终保持私有。

# Red words when a folder that keeps passwords or mail is chosen to share.
store-fence-passwords = 该文件夹存放密码或邮件，所以保持私有。

# Red words when a program has no folder of settings of its own to use.
store-fence-no-settings = 该程序没有可使用的设置文件夹。

# Red words under the box that names a site AI programs may reach, when the name is not one.
store-fence-bad-site = 请输入网站名称，例如 api.example.com，或用 *.example.com 表示该名称下的所有网站。

# Red words under the box that names a computer AI programs may reach by ssh, when the name is not one.
store-fence-bad-computer = 请输入电脑名称，例如 nas.local。

# Red words under the box of settings for AI programs, when a line is not NAME=value.
store-fence-bad-env = 请将每一项写成 NAME=value。

# Red words under the box of settings for AI programs, when a name has no capitals.
store-fence-bad-env-capitals = 请将每一项写成 NAME=value，名称用大写字母。

# Words above the question when an AI program asks to use a folder.
store-fence-ask-share = 一个 AI 程序正在请求使用该文件夹。它目前看不到该文件夹。

# Words above the question when an AI program asks to run something as the administrator.
store-fence-ask-admin = 一个 AI 程序正在请求以管理员身份运行该命令。它会在围栏之外运行，并能看到该账户能看到的一切。

# Small heading of the window that asks about an AI program.
store-fence-ai-program = AI 程序

# Words beside the switch that lets an AI program only read a folder, and the switch's spoken name.
store-fence-read-only = 只读

# Note under the question about a folder.
store-fence-sees-next = 该程序下次启动时才能看到该文件夹。

# Tip of the round button that refuses a folder.
# SAFETY: needs a human review before it ships
store-fence-no = 取消

# Tip of the round button that shares a folder until the session ends.
store-fence-share-session = 在本次会话中共享

# Main button that shares a folder for good.
# SAFETY: needs a human review before it ships
store-fence-share-always = 始终共享

# Tip of the round button that refuses to run something as the administrator.
# SAFETY: needs a human review before it ships
store-fence-dont-allow = 不允许

# Main button that lets something run as the administrator.
# SAFETY: needs a human review before it ships
store-fence-allow = 允许

# Said to an AI program: the command it asked to run as administrator is too long to show in full.
store-fence-ask-too-long = 这条命令太长，无法完整显示，所以 Trindle 没有运行它。

# Said to an AI program: another request is waiting for the person to answer.
store-fence-ask-busy = 另一个请求正在等待回答。

# Said to an AI program: the person did not allow its command.
store-fence-ask-refused = 该请求未被允许。

# Said to an AI program that asked for a program the fence does not offer. { $name } is its name.
store-fence-not-here = { $name } 在围栏内不可用。

# Said to an AI program: the command it asked for could not be started outside the fence.
store-fence-not-started = Trindle 无法在围栏之外启动它。

# Said to an AI program that asked to share a folder without giving its full path.
store-fence-share-path = 请给出文件夹的完整路径。

# Said to an AI program: the person did not share the folder it asked for.
store-fence-share-refused = 该文件夹未被共享。

# Said to an AI program: the folder it asked for is shared.
store-fence-shared = 已共享。该程序下次启动时即可看到该文件夹。

# Said to an AI program that asked for ssh without naming a computer.
store-fence-ssh-name = 请写明要连接的电脑名称。

# Said to an AI program that asked for ssh to a name that is not a computer ssh may reach from the fence.
store-fence-ssh-bad = 围栏内的 AI 程序无法用 ssh 连接那台电脑。

# Said to an AI program: the ssh key for AI programs could not be made. { $why } is the reason.
store-fence-key-failed = Trindle 无法生成 AI 程序使用的密钥：{ $why }

# Said to an AI program that asked to run something as administrator without naming a command.
store-fence-sudo-name = 请写明要运行的命令。

# Printed by a stand-in command inside the fence when the fence cannot reach the outside. { $name } is the command.
store-fence-stand-in-gone = { $name } 不可用。

# Printed by a stand-in command inside the fence for a command it does not offer. { $name } is the command.
store-fence-stand-in-outside = { $name } 在围栏内不可用。请让它在围栏之外运行。

# Printed by a stand-in command inside the fence when its line to the outside is missing. { $name } is the command.
store-fence-stand-in-line = { $name }：Trindle 无法连到围栏来发送请求。

# Printed by a stand-in command inside the fence when its request could not be sent. { $name } is the command.
store-fence-stand-in-unsent = { $name }：请求没有发出。

# Printed when the kernel refused the fence's file limits. { $why } is the kernel's reason.
store-fence-landlock = 围栏无法锁定它的文件夹：{ $why }

# Printed when the fence could not start. { $why } is the reason.
store-fence-start-sockets = 围栏没有启动：{ $why }。

# Printed when the fence could not make a private home. { $path } is the folder, { $why } the reason.
store-fence-start-home = 围栏没有启动：{ $path }：{ $why }

# Printed when an AI program starts in a folder it cannot see.
store-fence-private = 文件夹对 AI 程序保持私有。要让 AI 程序在某个文件夹中工作，请在“设置”的“AI 程序”中共享该文件夹。

# Printed when the fence could not start because its system call filter could not be made.
store-fence-start-filter = 围栏没有启动，因为 Trindle 无法设置它的安全过滤器。

# Printed when the fence could not start because its network limit could not be set up.
store-fence-start-net = 围栏没有启动：无法设置网络限制。

# Printed when the fence could not start because bubblewrap would not run. { $why } is the reason.
store-fence-start-bwrap = 围栏没有启动，因为 bubblewrap 无法运行：{ $why }

# Printed when the program asked for is not found outside the fence. { $name } is its name.
store-fence-not-found = 围栏之外的电脑上没有 { $name }。
# Printed when the fence could not start because the kernel is too old.
store-fence-kernel-old = 内核版本低于 Linux 6.12
# Reply to an AI program whose request header is too long.
store-fence-head-long = 请求头太长。
# Reply to an AI program that asks for anything but a secure connection.
store-fence-https-only = 围栏只允许与列出的主机建立安全（https）连接。
# Reply to an AI program whose host and port cannot be read.
store-fence-bad-target = 主机和端口无效。
# Reply to an AI program asking for a host that is not on the list. { $host } is the host.
store-fence-host-refused = { $host } 不在允许的主机列表中。请在“设置”的“AI 程序”中添加。
# Reply to an AI program when a listed host cannot be reached. { $host } is the host.
store-fence-host-unreachable = Trindle 无法连接 { $host }。
# Reply to an AI program using an ssh option the fence does not allow. { $name } is the option.
store-fence-ssh-option = 围栏中不允许使用 ssh 选项 { $name }。
# Reply to an AI program using an ssh flag with no value. { $flag } is the letter.
store-fence-ssh-needs-value = ssh 参数 -{ $flag } 需要一个值。
# Reply to an AI program using an ssh flag with a value that is not allowed.
store-fence-ssh-flag-value = 围栏中不允许使用 ssh 参数 -{ $flag } { $value }。
# Reply to an AI program using an ssh flag that is not allowed. { $flag } is the letter.
store-fence-ssh-flag = 围栏中不允许使用 ssh 参数 -{ $flag }。
# Reply to an AI program asking ssh to reach a computer that is not on the list.
store-fence-ssh-host-refused = { $host } 不在允许的电脑列表中。请在“设置”的“AI 程序”中添加。
# Reply to an AI program using a sudo option the fence does not allow. { $kind } is the command, { $option } the option.
store-fence-sudo-option = 围栏中无法使用 { $kind } { $option }。

# Printed once for each shared folder that is gone, or has a link on the way, when an AI program starts.
store-fence-share-left-out = 一个共享文件夹无法安全打开，因此未包含在内。
