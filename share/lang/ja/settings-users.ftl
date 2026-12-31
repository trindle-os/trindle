# machine translated (Japanese), not yet reviewed by a person.

# Settings: the Users page (src/settings/panels/users.rs).

## The Users page (src/settings/panels/users.rs)

# Name of the Users page, in the page list and as its heading.
settings-users-title = ユーザー
# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = アカウント ユーザー 人 パスワード 写真 画像 管理者 accounts people password picture photo administrator 指紋 指紋リーダー fingerprint finger reader
# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = パスワードの入力を待っています…
# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = 管理者がいないため、全員のためにインストールや変更をできる人がいません。
# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = コンピューターを使うのは1人で、その人が管理者です。
# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = コンピューターを使うのは1人です。
# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
       *[other] コンピューターを使うのは { $n } 人です。ログイン中の人が管理者です。
    }
# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
       *[other] コンピューターを使うのは { $n } 人で、そのうち1人が管理者です。
    }
# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
       *[other] コンピューターを使うのは { $n } 人で、そのうち { $a } 人が管理者です。
    }
# Under a person's name on their card when the card is yours.
settings-users-this-is-you = ログイン中
# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = ログイン名
# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = 写真を選ぶ
# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = 写真
# Tip of the round button on a person's card that changes their password.
settings-users-change-password = パスワードを変更
# Tip of the round button on a person's card that deletes them and their files.
settings-users-delete = アカウントとファイルを削除
# Said beside a person once they are deleted.
settings-users-deleted = 削除しました
# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
settings-users-administrator = 管理者
# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = 使用中のアカウントから管理者権限は外せません。
# Said beside a person after they are made an administrator.
settings-users-admin-now = 管理者になりました
# Said beside a person after they stop being an administrator.
settings-users-admin-no-longer = 管理者ではなくなりました
# Typing box in the change password form, for your own current password.
settings-users-current-password = 現在のパスワード
# Typing box in the change password form for the new password.
settings-users-new-password = 新しいパスワード
# Typing box in the change password form where the new password is typed again.
settings-users-again = パスワードを再入力
# Button in the change password form that saves the new password.
settings-users-save = 保存
# Spoken name of the Save button in the change password form.
settings-users-save-new = パスワードを保存
# Tip of the button that closes a form on the Users page without saving.
settings-users-cancel = キャンセル
# Red words in the change password form when your current password was left empty.
settings-users-need-current = 保存したログインが使い続けられるよう、現在のパスワードも入力してください。
# Red words in the change password form when the new password is too short.
settings-users-at-least-8 = 8文字以上にしてください。
# Red words in the change password form when the two new passwords differ.
settings-users-no-match = パスワードが一致しません。
# Said beside a person once their password is changed.
settings-users-password-changed = パスワードを変更しました
# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = パスワードは変更しましたが、保存したログインは古いパスワードのままです。
# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = PNG、JPG、WebP のいずれかの画像を選んでください。
# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = 写真を変更できませんでした。もう一度試してください。
# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = 写真はログイン画面に出ますが、Trindleは他のプログラムと共有できませんでした。
# Heading of the form for adding a person.
settings-users-add-someone = 人を追加
# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = 新しいアカウント
# Typing box in the Add someone form for the person's full name.
settings-users-full-name = フルネーム
# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = ログイン名(小文字)
# Typing box in the Add someone form for the first password.
settings-users-password = パスワード
# Tip of the button that adds the new person.
settings-users-add-this = 人を追加
# Red words when the login name typed is not allowed.
settings-users-login-rules = ログイン名は、小文字と数字で、最初は文字にします。
# Red words when the new person's password is too short.
settings-users-password-8 = パスワードは8文字以上必要です。
# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } はすでにあります。
# Heading of the Saved logins card.
settings-users-saved-logins = 保存したログイン
# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = Trindleのキーリング内
# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = GNOMEのキーリング内
# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = ログイン時にTrindleは移せませんでした。
# Tip of the button that moves saved logins to Trindle's keyring.
settings-users-move-keyring = Trindleのキーリングへ移す
# Typing box for your password in the form for moving saved logins.
settings-users-your-password = ログインパスワード
# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = 今すぐ移す
# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
settings-users-password-for = { $name } のパスワード
# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = ログインパスワードを入力してください。
# Said beside the Saved logins line while they are copied.
settings-users-copying = 保存したログインをコピーしています…
# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = { $n } 件をコピーしました
# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
settings-users-nothing-moved =
    { $n ->
       *[other] まだ何も移していません。{ $names } のパスワードを入力してください。
    }
# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = 完了できませんでした。もう一度試してください。
# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = アカウントを確認しています…
# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = ユーザー
# Under the Administrator line of the placeholder card.
settings-users-looking = 読み込み中…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = 指紋

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = 指紋を追加

# Name of the list for choosing which finger to add.
settings-users-fingers-which = 指

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = 指を追加

# Name of the button that stops adding a finger.
settings-users-fingers-stop = 中止

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = 指紋を外す

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $all } 回中 { $done } 回タッチ

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $all } 回中 { $done } 回スライド

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = 触れて、離して、繰り返す

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = リーダーの上で指をスライドしてください

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = 読み取れませんでした。もう一度触れてください。

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = 読み取れませんでした。もう一度スライドしてください。

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = パスワードを待っています。まだリーダーに触れないでください。

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = スマートフォンの後、パスワードを待ちます。まだリーダーに触れないでください。

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = 読み取れませんでした。少し強めに押し当て、動かさずにもう一度触れてください。

# While adding: a swipe was too short.
settings-users-fingers-retry-short = スワイプが短すぎます。端から端まで、もう一度スワイプしてください。

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = 指が中央にありません。指を中央に当てて、もう一度触れてください。

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = 指を離してから、もう一度触れてください。

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = その指は、別のシステムによるものかもしれませんが、すでにリーダーに保存されていて、ここには表示できません。別の指を試してください。

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = 指紋の上限数に達しました。

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = リーダーが取り外されました。

# Red words when another program is using the reader.
settings-users-fingers-busy = ほかのプログラムがリーダーを使っています。しばらくしてからもう一度お試しください。

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = 何も追加していません。パスワードが入力されませんでした。

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = しばらく指が触れなかったため、追加を中止しました。もう一度試してください。

# Red words when adding failed for any other reason.
settings-users-fingers-failed = 指紋を追加できませんでした。もう一度試してください。

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = 保存済みの指紋を読み取れませんでした。もう一度試してください。

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = 指紋を削除できなかったため、まだ画面のロックを解除できます。もう一度試してください。

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = 指紋はまだ保存されています。パスワードが入力されませんでした。

# The names of the fingers.
settings-users-finger-right-index = 右手の人差し指

settings-users-finger-left-index = 左手の人差し指

settings-users-finger-right-thumb = 右手の親指

settings-users-finger-left-thumb = 左手の親指

settings-users-finger-right-middle = 右手の中指

settings-users-finger-left-middle = 左手の中指

settings-users-finger-right-ring = 右手の薬指

settings-users-finger-left-ring = 左手の薬指

settings-users-finger-right-little = 右手の小指

settings-users-finger-left-little = 左手の小指

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = 自動ログイン

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = キーリングはロックされたまま

# Said beside a person after automatic login is turned on.
settings-users-auto-now = 自動的にログインします

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = パスワードを要求します
