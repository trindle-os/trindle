
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = 打开设置

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = 无法重新启动：{ $why }

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = 该更新需要新的权限，正在等待允许。

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = { $new } 已就绪。已安装 { $mine }。

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = 已安装版本 { $mine }。版本 { $new } 需要更多权限：{ $more }。{ $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = 完成后按钮会重新出现。

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = 正在查找插件……

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = 尚未安装插件，也没有可用的插件

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
       *[other] 还没有安装任何插件。有 { $n } 个可以安装。
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
       *[other] 已安装 { $n } 个插件
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
       *[other] 有 { $n } 个可更新
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
       *[other] 有 { $n } 个更新被暂缓
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }。{ $held }。

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }。

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }，全部为最新。

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed }，{ $have }。

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed }，{ $have }。{ $held }。

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = 不请求任何权限

# On a plugin's card: what it asks for.
store-plugins-asks = 请求：{ $list }

# Title of the Plugins page.
store-plugins-title = 插件

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = 已安装版本 { $mine }。版本 { $new } 已就绪。

# On a plugin's card: its installed version.
store-plugins-version-installed = 已安装版本 { $version }

# On a plugin's card: the version on offer.
store-plugins-version-offered = 版本 { $version }

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }。

# Tip of the round button that installs a plugin.
# SAFETY: needs a human review before it ships
store-plugins-install = 安装 { $name }

# Tip of the round button that releases a plugin whose updates are held back.
store-plugins-release = 允许更新 { $name }

# Tip of the round button that updates a plugin to a version.
# SAFETY: needs a human review before it ships
store-plugins-update-to = 更新到 { $version }

# Heading of the card that says where plugins come from.
store-plugins-where = 插件来源

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = 它已安装，但它的后台部分没有运行：{ $why }

# Red words under a plugin that could not be removed; the reason follows.
# SAFETY: needs a human review before it ships
store-plugins-not-removed = 无法删除它：{ $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = 可选附加功能

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = 助手连接

# The line under the assistant connection's name.
store-extras-mcp-about = 让电脑上的 AI 助手读取其设置方式，并在获得许可后进行更改。

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = 安装 { $name }

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = 卸载 { $name }
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = 未找到插件
