
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = 无法使用该登录名。

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = 这个登录名太长了。

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = 没有名为 { $name } 的用户。

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } 是系统账户，所以 Trindle 没有改动它。

# SAFETY: needs a human review before it ships
# Red words in Settings when no password reached the helper that sets it.
admin-password-none = 没有提供密码。

# SAFETY: needs a human review before it ships
# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
admin-password-short =
    { $n ->
       *[other] 密码至少需要 { $n } 个字符。
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = 密码不能包含换行。

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } 已存在。

# SAFETY: needs a human review before it ships
# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
admin-user-only-admin = { $name } 是唯一的管理员，所以必须保留管理员身份。

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = 无法删除当前登录的账户。

# SAFETY: needs a human review before it ships
# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
admin-delete-picture-kept = Trindle 已删除 { $name } 的账户，但无法移除其登录界面上的头像：{ $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = 这张图片太大了。

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = 这不是 Trindle 制作的图片。

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle 无法让登录界面访问头像文件夹：{ $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = 这不是有效的语言名称。

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle 无法读取 Debian 的语言列表：{ $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian 不认识语言 { $code }。

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = 电脑名称只能使用字母、数字和连字符。最多 63 个字符，不能以连字符开头或结尾。

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = 充电上限目前已开启，但关机后会失效：{ $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = 目前已开启充满电，但下次电脑启动时充电上限会恢复：{ $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# SAFETY: needs a human review before it ships
# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
admin-sharing-still-on = 其他电脑仍然可以连接，因为 Trindle 无法关闭共享：{ $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = 这不是插件标识。

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = 没有这个人。

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = 此人没有文件夹。

# SAFETY: needs a human review before it ships
# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle 无法保存允许使用的插件列表：{ $why }。

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = 没有这个插件。

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = 没有更新任何内容。Trindle 无法确定自己安装的是哪个版本，所以无法把自身的更新排除在外。

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = 正在安装更新

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = 在上次更新后等待几分钟

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = 正在整理

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = 正在安装 Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = 这不是软件包的名称。

# Red words when the package to remove is not installed.
# SAFETY: needs a human review before it ships
admin-package-not-installed = 该软件包未安装。

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = 这不是 fwupd 已知的设备。

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }；{ $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle 不知道是谁要求开启 Tailscale。

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = 网站拦截未能及时启动。

# SAFETY: needs a human review before it ships
# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = 拦截没有完全关闭：{ $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle 无法还原 { $path }：{ $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = 这不是网站名称。

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = 没有这个服务器。

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }：{ $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } 在拿到所需的全部内容之前就停止了，所以任务没有完成：{ $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } 失败了。

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-file-not-removed = Trindle 无法移除 { $path }：{ $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = 没有改动任何内容，因为 Trindle 无法读取 { $path }：{ $why }

# SAFETY: needs a human review before it ships
# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle 也无法恢复原状：{ $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = 该时长不在可选范围内。

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle 找不到主文件夹快照。

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = 主文件夹快照的文件夹所在位置是一个文件。

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle 不知道是谁提出的。

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = 它只能通过 pkexec 运行。

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = 这不是电脑的名称。

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = 这不是共享文件夹的名称。

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = 这不是电脑的地址。

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = 这不是共享文件夹的路径。

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = 此处只能关闭本人的共享文件夹。

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = 那里没有打开的共享文件夹。

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = 自 Trindle 设置好 { $path } 以来，有东西改动了它，所以不会在那里连接任何内容。

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } 已被改动。

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }：{ $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = 打开的共享文件夹太多了。

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = 没有安装 { $tool }。它随 Debian 的 { $package } 软件包提供。

# Red words in Folders when the login for a share could not be read.
# SAFETY: needs a human review before it ships
admin-login-unreadable = Trindle 无法读取登录信息。

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle 无法读取已挂载的内容：{ $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = 仍有程序在使用该文件夹中的内容。请关闭该程序，然后再试一次。

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = 那台电脑没有响应。共享文件夹会在注销时关闭。

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = 本地网络之外的计算机需要管理员密码。

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = 这不是用户编号。

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle 无法创建 sambashare 组。

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = 正在获取 Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = 正在设置共享

# SAFETY: needs a human review before it ships
# Red words in Settings when a sharing password is set before sharing is set up.
admin-sharing-not-set-up = 共享尚未设置。请先共享一个文件夹。

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = 电脑在网络上仍然可见：{ $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = 这不是快照编号。

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = 在设置中创建

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle 无法确定系统位于哪块磁盘。

# SAFETY: needs a human review before it ships
# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = 系统不在独立的 Btrfs 子卷中，所以 Trindle 无法把它换成快照。

# SAFETY: needs a human review before it ships
# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle 无法从 { $url } 获取签名密钥。

# SAFETY: needs a human review before it ships
# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = 该地址没有返回签名密钥。

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = 来自 { $url } 的签名密钥与已知密钥不匹配。未添加任何内容。

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = 没有改动任何内容，因为 Trindle 无法读取 { $path }：{ $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = 正在获取它的签名密钥

# Second line of the progress while a source is added.
admin-step-adding-source = 正在添加并读取它的列表

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle 无法使用该软件源。{ $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle 无法使用该软件源，所以已将其移除。{ $why }

# SAFETY: needs a human review before it ships
# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = { $user } 还不能开关它：{ $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle 无法为 { $user } 启动它：{ $why }

# SAFETY: needs a human review before it ships
# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
admin-source-claude-kvm = Trindle 无法让 { $user } 使用虚拟机，而 Cowork 需要它：{ $why }

# SAFETY: needs a human review before it ships
# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
admin-source-docker = Trindle 无法让 { $user } 免密码使用它：{ $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } 已安装，但 Trindle 无法完成对它的设置：{ $why }

# Line of the progress while a program is installed.
admin-step-installing-it = 正在安装

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = 这不是现成的软件源之一。

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } 不是为那种电脑（{ $arch }）制作的。

# Last line of the progress while a program is installed.
admin-step-setting-up = 正在设置

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = 每个地址必须是以 https:// 开头的普通网址。

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = 套件和组件必须是普通的词。

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = 这不是软件包名称。

# First line of the progress while a source and its program are taken away.
admin-step-removing = 正在移除

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = 正在重新读取列表

# SAFETY: needs a human review before it ships
# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = 在这里只能移除由 Trindle 添加的软件源。

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = 该软件源仍然存在：{ $why }

# SAFETY: needs a human review before it ships
# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = 磁盘上没有快照 { $n }。

# SAFETY: needs a human review before it ships
# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
admin-restore-not-ready = 没有改动任何内容，因为 Trindle 无法准备好快照。{ $why }

# SAFETY: needs a human review before it ships
# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
admin-restore-aside = Trindle 无法把当前系统暂时放到一边：{ $why }

# SAFETY: needs a human review before it ships
# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
admin-restore-stranded = 当前系统现在叫 { $aside }，而不是 { $sub }，在改回 { $sub } 之前电脑无法启动：{ $why }

# SAFETY: needs a human review before it ships
# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = Trindle 无法迁移快照：{ $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }；{ $second }

# SAFETY: needs a human review before it ships
# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
admin-restore-in-place = Trindle 无法把快照放到位：{ $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle 无法更新已搁置系统的列表：{ $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
# SAFETY: needs a human review before it ships
admin-restore-not-removed = Trindle 无法移除 { $names }。

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = 已移除，不再需要：{ $list }。

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = 并非所有更新都已安装。被保留：{ $list }。

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = 由于驱动（{ $driver }，DKMS）暂时无法为新的 Linux 内核构建，{ $feature }已关闭。

admin-driver-off = 驱动（{ $driver }，DKMS）暂时无法为新的 Linux 内核构建。需要它的功能已关闭。

# Said once after the drivers that are off.
admin-driver-off-rest = 内核和其余更新已安装。

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = 虚拟摄像头

admin-language-in-use = { $code } 是电脑启动时使用的语言，所以无法移除。

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = 没有可以关闭的拆分锁减速。

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle 找不到该磁盘，或者它是系统盘。

# The drive could not be closed where it was open.
admin-games-drive-busy = 该磁盘正在使用。请关闭其中的所有文件和程序，然后重试：{ $why }

# Another software change has the read-only system open.
admin-system-busy = 另一项软件更改正在进行。请在它完成后重试。

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = 没有做任何更改，因为 Trindle 无法解锁系统：{ $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle 无法重新锁定系统。下次启动时会将其锁定：{ $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle 无法保持 /usr/local 可写：{ $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = 只有 root 才能运行，且不能通过 pkexec 运行。

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = 需要 Btrfs。

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = 快照已就位，电脑将从它启动。Trindle 无法完成对旧系统的清理，会在电脑下次启动时再试一次：{ $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = 最多可开放 { $most } 个端口。

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle 无法保存已开放端口的列表：{ $why }。

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = 防火墙仍然开着：{ $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = 该插件现在请求的网络端口与已允许的不同。再次允许它即可打开所需端口。

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = 只能为提出请求的人添加程序。

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = 刚才另一次还原用了同一个名称。请等几秒钟，再试一次。

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle 无法断开 { $path }：{ $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
       *[other] 有 { $n } 个共享文件夹没有响应，所以仍处于连接状态。电脑关机时会断开。
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle 无法关闭交换文件 { $path }：{ $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle 无法重新开启交换文件 { $path }：{ $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } 不是系统的交换文件。

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle 不会使用交换文件 { $path }，因为其他人可能更改或读取 { $why }。

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle 找不到交换文件现在的位置。从休眠中唤醒可能失败。

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = 重启后，休眠即可再次使用。

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = 芯片正在设置中。请等它完成。

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = 磁盘密码不正确。

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = 输错的密码太多。请等一分钟再试。

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = 上次启动时芯片已解锁磁盘，无需操作。

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = 开机后磁盘已变化。请重启后再试。

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = 没有找到安全芯片。请在 BIOS 中打开它，再试一次。

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = 设置芯片的工具 clevis 没有安装。

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = 磁盘没有空位再存放密钥。

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = 无法设置芯片。磁盘仍可用密码打开。
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = 启动文件在更新之外被更改，因此未设置芯片。
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = 本次启动未使用当前的启动文件。请重新启动，然后重试。
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS 在 Trindle 之前从磁盘加载驱动或程序，因此芯片未设置。请在 BIOS 中关闭它，然后重新启动。
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = 这不是 Trindle 的常规启动，因此芯片未设置。磁盘仍可用其密码打开。
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = 安全启动已关闭，因此芯片未设置。请在 BIOS 中打开它，然后重新启动。
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = 安全启动密钥已更改，因此未设置芯片。
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = 芯片不再打开磁盘，因此无法替换忘记的密码。


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = 电脑从快照运行时，无法更改启动菜单。请先正常重启。

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = 没有 Trindle 能更改的启动菜单。

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = 启动菜单正在更改。请稍后再试。

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle 无法保存启动菜单的选择：{ $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = 生成启动菜单用时太长，所以保持原样。

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle 无法生成启动菜单：{ $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = 未安装，因为这会移除 { $list }。

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = 这不是附加组件之一。

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = 未移除，因为这还会一并移除 { $list }。

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = 无法移除 { $place }：{ $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = { $name } 的主文件夹不属于该账户，因此其中的 Flatpak 数据已保留。

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = 无法打开 { $name } 的主文件夹，因此其中的 Flatpak 数据已保留：{ $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = 电脑上没有 Wi-Fi 驱动的副本。

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = 未安装，因为 { $path } 可能已被更改。

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = 未安装，因为 Wi-Fi 驱动的副本已损坏。

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = 未安装，因为它还需要从互联网获取 { $list }。

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Wi-Fi 驱动的副本适用于另一个 Linux 内核。请连接网线，或用 USB 连接手机，然后打开“更多”。

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Wi-Fi 驱动无法为当前内核构建，所以已将它移除。

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = 开启安全启动时，该驱动只有在安装 Trindle 之后才能使用。请先安装 Trindle，再在其中安装驱动。

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = 只能使用字母和数字，最多 64 个。

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = 电脑上没有该驱动的密钥。请先安装驱动。

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = 没有 Trindle 能更改的压缩内存。

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = 无法开启压缩内存：{ $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = 无法关闭压缩内存：{ $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = 安全更新在 { $seconds } 秒后仍在安装，因此电脑不再等待，直接关机了。

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Flatpak 应用正在运行：{ $list }。请先关闭它们，再关闭 Flatpak。

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = 这些软件包在开启 Flatpak 之前不在这台电脑上，现在仍然保留：{ $list }。

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = 无法读取开启 Flatpak 之前保存的软件包列表，因此未检查保留了哪些内容：{ $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = 其中挂载了驱动器或共享文件夹

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = 未更新任何内容。无法读取更新来源。

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN 必须是 6 到 12 位数字。

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } 无法登录，因此 Trindle 没有做任何更改。

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = 无法设置自动登录。缺少登录界面的设置。

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = 自动登录已通过其他方式设置，因此 Trindle 没有做任何更改。

admin-cache-changed = { $path } 中的文件在复制时发生了变化，因此没有移动任何内容。
admin-cache-kept = { $path } 已保留：其中的内容并未全部在新文件夹里。
admin-cache-refused = { $path } 保持原样：它是链接、挂载点，或不是该用户自己的文件夹。
admin-cache-failed = { $name } 的缓存未能转为子卷：{ $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = PIN 不正确。

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = 新密码可用。旧密码无法移除。
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = 启动文件与已安装的软件包不一致，因此未做任何修复。
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = 备用启动文件夹中放着另一个系统的引导程序，因此未做任何修复。
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS 首先启动的不是 Trindle，因此未做任何修复。
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS 会在 Trindle 之前从磁盘加载驱动程序或程序，因此未做任何修复。
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = 无法从快照修复启动文件。请先正常重启。
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = 以前未使用过的计算机需要管理员密码。

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = 设备在显示后已更改。未配对任何设备。

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = 唯一已连接的键盘。请先连接另一个键盘。

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = 请先让设备进入配对模式。未删除任何内容。

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = 没有可显示配对码的屏幕。未删除任何内容。

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = 蓝牙对其他程序开放。未配对任何设备。
