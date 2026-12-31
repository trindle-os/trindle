
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = { $app } 的权限

# Under the list of switches in the permission window when all start off.
store-ask-above-off = 尚未允许任何权限

# Tip of the button that turns every switch on.
# SAFETY: needs a human review before it ships
store-ask-allow-all = 全部允许

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = 保留选择
store-first-title = { $app } 已获允许
store-first-asks = 先询问
store-first-may-record = 可能会使用
store-first-next = 下次打开时生效
store-first-close = 关闭
store-mic-asks = 允许 { $app } 使用麦克风吗？
store-mic-late = { $app } 已停止等待。允许后，请在 { $app } 中重试。
store-mic-never = 永不允许
store-mic-allow = 允许
store-mic-always = 始终允许
store-sandbox-did-not-open = { $app } 未能在其沙盒中打开
store-sandbox-off-can = 沙盒关闭后，{ $app } 可以读取、更改和删除此账户中的所有内容，并更改其他应用被允许做什么。
store-sandbox-on-may-not = 沙盒开启时，{ $app } 可能无法打开。
store-sandbox-turn-off = 关闭沙盒？
store-sandbox-flathub-can = 获得 Flatpak 能允许的一切后，{ $app } 可以读取、更改和删除此账户中的所有内容，并更改其他应用被允许做什么。这与没有沙盒不是一回事，而且可能仍然不够。
store-sandbox-flathub-may-not = 不允许的话，{ $app } 可能无法打开。
store-sandbox-flathub-allow = 允许 Flatpak 能允许的一切？
store-sandbox-from-flathub = { $app }，来自 Flathub
store-sandbox-no = 否
store-sandbox-yes = 是
store-sandbox-not-saved = 未保存
store-sandbox-from-debian = { $package } { $version }，来自 Debian
store-sandbox-from-github = { $package } { $version }，来自 github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }，来自文件
store-sandbox-from-image = { $file }，来自文件
store-sandbox-where = 可以在“设置”的“权限”中关闭它的沙盒。
store-sandbox-flathub-where = 可以在“设置”的“权限”中允许更多。
store-boxed-not-there = 这台电脑上没有 { $app }
store-boxed-not-there-package = 它已被卸载，但启动器还留着。
store-boxed-not-there-file = 它的文件不见了：{ $file }
store-boxed-did-not-open = { $app } 未能打开
store-boxed-part-missing = 缺少它需要的内容。
store-boxed-older-off = { $app } 可能需要它的旧式窗口
store-boxed-older-off-where = 在“设置”的“权限”中，它的旧式窗口已关闭。
store-boxed-files-refused = { $n ->
       *[other] { $n } 个文件没有交给 { $app }
    }
store-boxed-files-refused-why = 链接和系统文件永远不会交给它。
store-boxed-no-bus = { $app } 打开时缺少部分功能
store-boxed-no-bus-why = 它的文件窗口、托盘图标和通知将无法使用。
store-boxed-launchers-left = 以下项目未添加到应用中，因为有其他程序同名，或无法在隔离环境中运行：{ $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } 未能打开链接
store-link-no-browser = 未选择浏览器。可以在“设置”的“默认应用”中选择。
store-link-no-mail = 未选择邮件应用。可以在“设置”的“默认应用”中选择。
store-link-no-app = 没有应用可以打开 { $kind } 链接。
store-link-not-started = { $opener } 未能启动。
store-link-kind = 这类链接无法从沙盒中打开。
store-link-many = 一次打开的链接过多。
store-link-asks = { $app } 想要打开 { $opener }
store-link-open = 打开
