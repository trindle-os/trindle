store-driver-head = { $name } 包含驱动程序或后台服务，因此无法在沙盒中运行。
store-driver-install = 安装
store-driver-ask = 为整台电脑安装 { $name }？
store-driver-warning-driver = 它包含驱动程序，因此无法在沙盒中运行。它会成为系统的一部分，可以读取、更改和删除这台电脑上的所有内容。有缺陷的驱动程序可能导致电脑无法启动。
store-driver-warning-service = 它包含后台服务，因此无法在沙盒中运行。它会成为系统的一部分，可以读取、更改和删除这台电脑上的所有内容。
store-driver-warning-both = 它包含驱动程序和后台服务，因此无法在沙盒中运行。它会成为系统的一部分，可以读取、更改和删除这台电脑上的所有内容。有缺陷的驱动程序可能导致电脑无法启动。
store-driver-row-file = 文件
store-driver-row-holds = 包含
store-driver-row-also = 还会安装
store-driver-row-removes = 会移除
store-driver-row-snapshot = 快照
store-driver-row-updates = 更新
store-driver-updates-none = 无
store-driver-updates-source = 来自其自身的软件源
store-driver-also =
    { $count ->
        [0] 无
       *[other] 来自 Debian 的 { $count } 个软件包
    }
store-driver-nothing = 无
store-driver-snapshot-made = 先创建
store-driver-snapshot-none = 不可用
store-driver-holds-driver = 驱动程序
store-driver-holds-service = 后台服务
store-driver-holds-startup = 启动脚本
store-driver-holds-kernel = 内核组件
store-driver-holds-source = 软件源
store-driver-holds-key = 签名密钥
store-driver-holds-setuid = 管理员权限程序：{ $file }
store-driver-holds-sudo = Sudo 规则：{ $file }
store-driver-holds-polkit = 权限规则：{ $file }
store-driver-holds-cron = 计划任务：{ $file }
store-driver-holds-more = 另有 { $count } 项
store-driver-cancel = 取消
store-driver-go = 安装
store-driver-reading = 正在读取软件包…
store-driver-installing = 正在安装
store-driver-installed = { $name } 已为整台电脑安装。
store-driver-restart = 重启以完成。
store-driver-secure-key = Secure Boot 已开启，在这台电脑的驱动密钥获得批准之前，此驱动程序不会加载。
store-driver-secure-module = Secure Boot 已开启，此驱动程序可能无法加载。
store-driver-no-snapshot = 快照创建失败。不创建快照直接安装？
store-driver-changed = 安装内容已变化。请重新检查。
store-driver-row-driver = 驱动程序，用于整台电脑
store-driver-row-service = 服务，用于整台电脑
store-driver-row-both = 驱动程序和服务，用于整台电脑
store-driver-row-half = 未完成
store-driver-uninstall = 卸载
store-driver-stays = 保留：{ $what }
store-driver-stays-headers = Linux 头文件
store-driver-removed = 已移除：{ $what }
store-driver-un-ask = 卸载 { $name }？
store-driver-un-driver =
    { $count ->
        [0] 将移除驱动程序。之后需要重启电脑。
       *[other] 将移除驱动程序以及随它安装的 { $count } 个软件包。之后需要重启电脑。
    }
store-driver-un-both =
    { $count ->
        [0] 将移除驱动程序及其后台服务。之后需要重启电脑。
       *[other] 将移除驱动程序、其后台服务以及随它安装的 { $count } 个软件包。之后需要重启电脑。
    }
store-driver-un-service =
    { $count ->
        [0] 将移除后台服务。
       *[other] 将移除后台服务以及随它安装的 { $count } 个软件包。
    }
store-driver-not-offered = 该文件不包含驱动程序或后台服务。
store-driver-unreadable = 无法读取该软件包。
store-driver-bad-path = 该软件包含有指向其位置之外的文件路径。
store-driver-arch = 该软件包适用于 { $arch } 电脑。
store-driver-trindle = 该软件包是 Trindle 的一部分。
store-driver-essential = 该软件包自称为必需。
store-driver-debian-name = Debian 中有一个名为 { $name } 的软件包。
store-driver-no-lists = 缺少 Debian 软件包列表。请先检查更新。
store-driver-removes-needed = 这会移除电脑需要的 { $name }。
store-driver-changes-needed = 它需要更新版本的 { $name }。请先更新电脑。
store-driver-replaces = 它会取代 { $name }。
store-driver-downgrade = 这会安装旧版本的软件包。
store-driver-elsewhere = 它需要 { $name }，而后者并非来自 Debian。
store-driver-overwrites = 这会覆盖 { $file }。
store-driver-diverts = 它会把其他软件包的文件移到一旁。
store-driver-apt = 无法安装：{ $why }
store-driver-not-regular = 无法移交该文件。
store-driver-too-big = 软件包过大。
store-driver-not-same = 该文件不是显示的那个文件。
store-driver-snapshot-failed = 快照创建失败。
store-driver-failed = { $name } 未安装成功，已重新移除。
store-driver-build = 无法为这台电脑构建该驱动程序，已重新移除。
store-driver-stuck = { $name } 只安装了一部分。请在“已安装”中卸载它。
store-driver-diverted = { $name } 把系统文件移到了一旁，已重新移除。
store-driver-not-listed = 它不是从文件安装的。
store-driver-other-version = 已安装的版本发生了变化，因此未移除。
store-driver-takes-more = 移除它还会移除 { $name }。
store-driver-left = 它自带的移除步骤失败，已跳过。部分文件可能残留。
polkit-step-driver-take = 读取驱动程序软件包
polkit-step-driver-install = 从 { $file } 为整台电脑安装 { $name }（{ $code }）
polkit-step-driver-remove = 从整台电脑卸载 { $name }
store-driver-snapshot-name = 安装 { $name } 之前
