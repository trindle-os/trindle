# machine translated (Simplified Chinese), not yet reviewed by a person.

# Tip and name of the round button that closes or puts away a ring panel, a notice or a battery card.
ring-close = 关闭

# Tip and name of a button that opens what is shown (a notification's drive, a notification's program).
ring-open = 打开

# Name of the line or button that opens Settings from the ring (plugin menus, the ring's own tools).
ring-settings = 设置


# Line of a plugin's tray icon menu that shows its floating button again after it was closed.
ring-float-show = 显示按钮

# Button of the small window a plugin's menu line opens to ask for words: runs the line with the words typed.
ring-float-ask-save = 保存

# Button of the same window: shuts it and runs nothing.
# SAFETY: needs a human review before it ships
ring-float-ask-cancel = 取消

# First line of the ring's --help, printed in a terminal.
ring-cli-usage = 用法：

# Second line of the ring's --help, printed in a terminal: the command and where options go; the command's name is filled in.
ring-cli-command = { $program } [选项…]

# Line of the ring's --help, printed in a terminal, above the list of options.
ring-cli-options = 选项：

# Help for the ring's --say option, printed in a terminal.
ring-cli-say = 无需麦克风，用文字运行语音命令

# Help for the ring's --background option, printed in a terminal.
ring-cli-background = 不显示窗口直接启动，这样任务栏第一次打开时是瞬间完成的

# Help for the ring's --show-desktop option, printed in a terminal.
ring-cli-show-desktop = 隐藏所有窗口以显示桌面，或把它们恢复（Super+D）

# Help for the ring's --listen option, printed in a terminal.
ring-cli-listen = 打开圆环并立即开始聆听语音命令，就像键盘快捷键那样
# Help for the ring's --listen option, printed in a terminal.
# Shown instead of ring-cli-listen when the desktop has the bar.
ring-cli-listen-bar = 打开任务栏菜单并立即开始聆听语音命令，就像键盘快捷键那样

# Help for the ring's --all option, printed in a terminal.
ring-cli-all = 打开圆环，并在四周显示所有应用
# Help for the ring's --all option, printed in a terminal.
# Shown instead of ring-cli-all when the desktop has the bar.
ring-cli-all-bar = 打开任务栏菜单，并显示所有应用

# Help for the ring's --power option, printed in a terminal.
ring-cli-power = 打开圆环的电源选项：注销、重启和关机
# Help for the ring's --power option, printed in a terminal.
# Shown instead of ring-cli-power when the desktop has the bar.
ring-cli-power-bar = 打开任务栏的电源选项：注销、重启和关机

# Help for the ring's --favourites option, printed in a terminal.
ring-cli-favourites = 打开“设置”中的收藏页面

# Help for the ring's --restyle option, printed in a terminal.
ring-cli-restyle = 立即采用“设置”中的新外观（浅色或深色，或新的强调色）

# Help for the ring's --corners option, printed in a terminal.
ring-cli-corners = 重新设置顶部角落的触控点

# Help for the ring's --notes option, printed in a terminal.
ring-cli-notes = 把键盘控制移到屏幕上的通知（Super+N）

# Help for the ring's --float option, printed in a terminal.
ring-cli-float = 把键盘控制移到插件的悬浮按钮，再按则移到下一个（Super+B）

# Error printed in a terminal when the ring is given an option it does not know.
ring-cli-unknown = 未知选项 { $option }

# Error printed in a terminal when --say is given no words.
ring-cli-missing-say = --say 缺少参数
# Error printed in a terminal when --say or --listen is run other than by a keyboard shortcut.
ring-cli-key-only = --say 和 --listen 只能通过键盘快捷键使用

# SAFETY: needs a human review before it ships
# Tip of the round button on an app's menu that removes the app.
ring-uninstall = 卸载

# SAFETY: needs a human review before it ships
# Line that replaces the uninstall button while the app is being removed.
ring-uninstalling = 正在卸载

# SAFETY: needs a human review before it ships
# Line that replaces the uninstall button once the app is removed.
ring-uninstalled = 已卸载

# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
ring-take-off = 从圆环中移除
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
# Shown instead of ring-take-off when the desktop has the bar.
ring-take-off-bar = 从任务栏中移除

# Line that replaces that button while the app is being taken off the ring.
ring-taking-off = 正在移除

# Line that replaces that button once the app is off the ring.
ring-taken-off = 已移除

# Name of the ring's round button that opens Apps.
ring-tool-apps = 应用

# Name of the ring's round button that opens Activity.
ring-tool-activity = 活动

# Name of the ring's round button that opens Drives.
ring-tool-drives = 驱动器

# Name of the ring's round button that takes a screenshot.
ring-tool-screenshot = 截图

# Name of the ring's round button that opens the clipboard page.
ring-tool-clipboard = 剪贴板

# Name of the ring's round button that opens the notifications page.
ring-tool-notifications = 通知

# Name of the ring's round button that starts the magnifier.
ring-tool-magnifier = 放大镜

# Name of the ring's round button that picks a colour from the screen.
ring-tool-eye-dropper = 取色器

# Name of the ring's round button that opens the report a problem window.
ring-tool-report = 报告问题或提供反馈

# Line in the ring when the item that was pressed is not there any more.
ring-gone = 它已经不在了。

# Line in the ring when nothing could open the item that was pressed.
ring-could-not-open = Trindle 无法打开它。

# Line in the ring while it listens to a spoken command.
ring-listening = 正在聆听…说出命令。

# Line in the ring while it works out what was said.
ring-working-out = 正在处理…

# Answer to the spoken command to close windows when none are open.
ring-nothing-to-close = 没有可关闭的窗口

# Answer to the spoken question what the time is: the time as 24 hour clock, then the weekday, day and month.
ring-voice-time = 现在是 { $date } { $time }

# Answer to the spoken command to change brightness when the screen has no brightness control.
ring-brightness-fixed = 无法在圆环中调节亮度
# Answer to the spoken command to change brightness when the screen has no brightness control.
# Shown instead of ring-brightness-fixed when the desktop has the bar.
ring-brightness-fixed-bar = 无法在任务栏中调节亮度

# Answer to the spoken command for the on-screen keyboard when it is not installed.
ring-keyboard-missing = 屏幕键盘没有安装

# Screen reader name of the ring of open windows.
ring-open-windows = 已打开的窗口

# Tip of the button on a window's menu that brings a minimised window back.
ring-window-restore = 还原

# Tip of the button on a window's menu that minimises it.
ring-window-minimise = 最小化

# Tip of the button on a window's menu that brings a maximised window back to its size.
ring-window-restore-size = 还原大小

# Tip of the button on a window's menu that maximises it.
ring-window-maximise = 最大化

# Tip of the button on a window's menu that moves the window to another desktop; { $n } is that desktop's number.
ring-window-move-desktop = 移到桌面 { $n }
# Tip of the marked button on a window's menu for the desktop the window is on; { $n } is its number.
ring-window-on-desktop = 在桌面 { $n }
# Tip of the ring's desktops button; { $n } is the desktop showing and { $count } how many there are.
ring-desktops = 第 { $n } 个桌面，共 { $count } 个
# Tip of a button in the ring's card of desktops that goes to that desktop; { $n } is its number.
ring-desktop-go = 前往桌面 { $n }
# SAFETY: needs a human review before it ships
# Tip of the button on a window's menu that stops a program that does not answer.
ring-window-force-close = 强制关闭

# Name and screen reader name of the button in the ring that shows every app.
ring-all-apps = 所有应用
ring-bar-letters = 按首字母查看应用

# Name of the ring's round button that opens the power page.
ring-power = 电源

# SAFETY: needs a human review before it ships
# Screen reader description of the ring's power button.
ring-power-spoken = 注销、重启或关机

# Screen reader name of the ring's results while something is typed.
ring-finding = 正在查找 { $typed }

# Screen reader name of the time and date in the middle of the ring; pressing it opens Settings, Date and time.
ring-date-time = 日期和时间

# Tip of the button on an app's menu that opens another window of an app already running.
ring-new-window = 新窗口

# Tip of the button on an app's menu that closes its windows.
ring-close-window =
    { $n ->
       *[other] 关闭全部 { $n } 个窗口
    }

# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
ring-star-unpin = 从圆环中取消固定
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
# Shown instead of ring-star-unpin when the desktop has the bar.
ring-star-unpin-bar = 从任务栏中取消固定

# Tip of the star on the menu of a favourite app: removes it from the favourites.
ring-star-remove = 从收藏中移除

# Tip of the star on the menu of an app: adds it to the favourites.
ring-star-add = 添加到收藏

# Screen reader name of the red button that shows why an uninstall failed.
ring-not-done = 显示原因

# Note on an app's menu when the middle of the ring has no room for another favourite; the number is how many it holds.
ring-middle-full = 已达到收藏上限（{ $n } 个）

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: lock the screen.
ring-power-lock = 锁定

# Choice on the ring's power page: start the screensaver.
ring-power-screensaver = 屏幕保护程序

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: put the computer to sleep.
ring-power-suspend = 睡眠

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: hibernate.
ring-power-hibernate = 休眠

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: log out.
ring-power-log-out = 注销

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: restart the computer.
ring-power-restart = 重启

# SAFETY: needs a human review before it ships
# Choice on the ring's power page: turn the computer off.
ring-power-shut-down = 关机

# SAFETY: needs a human review before it ships
# Line in the ring when a spoken or typed power choice needs a click to confirm.
ring-power-only-click = 点击确认。

# Line in the ring when something other than the person tried to shut the computer down.
ring-power-only-own = 用电脑自身的鼠标或键盘关机。

# SAFETY: needs a human review before it ships
# Line in the ring when the power page closed because a program pressed a key.
ring-power-closed = 电源页面已关闭，因为某个程序发送了按键。

# Said in the middle of the ring when Close is chosen on a plugin's icon and none of its windows are open.
ring-plugin-not-open = 没有可关闭的内容

ring-startup-add = 登录时启动

ring-startup-remove = 不再在登录时启动

# Help for the option that opens the shortcut list, or closes it when it is showing.
ring-cli-shortcuts = 显示或隐藏键盘快捷键列表（Super 和 K，除非在“设置”中更改）

# Tip on the app menu's red button when removing the app did not work.
ring-uninstall-failed = 无法卸载。

# Shorter name of the Sound and video piece of All apps, for when the full name does not fit along it.
ring-category-media-short = 声音

# Line in the ring when a spoken command, such as turning the sound down, did not work.
ring-voice-failed = 无法执行该命令。

# Said under the ring when sleep, log out, restart or shut down is pressed while Trindle is being installed.
ring-power-installing = 正在安装 Trindle，请等它完成。

# Help for the option that moves the keyboard onto the bar.
ring-cli-bar = 在使用任务栏时，把键盘控制移到任务栏（Super+T）

# Screen reader name of the bar.
ring-bar = 任务栏

# Choice on the right click of a tool in the bar's tools list: take it out of the list.
ring-bar-hide = 隐藏

# Tip and screen reader name of the bar button with a spanner, which opens the list of tools; also the list's name.
ring-bar-tools = 工具
# Choice on the right click of a hidden tool in the bar's tools list: list it again.
ring-bar-unhide = 取消隐藏
# Tip of the eye at the top of the bar's tools list, which shows the hidden tools too, greyed; and while they show.
ring-bar-eye-on = 显示隐藏项
ring-bar-eye-off = 不显示隐藏项
# Said by the screen reader after the name of a hidden tool in the bar's tools list.
ring-bar-hidden-said = 已隐藏

# Tip and screen reader name of the bar button with a star and a list, which opens the list of every favourite; also the list's name.
ring-bar-favourites = 收藏
# Tip of the button at the head of a favourite's menu with the bar: keep it on the bar as an icon, or take it off (it stays a favourite).
ring-bar-keep = 留在栏上
ring-bar-take-off = 从栏上移除
# Said by the screen reader after the name of a favourite kept on the bar, in the favourites list.
ring-bar-kept-said = 在栏上
# Red line above the bar when a tool was hidden or put back but the choice could not be saved, so the strip is as it was.
ring-bar-tools-not-kept = 未保存。任务栏保持原样。

# Choice on the menu of a tray icon the bar does not show: put it back on the bar.
ring-bar-add = 取消隐藏

# Said by the screen reader after a window's title on the bar, parted by commas: the window is in front, put away, or asking to be looked at.
ring-bar-window-front = 在最前面

ring-bar-window-minimised = 已最小化

ring-bar-window-attention = 需要注意

# Tip of the button at the end of the bar's windows when they do not all fit; it opens the rest.
ring-bar-more-windows =
    { $count ->
       *[other] 还有 { $count } 个窗口
    }

# Screen reader name of the clock on the bar: the time, then the date.
ring-bar-clock = { $time }，{ $date }

# Screen reader name of the bar's menu of apps.
ring-bar-menu = 应用

# Tip of the app menu button that starts the app on the second graphics card; shown only on a computer with two.
ring-other-gpu = 使用另一块显卡
ring-layout = 布局：{ $name }
