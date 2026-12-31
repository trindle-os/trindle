
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Under the app's name: its one line, with the maker left out because the app has none to show.
store-app-line-said = { $said }

# Under the app's name when only the maker is known.
store-app-line-by = 开发者：{ $by }

# Under the app's name: its one line, then who made it.
store-app-line-both = { $said }，开发者：{ $by }

# The state beside the dot while the app is being taken off.
store-app-state-removing = 正在移除

# The state beside the dot while the app is being fetched.
store-app-state-downloading = 正在下载

# The state beside the dot while Flatpak is putting the fetched app in.
store-app-state-putting-in = 正在安装

# The state beside the dot while the app's own update goes in.
store-app-state-updating = 正在更新

# The state beside the dot for an installed app whose updates are held back and whose version is not known.
store-app-state-held = 已安装，已暂缓更新

# The state beside the dot for an installed app whose updates are held back.
store-app-state-held-version = 已安装，已暂缓更新，停留在版本 { $version }

# The state beside the dot for an installed app with an update waiting; the end says what waits.
store-app-state-waiting = 已安装，{ $waits }

# The same, with the installed version.
store-app-state-waiting-version = 已安装，版本 { $version }，{ $waits }

# The state beside the dot for an installed app that is up to date.
store-app-state-current = 已安装，已是最新

# The same, with the installed version.
store-app-state-current-version = 已安装，版本 { $version }，已是最新

# The state beside the dot for an app that is not installed and whose size is not known.
store-app-state-absent = 未安装

# The same, with the size of the download.
store-app-state-absent-size = 未安装，需下载 { $size }

# Word beside the spinner while the app is being taken off.
store-app-busy-removing = 正在移除

# Word beside the spinner while the app is being put in.
store-app-busy-installing = 正在安装

# Tip and spoken name of the round button that gives up a download.
# SAFETY: needs a human review before it ships
store-app-stop = 停止

# Tip and spoken name of the round button that takes the app off.
# SAFETY: needs a human review before it ships
store-app-remove = 卸载

# Round button beside Update or Release that opens the app.
store-app-open-round = 打开

# Main button that releases an app whose updates are held back.
store-app-release = 允许更新

# Main button that updates the app.
store-app-update = 更新

# Main button that opens the app.
store-app-open = 打开

# Main button that installs the app.
store-app-install = 安装

# Button that opens the app's website.
store-app-website = 网站

# In the picture frame when the app has no pictures.
store-app-no-pictures = 没有图片

# In the picture frame when the picture could not be fetched.
store-app-picture-missed = Trindle 无法获取图片。

# In the picture frame while the picture is being fetched.
store-app-picture-fetching = 正在获取图片…

# In the picture frame when the computer has no internet.
store-app-picture-offline = 连接互联网后才能查看图片。

# Between the picture buttons: which picture, when it has no caption.
store-app-picture-of = 第 { $at } 张，共 { $n } 张

# Between the picture buttons: which picture, then its caption.
store-app-picture-of-caption = 第 { $at } 张，共 { $n } 张：{ $caption }

# Tip of the round button that shows the picture before.
store-app-picture-earlier = 上一张图片

# Tip of the round button that shows the picture after.
store-app-picture-later = 下一张图片

# Licence shown in Facts for an app that is not open source.
store-app-proprietary = 专有软件

# Name of the Facts card.
store-app-facts = 详情

# Facts line: the size of the download.
store-app-fact-download = 下载大小

# Facts line: where the app comes from.
store-app-fact-source = 来源

# Facts line: the version.
store-app-fact-version = 版本

# Facts line: the licence of an open source app.
store-app-fact-licence = 许可证

# Facts line: the licence of an app that is not open source.
store-app-fact-licence-closed = 许可证，非开源

# Facts line: who made the app.
store-app-fact-made-by = 开发者

# Under the stars: how many people rated the app.
store-app-rating-from = { $stars }  来自 { $n ->
       *[other] { $count } 个评分
    }

# Under the stars when nobody has rated the app.
store-app-rating-none = 还没有评分

# Under the stars when ratings cannot be fetched.
store-app-rating-none-offline = 没有可显示的评分

# Under the stars while the ratings are being fetched.
store-app-rating-looking = 正在查找评分…

# Last line of the Rating card: where the ratings come from.
store-app-rating-source = 来自 GNOME 的开放评价服务

# Last line of the Rating card when there is no internet.
store-app-rating-offline = 电脑没有连接互联网

# Name of the Rating card.
store-app-rating = 评分

# Text of the About card when the app says nothing of itself.
store-app-no-description = 没有介绍

# Name of the About card.
store-app-about = 关于

# Heading of a review that has no title.
store-app-review-no-title = 无标题

# Under What people say when nobody has written.
store-app-people-none = 还没有评价

# Under What people say when there is no internet.
store-app-people-offline = 连接互联网后才能阅读评价。

# Under What people say while reviews are being fetched.
store-app-people-looking = 正在加载评价…

# Name of the card of reviews.
store-app-people = 评价
# Name of a star row in the ratings bars, such as 5 ★. { $n } is the number of stars.
store-app-stars = { $n } ★
# Under a review: who wrote it and when. { $who } is the name, { $when } the date.
store-review-by-when = { $who }，{ $when }

# Facts line: when the app's project was made.
store-app-fact-created = 创建于

