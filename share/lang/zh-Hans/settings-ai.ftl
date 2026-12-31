# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = AI 程序

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ai 程序 人工智能 claude codex cursor gemini aider 代理 围栏 沙盒 私有 文件夹 共享 ssh 密钥 令牌 sudo

# Headline of the AI programs page.
settings-ai-note = 围栏让 AI 程序远离个人文件。比如，它能阻止被骗的程序收集银行对账单并发送出去。该保护有限，并非保证。如果程序执意突破、电脑软件有漏洞，或批准了某个请求、共享了某个文件夹，仍可能有内容漏出去。

# Red words when a change to the fence could not be made.
settings-ai-not-changed = 无法更改设置。再试一次。

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = 已保存

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = 选择要共享的文件夹

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = 无法生成密钥。再试一次。

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = 仅限列出的网站

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = 移除网站

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = 添加网站

# SAFETY: needs a human review before it ships
# Heading of the line for adding a site.
settings-ai-add-site = 添加网站

# SAFETY: needs a human review before it ships
# Heading of the card that limits the network of AI programs.
settings-ai-network = 网络

# Help text of the Network card (the information button).
settings-ai-network-about = 关闭时，AI 程序照常使用网络。开启时，它们只能通过 https 访问下面的网站，围栏本身没有网络。程序的工具必须使用提供给它们的代理设置。添加 AI 服务的网站，以及安装时需要的软件包来源。

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = 保持在围栏内

# Under the fence switch when it is off.
settings-ai-fence-off = 围栏已关闭。AI 程序现在能看到用户能看到的一切。

# SAFETY: needs a human review before it ships
# Heading of the card with the fence switch.
settings-ai-the-fence = 围栏

# Help text of The fence card (the information button).
settings-ai-fence-about = AI 程序仍能使用系统。它们得到的不是主文件夹，而是一个空的私有文件夹，多次运行之间会保留。里面只有共享的文件夹。它们看不到其他程序、会话、密钥或密码。不是通过列表中的名称启动的程序，不受围栏限制。

# SAFETY: needs a human review before it ships
# Label of the switch that fences one AI program: its name is { $name }.
settings-ai-fence-name = 围住 { $name }

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = 移除 { $name }

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = 为 { $name } 使用现有文件夹

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = 使用现有文件夹

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = 添加程序

# Help text of the AI programs card (the information button).
settings-ai-programs-about = 程序在围栏内启动。“使用现有文件夹”关闭时，程序会用全新的私有文件夹启动。每个程序都在围栏内自行登录。

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = 没有共享任何内容

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = 只读

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = 移除文件夹

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = 只读

# SAFETY: needs a human review before it ships
# Tip of the button that shares a folder, and heading of its line.
settings-ai-share-folder = 添加文件夹

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = 共享的文件夹

# Help text of the shared folders card (the information button).
settings-ai-shared-about = 主文件夹中的其他文件夹保持私有。隐藏文件夹，以及存放密钥、密码或邮件的文件夹，永远无法共享。共享的文件夹在程序下次启动时可用。

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = 移除电脑

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = 添加电脑

# SAFETY: needs a human review before it ships
# Heading of the line for adding a computer.
settings-ai-add-computer = 添加电脑

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = 把密钥放到每台电脑上：{ $key }

# SAFETY: needs a human review before it ships
# Tip of the button that makes a key for AI programs.
settings-ai-make-key = 生成密钥

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = 生成密钥

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = 电脑（ssh）

# Help text of the ssh card (the information button).
settings-ai-ssh-about = 在围栏内，ssh 通过 Trindle 连接，使用 Trindle 自己的密钥，且只用于列出的电脑。AI 程序永远看不到个人密钥。

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = 移除密钥

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = 名称=值

# Tip of the button that gives AI programs a key.
settings-ai-give-key = 添加密钥

# SAFETY: needs a human review before it ships
# Heading of the line for adding a key.
settings-ai-add-key = 添加密钥

# Heading of the card listing keys given to AI programs.
settings-ai-keys = 密钥

# Help text of the keys card (the information button).
settings-ai-keys-about = AI 程序永远得不到会话中的密钥和令牌，只能得到添加到列表中的密钥。
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = 未安装 AI 程序
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = 程序未安装。检查名称。

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Claude 的副本

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = 把 Claude 的文件夹和设置，以及添加的项目文件夹，保存为 Claude 备份文件夹中一个带日期的文件。不含登录信息。Claude 必须未在运行。会被替换的文件会保留在新文件旁边。

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = 保存副本

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = 恢复最新副本

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = 添加项目文件夹

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = 移除

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = 选择项目文件夹

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = 处理中

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = 无法完成。再试一次。

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = 完成。有 { $count } 个文件未包含。

# Red words when Claude is running.
settings-ai-backup-running = Claude 正在运行。请关闭它，然后再试一次。

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = 另一个副本正在保存或放回。稍后再试。

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = 没有可保存或恢复的内容

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = 这个副本无法使用。没有任何更改。

# Red words when there is too much to save.
settings-ai-backup-too-much = 要保存的内容太多。移除一些项目文件夹，然后再试一次。

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = 无法添加该文件夹。选择另一个。
