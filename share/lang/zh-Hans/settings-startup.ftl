
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = 登录时启动

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = 自启动 启动 开机 登录 自动 启动项 延迟 autostart startup login boot delay
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] 登录时不启动任何应用。
        [one] { $name } 在登录时启动。
       *[many]
            { $count ->
               *[other] { $count } 个应用在登录时启动。
            }
    }{ $off ->
        [0] { "" }
       *[other] { "" }另有 { $off } 个已关闭。
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = 立即

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = 1 分钟后

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = 2 分钟后

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
       *[other] { $n } 秒后
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = { $name } 的延迟

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = 登录时启动

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = 移除

# Red words under an app's line when it could not be taken off the list.
# SAFETY: needs a human review before it ships
settings-startup-not-removed = Trindle 无法将它删除，因此它仍会在登录时启动。

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = 系统自带：{ $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = 上次登录时未能启动：它刚启动就因错误 { $code } 退出。

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = 上次登录时未能启动：它刚启动就被停止了。

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = 上次登录时未能启动：找不到它的程序。

# Red words under the add card when something could not be added.
settings-startup-not-added = 无法添加它。

# Placeholder of the search box above the list of installed apps.
settings-startup-find = 搜索应用

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = 添加到启动项

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle 无法添加它，因为该应用已不再安装。

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = 选择程序

# Heading of the line for adding a command.
settings-startup-command = 命令

# Red words under the command line when nothing was typed.
settings-startup-command-empty = 请输入命令，或选择一个程序。

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = 选择程序

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = 没有启动项

# Title of the card listing what starts at login.
settings-startup-list-title = 登录时启动

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } 运行：{ $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = 选择已安装的应用

# Name of the button that opens the box for typing a command.
settings-startup-open-command = 输入命令，或选择程序

# Heading of the line for adding an installed app.
settings-startup-app-heading = 已安装的应用

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = 命令或程序

# Title of the card for adding an app.
settings-startup-add-title = 添加应用
