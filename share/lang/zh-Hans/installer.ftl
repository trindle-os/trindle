# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = 安装 { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = 欢迎

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = 磁盘

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = 隐私

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = 密码

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = 账户

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = 就绪

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = 正在安装

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = 完成

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = 正在准备

# Red line at the foot when the installer's helper could not be started.
installer-no-start = 无法启动安装程序：{ $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = 无法读取安装计划。

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = 无法读取安装计划：{ $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = 安装已停止，之后没有再写入任何内容。

# Name of the round button at the foot that goes back a page.
installer-back = 返回

# Name of the main button at the foot that goes to the next page.
installer-next = 下一步

# SAFETY: needs a human review before it ships
# Name of the main button at the foot of the Ready page that starts the install.
installer-install = 安装

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = 立即重启

# Beside the keyboard test box on the first page.
installer-try-keyboard = 试试键盘

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = 输入以试用键盘

# SAFETY: needs a human review before it ships
# Note beside Install after one press, when the second press writes beside another system.
installer-arm = 再点一次即可安装

# SAFETY: needs a human review before it ships
# Note beside Install after one press, when the second press erases a whole disk.
installer-arm-erase = 再点一次即可清除整个磁盘并安装

# Note beside Next on the first page while no language is chosen.
installer-missing-language = 选择语言
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = 请选择 Trindle 的语言

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = 请选择键盘

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = 设置时区

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = 选择磁盘

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = 正在重新读取驱动器

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = 输入两次相同的磁盘密码

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = 请填写登录名

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = 输入电脑名称

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = 输入两次密码

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = 选择圆环或任务栏

installer-flatpak-no-browser = 不会安装任何网页浏览器

# Title of the first page.
installer-welcome-title = 欢迎使用 { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = 语言
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Trindle 的语言

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = 键盘

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = 时区

# Under a card's head while nothing has been chosen in its list.
installer-select = 选择

# Title of the disk page.
installer-disks-title = { $name } 的磁盘

# Sentence under the title of the disk page.
installer-disks-help = 替换所选磁盘上的全部内容，除非选择安装在现有内容旁边。

# Shown when the chosen disk is too small for the install.
installer-disks-none = 没有找到足够大的磁盘。Trindle 需要 20 GB。

# Name and words of the choice to erase a whole disk.
installer-disks-whole = 抹掉整个磁盘

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = 与 { $what } 共用磁盘

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = 给现有内容留 { $kept }，给 Trindle { $mine }

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }，{ $size }

# Name of a partition with nothing on it.
installer-empty-space = 空闲空间

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest }和{ $last }

# Under a disk's name: what is on it.
installer-disk-has = 上面有 { $list }

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = 上面有 { $list }，已加密

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = 上面有一个已加密的系统

# Under a disk's name: there is nothing on it.
installer-disk-empty = 空

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = 上面有文件，但没有 Trindle 能识别的系统

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = 交换文件，{ $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = 创建交换文件

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = 安装 Flatpak

# The two answers to that card's question.
installer-flatpak-yes = 是
installer-flatpak-no = 否

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = 安全启动已开启，所以无法休眠，但内存不足时交换文件仍然有用。只有磁盘空间充裕时才会创建。

# Title of the page about encrypting the disk.
installer-privacy-title = 磁盘加密

# Head of the card with the three choices.
installer-privacy-locked = 磁盘锁定

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = 不加密

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = 加密，启动时要求输入密码

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = 加密，用 TPM 芯片解锁

# Head of the card about the TPM chip.
installer-privacy-about = TPM 芯片

# In the card about the chip, on a computer that has one.
installer-privacy-chip = 电脑有 TPM 芯片。安装后第一次启动时，设置芯片期间会要求输入一次密码。之后由芯片解锁磁盘。保管好密码。更换芯片或把磁盘装到另一台电脑上时需要用到它。

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = 电脑没有 Trindle 能使用的 TPM 芯片，所以每次启动都会要求输入密码。

# Title of the disk password page.
installer-disk-title = 磁盘密码

# SAFETY: needs a human review before it ships
# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = 磁盘密码

# Name of the round button that makes up a passphrase.
installer-disk-suggest = 建议密码短语

# Label and name of the second box of a password, where it is typed again.
installer-same-again = 重复密码

# SAFETY: needs a human review before it ships
# Red line under the password boxes when the two do not match.
installer-mismatch = 两次输入的密码不一致。

# Head of the card that tells the person to write the password down.
installer-disk-write-down = 纸质副本

# Words in that card.
installer-disk-write-down-text = 把密码写在纸上，放在远离电脑的安全地方。没有它，任何人都永远无法打开磁盘。没有其他办法进入。由四个普通词语组成的密码短语，容易输入，又难以猜到。

# Title of the account page.
installer-you-title = 用户账户

# Head of the card with the name boxes.
installer-account = 名称

# Label and name of the box for the person's name.
installer-your-name = 全名

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = 张三
installer-user-name-example = zhangsan
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = 登录名

# Label and name of the box for the computer's name.
installer-host-name = 电脑名称

# Head of the card with the password boxes.
installer-your-password = 密码

# SAFETY: needs a human review before it ships
# Label and name of the first password box.
installer-password = 密码

# Label of the strength meter and the name a screen reader gives it.
installer-strength = 密码强度

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = 请填写登录名。

# Red line under the account boxes: a name is too long.
installer-name-too-long = 这个名称太长。

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = 请以字母 a-z 开头。

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = 只能用 a-z、0-9、- 和 _。

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = 系统已经在使用这个名称。

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = 给电脑命名。

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = 只能用字母、数字和 -。

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = 立即就能猜中。

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
       *[other] 大约 { $n } 分钟就能猜中。
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
       *[other] 大约 { $n } 小时就能猜中。
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
       *[other] 大约 { $n } 天就能猜中。
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
       *[other] 大约需要 { $n } 年才能猜中。
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = 猜中所需的时间比有记载的历史还长。

# Title of the Ready page.
installer-ready-title = 准备安装

# Head of the card about security updates.
installer-ready-security = 安全更新

# In the card about security updates.
installer-ready-security-text = { $name } 每天安装 Debian 的安全修复。可在“设置”的“关于电脑”中关闭。
installer-ready-notice = 免费的开源软件，遵循 GNU GPL 第 3 版，不提供任何保证。

# SAFETY: needs a human review before it ships
# Sentence under the title when a whole disk will be replaced.
installer-ready-replaced = { $disk } 上的所有内容都将被替换。

# SAFETY: needs a human review before it ships
# Sentence under the title when the install goes beside what is there.
installer-ready-kept = { $part } 上的所有内容都会保留，但请先备份。缩小过程中如果断电，可能会丢失文件。

# Sentence under the title when no disk has been chosen.
installer-ready-none = 未选择磁盘

# SAFETY: needs a human review before it ships
# Name of a row in the list: the whole disk will be used.
installer-ready-whole = 整个 { $disk }

# SAFETY: needs a human review before it ships
# Words of that row.
installer-ready-whole-text = 其上的所有内容都会被 { $name } 替换。

# SAFETY: needs a human review before it ships
# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = 在 { $part } 旁边

# Words of that row.
installer-ready-beside-text = { $part } 缩小到 { $size }，{ $name } 安装在腾出的空间中。

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = 没有磁盘

# Words of that row.
installer-ready-no-disk-text = 请选择磁盘。

# SAFETY: needs a human review before it ships
# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = 未加密

# SAFETY: needs a human review before it ships
# Words of that row.
installer-ready-plain-text = 任何人取下磁盘后都可以读取其中的内容。

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = 已加密

# Words of that row when a password is typed at each start.
installer-ready-locked-password = 每次启动时输入密码。

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = 输入一次密码，之后由 TPM 芯片解锁磁盘。

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = 另加一个 { $gb } GB 的交换文件。

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = 需要 Trindle 能使用的 TPM 芯片。

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = 电脑有 TPM 芯片，可以解锁加密的磁盘。

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = 电脑没有 Trindle 能使用的 TPM 芯片。

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle 使用{ $trindle }，{ $keyboard } 键盘，{ $zone } 时间。

# Title of the page shown while the install runs.
installer-installing-title = 正在安装 { $name }

# Head of the card that holds the short tour.
installer-tour = 简短导览

# Title of the last page.
installer-done-title = { $name } 已安装

# Head of the card that repeats the warning about the disk password.
installer-done-keep = 磁盘密码

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = 磁盘已加密。第一次启动时，设置芯片期间会要求输入一次磁盘密码，之后磁盘会自行打开。把密码写在纸上，放在远离电脑的安全地方。没有它，任何人都永远无法打开磁盘。

# In that card when the password is typed at each start.
installer-keep-password = 磁盘已加密。如果还没有记下磁盘密码，把它写在纸上，放在远离电脑的安全地方。没有它，任何人都永远无法打开磁盘。

# Title of the first slide.
installer-slide-ring = 一切尽在一个圆环
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = 一切尽在一个菜单

# Words of the first slide.
installer-slide-ring-text = 把指针移到屏幕边缘并单击，即可打开圆环。程序在外圈，时间和各种开关在中间。
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = 点击栏左端的按钮，或按 Super 键，即可打开菜单。程序在菜单里，旁边是声音和亮度滑块以及各种开关。

# Title of the second slide.
installer-slide-snapshots = 撤销出问题的更新

# Words of the second slide.
installer-slide-snapshots-text = Trindle 会在每次软件变更前后为系统拍摄快照。可在“设置”中把系统恢复到其中任何一个；如果电脑无法启动，也可在启动菜单中恢复。

# Title of the third slide.
installer-slide-apps = 不碍事的应用

# Words of the third slide.
installer-slide-apps-text = Flathub 应用、Debian 自带的应用、AppImage 和软件源都在一处，备份还能带到另一台电脑上。

# Title of the fourth slide.
installer-slide-yours = 个性化

# Words of the fourth slide.
installer-slide-yours-text = 选择浅色或深色，挑选声音，还能使用记住所复制内容的剪贴板。

# Title of the fifth slide.
installer-slide-small = 小巧安静

# Words of the fifth slide.
installer-slide-small-text = 桌面占用的内存很少，几秒钟就能启动，旧笔记本也会焕然一新。

# Title of the tour slide about the ring.
installer-tour-ring = 圆环就是整个桌面

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = 单击屏幕边缘，圆环就会打开

# Note on the ring picture, at the time.
installer-tour-ring-time = 中间是时间和日期

# Note on the ring picture, at the programs.
installer-tour-ring-programs = 程序在外圈

# Note on the ring picture, at the switches.
installer-tour-ring-switches = 声音、屏幕、所有应用、保持唤醒和关机的开关

# Title of the tour slide about Settings.
installer-tour-settings = 设置，用平实的话说

# Note on the Settings picture, at Network.
installer-tour-settings-network = 在“网络”中连接 Wi-Fi

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = 浅色或深色，随时可换

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = 二十种颜色，或输入其他颜色

# Title of the tour slide about Apps.
installer-tour-apps = 应用，满足其他一切需要

# Note on the Apps picture, at the list.
installer-tour-apps-many = 来自 Flathub 和 Debian 的数千个免费程序

# Note on the Apps picture, at updates.
installer-tour-apps-updates = 所有软件的更新，包括 Trindle 本身

# Title of the tour slide about voice control.
installer-tour-voice = 对电脑说话

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = 语音控制在“设置”中的“圆环”里
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = 语音控制在“设置”中的“任务栏”里

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = 点一次“添加语音控制”。下载大小约 150 MB，需要几分钟

# Note on the voice picture, about what to say.
installer-tour-voice-say = 然后点按圆环中间，说出应用的名称、“调大声音”或“Wi-Fi 设置”
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = 然后按住菜单按钮，说出应用的名称、“调大声音”或“Wi-Fi 设置”

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = 语音只在电脑上识别，绝不发往别处

# Title of the tour slide about snapshots.
installer-tour-snapshots = 退回到更改之前

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = 每次更新前，Trindle 都会拍一个快照

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = 如果出了问题，可从启动菜单退回

# Name of the picture of the ring, and the head of its card.
installer-live-caption = 圆环，一切尽在其中
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = 任务栏及其菜单

# Head of the card with the three first things to do.
installer-live-begin = 入门

# Name of the first thing to do.
installer-live-open = 打开圆环
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = 打开菜单

# Name of the second thing to do.
installer-live-speak = 使用语音控制

# Name of the third thing to do.
installer-live-tab = 全都在圆环里
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = 全都在菜单里

# The choice of the dark look.
installer-live-dark = 深色

# The choice of the light look.
installer-live-light = 浅色

# Name the screen reader gives to the choice between dark and light.
installer-live-look = 浅色或深色

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = 先随便看看

# Name of the main button that opens the installer.
installer-live-install = 安装 { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = 正在对磁盘分区

# Foot of the install page while the disk is prepared.
installer-step-prepare = 正在准备磁盘

# Foot of the install page while a place is made beside another system.
installer-step-place = 正在为 Trindle 创建分区

# Foot of the install page while the disk is looked at.
installer-step-check = 正在检查磁盘上已有的内容

# Foot of the install page while another system is made smaller.
installer-step-smaller = 正在缩小另一个系统

# Foot of the install page while the disk is encrypted.
installer-step-lock = 正在加密磁盘

# Foot of the install page while the TPM chip is set up.
installer-step-chip = 正在设置 TPM 芯片

# Foot of the install page while the system is copied.
installer-step-copy = 正在把 Trindle 复制到磁盘

# Foot of the install page while settings are written.
installer-step-settings = 正在写入设置

# Foot of the install page while the person's account is made.
installer-step-account = 正在创建账户

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = 正在移除只在 U 盘上需要的文件

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = 正在添加 Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = 正在生成启动文件

# Foot of the install page while the boot menu is set up.
installer-step-boot = 正在设置启动菜单

# Foot of the install page while snapshots are set up.
installer-step-snapshots = 正在设置快照

# Foot of the install page at the very end.
installer-step-finishing = 正在收尾

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } 无法启动：{ $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } 未能完成。{ $why }

# Red line at the foot: a file could not be written.
installer-write-failed = 无法写入 { $path }：{ $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } 不是磁盘。

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } 不是磁盘。

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = 没有选择磁盘。

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindle 无法使用这个登录名。

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Trindle 无法使用这个电脑名称。

# Red line at the foot: the language cannot be used.
installer-bad-language = Trindle 无法使用这种语言。

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Trindle 无法使用这个键盘。

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Trindle 无法使用这个时区。

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = 这个姓名中有 Trindle 无法使用的字符。

# Red line at the foot: a password has a line break in it.
installer-bad-password = 密码不能包含换行。

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = 安装程序的后半部分必须以 root 身份运行。

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = 磁盘没有可共用的启动分区，所以 Trindle 无法安装在现有内容旁边。

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle 找不到新建的分区。

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = 无法读取 { $part } 的大小。

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle 无法缩小 { $fs } 分区。

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle 无法缩小未知类型的分区。

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = 加密磁盘需要密码。
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = 仅由 4 到 12 位数字组成的密码会被当作 PIN。

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = 无法复制系统：{ $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = 无法复制系统。{ $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = 空间不足，放不下交换文件。

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = 空间太小，放不下交换文件。

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle 无法读取交换文件在磁盘上的位置。

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle 无法识别新建的分区。

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = 无法设置时区：{ $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle 无法安装启动菜单。

# Name of that button after one press, when a second press goes ahead.
installer-sure = 确认安装

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = 查看已打开的内容，使用剪贴板，还可以用一个按钮显示桌面

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } 是 Trindle 正在运行的那个 U 盘。

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } 正在使用。请关闭正在使用它的程序，然后重新选择这个磁盘。

# Said beside how far the install has got, once it has started.
installer-started = 正在安装

# The button that ends an install under way.
installer-halt = 停止

# Beside Stop after its first press.
installer-halt-sure = 要停止安装吗？这块磁盘上原来的内容已经被清除了。

# While an install is being stopped.
installer-halting = 正在停止

# When Stop could not let go of the disk.
installer-halt-stuck = Trindle 无法释放这块磁盘。请重新启动电脑后再试。

# The copy is done and the person is still answering.
installer-step-waiting = 已复制。正在等待回答。

installer-already-running = 另一个安装程序已在运行。

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle 至少需要 1 GB 内存，而电脑的内存不足。

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = 磁盘加密需要 UEFI 启动，而电脑未使用 UEFI。

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = { $part } 上的 Windows 处于休眠状态，或是在启用快速启动的情况下关机的。现在缩小它可能会丢失其中的文件。请启动 Windows，选择“重启”，然后再试一次。

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle 已安装，但无法设置快照：{ $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle 已安装，但未能把快照添加到启动菜单：{ $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = 并非所有内容都已设置好

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle 无法生成密码短语。改为自行输入一个。

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } 不是之前显示的那个磁盘。请重新选择磁盘。

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = 固件是 32 位的，因此 Trindle 需要整个磁盘。

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } 没有使用 GPT 分区表，所以 Trindle 无法装在其现有内容旁边。

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = 磁盘上的启动分区太小，无法共用，所以 Trindle 无法安装在现有内容旁边。

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle 已安装，但无法创建交换文件：{ $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = 设置完成后，Trindle 无法识别 { $dev }。

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = { $disk } 上的所有内容都将被替换（{ $holds }）。

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }，{ $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } 在完成之前停止了：{ $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = 无法设置 TPM 芯片，所以每次电脑启动时，磁盘都会要求输入密码。

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle 已安装，但磁盘密码界面可能使用的是美式键盘。

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle 已安装，但无法开启登录界面：{ $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle 已安装，但无法添加 Flatpak：{ $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak 已添加，但关闭它时其组件会保留：{ $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle 已安装，但暂时还不会接收自己的更新：{ $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle 已安装，但主文件夹的每日快照处于关闭状态。请在“设置”的“快照”中开启。

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle 已安装，但无法把自己加入电脑的启动列表：{ $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = 无法从新系统中删除 U 盘的账户 { $user }。

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = 小于电脑的内存，所以无法休眠。

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB，足够休眠

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = 交换文件大小

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = 正在安装 Trindle

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle 没有找到可用的磁盘。它需要 20 GB。有些笔记本电脑会隐藏磁盘：请把 BIOS 的存储模式设为 AHCI。如果上面有 Windows，请先让 Windows 改用 AHCI，否则它将无法启动。

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = 无法读取安装盘上 Flatpak 的软件包

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle 已安装，但安装盘上的 Flatpak 副本仍留在磁盘上：{ $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = 加密，用 TPM 芯片和 PIN 解锁

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = 电脑有 TPM 芯片。安装后第一次启动时，设置芯片期间会要求输入一次密码。之后输入 PIN，由芯片解锁磁盘，PIN 输入错误几次后芯片会自行锁定。保管好密码。忘记 PIN、更换芯片或把磁盘装到另一台电脑上时需要用到它。

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = 再次输入 PIN

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PIN 必须是 6 到 12 位数字。

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = 两次输入的 PIN 不一致。

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = 请输入两次相同的 PIN

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = 芯片需要一个 6 到 12 位数字的 PIN。

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = 输入一次密码，之后由 TPM 芯片凭 PIN 解锁磁盘。

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = 磁盘已加密。第一次启动时，设置芯片期间会要求输入一次磁盘密码，之后由芯片凭 PIN 解锁磁盘。把密码写在纸上，放在远离电脑的安全地方。没有它，任何人都永远无法打开磁盘。

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = 带 Flatpak。

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = 不带 Flatpak。

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle 测试版
# Line under the beta heading.
installer-beta-line = 非常欢迎提出反馈。
# Button in the beta note that opens the report window.
installer-beta-send = 报告问题或提供反馈
installer-privacy-chip-bios = 需要 UEFI 启动。
installer-privacy-chip-32 = 需要 64 位 UEFI 启动。
installer-chip-needs-64 = TPM 芯片需要 64 位 UEFI 启动，而这台计算机没有。
