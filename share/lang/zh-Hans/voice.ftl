
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Said under the ring when a radio is switched on by speaking; the radio's name comes first.
voice-radio-on = { $name }已开启

# Said under the ring when a radio is switched off by speaking; the radio's name comes first.
voice-radio-off = { $name }已关闭

# Said under the ring after "brighter" turns the screen up.
voice-brighter = 调亮

# Said under the ring after "dimmer" turns the screen down.
voice-dimmer = 调暗

# Said under the ring when the request is to let the screen rest again.
voice-keep-awake-off = 屏幕可以再次休眠

# Said under the ring when the screen is kept awake.
voice-keep-awake-on = 保持唤醒

# Said under the ring when the request is to look for updates.
voice-updates = 正在查找更新

# Said under the ring when nothing was heard at all.
voice-nothing-heard = Trindle 没有听到任何声音。轻点圆环中间并说话。
# Said under the ring when nothing was heard at all.
# Shown instead of voice-nothing-heard when the desktop has the bar.
voice-nothing-heard-bar = Trindle 没有听到任何声音。按住菜单按钮并说话。

# Said under the ring when the volume goes up.
voice-louder = 调大声

# Said under the ring when the volume goes down.
voice-quieter = 调小声

# Said under the ring when the sound is switched back on.
voice-sound-on = 声音已开启

# Said under the ring when the sound is muted.
voice-muted = 已静音

# Said under the ring when the wallpaper changes to the next one.
voice-next-wallpaper = 下一张壁纸

# Said under the ring after a screenshot is taken; Pictures is the folder's name.
voice-screenshot-saved = 截图已保存到“图片”

# Said under the ring when the request is to show every app.
voice-all-apps = 全部应用

# Said under the ring before shutting down, which waits for a click to confirm.
# SAFETY: needs a human review before it ships
voice-confirm-power-off = 要关机吗？点击确认

# Said under the ring before restarting, which waits for a click to confirm.
# SAFETY: needs a human review before it ships
voice-confirm-reboot = 要重启吗？点击确认

# Said under the ring before logging out, which waits for a click to confirm.
# SAFETY: needs a human review before it ships
voice-confirm-logout = 要退出登录吗？点击确认

# Said under the ring when the request is to find an app in Apps; the words the person said for it come in.
voice-looking-for-app = 正在“应用”中查找 { $what }

# Said under the ring when the request opens Apps (the store).
voice-apps = 应用

# Said under the ring when the request opens the disks page of Settings; Drives is the page's name.
voice-drives = 磁盘

# Said under the ring when the request opens Settings.
voice-settings = 设置

# Said under the ring when the request closes the window in front.
voice-closing-window = 正在关闭窗口

# Said under the ring when an open app is closed; the app's name comes in.
voice-closing-app = 正在关闭 { $name }

# Said under the ring when no app has the name the person said; the name they said comes in.
voice-no-app = 没有名为 { $name } 的应用

# Said under the ring when a window is brought to the front; the app's name comes in.
voice-showing-app = 正在显示 { $name }

# Said under the ring when an app is opened; the app's name comes in.
voice-opening-app = 正在打开 { $name }

# Said under the ring when the request was heard but not understood; what was heard comes in.
voice-heard-unknown = Trindle 无法识别命令“{ $heard }”

# Said in the ring when voice has not been added yet.
voice-optional = 语音是可选的附加功能。请在“设置”的“圆环”页面中添加。
# Said in the ring when voice has not been added yet.
# Shown instead of voice-optional when the desktop has the bar.
voice-optional-bar = 语音是可选的附加功能。请在“设置”的“任务栏”页面中添加。

# Said in the ring when voice has been added but is switched off.
voice-switched-off = 语音已关闭。请在“设置”的“圆环”页面中打开。
# Said in the ring when voice has been added but is switched off.
# Shown instead of voice-switched-off when the desktop has the bar.
voice-switched-off-bar = 语音已关闭。请在“设置”的“任务栏”页面中打开。

# Said in the ring when the microphone cannot be opened; the reason comes after it.
voice-mic-failed = Trindle 无法访问麦克风：{ $why }

# Said in the ring when the microphone's recorder would not start.
voice-mic-not-started = 录音程序没有启动，Trindle 无法访问麦克风

# Said in the ring when listening stopped and nothing was recorded.
voice-nothing-recorded = 没有录到内容

# Said in the ring when the recording had no speech in it.
voice-nothing-heard-after = Trindle 没有听到任何声音。轻点圆环中间并说话。
# Said in the ring when the recording had no speech in it.
# Shown instead of voice-nothing-heard-after when the desktop has the bar.
voice-nothing-heard-after-bar = Trindle 没有听到任何声音。按住菜单按钮并说话。

# Said in the ring when the speech engine failed and gave no reason.
voice-whisper-failed = Whisper 失败

# Progress line while the build tools are added for the build; the names of the packages come in.
voice-installing-tools = 暂时安装构建工具：{ $names }

# Progress line while whisper.cpp is built; its version comes in.
voice-building = 正在为语音控制构建 whisper.cpp { $version }。需要一两分钟。

# Progress line while the speech model is downloaded (148 MB).
voice-fetching-model = 正在下载语音模型（148 MB）

# Progress line while the build tools are taken away again.
# SAFETY: needs a human review before it ships
voice-removing-tools = 正在删除构建工具

# Said once voice is added and ready to use.
voice-ready = 语音控制已就绪。请打开圆环，轻点中间并说话。
# Said once voice is added and ready to use.
# Shown instead of voice-ready when the desktop has the bar.
voice-ready-bar = 语音控制已就绪。请按住菜单按钮并说话。

# Said once voice is removed.
voice-removed = 语音控制已删除

# Shown in the terminal window that stays open, asking for Enter to close it.
voice-press-enter = 按回车键关闭。

# Shown when the command is run with neither install nor remove.
voice-usage = 用法：trindle-voice-setup install | remove

# Said when a step of the voice set-up fails. { $program } is the program that was run, with its first word.
voice-step-failed = { $program } 失败。

# Said when the whisper.cpp download isn't the one Trindle checks for, so nothing is built from it.
voice-whisper-fingerprint = 下载的 whisper.cpp 不是 Trindle 预期的那个，所以没有构建。

# Said when the speech model download isn't the one Trindle checks for, so it isn't installed.
voice-model-fingerprint = 下载的语音模型不是 Trindle 预期的那个，所以没有安装。


# The reason after "Trindle couldn't access the microphone:" when the session has no private folder to keep a recording in.
voice-no-private-folder = 没有可用的私有文件夹。
