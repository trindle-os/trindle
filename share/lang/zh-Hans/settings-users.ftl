
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = 用户

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = 账户 人员 密码 头像 照片 管理员 指纹 指纹读取器 fingerprint finger reader

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = 正在等待输入密码…

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = 没有人是管理员，所以无人能为所有人安装或更改内容。

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = 一人使用电脑，是管理员。

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = 一人使用电脑。

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
       *[other] { $n } 人使用电脑。当前登录的用户是管理员。
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
       *[other] { $n } 人使用电脑，其中一人是管理员。
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
       *[other] { $n } 人使用电脑，其中 { $a } 人是管理员。
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = 当前已登录

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = 登录名

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = 选择头像

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = 图片

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = 更改密码

# Tip of the round button on a person's card that deletes them and their files.
# SAFETY: needs a human review before it ships
settings-users-delete = 删除账户及其文件

# Said beside a person once they are deleted.
# SAFETY: needs a human review before it ships
settings-users-deleted = 已删除

# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
# SAFETY: needs a human review before it ships
settings-users-administrator = 管理员

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = 无法取消正在使用的账户的管理员权限。

# Said beside a person after they are made an administrator.
settings-users-admin-now = 现为管理员

# Said beside a person after they stop being an administrator.
# SAFETY: needs a human review before it ships
settings-users-admin-no-longer = 不再是管理员

# Typing box in the change password form, for your own current password.
# SAFETY: needs a human review before it ships
settings-users-current-password = 当前密码

# Typing box in the change password form for the new password.
# SAFETY: needs a human review before it ships
settings-users-new-password = 新密码

# Typing box in the change password form where the new password is typed again.
settings-users-again = 重复密码

# Button in the change password form that saves the new password.
settings-users-save = 保存

# Spoken name of the Save button in the change password form.
settings-users-save-new = 保存密码

# Tip of the button that closes a form on the Users page without saving.
# SAFETY: needs a human review before it ships
settings-users-cancel = 取消

# Red words in the change password form when your current password was left empty.
settings-users-need-current = 还需输入当前密码，已保存的登录信息才能继续使用。

# Red words in the change password form when the new password is too short.
# SAFETY: needs a human review before it ships
settings-users-at-least-8 = 请至少输入 8 个字符。

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = 密码不一致。

# Said beside a person once their password is changed.
# SAFETY: needs a human review before it ships
settings-users-password-changed = 密码已更改

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = 密码已更改，但已保存的登录信息仍使用旧密码。

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = 选择 PNG、JPG 或 WebP 图片。

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = 无法更改头像。请重试。

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = 头像会显示在登录界面，但 Trindle 无法把它提供给其他程序。

# Heading of the form for adding a person.
settings-users-add-someone = 添加用户

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = 新账户

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = 全名

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = 登录名，小写

# Typing box in the Add someone form for the first password.
# SAFETY: needs a human review before it ships
settings-users-password = 密码

# Tip of the button that adds the new person.
settings-users-add-this = 添加用户

# Red words when the login name typed is not allowed.
settings-users-login-rules = 登录名由小写字母和数字组成，且以字母开头。

# Red words when the new person's password is too short.
# SAFETY: needs a human review before it ships
settings-users-password-8 = 密码至少需要 8 个字符。

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } 已存在。

# Heading of the Saved logins card.
# SAFETY: needs a human review before it ships
settings-users-saved-logins = 保存的登录信息

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
# SAFETY: needs a human review before it ships
settings-users-kept-trindle = 在 Trindle 的密钥环中

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
# SAFETY: needs a human review before it ships
settings-users-kept-gnome = 在 GNOME 的密钥环中

# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = Trindle 登录时未能迁移它们。

# Tip of the button that moves saved logins to Trindle's keyring.
# SAFETY: needs a human review before it ships
settings-users-move-keyring = 迁移到 Trindle 的密钥环

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = 登录密码

# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = 立即迁移

# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
# SAFETY: needs a human review before it ships
settings-users-password-for = { $name } 的密码

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = 输入登录密码。

# Said beside the Saved logins line while they are copied.
settings-users-copying = 正在复制已保存的登录信息…

# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = 已复制 { $n } 条

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
# SAFETY: needs a human review before it ships
settings-users-nothing-moved =
    { $n ->
       *[other] 尚未迁移任何内容。请输入 { $names } 的密码。
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = 无法完成。请重试。

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = 正在检查账户……

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = 用户

# Under the Administrator line of the placeholder card.
settings-users-looking = 加载中……

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = 指纹

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = 添加指纹

# Name of the list for choosing which finger to add.
settings-users-fingers-which = 手指

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = 添加手指

# Name of the button that stops adding a finger.
settings-users-fingers-stop = 停止

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = 移除指纹

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = 已触摸 { $done }/{ $all } 次

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = 已划动 { $done }/{ $all } 次

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = 触摸，抬起，重复

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = 将手指划过读取器

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = 读取器没能读取。请再触摸一次。

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = 读取器没能读取。请再划一次。

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = 正在等待密码。请先不要触摸读取器。

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = 正在等待手机，然后是密码。请先不要触摸读取器。

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = 没有读到。请再次触摸，稍微用力按住并保持不动。

# While adding: a swipe was too short.
settings-users-fingers-retry-short = 滑动距离太短。请再滑一次，滑过整个读取器。

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = 手指没有居中。请将手指放在中间，再次触摸。

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = 请抬起手指，然后再次触摸。

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = 这根手指已经保存在读取器中（可能由其他系统保存），无法在这里显示。请换一根手指。

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = 已达到指纹数量上限。

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = 读取器已被拔出。

# Red words when another program is using the reader.
settings-users-fingers-busy = 另一个程序正在使用读取器。请稍后再试。

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = 未添加任何内容。未提供密码。

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = 一段时间内未检测到触摸，因此已停止添加。请再试一次。

# Red words when adding failed for any other reason.
settings-users-fingers-failed = 无法添加指纹。请再试一次。

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = 无法读取已保存的指纹。请再试一次。

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = 无法移除指纹，因此该指纹仍可解锁屏幕。请再试一次。

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = 指纹仍然保留。未提供密码。

# The names of the fingers.
settings-users-finger-right-index = 右手食指

settings-users-finger-left-index = 左手食指

settings-users-finger-right-thumb = 右手拇指

settings-users-finger-left-thumb = 左手拇指

settings-users-finger-right-middle = 右手中指

settings-users-finger-left-middle = 左手中指

settings-users-finger-right-ring = 右手无名指

settings-users-finger-left-ring = 左手无名指

settings-users-finger-right-little = 右手小指

settings-users-finger-left-little = 左手小指

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = 自动登录

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = 密钥环保持锁定

# Said beside a person after automatic login is turned on.
settings-users-auto-now = 自动登录

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = 询问密码
