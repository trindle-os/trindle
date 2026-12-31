# machine translated (Simplified Chinese), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = 管理员密码

# SAFETY: needs a human review before it ships
# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = { $user } 的密码

# SAFETY: needs a human review before it ships
# Button that lets the step go ahead once the password is typed.
polkit-allow = 允许

# SAFETY: needs a human review before it ships
# Button that stops the step and closes the question.
polkit-cancel = 取消

# SAFETY: needs a human review before it ships
# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = 密码不正确。请重试。

# Name a screen reader speaks for the password question window.
polkit-spoken = 密码

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
       *[other] 还有 { $n } 个请求在等待。
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = 驱动器需要管理员的密码，才能在腾出空间前创建快照。

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = 驱动器需要管理员的密码，才能在腾出空间时关闭交换文件。

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = 驱动器需要管理员的密码，才能重新开启交换文件。

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = 开启自动更新

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = 关闭自动更新

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = 添加用户 { $name }
polkit-step-password = 更改 { $name } 的密码
polkit-step-admin-on = 将 { $name } 设为管理员
polkit-step-admin-off = 取消 { $name } 的管理员身份
polkit-step-delete = 删除用户 { $name } 及其文件
polkit-step-face = 更改 { $name } 的头像
polkit-step-face-remove = 移除 { $name } 的头像
polkit-step-hands-clicker = 登录时保持开启点击辅助
polkit-step-hands-plugin = 保留 { $name } 的鼠标和键盘选择
polkit-step-chip-reseal = 更新芯片磁盘解锁
polkit-step-locale = 添加语言 { $name }
polkit-step-locale-remove = 移除语言 { $name }
polkit-step-hostname = 将计算机重命名为 { $name }
polkit-step-apt-refresh = 检查 Debian 更新
polkit-step-apt-upgrade = 更新 Debian 软件包和 Trindle
polkit-step-apt-upgrade-named =
    { $count ->
       *[other] 更新 { $count } 个 Debian 软件包和 Trindle：{ $names }
    }
polkit-step-apt-upgrade-debian = 更新 Debian 软件包
polkit-step-apt-upgrade-debian-named =
    { $count ->
       *[other] 更新 { $count } 个 Debian 软件包：{ $names }
    }
polkit-step-apt-upgrade-trindle = 更新 Trindle
polkit-step-source-add = 安装 { $name }
polkit-step-source-custom = 添加软件源 { $name }
polkit-step-source-remove = 移除 { $name }
polkit-step-charge-limit-on = 将充电限制在 80%
polkit-step-charge-limit-off = 允许充电至 100%
polkit-step-boot-menu-shown = 显示启动菜单
polkit-step-boot-menu-hidden = 隐藏启动菜单
polkit-step-update-checks-on = 开启更新检查
polkit-step-update-checks-off = 关闭更新检查
polkit-step-security-updates-on = 开启自动安全更新
polkit-step-security-updates-off = 关闭自动安全更新
polkit-step-radio-wifi = 开启 Wi-Fi
polkit-step-radio-bluetooth = 开启 Bluetooth
polkit-step-bluetooth-off = 关闭 Bluetooth
polkit-step-bluetooth-hide = 对其他设备隐藏这台电脑
polkit-step-firewall-sharing-on = 允许其他计算机访问共享文件夹
polkit-step-firewall-sharing-off = 禁止其他计算机访问共享文件夹
polkit-step-firewall-on = 开启防火墙
polkit-step-firewall-off = 关闭防火墙
polkit-step-firewall-plugin = 为插件 { $name } 打开防火墙端口
polkit-step-firewall-plugin-close = 关闭插件 { $name } 的防火墙端口
polkit-step-firewall-port-open = 打开防火墙端口 { $name }
polkit-step-firewall-port-close = 关闭防火墙端口 { $name }
polkit-step-firmware-update = 更新固件
polkit-step-firmware-update-named = 更新 { $names } 的固件
polkit-step-tailscale-on = 开启 Tailscale
polkit-step-tailscale-off = 关闭 Tailscale
polkit-step-remove = 移除 { $name }
polkit-step-install = 安装 { $name }
polkit-step-flatpak-on = 安装 Flatpak
polkit-step-flatpak-off = 移除 Flatpak 及其应用
polkit-step-wifi-driver-install = 安装 Wi-Fi 驱动
polkit-step-dns-on = 开启私有 DNS
polkit-step-dns-off = 关闭私有 DNS
polkit-step-dns-allow = 不再拦截 { $name }
polkit-step-dns-block = 重新拦截 { $name }
polkit-step-dns-provider = 使用 { $name } 作为私有 DNS
polkit-step-plugin-catalogue-restart = 重启插件目录
polkit-step-snapshot-create = 创建快照
polkit-step-snapshot-delete = 删除快照 { $name }
polkit-step-snapshot-restore = 恢复快照 { $name }
polkit-step-snapshot-forget = 删除恢复后保留的系统
polkit-step-zram-on = 开启压缩内存
polkit-step-zram-off = 关闭压缩内存
polkit-step-home-snapshots-on = 开启主文件夹快照
polkit-step-home-snapshots-off = 关闭主文件夹快照
polkit-step-home-snapshots-keep = 更改主文件夹快照的保留时间
polkit-step-home-snapshots-clear = 删除所有主文件夹快照
polkit-step-split-lock-on = 开启拆分锁减速
polkit-step-split-lock-off = 关闭拆分锁减速
polkit-step-games-drive = 将驱动器用于游戏
polkit-step-games-drive-forget = 停止将驱动器用于游戏
polkit-step-voice-install = 安装 Voice
polkit-step-voice-remove = 移除 Voice
polkit-step-voice-tools-remove = 移除 Voice 工具
polkit-step-mount = 挂载共享 { $name }
polkit-step-unmount = 卸载共享 { $name }
polkit-step-unmount-all = 卸载所有共享
polkit-step-sharing-setup = 设置文件夹共享
polkit-step-sharing-password = 更改共享密码
polkit-step-read-only-on = 开启系统保护
polkit-step-read-only-off = 关闭系统保护
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = 更改系统设置
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } 及另外 { $n } 项

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = 以管理员身份运行 { $name }
# The live system's installer asking for the password.
polkit-run-installer = 安装 Trindle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = 以管理员身份运行插件 { $name }
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what }（由 { $asker } 请求）
# When only the program that asked is known.
polkit-asked-only-by = { $asker } 的管理员权限

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = 让 { $name } 自动登录

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = 停止让 { $name } 自动登录

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = 将磁盘解锁迁移到芯片

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = 设置磁盘密码

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = 显示手机代码
polkit-step-chip-repair = 修复启动文件
polkit-step-smb-new = 打开以前未使用过的计算机上的共享文件夹
polkit-step-smb-outside = 打开本地网络之外的共享文件夹
polkit-step-hands-clicker-off = 关闭点击辅助
polkit-step-hands-plugin-drop = 移除 { $name } 的鼠标和键盘选择

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = 打开朗读
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = 打开屏幕键盘
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = 将 { $name } 视为真实的键盘或鼠标
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = 配对 { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = 配对键盘 { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = 配对鼠标 { $name }
polkit-ask-forget = 移除 { $name }
polkit-pair-code = 在键盘上输入，然后按 Enter
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = 让其他设备看到这台电脑
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = 允许 { $name } 控制键盘、鼠标和剪贴板
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = 允许 { $name } 与另一台电脑共享鼠标和键盘
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = 与 AI 程序共享 { $name }
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = 密码
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = 未输入密码
