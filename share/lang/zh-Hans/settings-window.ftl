# machine translated (Simplified Chinese), not yet reviewed by a person.

# Title of the Settings window, spoken by a screen reader and shown in the window list.
settings-window-title = 设置

# Typing box at the top of the Settings side bar; it filters the pages.
settings-window-search = 搜索设置

# Small grey heading over the side bar's first group of pages: how it looks and sounds.
settings-window-group-personal = 个人

# Small grey heading over the side bar's group of pages for the computer's parts.
settings-window-group-devices = 设备

# Small grey heading over the side bar's group of pages for networks.
settings-window-group-network = 网络

# Small grey heading over the side bar's group of pages for the system.
settings-window-group-system = 系统

# Small grey heading over the side bar's last group of pages: about Trindle, thanks and help.
settings-window-group-about = 关于

# Small grey heading over pages a search finds that are in the Apps program.
settings-window-in-apps = 在“应用”中

# Small grey heading over the row a search finds that opens the Folders program's settings.
settings-window-in-folders = 在 Folders 中

# The side bar row that opens the Folders program at its own settings.
settings-window-in-folders-name = Folders 自己的设置

# Words the Settings search matches the Folders settings row by, in lower case, separated by spaces.
settings-window-in-folders-keywords =
    文件夹 文件 文件管理器 起始窗格 主文件夹 最近 驱动器 u盘 优盘 sd卡 插入 打开 弹出 列表 扩展名 名称 勾选框 复选框 选择 行 紧凑 正常 宽松

# The side bar row, found by a search, that opens Apps at the Flatpak switch.
settings-window-flatpak-name = Flatpak

# Words the Settings search matches the Flatpak row by, in lower case, separated by spaces.
settings-window-flatpak-keywords = flathub 应用 软件 来源 安装 移除 开关 开 关 steam

# Quiet line in the side bar when a search finds no page.
settings-window-no-page = 没有匹配的页面。请试试更短的词，或到“帮助”中查找。

# Printed in a terminal by trindle-settings --themes for a theme that cannot be used; id is its short name, name its full name, why the reason.
settings-window-theme-refused = {"  "}{ $id }  { $name }（无法使用：{ $why }）

# Printed in a terminal when trindle-settings --theme is given no theme name.
settings-window-theme-name = 请输入主题名称，例如：trindle-settings --theme default

# Printed in a terminal after trindle-settings --theme worked; theme is the theme's name.
settings-window-theme-now = 当前主题为 { $theme }。

# The name printed for the built-in theme in the line above.
settings-window-theme-own = Trindle 自带

# Printed in a terminal when the theme could not be chosen; error says why and ends with a full stop.
settings-window-themes-list = { $error } 运行 trindle-settings --themes 可查看列表。

# Printed in a terminal when trindle-settings --keys is not given the word default.
settings-window-keys-how = 要把所有按键和按钮恢复正常，请运行：trindle-settings --keys default

# Printed in a terminal after every key and button was put back.
settings-window-keys-back = 所有按键和按钮已恢复正常。

# Printed in a terminal when the keys could not be put back; error says why.
settings-window-keys-failed = Trindle 无法恢复按键：{ $error }
