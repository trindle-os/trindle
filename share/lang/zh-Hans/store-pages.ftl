
# machine translated (Simplified Chinese), not yet reviewed by a person.

# How many apps there are, as part of a line under a page title.
store-grid-apps-count =
    { $n ->
       *[other] { $count } 个应用
    }

# How many updates wait, as part of the line under the front page's title.
store-grid-updates-waiting =
    { $n ->
       *[other] 有 { $count } 个更新等待安装
    }

# Line under the title of the front page; says how many apps there are and what waits.
store-grid-home-line = Flathub 上有 { $apps } 可供选择；{ $more }。

# Part of the front page's line when nothing waits to be updated.
store-grid-home-uptodate = 一切都是最新的


# Line under the title of a search that found nothing.
store-grid-none-found = 没有与“{ $text }”匹配的应用

# Line under the title of an empty page of apps.
store-grid-none-here = 列表中还没有应用

# Under a page of apps: how many are shown of how many there are.
store-grid-showing = 显示 { $shown } 个，共 { $apps } 个

# Link under a page of apps that shows more of them.
store-grid-show-more = 再显示 { $next } 个

# Under the title of the page that waits for Flathub's list of apps.
store-wait-fetching = 正在从 Flathub 获取应用列表。第一次需要一分钟左右。

# Under the title of the waiting page when Flathub could not be reached though the computer is online.
store-wait-no-reach = “应用”无法连接到 Flathub。

# Under the title of the waiting page when the computer is not connected.
store-wait-offline = 未连接互联网。连接后会重新获取列表。

# Main button of the waiting page that tries again to fetch Flathub's list.
store-wait-try-again = 重试

# Name of the way back from an app's page that was opened from the results of a search.
store-back-results = 结果

# Red words under the search box when no web browser opens a link.
store-no-browser = 没有可以打开 { $url } 的网页浏览器。请先在“应用”中安装一个。

# Said in the card or under the title while the lists are being read.
store-looking = 正在查找……

# Said under an app's row when it was taken off, and the word on its dial.
# SAFETY: needs a human review before it ships
store-done-removed = 已删除

# The word on an app's dial when installing or removing did not work.
store-done-not = 失败

# The word on an app's dial when it was installed.
store-done-installed = 已安装

# Red words under an app when Flatpak gave no reason it would not work.
store-flatpak-refused = Flatpak 操作失败。

# Tab of the Installed page that shows everything.
store-tab-all = 全部

# Tab of the Installed page that shows apps from Flatpak files.
store-tab-flatpak-files = Flatpak 文件

# Tab of the Installed page that shows AppImages.
store-tab-appimages = AppImage

# Tab of the Installed page that shows programs from .deb files.
store-tab-deb-files = Deb 文件

# Tab of the Installed page that shows plugins.
store-tab-plugins = 插件

# Line under the title of the Installed page when nothing is installed.
store-installed-nothing = 还没有安装任何内容。在“发现”中查找应用。

# Line under the title of the Installed page when only plugins are installed.
store-installed-only-plugins =
    { $n ->
       *[other] 已安装 { $n } 个插件
    }

# Start of the Installed page's line when programs are installed.
store-installed-programs =
    { $n ->
       *[other] 已安装 { $n } 个程序
    }

# Start of the Installed page's line when plugins are installed with other things.
store-installed-things = 已安装 { $n } 项内容

# Installed line when every program is from Flathub.
store-installed-all-flathub =
    { $n ->
       *[other] { $start }，全部来自 Flathub
    }

# Installed line when every program is from a Flatpak file.
store-installed-all-files =
    { $n ->
       *[other] { $start }，全部来自 Flatpak 文件
    }

# Installed line when every program is an AppImage.
store-installed-all-appimages =
    { $n ->
       *[other] { $start }，全部是 AppImage
    }

# Installed line when every program is from a .deb file.
store-installed-all-debs =
    { $n ->
       *[other] { $start }，全部来自 .deb 文件
    }

# Installed line when programs come from several places; the places are listed after the comma.
store-installed-mixed-list = { $start }，{ $parts }

# Installed line when plugins or .deb programs are among the apps; the kinds are listed after the colon.
store-installed-mixed-kinds = { $start }：{ $parts }

# Part of the Installed line: how many apps are from Flathub.
store-installed-part-flathub = { $n } 个来自 Flathub

# Part of the Installed line: how many apps are from Flatpak files.
store-installed-part-files =
    { $n ->
       *[other] { $n } 个来自 Flatpak 文件
    }

# Part of the Installed line: how many AppImages there are.
store-installed-part-appimages =
    { $n ->
       *[other] { $n } 个 AppImage
    }

# Part of the Installed line: how many apps there are.
store-installed-part-apps =
    { $n ->
       *[other] { $n } 个应用
    }

# Part of the Installed line: how many programs are from .deb files.
store-installed-part-debs =
    { $n ->
       *[other] { $n } 个来自 .deb 文件
    }

# Part of the Installed line: how many plugins there are.
store-installed-part-plugins =
    { $n ->
       *[other] { $n } 个插件
    }

# The whole Installed line: what is installed, then how up to date it is.
store-installed-line = { $said }。{ $state }

# End of the Installed line when the one thing installed is up to date.
store-installed-state-one = 它是最新的。

# End of the Installed line when everything is up to date.
store-installed-state-all = 全部都是最新的。

# End of the Installed line when some have updates waiting.
store-installed-state-waiting =
    { $n ->
       *[other] 有 { $n } 个更新在等待安装。
    }

# Line under the Installed title when the list is narrowed by a search, for programs.
store-installed-match-programs = 共 { $total } 个程序，其中 { $shown } 个与“{ $find }”匹配。

# The same when plugins are among the things.
store-installed-match-things = 共 { $total } 项内容，其中 { $shown } 项与“{ $find }”匹配。

# Line under the Installed title while updates go in elsewhere: who is updating, then when the buttons come back.
store-installed-other-busy = { $who } { $back }

# Button at the top of the Installed page that adds an AppImage.
store-installed-add-appimage = 添加 AppImage

# Placeholder of the typing box on the Installed page.
store-installed-search = 搜索已安装

# Line under the Installed title when an AppImage could not be added.
store-installed-appimage-failed = 无法添加该 AppImage。

# In the card of the Installed page when the search matches nothing.
store-installed-no-match = 没有与“{ $find }”匹配的已安装内容。

# On an installed thing's line: its version.
store-installed-version = 版本 { $version }

# On an installed thing's line: its updates are held back.
store-installed-held = 已暂缓

# On an installed thing's line: its updates are held back and a newer one waits.
store-installed-held-waits = 已暂缓；{ $waits }

# Tip and spoken name of the button while an app is updating.
# SAFETY: needs a human review before it ships
store-installed-updating = 正在更新 { $name }

# Tip and spoken name of the button that updates an app or plugin.
# SAFETY: needs a human review before it ships
store-installed-update = 更新 { $name }

# Tip of the round button that shows an installed app's page.
store-installed-about = 关于

# Under an installed thing's row while it is being taken off.
# SAFETY: needs a human review before it ships
store-installed-removing = 正在删除……

# Red words in the Installed card when the session bus cannot be asked for a file.
store-add-no-bus = Trindle 目前无法打开文件选择器。

# Title of the window that asks which AppImage to add.
store-add-choose-title = 选择 AppImage

# Name of the filter in the window that asks which AppImage to add.
store-add-filter = AppImage

# Red words in the Installed card when the file chooser could not be asked.
store-add-no-chooser = Trindle 无法打开文件选择器。

# Words in the Installed card while an AppImage is being added.
store-add-adding = 正在添加……

# Words under the search box when an AppImage let go on the window is already there.
store-add-already = { $name } 已安装。在“已安装”中查看。

# Words once an AppImage is in the ring.
store-add-in-ring = 已添加到列表。

# Red words under the search box when a dropped file is not a Flatpak reference this computer can use.
store-add-bad-ref = 这不是电脑可以使用的 Flatpak 引用。

# Words under the search box once a Flatpak reference is installed.
store-add-installed-ref = 已安装 { $name }

# Red words when Flatpak gave no reason it would not install a reference.
store-add-ref-refused = Flatpak 无法安装它。

# Red words under the search box when a Flatpak reference could not be installed; the reason follows.
store-add-ref-failed = Trindle 无法安装 { $name }。{ $why }

# Words in the Installed card while an AppImage replaces another.
store-add-replacing = 正在替换……
# Red words under the search box when an AppImage is built for Intel or AMD and this computer is not.
store-add-intel = 为 Intel 或 AMD 电脑构建，不适用于这台电脑。
# Red words under the search box when an AppImage is built for ARM and this computer is not.
store-add-arm = 为 ARM 电脑构建，不适用于这台电脑。
# Red words under the search box when an AppImage is built for 32-bit computers.
store-add-32bit = 为 32 位电脑构建，不适用于这台电脑。
# Red words under the search box when an AppImage is built for some other kind of computer.
store-add-other-machine = 为其他类型的电脑构建。
# Red words under the search box when a file is no AppImage program.
store-add-not-appimage = 不是 AppImage。
store-add-link = 不会打开链接。请选择 AppImage 文件本身。
store-add-unreadable = 无法读取文件。

# Heading of the question when an AppImage has the name of one already there.
store-replace-head = { $name } 已经在这里了

# Small heading over the AppImage being brought.
store-replace-new = 新的

# Small heading over the AppImage already there.
store-replace-old = 现有的

# Tip of the round button that keeps the AppImage already there.
store-replace-skip = 保留旧的

# Button that replaces the AppImage already there with the new one.
# SAFETY: needs a human review before it ships
store-replace-do = 替换

# Red words under a button when a job ended and gave no reason.
store-job-no-reason = 它没有完成，也没有给出原因。

# Tip of the round i button beside a refusal that shows what is behind it.
store-show-behind = 显示问题

# Note in the Search GitHub card when the computer has no internet.
store-gh-offline-note = 没有互联网连接，Trindle 无法搜索 GitHub。

# Note in the Search GitHub card while GitHub is being asked.
store-gh-asking = 正在检查 GitHub……

# Note in the Search GitHub card when GitHub knows nothing more.
store-gh-nothing-more = GitHub 上没有更多了。

# Note in the Search GitHub card while the projects found are looked through.
store-gh-looking =
    { $n ->
       *[other] 正在 { $n } 个项目中查找 AppImage 和 Flatpak 文件……
    }

# Note in the Search GitHub card when no match has a file for this computer.
store-gh-none-fit = GitHub 上的匹配项中，没有一个带有适用于电脑的 AppImage 或 Flatpak 文件。

# Heading of the card of matches from GitHub.
store-gh-on = 在 GitHub 上

# Heading of the card that holds the search box.
store-gh-search-card = 搜索 GitHub


# Line under the title of GitHub's results when the computer has no internet.
store-gh-offline = 没有互联网连接时无法搜索 GitHub。

# On a GitHub project's line: it has a Flatpak file and an AppImage.
store-gh-both-kinds = Flatpak 和 AppImage

# Tip of the round button that shows or hides a project's files.
store-gh-see-files = 查看文件

# Button that installs a GitHub project or file.
# SAFETY: needs a human review before it ships
store-gh-install = 安装

# Link to a project's page on GitHub.
store-gh-open = 在 GitHub 上打开

# Under a file of a GitHub project: its kind, its size and its release.
store-gh-file-line = { $kind }，{ $size }，发布版本 { $tag }

# Name of the GitHub key's button and of its box.
store-gh-key = GitHub 密钥

# Name of the GitHub key's button when a key is stored.
store-gh-key-stored = 已保存 GitHub 密钥

# In the GitHub key's box: what the key is for.
store-gh-key-words = 几乎肯定不需要密钥。没有密钥时，GitHub 允许电脑每小时发出 60 次请求；有密钥时允许 5,000 次。密钥只用来查看公开文件，别无他用，也不会让 Trindle 进入 GitHub 账户。它保存在密钥环中，只会发送给 GitHub。

# Red words under the GitHub key's box when the key could not be removed.
# SAFETY: needs a human review before it ships
store-gh-key-not-removed = 无法删除它：{ $why }

# Red words under the GitHub key's box when the key could not be kept.
store-gh-key-not-kept = 无法保存它：{ $why }

# Placeholder of the GitHub key's box when a key is stored already.
store-gh-key-keep-empty = 留空即保留原密钥

# Placeholder of the GitHub key's box.
store-gh-key-paste = 粘贴密钥

# Tip of the round button that removes the stored GitHub key.
store-gh-key-remove = 删除密钥

# Link in the GitHub key's box to the page where a key is made.
store-gh-key-make = 在 GitHub 上创建密钥

# Tip of the round button that keeps the GitHub key typed.
store-gh-key-keep = 保存密钥

# Red words when a project's newest release has nothing for this computer.
store-gh-nothing-installs = 其最新发布版本中没有可以安装在电脑上的内容。

# Word on the file's dial and under a GitHub file when it was added.
store-added = 已添加

# Heading of the card that makes a backup.
store-bk-card = 备份

# Tip of the round button while the backup is being made.
store-bk-making-tip = 正在制作备份

# Main button that makes the backup.
store-bk-make = 制作备份

# Tip of the round button that shows the backup in Folders.
store-bk-show = 打开文件夹

# Name of the switch for the list of apps in a backup.
store-bk-apps = 应用

# Under the Apps switch: how many Flatpak apps are listed.
store-bk-apps-list =
    { $n ->
       *[other] { $n } 个 Flatpak 应用的列表。
    }

# Under the Apps switch: the list, then why the file stays small.
store-bk-apps-sub = { $list }

# Name of the switch for the apps' own data in a backup.
store-bk-data = 应用自己的数据

# Name of the switch for AppImages in a backup.
store-bk-appimages = AppImage

# Name of the switch for Trindle's settings in a backup.
store-bk-settings = Trindle 设置

# Under a switch: what it holds, then how big it is now.
store-bk-now = { $sub } 目前 { $size }。

# Name of the row that says where the backup goes.
store-bk-where = 备份位置

# Under that row: the folder and the file's name.
store-bk-where-sub = 主文件夹，名为 { $name }

# Heading of the card that puts a backup back.
store-bk-back-card = 恢复备份

# Tip of the round button, and name of the row, that choose a backup file.
store-bk-choose = 选择备份文件

# Note in the card that puts a backup back.
store-bk-back-note = 恢复时会安装应用，并恢复其数据和设置。文档和图片不在备份中，需另行复制。

# Said while a backup is being made.
store-bk-making = 正在备份。可能需要几分钟。

# Said when a backup is made: the file and its size.
store-bk-made = 备份文件是 { $path }（{ $size }）。复制到 U 盘或云存储即可带到别处。

# Red words when no connection to the file chooser exists.
store-bk-no-bus = 没有选择备份，因为 Trindle 无法连接到文件选择器。

# Title of the window that asks which backup to use.
store-bk-choose-title = 选择备份

# Name of the filter in the window that asks which backup to use.
store-bk-filter = Trindle 和 Flat 备份

# Red words when the file chooser gave no answer.
store-bk-no-answer = 没有选择备份，因为文件选择器没有响应。

# Said while a backup file is read.
store-bk-reading = 正在读取备份……

# Said when a backup was put back, after what was done; the first part is given.
store-bk-logout-after = { $last } 请退出登录后重新登录，以查看所有设置。

# Said once a Flat backup is read: how many apps and how many have settings.
store-bk-found =
    { $apps ->
       *[other] 找到 { $apps } 个应用，其中 { $with } 个带有设置。正在开始……
    }

# Line under the title of the Software sources page: how many makers' sources are added.
store-src-line =
    { $n ->
        [0] 还没有添加软件源。
       *[other] 已添加 { $n } 个软件源，并随 Debian 的更新保持最新。
    }

# Under a maker's source that is added and installed.
store-src-added = { $what }已添加，并会保持更新。

# Under a maker's source that is added but whose program is not installed.
store-src-no-program = { $what }。软件源已添加，但程序没有安装。

# Under a maker's source whose program is installed another way.
store-src-other-way = { $what }。通过其他方式安装。

# Tip of the round button that removes a maker's source and its program.
store-src-remove-both = 连同软件源删除

# Link to a maker's page, naming the program.
store-src-open = 打开 { $name }

# Tip of the round button that signs in to Tailscale.
store-src-tailscale-sign-in = 登录 Tailscale

# Tip of the round button that adds a maker's source, naming the program.
# SAFETY: needs a human review before it ships
store-src-add = 添加 { $name }

# Heading of the card of makers' sources that can be added.
store-src-ready = 可以添加

# Name of the field for the address of a source.
store-src-address = 地址

# Name of the field for the suite of a source.
store-src-suite = 套件

# Name of the field for the components of a source.
store-src-components = 组件

# Name of the field for a source's signing key.
store-src-key = 签名密钥

# Name of the field for the program to install from a source.
store-src-program = 要安装的程序

# Placeholder of the program field.
store-src-program-hint = 可选

# Tip of the round button that adds the source typed.
store-src-add-this = 添加软件源

# Heading of the card that adds another source.
store-src-another = 添加另一个软件源

# Note in that card.
store-src-another-note = 软件源可以为整台电脑安装更新，所以只添加可信的制作者。每个软件源都需要管理员密码。

# Tip of the round button that removes a source that is already on the computer.
store-src-remove-this = 删除软件源

# Heading of the card of sources already on the computer.
store-src-already = 已在电脑上

# Red words when the addresses of a new source are not secure.
store-src-bad-address = 两个地址都必须以 https:// 开头

# Red words when the suite or components are not plain words.
store-src-bad-words = 套件和组件必须是普通词语。

# Red words when the program is not a package name.
store-src-bad-package = 这不是软件包名称。

# Word on a source's dial while its job starts.
store-src-starting = 正在启动

# Said under Tailscale's row while its sign-in page is opened.
store-src-opening = 正在打开 Tailscale 的登录页面……

# Said under Tailscale's row when it is connected.
store-src-connected = 已连接

# Said under the backup row when its apps come from an http address on the local network: the link is not encrypted, and the restore goes on.
store-bk-http-line = 通往应用的链接没有加密。

# Title of the card shown before a restore from an http address over the internet.
# SAFETY: needs a human review before it ships
store-bk-http-title = 未加密

# Words of that card.
store-bk-http-card = 该连接未加密。别人可能在传输途中看到所发送的内容，或把备份换成另一个。

# Label of the tick box on that card; the restore button works only once it is on.
store-bk-http-tick = 接受风险

# Button on that card that restores the backup.
# SAFETY: needs a human review before it ships
store-bk-http-go = 恢复

# Button on that card that gives the restore up.
# SAFETY: needs a human review before it ships
store-bk-http-cancel = 取消

# Heading of the card that asks what to do with a Flatpak being removed.
# SAFETY: needs a human review before it ships
store-flatpak-ask-head = 要卸载 { $name } 吗？

# Under that heading: how much saved data the app has.
store-flatpak-ask-size = 它保存的数据占用 { $size }。

# Under that heading when the app has saved no data.
store-flatpak-ask-none = 它没有保存任何数据。

# Under that heading while the size of the saved data is being counted.
store-flatpak-ask-measuring = 正在测量其已保存数据的大小……

# Under the choices: the two that delete data cannot be undone.
# SAFETY: needs a human review before it ships
store-flatpak-ask-undone = 删除的数据无法恢复。

# Button: remove the app and leave the data it saved.
# SAFETY: needs a human review before it ships
store-flatpak-keep = 卸载但保留数据

# Button (red): remove the app and delete its saved data.
store-flatpak-wipe = 连同数据卸载

# Button (red): delete only the saved data and keep the app.
store-flatpak-data-only = 仅删除数据

# Why Delete its data only is greyed.
store-flatpak-data-only-none = 它没有可删除的已保存数据。

# Tip of the round button that shuts the card with nothing done.
# SAFETY: needs a human review before it ships
store-flatpak-cancel = 取消

# Said under the card or the row once only the data has been deleted.
store-flatpak-data-gone = 已保存的数据已删除

# Words while only the data is being deleted.
store-flatpak-data-going = 正在删除其已保存的数据...

# Under that heading when the folder of the saved data cannot be read, so its size is not known.
# SAFETY: needs a human review before it ships
store-flatpak-ask-uncounted = 无法测量其已保存数据的大小。

# Said before every Add of an AppImage from AppImageHub, in plain ink: what is and is not checked, and how Trindle boxes it.
store-hub-warning = AppImageHub 只列出项目。没有人审查或扫描它们，也不一定有签名。Trindle 在带有独立私有主文件夹的隔离环境中运行每个 AppImage。一开始它可以使用互联网、声音以及文档、下载、图片、音乐、视频和桌面文件夹。每一项都可以在“权限”中关闭。

# Said once where AppImages are listed: the line saying where each comes from is not checked.
store-from-hint = AppImage 自称的来源只是参考，Trindle 不会检查。

# Where an AppImage comes from: a project on GitHub, by its owner and name.
store-from-github = 在 GitHub：{ $repo }

# The same, with how many stars the project has.
store-from-github-stars =
    { $n ->
       *[other] 在 GitHub：{ $repo }，{ $stars } 个星标
    }

# Where an AppImage comes from: a website, by its name.
store-from-site = 不在 GitHub。来自 { $site }

# Where an AppImage comes from, for one added by hand.
store-from-unknown = 来源不明

# Round button that opens the website an AppImage is fetched from.
store-from-site-open = 打开网站

# When an app was last updated.
store-age-updated = 最后更新：{ $date }

# The same, said in red, when that is more than six months ago.
store-age-updated-old = 最后更新：{ $date }。已超过六个月没有更新，可能有尚未修复的安全问题。

# When the source does not say when an app was last updated.
store-age-updated-unknown = 最后更新：不详

# When an app's project was made.
store-age-created = 创建于 { $date }

# When the source does not say when an app's project was made.
store-age-created-unknown = 创建时间：不详

# A date the source does not give, on a line of Facts.
store-age-not-known = 不详

# Title of the Browse AppImages page's first card, with the plain warning.
store-browse-about = 添加之前

# Title of the card that lists the AppImages.
store-browse-list = AppImage

# The same while AppImageHub's list is being fetched.
store-browse-fetching = 正在获取 AppImageHub 的列表…

# The same when the list could not be fetched.
store-browse-failed = Trindle 无法获取 AppImageHub 的列表。

# The same with no internet and no copy kept.
store-browse-offline = 没有互联网连接时无法获取 AppImageHub 的列表。

# In the list when the kind chosen has none.
store-browse-none = 没有列出 AppImage

# Under the rows: how many are shown of how many.
store-browse-showing = 显示 { $shown } 个，共 { $n } 个

# Round button that fetches an AppImage and adds it to Trindle's apps.
store-browse-add = 添加到应用

# Round button that asks GitHub for a project's dates, stars and files.
store-browse-details = 详情和文件

# Part of the front page's line when nothing is known to wait and looking for updates by itself is switched off in Settings.
store-grid-home-unchecked = 检查更新已关闭

# One line at the foot of Apps' results when the search asks for ChatGPT, OpenAI or Codex.
store-chatgpt-returns = OpenAI 为其下载签名后，ChatGPT 就会回来。

# Line under the front page's title when it lists Flathub's apps and AppImageHub's; says how many there are and what waits.
store-grid-home-both = 在 Flathub 和 AppImageHub 上有 { $apps } 可供选择；{ $more }。

# Line under the front page's title when it lists only AppImageHub's apps.
store-grid-home-images = 在 AppImageHub 上有 { $apps } 可供选择。

# The same: only Flatpaks.
store-show-flatpaks = Flatpak

# The same: only AppImages.
store-show-appimages = AppImage

# Line under the name of an AppImage on a tile, with what it does.
store-appimage-line = AppImage：{ $summary }

# The same when the list says nothing of what it does.
store-appimage-line-bare = AppImage

# Head of the card shown before any AppImage is installed.
store-appimage-warn-head = AppImage 未经检查，没有人审核或扫描它们。

# Under it: how Trindle boxes an AppImage.
store-appimage-warn-box = Trindle 在带有独立私有主文件夹的隔离环境中运行每个 AppImage。一开始它可以使用互联网、声音以及文档、下载、图片、音乐、视频和桌面文件夹。每一项都可以在“权限”中关闭。

# Label of the small tick in that card's corner; once it is set the card never comes again.
store-appimage-warn-hide = 不再显示

# Button on that card that goes on with the install.
store-appimage-warn-ok = 继续

# Button on that card that gives the install up.
store-appimage-warn-cancel = 取消

# Printed by the command line after a backup. { $size } is how big the file is.
store-cli-backed-up = 已备份（{ $size }）

# Printed by the command line after Trindle's own settings were put back.
store-cli-settings-back = Trindle 的设置已恢复

# The row's name, its switch's name, and the ring's tooltip while it works.
store-flatpak-name = Flatpak

# Tooltip of the button, pressed twice, that removes Flatpak completely.
# SAFETY: needs a human review before it ships
store-flatpak-remove = 卸载 Flatpak

# Red words under the row after the switch is pressed while Flatpak is on: what removing it deletes.
# SAFETY: needs a human review before it ships
store-flatpak-warning = 将删除 Flatpak、用它安装的所有应用以及这些应用的数据，涉及所有账户。无法恢复。

# Red words under the row when the switch is pressed to turn Flatpak on with no internet connection.
store-flatpak-offline = 没有网络连接。Flatpak 需要通过网络安装。

# Red words under the Flatpak row when the switch is pressed to turn it off while a Flatpak app is open.
store-flatpak-apps-open = Flatpak 应用正在运行。请先关闭它们。

# Line under the front page's title when it lists Flathub's apps and Debian's own; says how many there are and what waits.
store-grid-home-flathub-debian = 在 Flathub 和 Debian 上有 { $apps } 可供选择；{ $more }。

# Line under the front page's title when it lists AppImageHub's apps and Debian's own; says how many there are and what waits.
store-grid-home-images-debian = 在 AppImageHub 和 Debian 上有 { $apps } 可供选择；{ $more }。

# Line under the front page's title when it lists Flathub's, AppImageHub's and Debian's apps; says how many there are and what waits.
store-grid-home-all = 在 Flathub、AppImageHub 和 Debian 上有 { $apps } 可供选择；{ $more }。

# Line under the front page's title when it lists only Debian's own apps.
store-grid-home-debian = 在 Debian 上有 { $apps } 可供选择。

# Line under the title when only Debian's apps are chosen and its list of them is not on this computer.
store-debian-no-list = 电脑上还没有 Debian 的应用列表。下次检查更新时会获取。

# Selector by the title of Discover, a kind and results: every kind of app together.
store-show-all = 全部

# The same: only Debian's own apps.
store-show-debian = Debian

# Line under the name of one of Debian's own apps on a tile, with what it does.
store-debian-line = Debian：{ $summary }

# Line under the name of a Flatpak on a tile of results, with what it does.
store-flatpak-line = Flatpak: { $summary }

# Said under results when one place searched did not answer, so the others' results still show.
store-source-failed = { $source } 没有响应
store-source-fetching = 正在获取结果

# Tip of the round button that installs one of Debian's apps in a box of its own, with no password.
store-debian-install = 安装 { $name }

# Tip of the round button that takes one of Debian's apps out of its box, with everything it saved.
# SAFETY: needs a human review before it ships
store-debian-remove = 卸载 { $name }

# Tip of the round button that takes off the computer one of Debian's apps that an older Trindle installed for everyone, after the administrator's password.
# SAFETY: needs a human review before it ships
store-debian-remove-all = 为所有人卸载 { $name }

# Red words under the search box when the app asked for is not in Debian's list of apps on this computer.
store-debian-not-listed = 该应用不在 Debian 的应用列表中。

# Red words when Debian's lists have not been fetched to this computer, so no app can be installed from them.
store-debian-no-lists = 这台电脑上还没有 Debian 的应用列表。请检查更新，然后重试。

# Red words when the computer could not reach Debian's servers to download an app.
store-debian-offline = 无法连接到 Debian 的服务器。请检查网络连接，然后重试。

# Red words when apt's download of an app did not give a file. { $name } is the app's name.
store-debian-not-fetched = 无法从 Debian 下载 { $name }。请几分钟后重试。
store-debian-large = { $name } 下载量较大：{ $size }。再次点击安装即可下载。


# Red words when the file that came for an app was not the size Debian's lists give. { $name } is the app's name.
store-debian-cut-short = { $name } 的下载中途停止了。请重试。

# Red words when the file that came for an app was not that app's package. { $name } is the app's name.
store-debian-wrong-file = 为 { $name } 收到的文件不正确，因此没有安装任何内容。

# Red words when the disk has no room for an app and what it needs. { $name } is the app's name.
store-debian-disk-full = 磁盘空间不足，无法容纳 { $name }。请释放一些空间，然后重试。
store-too-many-installs = 同时最多只能有 { $most } 个文件等待安装。
