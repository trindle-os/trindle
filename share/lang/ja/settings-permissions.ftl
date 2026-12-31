# machine translated (Japanese), not yet reviewed by a person.

# Settings: the Permissions page (src/settings/panels/permissions.rs).

## The Permissions page (src/settings/panels/permissions.rs)

# Name of the Permissions page, in the page list and as its heading.
settings-permissions-title = 権限
# Words people may search for to find the Permissions page, separated by spaces.
settings-permissions-keywords = 権限 許可 プライバシー flatpak flathub サンドボックス インターネット ネットワーク ファイル 音 マイク カメラ bluetooth 通知 プラグイン deb x11 xwayland 古いプログラム steam wine java 画面 ターミナル コンピューター thunderbolt usb4 ドック デバイス 外 お知らせ ダウンロード ダウンロードしたファイル
# Red words when a permission could not be changed and nothing more is known.
settings-permissions-not-changed = 許可を変更できませんでした。もう一度試してください。
# Words beside a plugin when its change was saved but the plugin could not be started again.
settings-permissions-plugin-not-restarted = 保存しましたが、Trindleはプラグインを再起動できませんでした。変更は次に起動したときに反映されます。
# Said beside an app, plugin or switch once a permission change is saved.
settings-permissions-saved = 保存しました
settings-permissions-version-and-note = { $version }。{ $note }
settings-permissions-next-opening = 保存しました。次に開くときから反映されます。
# A permission's name and what is true with it off, one after another in a card's help text: { $title } is the permission, { $words } what it means.
settings-permissions-title-and-words = { $title }：{ $words }
# Under the Allow older programs switch.
settings-permissions-older-why = それぞれ別々に動きます。オフにすると開けません。
# Heading of the card with the switch for older programs.
settings-permissions-older = 古いプログラム
# Label and tip of the switch that lets older programs open.
settings-permissions-allow-older = 古いプログラムを開く
# Help text on the Thunderbolt and USB4 card when the ports only carry screens.
settings-permissions-lets-in-screens = ポートは画面専用なので、どのデバイスもコンピューターのメモリに触れられません。確認することはありません。
# Help text on the Thunderbolt and USB4 card when the ports only carry USB and screens.
settings-permissions-lets-in-usb = ポートは USB と画面専用なので、どのデバイスもコンピューターのメモリに触れられません。確認することはありません。
# Help text on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-lets-in-all = ポートはすべてのデバイスを接続するので、確認することはありません。コンピューターのファームウェアで決まります。
# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry screens.
settings-permissions-short-screens = ポートを使うのは画面だけです。
# Under Nothing to ask on the Thunderbolt and USB4 card, when the ports only carry USB and screens.
settings-permissions-short-usb = ポートを使うのは USB と画面だけです。
# Under Nothing to ask on the Thunderbolt and USB4 card, when the firmware lets every device in.
settings-permissions-short-firmware = ファームウェアが、すべてのデバイスを接続します。
# Under a package's name: its version number is { $v }.
settings-permissions-version = バージョン { $v }
# Under a plugin's name when it asks for nothing: its version number is { $v }.
settings-permissions-version-asks-nothing = バージョン { $v }。何も求めません。
# Under a plugin's name, with no full stop, since more may follow: its version number is { $v }, and { $notes } lists what it may do that matters most, such as "it can act as you and it can type into your windows".
settings-permissions-version-notes = バージョン { $v }：{ $notes }
# Under a plugin's name: the words so far are { $sub }, then the ports it listens on in { $detail }.
settings-permissions-sub-listen = { $sub }。{ $detail }
# Red words when a Thunderbolt or USB4 device could not be forgotten.
settings-permissions-not-forgotten = デバイスを削除できませんでした。もう一度試してください。
# Heading of the Thunderbolt and USB4 card.
settings-permissions-thunder = ThunderboltとUSB4
# Help text of the Thunderbolt and USB4 card: { $about } is a further sentence, or nothing.
settings-permissions-thunder-about = 許可した Thunderbolt と USB4 のデバイスは、いつも確認なしで接続されます。もう一度確認させるには、デバイスを削除します。{ $about }
# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-ports = ポート
# Under The ports while the Thunderbolt and USB4 card is read.
settings-permissions-reading-ports = ポートを確認しています…
# Heading of a line on the Thunderbolt and USB4 card.
settings-permissions-devices-allowed = 許可したデバイス
# Under a line of the Thunderbolt and USB4 card while it is read.
settings-permissions-reading = 読み込み中…
# Heading of a line on the Thunderbolt and USB4 card while it is read.
settings-permissions-memory-apart = メモリの保護
# Heading of the line on the Thunderbolt and USB4 card when the computer has no such ports.
settings-permissions-no-ports = ThunderboltとUSB4のポートがありません
# Under Devices allowed when the computer has no Thunderbolt or USB4 ports.
settings-permissions-none-plug = その方法で接続するデバイスはありません。
# Heading of the line on the Thunderbolt and USB4 card when the ports let every device in.
settings-permissions-nothing-ask = 確認はありません
# Under Devices allowed when the ports let every device in themselves.
settings-permissions-every-one = すべてです。ポートが決めます。
# Help text of the Thunderbolt and USB4 card when the computer keeps devices away from memory.
settings-permissions-iommu = コンピューターはデバイスがほかのメモリに触れることも防ぐので、危険は小さくなります。削除したデバイスも、取り外すまでは接続されたままです。
# Help text of the Thunderbolt and USB4 card when the computer does not keep devices away from memory.
settings-permissions-no-iommu = 削除したデバイスも、取り外すまでは接続されたままです。もう一度差し込むと、また確認します。
# Heading of the line on the Thunderbolt and USB4 card that lists the devices.
settings-permissions-asked-before = 新しいデバイスは確認
# Red words when the list of allowed Thunderbolt devices could not be read: the reason is { $why }.
settings-permissions-devices-not-read = Trindleは許可したデバイスの一覧を読み込めませんでした：{ $why }
# Shown when no Thunderbolt or USB4 device has been allowed always.
settings-permissions-no-device = 許可したデバイスはまだありません
# Tip of the button that forgets an allowed Thunderbolt or USB4 device.
settings-permissions-forget-device = デバイスを外す
# Name given to a Thunderbolt or USB4 device that has none.
settings-permissions-a-device = Thunderboltデバイス
# Under an allowed device's name when its maker is not known.
settings-permissions-may-always = いつでも接続できます
# Under an allowed device's name: the maker is { $vendor }.
settings-permissions-made-by = 製造元：{ $vendor }。いつでも接続できます。
# Headline while the list of apps is being read.
settings-permissions-reading-apps = アプリが使えるものを確認しています…
# Headline while Flatpak is still answering: how many apps are listed.
settings-permissions-reading-each =
    { $n ->
       *[other] { $n } 個のアプリが使えるものを確認しています…
    }
# Headline when no app or plugin is kept in a box of its own.
settings-permissions-no-apps = 専用の箱で動くアプリやプラグインはありません
# Headline when exactly one app is kept in a box of its own.
settings-permissions-one-app = 1つのアプリが専用の箱の中で動き、権限で許可したものだけを使えます。
# Headline: how many apps and plugins are kept in a box of their own.
settings-permissions-many-apps =
    { $n ->
       *[other] { $n } 個のアプリとプラグインがそれぞれ専用の箱の中で動き、権限で許可したものだけを使えます。
    }
# Heading of the card for apps from Flathub.
settings-permissions-flathub-apps = Flathubのアプリ
# Heading of the card for programs installed in their own folder.
settings-permissions-own-folder = プログラム
# Heading of the card for plugins.
settings-permissions-plugins = プラグイン
# Heading of the card for AppImages.
settings-permissions-appimages = AppImage
# Heading of the card for programs started from Folders.
settings-permissions-from-folders = Foldersから起動
settings-permissions-other = その他の設定
# Under a kind of app on the Permissions page when none is installed.
settings-permissions-none-installed = インストールされていません
# Under a kind of app on the Permissions page when none has been run.
settings-permissions-none-run = まだありません
settings-permissions-kind-tip = アプリの種類
# Help text of the Plugins card (the information button).
settings-permissions-plugins-about = プラグインは制限がかかった状態で始まり、許可できるのはプラグインが求めたものだけです。バックグラウンドで動くプラグインは、変更するとすぐに再起動します。
# Typing codes card: every short code Trindle swaps for words as words are typed.
settings-permissions-codes = 入力コード
settings-permissions-codes-about = 入力中に Trindle が言葉に置き換える短いコードです。それぞれ、元のプラグインが表示されます。
settings-permissions-codes-none = 有効なコードはありません
# Line on the typing codes card when the plugins folder could not be read: the list may be missing codes.
settings-permissions-codes-unread-line = プラグインのフォルダーを読み込めませんでした
# Red words under that line.
settings-permissions-codes-unread = Trindleはプラグインのフォルダーを読み込めなかったため、表示されないコードがあるかもしれません。
# Button on a plugin's row: stops that plugin's codes.
settings-permissions-codes-off = { $name } のコードをオフにする
settings-permissions-codes-count =
    { $n ->
       *[other] { $n } 個のコード、{ $id }
    }
# A code's second line: what it types and who owns it.
settings-permissions-code-types = { $name } 用に「{ $words }」と入力します
settings-permissions-codes-more =
    { $n ->
       *[other] ほかに { $n } 個のコードが有効です
    }

## Programs outside a box, and downloaded files (src/settings/panels/outside_card.rs)

# Heading of the card for programs that are not in a box.
settings-outside-heading = 箱の外
# Help text of that card (the information button): what Trindle can and cannot do for them.
settings-outside-about = Trindle は数秒ごとに確認し、見つけたものを知らせます。こうしたプログラムを止めることはできず、一瞬だけ動くものは見逃すことがあります。箱の中のプログラムは、その箱が許すものだけを使えます。
# Label of the switch for the notice about the network.
settings-outside-network = ネットワーク使用を通知
# Label of the switch for the notice about the person's files.
settings-outside-files = ファイルアクセスを通知
# Tip of the round button that makes a program be said again; { $name } is the program.
settings-outside-forget = { $name } を外す
# Under a program marked fine for the network.
settings-outside-fine-network = ネットワークを使っても通知されません。
# Under a program marked fine for the person's files.
settings-outside-fine-files = ファイルを開いていても通知されません。
# The line in the card when no program is marked fine.
settings-outside-no-fine = 無視しているプログラムはありません
# Heading of the card for downloaded files.
settings-downloads-heading = ダウンロードしたファイル
# Help text of that card (the information button).
settings-downloads-about = ダウンロードフォルダー内のファイルと、ブラウザーがダウンロードしたと記録したファイルは、箱の中で開きます。開くプログラムにはそのファイルだけが読み取り専用で渡され、インターネットやフォルダーは使えません。ブラウザー自身の「開く」ボタンは対象外です。そのボタンはプログラムを直接起動します。
# Label of the switch that opens downloaded files in a box.
settings-downloads-box = 箱の中で開く
# Tip of the switch that opens one type of downloaded file as normal; { $kind } is the type, such as pdf.
settings-downloads-normal = { $kind } ファイルを通常どおり開く
# Name of a file type in the list; { $kind } is the ending, such as pdf.
settings-downloads-type = { $kind } ファイル
# The line in the card when no downloaded file has been opened in a box yet.
settings-downloads-none = 種類はまだありません

# Behind the i beside a box's folders switch (AppImages and programs started from Folders); "this" and "it" are that switch.
settings-permissions-files-off-about = これがオフのとき、アプリが受け取るのは、そのアプリで開いたファイルだけです。ほかの場所に保存するには、オンにする必要があります。
