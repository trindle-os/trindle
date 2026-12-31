
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the Settings page about displays, in the list and as its heading.
settings-display-title = 显示器

# Words a person might type into the Settings search to find the display page; separate them with spaces.
settings-display-keywords = 屏幕 显示器 分辨率 大小 缩放 放大 缩小 旋转 刷新率 夜间模式 暖色 蓝光 晚上 眼睛 screen monitor resolution size scale zoom bigger smaller rotate refresh night light warm blue light evening eyes

# Introduction under the heading of the display page, and the words behind the page i.
settings-display-help = 更改会立即生效。如果屏幕显示异常，无需操作：15 秒后会自动恢复，除非按下“保留”。

# Question along the bottom of the page while a change of displays waits to be kept.
settings-display-foot-keep = 保留该布局？

# Sentence at the top of the page while the displays are being found.
settings-display-looking = 正在检查显示器…

# Sentence at the top of the page when no display was found.
settings-display-none-found = 找不到显示器。

# First half of the sentence at the top of the page: no display is in use.
settings-display-used-none = 没有正在使用的显示器

# First half of the sentence at the top of the page: one display is in use.
settings-display-used-one = 正在使用一台显示器

# First half of the sentence at the top of the page; { $n } is how many displays are in use.
settings-display-used-many =
    { $n ->
       *[other] 正在使用 { $n } 台显示器
    }

# Second half of the sentence at the top of the page: night light is off.
settings-display-warm-off = 夜间模式已关闭

# Second half of the sentence at the top of the page; { $from } and { $to } are times.
settings-display-warm-times = 夜间模式会在 { $from } 到 { $to } 之间让屏幕变暖

# Second half of the sentence at the top of the page: night light follows the sun.
settings-display-warm-sun = 夜间模式会在日落到日出之间让屏幕变暖

# Sentence at the top of the page; { $used } says how many displays are in use and { $warm } what night light does.
settings-display-sum-up = { $used }；{ $warm }。

# Choice in the list of rotations: not rotated.
settings-display-turn-normal = 正常

# Choice in the list of rotations: turned a quarter to the right.
settings-display-turn-right = 向右旋转

# Choice in the list of rotations: turned a quarter to the left.
settings-display-turn-left = 向左旋转

# Choice in the list of rotations: turned upside down.
settings-display-turn-upside = 上下颠倒

# Choice in the list of where a display sits: to the right of the other.
settings-display-place-right = 在其右侧

# Choice in the list of where a display sits: to the left of the other.
settings-display-place-left = 在其左侧

# Choice in the list of where a display sits: above the other.
settings-display-place-above = 在其上方

# Choice in the list of where a display sits: below the other.
settings-display-place-below = 在其下方

# A screen resolution; { $width } and { $height } are the dots across and down.
settings-display-mode = { $width } x { $height }

# A screen resolution with its refresh rate; { $width } and { $height } are the dots across and down and { $hz } the times a second.
settings-display-mode-hz = { $width } x { $height }，{ $hz } Hz

# Choice in the list of resolutions that is the screen's own; { $mode } is the resolution.
settings-display-recommended = { $mode }  （推荐）

# A refresh rate; { $hz } is the times a second.
settings-display-hz = { $hz } Hz

# Choice in the list of sizes that is the standard one; { $percent } is the percent.
settings-display-size-standard = { $percent }%  （标准）

# Name of the list of resolutions; { $display } is the display.
settings-display-resolution-of = { $display }的分辨率

# Name of the list of sizes; { $display } is the display.
settings-display-size-on = { $display }上的大小

# Name of the list of rotations; { $display } is the display.
settings-display-rotation-of = { $display }的旋转

# Heading of the resolution line.
settings-display-resolution = 分辨率

# Heading of the size line.
settings-display-size = 大小

# Heading of the rotation line.
settings-display-rotation = 旋转

# Heading of the line, and name of its switch, that turns a display on or off.
settings-display-use = 使用显示器

# Small words under that line for the only display in use.
settings-display-use-only = 唯一在用的显示器无法关闭。

# Name of the list of where a display sits, and heading of its line when there are more than two displays; { $display } is the display.
settings-display-place-name = 放置{ $display }

# Heading of the line for placing the second display, when there are only two.
settings-display-place-it = 位置

# Small words under a display's placing line; { $display } is the display and { $other } the one it is placed beside.
settings-display-relative = { $display }相对于{ $other }

# Title of the card about where displays sit.
settings-display-arrangement-title = 排列

# Small words on that card while fewer than two displays are in use.
settings-display-arrangement-waits = 放置显示器需要两台显示器。

# Red words when the desktop refused a change of displays and gave no reason.
settings-display-refused = 无法更改显示器。请重试。

# Said aloud after the displays changed; { $seconds } is how long until they go back.
settings-display-aloud-changed =
    { $seconds ->
       *[other] 显示器已更改。除非按下“保留”，否则将在 { $seconds } 秒后恢复。
    }

# Red words when a change of displays could not be undone; { $why } is the desktop's reason.
settings-display-not-undone = 无法撤销更改。{ $why }

# Red words when the arrangement could not be kept for the next login.
settings-display-not-kept = 该布局已生效，但无法保存到下次登录。请重试。

# Heading of the line under the picture of the displays when the desktop refused a change.
settings-display-nothing-changed = 未做任何更改

# Small words under that line.
settings-display-refused-change = 无法更改显示器。请重试。

# Title of the night light card.
settings-display-night-title = 夜间模式

# Heading of the night light line, and name of its switch.
settings-display-night = 夜间模式

# Small words under the When line; { $zone } is the time zone.
settings-display-when-zone = { $zone }的日落和日出。

# Small words under the When line when the time zone gives no place.
settings-display-when-no-place = Trindle 不知道日落时间，所以使用设定的时间。

# Choice in the When list: from sunset to sunrise.
settings-display-when-sun = 日落到日出

# Choice in the When list: between times the person sets.
settings-display-when-times = 设定时间

# Heading of the When line, and name of its list.
settings-display-when = 时间安排

# Heading of the line, and name of its list, for the time night light starts.
settings-display-from = 从

# Heading of the line, and name of its list, for the time night light ends.
settings-display-to = 到

# Heading of the warmth line, and name of its slider.
settings-display-warmth = 暖度

# Small word under the left end of the warmth slider.
settings-display-little = 稍暖

# Small word under the right end of the warmth slider.
settings-display-very = 很暖

# Spoken description of the strip of colours night light runs through.
settings-display-strip = 从稍暖到很暖

# Spoken description of the picture of the displays when none is in use.
settings-display-no-display-tip = 没有正在使用的显示器

# Spoken description of the picture of the displays when one is in use; { $name } is its name and { $res } its resolution.
settings-display-one-display-tip = { $name }，{ $res }

# Spoken description of the picture of the displays when several are in use; { $n } is how many.
settings-display-many-displays-tip =
    { $n ->
       *[other] { $n } 台显示器，按当前排列
    }

# Word drawn in the picture of the displays when none is in use.
settings-display-no-display = 无显示器

# Name of the large picture of the displays.
settings-display-your-displays = 显示器

# Small words under Nothing to show on when the desktop listed no displays.
settings-display-listed-none = Trindle 没有找到任何显示器。

# Title of the card shown when no display was found.
settings-display-none-title = 未找到显示器

# Heading of the line in that card.
settings-display-none-heading = 没有找到显示器

# Title of the card about the graphics card.
settings-display-graphics-title = 显卡

# Words behind the i of that card.
settings-display-graphics-about = NVIDIA 显卡使用开源驱动。它能正常工作，但大约 2022 年及以后的显卡会感觉较慢，因为开源驱动无法提高显卡的速度。可以改为安装 NVIDIA 自己的驱动。

# Heading of the line about an NVIDIA card on the open driver.
settings-display-nvidia = NVIDIA 开源驱动

# Words of the link that opens help about the NVIDIA driver.
settings-display-nvidia-help = 驱动帮助

# Choice in the list of where a display sits: on top of the other, both showing the same picture.
settings-display-place-same = 两块屏幕显示相同内容

# Title of the card, with more than one screen, that chooses where apps open.
settings-display-main-title = 主屏幕

# Name of the list of screens apps open on.
settings-display-main = 应用所在屏幕

# Last choice in that list: apps open on the screen the pointer is on.
settings-display-main-pointer = 指针所在的屏幕

# Title of the card that lists touch screens and pen devices.
settings-display-touch-title = 触摸和手写笔

# First choice in a touch or pen device's list: the computer picks the screen.
settings-display-touch-auto = 自动

# Name of the switch, on a tablet, that turns the picture when the tablet is turned. Off keeps the screen as it is.
settings-display-auto-turn = 自动旋转

# Title of the card with the switch for the brightness keys on external screens.
settings-display-ddc-title = 亮度键

# Name of the switch that lets the brightness keys change external screens as well.
settings-display-ddc = 外接屏幕
