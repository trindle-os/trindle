
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = 没有人审查这些项目。每次下载都会在 GitHub 提供校验和时与之核对；签名不会被检查。

# What a project with nothing to install here is told as.
store-gh-no-files = 该项目的发布版本中没有适用于电脑的 AppImage、Flatpak 或 .deb 文件。

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub 上没有该项目的发布版本。

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = 正在密钥环中查找密钥

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = 已保存密钥

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = 没有保存密钥

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = 没有密钥环，所以无法保存密钥

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = GitHub 密钥仍在一个旧的普通文件里，Trindle 已不再读取它。{ $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } 因此 Trindle 访问 GitHub 时不会带密钥，即使已保存了密钥。

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle 无法发送已保存的 GitHub 密钥，因为其中有空格或换行，所以访问 GitHub 时不带密钥。请删除该密钥，然后重新粘贴。

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = 无法删除该文件。

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = 密钥环没有保存它，所以 Trindle 在没有密钥的情况下使用 GitHub。

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = 密钥是一行，中间没有空格。粘贴的密钥中有换行或空格。只粘贴密钥本身。

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub 暂时不再回应，因为{ $which }。{ $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub 暂时不再回应，因为{ $which }。{ $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = 请稍后再试。

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
       *[other] 大约 { $n } 分钟后它应会再次响应。
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = 它每分钟允许 30 次搜索

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = 它每分钟允许 10 次搜索

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = 密钥每小时允许的 5,000 次请求已用完

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = 它不带密钥时，每个地址每小时允许 60 次请求

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = 使用 GitHub 密钥可提高到 5,000 次。请按“搜索 GitHub”右上角的密钥按钮。

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub 没有接受该密钥。请用“搜索 GitHub”右上角的密钥按钮新建一个，或删除旧的。

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub 返回了 { $code }。

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub 拦截了该请求，尽管尚未达到上限。

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub 拦截了该请求：{ $why }。

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
       *[other] Trindle 无法查看它找到的 { $n } 个项目，所以没有列出
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }。

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }：{ $why }。

# Red words when GitHub could not be reached.
store-gh-unreached = 无法连接到 GitHub。

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = 提到 AppImage 的项目没有被搜索，因为 GitHub 没有回应。{ $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = 正在下载

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = 正在安装

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = 下载没有完成。{ $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = 下载的文件与 GitHub 的校验和不符，因此没有安装。
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = 地址不是以 https 开头。

# The size of a download that is under a megabyte.
store-size-under = 不到 1 MB
