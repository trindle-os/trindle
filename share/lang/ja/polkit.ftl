# machine translated (Japanese), not yet reviewed by a person.

# Trindle's administrator password question, the box that asks for the
# password when a step needs the administrator (polkit's agent in src/polkit).
#
# Rules for new words: one key for each, a comment above saying where it is
# shown, sentence case, UK English, no em dashes, and never written inline in
# the code. Keys start with the part of Trindle that shows them.

## The password question (src/polkit/mod.rs)

# Heading of the card asking for the administrator's password.
polkit-title = 管理者のパスワード
# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = { $user } のパスワード
# Button that lets the step go ahead once the password is typed.
polkit-allow = 許可
# Button that stops the step and closes the question.
polkit-cancel = キャンセル
# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = パスワードが正しくありません。もう一度入力してください。
# Name a screen reader speaks for the password question window.
polkit-spoken = パスワード
# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
       *[other] ほかに { $n } 件の要求が待っています。
    }

## Why Drives asks (src/polkit/mod.rs)

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Drivesが空きを作る前にスナップショットを取るため、管理者のパスワードが必要です。
# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Drivesが空きを作る間スワップファイルをオフにするため、管理者のパスワードが必要です。
# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Drivesがスワップファイルをもう一度オンにするため、管理者のパスワードが必要です。

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = 自動更新をオンにする

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = 自動更新をオフにする

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = ユーザー { $name } を追加

polkit-step-password = { $name } のパスワードを変更

polkit-step-admin-on = { $name } を管理者にする

polkit-step-admin-off = { $name } の管理者権限を外す

polkit-step-delete = ユーザー { $name } とそのファイルを削除

polkit-step-face = { $name } の画像を変更

polkit-step-face-remove = { $name } の画像を削除
polkit-step-hands-clicker = ログイン時にクリック補助をオンのままにする
polkit-step-hands-plugin = { $name } のマウスとキーボードの選択を保存

polkit-step-chip-reseal = チップによるディスク解除を更新

polkit-step-locale = 言語 { $name } を追加

polkit-step-locale-remove = 言語 { $name } を削除

polkit-step-hostname = コンピューター名を { $name } に変更

polkit-step-apt-refresh = Debian の更新を確認

polkit-step-apt-upgrade = Debian パッケージと Trindle を更新

polkit-step-apt-upgrade-named =
    { $count ->
       *[other] Debian パッケージ { $count } 個と Trindle を更新: { $names }
    }

polkit-step-apt-upgrade-debian = Debian パッケージを更新

polkit-step-apt-upgrade-debian-named =
    { $count ->
       *[other] Debian パッケージ { $count } 個を更新: { $names }
    }

polkit-step-apt-upgrade-trindle = Trindle を更新

polkit-step-source-add = { $name } をインストール

polkit-step-source-custom = ソフトウェアソース { $name } を追加

polkit-step-source-remove = { $name } を削除

polkit-step-charge-limit-on = 充電を80%に制限

polkit-step-charge-limit-off = 100%までの充電を許可

polkit-step-boot-menu-shown = 起動メニューを表示

polkit-step-boot-menu-hidden = 起動メニューを非表示

polkit-step-update-checks-on = 更新の確認をオンにする

polkit-step-update-checks-off = 更新の確認をオフにする

polkit-step-security-updates-on = 自動セキュリティ更新をオンにする

polkit-step-security-updates-off = 自動セキュリティ更新をオフにする

polkit-step-radio-wifi = Wi-Fi をオンにする

polkit-step-radio-bluetooth = Bluetooth をオンにする
polkit-step-bluetooth-off = Bluetooth をオフにする
polkit-step-bluetooth-hide = このコンピューターを他のデバイスから隠す

polkit-step-firewall-sharing-on = ほかのコンピューターから共有フォルダーへの接続を許可

polkit-step-firewall-sharing-off = ほかのコンピューターから共有フォルダーへの接続を停止

polkit-step-firewall-on = ファイアウォールをオンにする

polkit-step-firewall-off = ファイアウォールをオフにする

polkit-step-firewall-plugin = プラグイン { $name } のファイアウォールポートを開く

polkit-step-firewall-plugin-close = プラグイン { $name } のファイアウォールポートを閉じる

polkit-step-firewall-port-open = ファイアウォールポート { $name } を開く

polkit-step-firewall-port-close = ファイアウォールポート { $name } を閉じる

polkit-step-firmware-update = ファームウェアを更新

polkit-step-firmware-update-named = { $names } のファームウェアを更新

polkit-step-tailscale-on = Tailscale をオンにする

polkit-step-tailscale-off = Tailscale をオフにする

polkit-step-remove = { $name } を削除

polkit-step-install = { $name } をインストール

polkit-step-flatpak-on = Flatpak をインストール

polkit-step-flatpak-off = Flatpak とそのアプリを削除

polkit-step-wifi-driver-install = Wi-Fi ドライバーをインストール


polkit-step-dns-on = プライベート DNS をオンにする

polkit-step-dns-off = プライベート DNS をオフにする

polkit-step-dns-allow = { $name } を常にブロックしない

polkit-step-dns-block = { $name } を再びブロック

polkit-step-dns-provider = プライベート DNS に { $name } を使用

polkit-step-plugin-catalogue-restart = プラグインカタログを再起動

polkit-step-snapshot-create = スナップショットを取る

polkit-step-snapshot-delete = スナップショット { $name } を削除

polkit-step-snapshot-restore = スナップショット { $name } を復元

polkit-step-snapshot-forget = 復元後に残したシステムを削除

polkit-step-zram-on = 圧縮メモリをオンにする

polkit-step-zram-off = 圧縮メモリをオフにする

polkit-step-home-snapshots-on = ホームフォルダーのスナップショットをオンにする

polkit-step-home-snapshots-off = ホームフォルダーのスナップショットをオフにする

polkit-step-home-snapshots-keep = ホームフォルダーのスナップショットの保存期間を変更

polkit-step-home-snapshots-clear = ホームフォルダーのスナップショットをすべて削除

polkit-step-split-lock-on = スプリットロックの減速をオンにする

polkit-step-split-lock-off = スプリットロックの減速をオフにする

polkit-step-games-drive = ゲーム用にドライブを使用

polkit-step-games-drive-forget = ゲーム用のドライブの使用を停止

polkit-step-voice-install = Voice をインストール

polkit-step-voice-remove = Voice を削除

polkit-step-voice-tools-remove = Voice のツールを削除

polkit-step-mount = 共有 { $name } をマウント

polkit-step-unmount = 共有 { $name } をアンマウント

polkit-step-unmount-all = すべての共有をアンマウント

polkit-step-sharing-setup = フォルダー共有を設定

polkit-step-sharing-password = 共有のパスワードを変更

polkit-step-read-only-on = システム保護をオンにする

polkit-step-read-only-off = システム保護をオフにする

# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = システム設定を変更

# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } ほか { $n } 件

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = { $name } を管理者として実行

# The live system's installer asking for the password.
polkit-run-installer = Trindle をインストール

# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = プラグイン { $name } を管理者として実行

# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what }（要求元: { $asker }）

# When only the program that asked is known.
polkit-asked-only-by = { $asker } への管理者アクセス

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = { $name } を自動的にログインさせる

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = { $name } の自動ログインを停止

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = ディスクの解除をチップへ移行

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = ディスクのパスワードを設定

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = スマートフォン用コードを表示
polkit-step-chip-repair = 起動ファイルを修復
polkit-step-smb-new = これまで使ったことのないコンピューターの共有フォルダーを開く
polkit-step-smb-outside = ローカルネットワーク外の共有フォルダーを開く
polkit-step-hands-clicker-off = クリック補助をオフにする
polkit-step-hands-plugin-drop = { $name } のマウスとキーボードの選択を削除

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = 読み上げをオンにする
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = スクリーンキーボードをオンにする
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = { $name } を本物のキーボードまたはマウスとして扱う
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = { $name } をペアリング
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = キーボード { $name } をペアリング
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = マウス { $name } をペアリング
polkit-ask-forget = { $name } を外す
polkit-pair-code = キーボードで入力し、Enter を押す
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = このコンピューターを他のデバイスから見えるようにする
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = { $name } にキーボード、マウス、クリップボードの操作を許可
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = { $name } に別のコンピューターとのマウスとキーボードの共有を許可
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = { $name } を AI プログラムと共有
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = パスワード
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = パスワードが入力されていません
