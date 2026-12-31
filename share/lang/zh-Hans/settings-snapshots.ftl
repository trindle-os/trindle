
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = 快照

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = 快照 还原 恢复 撤销 回滚 备份 更新 出错 btrfs snapper 启动菜单 grub 早期版本 旧版本 以前的版本 已删除的文件 找回 主目录 副本 主文件夹 每日快照 隐藏文件 点文件

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = 磁盘快满了，Trindle 没有创建快照。

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = 今天 { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = 昨天 { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = 无法重启电脑。请改从圆环中重启。
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = 无法重启电脑。请改从任务栏中重启。

# Said beside the Take a snapshot line while it works.
settings-snap-taking = 正在创建快照

# Said beside the set aside line while the space is freed.
settings-snap-freeing = 正在释放……

# Said beside the set aside line once the space is freed.
settings-snap-freed = 已释放

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = 正在还原

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = 下次重启后，系统会回到快照 { $n }。此后的更改会被另外保存，不会丢失。

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = 正在删除

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = 已删除

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = 正在等待密码…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = 每天创建一个快照

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = 不再创建快照

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = 已保留

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = 正在删除

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = 已删除

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] 还没有快照
       *[other] { $n } 个快照
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = 第一份会在一天之内创建。

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = 它们占用 { $size }，测量时间：{ $when }。

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = 全部删除

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = 主文件夹快照

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = 每天为这台电脑上每个人的整个主文件夹创建一个快照，包括 .config 之类的隐藏文件夹。每个快照保留所选天数后删除。Folders 可以找回任何文件的旧版本或误删的文件：右键点击它，然后选择“早期版本”。每个人只能看到当天自己能看到的内容，因此私人主文件夹依然保持私密。当时他人可以打开的文件，在该快照被删除之前，在快照中仍对他们开放。位于单独磁盘上的主文件夹不包括在内。这些快照与系统快照相互独立。它们会占用磁盘空间：删除或更改的文件会一直占用空间，直到保存它的最后一个快照被删除。删除快照会立即为所有人释放空间，且无法撤销。磁盘快满时不会创建快照。更改这里的任何设置都需要管理员密码。

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = 主文件夹每日快照

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = 每天一次保存所有主文件夹的全部内容，包括隐藏文件夹。保留 { $time }。

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = 快照保留时间

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = 保留时间

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = 正在检查快照……

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = 无法读取快照。

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = 已从快照 { $n } 启动，因此现在所做的任何操作都不会保留。

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
       *[other] { $n } 个快照。最新的创建于 { $when }。
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = 还没有快照。每次软件更改前都会创建一个。

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }，保留到被删除为止

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = 还原快照

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = 删除快照

# Tip of the button that restarts the computer after a restore.
# SAFETY: needs a human review before it ships
settings-snap-restart-now = 立即重启

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = 尚未设置。

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = 尚未设置快照。重新安装 trindle 软件包即可设置：sudo apt install --reinstall trindle。

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = 其他类型

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = 快照需要 Btrfs。系统使用的是 { $fs }。

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = 快照需要 Btrfs。系统使用的是 { $fs }。安装 Debian 时请为系统选择 Btrfs。

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = 没有快照

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = 没有快照

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = 没有快照

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = 加载中……

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = 无法读取快照

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = 暂无

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = 立即创建快照

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = 请先正常重启。

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
       *[other] 还原后留下了 { $n } 个旧系统
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = 删除

# Heading of the card for taking a snapshot.
settings-snap-take-one = 新建快照

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = 从快照 { $n } 启动

# Under the Started from snapshot heading.
settings-snap-nothing-kept = 更改不会保留。

# Heading of a line on the Before restoring card.
settings-snap-files-too = 快照中的个人文件

# Heading of the card about what to know before restoring.
settings-snap-before = 还原之前

# Help text of the Before restoring card (the information button).
settings-snap-before-about = 已从快照启动，因此现在所做的任何操作都不会保留。要保持系统现状，请在列表中点击其旁边的“还原快照”，然后重启。主目录可能属于系统的一部分。如果属于，还原也会把个人文件恢复到当时的样子，因此请先把新内容复制到安全的地方。
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = 系统文件已锁定

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = 已锁定

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = 已解锁
