## What an app can be allowed to do. Each permission has a name (said after
## "asks for", as in "Weather asks for the internet and sound"), a title, and
## for some a warning.

access-network-name = 互联网
access-sound-name = 声音
access-microphone-name = 麦克风
access-camera-name = 摄像头
access-sound-and-microphone-name = 声音和麦克风
access-files-name = 文档、下载、图片、音乐、视频和桌面文件夹

access-home-name = 主文件夹中的所有内容，包括隐藏的设置文件
access-devices-name = 摄像头和其他接入的设备
access-bluetooth-name = 耳机等蓝牙设备
access-notifications-name = 通知
access-background-name = 登录时启动
access-screen-name = 屏幕截图、复制的内容，以及像键盘一样输入
access-x11-name = 用较旧的方式绘制窗口，这样它就能监视其他旧程序以及在其中输入的内容
access-computer-name = 在隔离环境之外运行，可使用账户能访问的一切
access-control-name = 控制键盘、鼠标和剪贴板
access-capture-name = 与另一台电脑共享鼠标和键盘
access-copied-name = 复制的文件
access-summon-name = 在全屏窗口上方打开圆环，如同按下了快捷键
# Shown instead of access-summon-name when the desktop has the bar.
access-summon-name-bar = 在全屏窗口上方打开任务栏菜单，如同按下了快捷键
access-listen-name = 被本地网络中的其他电脑访问
access-home-network-name = 仅限本地网络中的设备
access-usb-devices-name = 扫描仪和 USB 设备
access-expand-name = 在输入时展开简短代码
access-accessibility-name = 朗读每个窗口的内容
access-float-name = 在屏幕上、窗口上方保留一个按钮
access-type-name = 按下它的按钮或快捷键后，把它的文字输入到正在使用的窗口并复制
access-selection-name = 仅在按下它的快捷键或按钮后，读取一次高亮选中的文字
access-unnamed-name = 某些未命名的内容
access-flathub-everything-name = Flatpak 能允许的一切
access-flathub-everything-warning = 获得 Flatpak 能允许的一切后，它可以读取、更改和删除此账户中的所有内容，并更改其他应用被允许做什么。这与没有沙盒不是一回事。
access-sandbox-off-name = 在关闭沙盒的情况下打开
access-sandbox-off-warning = 沙盒关闭后，它可以读取、更改和删除此账户中的所有内容，并更改其他应用被允许做什么。此时它的设置保存在主文件夹中，而不是它的沙盒中。

access-control-warning = 像坐在键盘前的人一样输入、点击并读取复制的内容。仅对可信的插件允许。
# Said under control in the permission window for a plugin with a part that runs from login.
# SAFETY: needs a human review before it ships
access-control-background = 它的后台部分可以随时移动鼠标和输入文字。
access-capture-warning = 指针在另一台电脑上时，所有输入和点击都会发送给该插件。仅对可信的插件允许。
access-copied-warning = 在允许期间，只读取所复制的文件，其他一概不读取。仅对可信的插件允许。
access-summon-warning = 无需按任何键，即可将接收所有输入内容的圆环置于游戏或影片之上。仅对可信的插件允许。
# Shown instead of access-summon-warning when the desktop has the bar.
access-summon-warning-bar = 无需按任何键，即可将接收所有输入内容的任务栏菜单置于游戏或影片之上。仅对可信的插件允许。
access-home-network-warning = 与本地网络中的每台设备（包括路由器）通信，但不与互联网通信。仅对可信的插件允许。
access-usb-devices-warning = 使用启动时已接入的扫描仪和图像设备，不使用其他 USB 设备。仅对可信的插件允许。
access-expand-warning = Trindle 会留意输入内容中是否有该插件的代码，并在原处输入对应的文字。插件看不到输入的内容。仅对可信的插件允许。
access-accessibility-warning = 读取屏幕上的所有内容。和任何屏幕阅读器一样，也会在其他窗口中按按钮和输入文字，尽管自身没有键盘或鼠标。仅对可信的插件允许。
# SAFETY: needs a human review before it ships
access-type-warning = 按下其按钮或快捷键后的十分钟内，向正在使用的窗口输入内容，并替换已复制的内容。不会看到输入或复制的内容。仅对可信的插件允许。
# SAFETY: needs a human review before it ships
access-selection-warning = 每按一次其按钮或快捷键，在五秒内读取一次任意窗口中高亮选中的文字，其中可能包含私密内容。无法更改这些文字。仅对可信的插件允许。

## Titles (for a tooltip) and the line under a switch, which says what switching it off means.
access-network-title = 互联网
access-sound-title = 播放声音
access-microphone-title = 麦克风
access-camera-title = 摄像头
access-sound-and-microphone-title = 播放声音并使用麦克风
access-files-title = 文档、下载、图片、音乐、视频和桌面文件夹
access-home-title = 主文件夹中的所有内容，包括隐藏的设置文件
access-devices-title = 摄像头和其他设备
access-bluetooth-title = 蓝牙设备
access-notifications-title = 显示通知
access-background-title = 登录时启动
access-screen-title = 截取屏幕、读取复制的内容，并像键盘一样输入
access-x11-title = 用较旧的方式绘制窗口，这样它就能监视其他旧程序以及在其中输入的内容
access-computer-title = 在隔离环境之外运行，可使用账户能访问的一切
access-sandbox-off-title = 在关闭沙盒的情况下打开
access-flathub-everything-title = Flatpak 能允许的一切
access-control-title = 控制键盘、鼠标和剪贴板
access-capture-title = 共享鼠标和键盘
access-copied-title = 读取复制的文件
access-summon-title = 在全屏窗口上方打开圆环，如同按下了快捷键
# Shown instead of access-summon-title when the desktop has the bar.
access-summon-title-bar = 在全屏窗口上方打开任务栏菜单，如同按下了快捷键
access-listen-title = 可被本地网络访问
access-home-network-title = 访问本地网络
access-usb-devices-title = 使用扫描仪和 USB 设备
access-expand-title = 展开简短代码
access-accessibility-title = 朗读窗口内容
# SAFETY: needs a human review before it ships
access-float-title = 在屏幕上保留按钮
# SAFETY: needs a human review before it ships
access-type-title = 向正在使用的窗口输入文字并复制
# SAFETY: needs a human review before it ships
access-selection-title = 读取高亮选中的文字
access-unnamed-title = 未命名的权限

## The few words on a plugin's row of the Permissions page.
access-note-acts-as-you = 像坐在键盘前的人一样操作
access-note-home-network = 连接本地网络中的每台设备
access-note-usb-devices = 使用扫描仪和图像设备
access-note-expand = 在窗口中输入文字
access-note-sandbox-off = 沙盒已关闭
access-note-flathub-everything = Flatpak 能允许的一切
access-note-selection = 读取高亮选中的文字
access-note-accessibility = 读取屏幕上的所有内容

access-listen-detail = { $ports }，仅限本地网络中的电脑访问。同时需要允许访问互联网。

## A request that is unusual for the kind of app that makes it.
access-unusual = 对{ $kind }来说不寻常。仅在应用来源可信时允许。
access-kind-terminal = 终端
access-kind-calculator = 计算器
access-kind-photo = 照片应用
access-kind-text-editor = 文本编辑器
access-kind-browser = 网页浏览器
access-kind-office = 办公应用
access-kind-graphics = 图形应用
access-kind-game = 游戏
access-kind-sound-video = 音频和视频应用
access-kind-programming = 编程工具
access-kind-utility = 实用工具
access-kind-other = 此类应用
