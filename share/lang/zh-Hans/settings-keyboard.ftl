
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = 键盘和鼠标

# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = 键盘 布局 语言 输入 大写锁定 屏幕键盘 按钮 圆环 鼠标 触摸板 指针 速度 轻点 点击 滚动 滚轮 慢 快 自然 左手 插件 快捷键 重映射 更改 交换 ctrl escape super alt mac 侧键 程序创建 keyd layout language typing caps lock on-screen keyboard button ring mouse touchpad trackpad pointer speed tap click scroll wheel natural left handed plugin shortcut remap swap side buttons

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = 当前输入布局：{ $layout }。

# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = 按 Alt 和 Shift 切换到 { $layout }。

# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Caps Lock 不起作用。

# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Caps Lock 当作 { $key } 使用。

# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = 另一个 Ctrl

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace

# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = 键盘布局列表缺失。

# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = 键盘

# Heading of the line in that card.
settings-keyboard-no-list-heading = 无法使用键盘布局列表

# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = 请用以下命令安装：sudo apt install xkb-data

# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
       *[other] 已更改 { $n } 个按键和按钮。
    }

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = 布局

# Heading of the layout line, and the name of its list.
settings-keyboard-layout = 布局

# Heading of the variant line, and the name of its list.
settings-keyboard-variant = 变体

# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = 标准

# First choice in the list of second layouts: no second layout.
settings-keyboard-none = 无

# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = 切换到

# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = 正在使用

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Caps Lock

# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = 另一个 Ctrl

# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape

# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace

# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = 无

# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Caps Lock 键

# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = 圆环中的键盘按钮
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = 任务栏中的键盘按钮

# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = 其他按键

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = 程序无法更改。

# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = 请按下要更改的按键或鼠标按钮。

# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = 未按下任何键，因此未添加任何内容。

# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = 输入要改用的按键，例如 Escape 或 Ctrl+C，或输入 Nothing。

# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle 无法判断是哪个键。请改为从列表中选择该键。

# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = 所有键盘和鼠标

# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = 已被下方的更改覆盖

# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = 在以下设备上更改 { $key }

# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = 将 { $key } 改为

# Name of the bin button that takes a change away.
settings-keyboard-take-away = 移除更改

# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = 第 { $n } 行已被忽略：{ $why }

# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = 无法读取已更改的按键

# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = 在 Trindle 能读取更改之前，按键照常工作。{ $why }

# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = 按键或按钮

# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = 按下按键或按钮

# Heading of the line for changing a key or button.
settings-keyboard-keys-add = 更改按键

# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = { $key } 已更改过。

# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = 按键和按钮

# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = 任何按键或鼠标按钮都可以改作他用。可以变成另一个按键或按钮、同时按下的组合键（如 Ctrl+C），或依次按下的一串键（如 H、I）。也可以不起作用，或者轻点和按住时作用不同，例如轻点为 Escape，按住为 Ctrl。从登录界面起在所有地方生效。按 Ctrl、Alt 加一个 F 键始终可以打开文本控制台，在其中输入 trindle-settings --keys default 即可恢复所有按键。

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = 交换 Ctrl 和 Caps Lock

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Caps Lock：轻点为 Escape，按住为 Ctrl

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = 交换 Escape 和 Caps Lock

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = 交换 Alt 和 Super（与 Mac 键盘一致）

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = 鼠标侧键用于复制和粘贴

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
# SAFETY: needs a human review before it ships
settings-keyboard-made-switch = 信任 { $name }

# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = 目前没有

# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = 程序创建的设备

# Words behind the i of that card.
settings-keyboard-made-about = 按键重映射工具和游戏启动器可以创建自己的键盘或鼠标。它们的按键和点击可以输入和玩游戏，但不能按受保护的按钮（如“关机”或“允许”），也不能回答需由电脑前的人回答的提问。打开其中一项，即可让它也能按受保护的按钮。需要密码或手机确认的提问，仍然只接受电脑自身的键盘、鼠标或触摸板（有线或蓝牙）。

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = 手柄 { $vendor }:{ $product }

# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $title } 上的“{ $name }”

# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = { $title } 的操作

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = 交换 A 和 B

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = 交换 X 和 Y

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = 反转右摇杆

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = 插件快捷键

# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } 未被使用：{ $why }

# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = { $label } 的按键

# Title of the mouse card.
settings-keyboard-mouse-title = 鼠标

# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = 指针速度

# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = 滚动速度

# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = 自然滚动

# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = 左手模式

# Heading and switch name for the clicking helper.
settings-keyboard-clicker = 点击辅助

# Title of the touchpad card.
settings-keyboard-touchpad-title = 触摸板

# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = 轻点即点击
settings-keyboard-tap-drag = 轻点后拖动

# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = 打字时关闭

# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = 较慢

# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = 正常

# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = 较快

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = USB 端口

# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle 也无法撤销这项更改：{ $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = 减号
settings-keyboard-key-equals = 等号
settings-keyboard-key-backspace = Backspace
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = 左方括号
settings-keyboard-key-right-bracket = 右方括号
settings-keyboard-key-enter = Enter
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = 分号
settings-keyboard-key-apostrophe = 撇号
settings-keyboard-key-grave = 重音符
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = 反斜杠
settings-keyboard-key-comma = 逗号
settings-keyboard-key-full-stop = 句点
settings-keyboard-key-slash = 斜杠
settings-keyboard-key-right-shift = 右 Shift
settings-keyboard-key-keypad-star = 小键盘星号
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = 空格
settings-keyboard-key-caps-lock = Caps Lock
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Scroll Lock
settings-keyboard-key-keypad-minus = 小键盘减号
settings-keyboard-key-keypad-plus = 小键盘加号
settings-keyboard-key-keypad-full-stop = 小键盘句点
settings-keyboard-key-extra-backslash = 额外反斜杠
settings-keyboard-key-keypad-enter = 小键盘 Enter
settings-keyboard-key-right-ctrl = 右 Ctrl
settings-keyboard-key-keypad-slash = 小键盘斜杠
settings-keyboard-key-print-screen = Print Screen
settings-keyboard-key-right-alt = 右 Alt
settings-keyboard-key-home = Home
settings-keyboard-key-up = 上箭头
settings-keyboard-key-page-up = Page Up
settings-keyboard-key-left = 左箭头
settings-keyboard-key-right = 右箭头
settings-keyboard-key-end = End
settings-keyboard-key-down = 下箭头
settings-keyboard-key-page-down = Page Down
settings-keyboard-key-insert = Insert
settings-keyboard-key-delete = Delete
settings-keyboard-key-mute = 静音
settings-keyboard-key-volume-down = 音量减
settings-keyboard-key-volume-up = 音量加
settings-keyboard-key-power = 电源
settings-keyboard-key-keypad-equals = 小键盘等号
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = 右 Super
settings-keyboard-key-menu = 菜单
settings-keyboard-key-stop = 停止
settings-keyboard-key-undo = 撤销
settings-keyboard-key-copy = 复制
settings-keyboard-key-paste = 粘贴
settings-keyboard-key-find = 查找
settings-keyboard-key-cut = 剪切
settings-keyboard-key-help = 帮助
settings-keyboard-key-calculator = 计算器
settings-keyboard-key-sleep = 睡眠
settings-keyboard-key-mail = 邮件
settings-keyboard-key-back = 后退
settings-keyboard-key-forward = 前进
settings-keyboard-key-next-track = 下一曲
settings-keyboard-key-play-pause = 播放或暂停
settings-keyboard-key-previous-track = 上一曲
settings-keyboard-key-stop-playing = 停止播放
settings-keyboard-key-home-page = 主页
settings-keyboard-key-brightness-down = 亮度减
settings-keyboard-key-brightness-up = 亮度加
settings-keyboard-key-left-click = 左键单击
settings-keyboard-key-right-click = 右键单击
settings-keyboard-key-middle-click = 中键单击
settings-keyboard-key-back-button = 后退按钮
settings-keyboard-key-forward-button = 前进按钮
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = 小键盘 { $digit }
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = 按钮 { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = 按键 { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = 轻点为 { $tap }，按住为 { $hold }
# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = 截图、报告和快捷键

# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = 截图

# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = 显示快捷键

# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = 立即截图

# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = 立即显示列表

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = 重启桌面

# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = 重启圆环和辅助程序
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = 重启任务栏和辅助程序

# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = 全部重启

# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = { $label }的按键

# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = 立即重启，保留已打开的窗口

# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = 先询问，然后全部重启

# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = 已重启

# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = { $keys } 已被另一个快捷键使用。

# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = 无法保存。{ $why }

# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = 报告问题或提供反馈

# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = 立即报告问题或提供反馈

# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = 无法读取已更改的按键，因此无法保存更改。未做任何更改。
