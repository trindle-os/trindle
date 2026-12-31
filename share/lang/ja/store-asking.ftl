# machine translated (Japanese), not yet reviewed by a person.

# Apps: the permission window (src/store/asking.rs).

## The permission window (src/store/asking.rs)

# Heading of the permission window, naming the app.
store-ask-title = { $app } の権限
# Under the list of switches in the permission window when all start off.
store-ask-above-off = まだ何も許可されていません
# Tip of the button that turns every switch on.
store-ask-allow-all = すべて許可
# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = 選択を保存
store-first-title = { $app } に許可されていること
store-first-asks = 先に確認する
store-first-may-record = 使われる可能性あり
store-first-next = 次に開くときから
store-first-close = 閉じる
store-mic-asks = { $app } にマイクの使用を許可しますか？
store-mic-late = { $app } は待機を終えました。許可した後、{ $app } でもう一度試してください。
store-mic-never = 今後も許可しない
store-mic-allow = 許可
store-mic-always = 常に許可
store-sandbox-did-not-open = { $app } はサンドボックス内で開きませんでした
store-sandbox-off-can = サンドボックスをオフにすると、{ $app } はこのアカウント内のすべてを読み取り、変更、削除でき、ほかのアプリに許可されている内容も変更できます。
store-sandbox-on-may-not = オンのままでは、{ $app } は開かない可能性があります。
store-sandbox-turn-off = サンドボックスをオフにしますか？
store-sandbox-flathub-can = Flatpak が許可できるすべてを与えると、{ $app } はこのアカウント内のすべてを読み取り、変更、削除でき、ほかのアプリに許可されている内容も変更できます。サンドボックスなしと同じではなく、それでも足りない可能性があります。
store-sandbox-flathub-may-not = 許可しないと、{ $app } は開かない可能性があります。
store-sandbox-flathub-allow = Flatpak が許可できるすべてを許可しますか？
store-sandbox-from-flathub = { $app }（Flathub から）
store-sandbox-no = いいえ
store-sandbox-yes = はい
store-sandbox-not-saved = 保存できませんでした
store-sandbox-from-debian = { $package } { $version }（Debian から）
store-sandbox-from-github = { $package } { $version }（github.com/{ $repo } から）
store-sandbox-from-file = { $package } { $version }（ファイルから）
store-sandbox-from-image = { $file }（ファイルから）
store-sandbox-where = サンドボックスは「設定」の「権限」でオフにできます。
store-sandbox-flathub-where = 「設定」の「権限」で、さらに許可できます。
store-boxed-not-there = { $app } はこのコンピューターにありません
store-boxed-not-there-package = アンインストールされましたが、ランチャーが残っていました。
store-boxed-not-there-file = ファイルがなくなっています: { $file }
store-boxed-did-not-open = { $app } は開きませんでした
store-boxed-part-missing = 必要なものが不足しています。
store-boxed-older-off = { $app } には古い方式のウィンドウが必要かもしれません
store-boxed-older-off-where = このアプリでは、「設定」の「権限」でオフになっています。
store-boxed-files-refused = { $n ->
       *[other] { $app } に { $n } 個のファイルは渡されませんでした
    }
store-boxed-files-refused-why = リンクとシステムファイルは、アプリに渡されることはありません。
store-boxed-no-bus = { $app } は一部が欠けた状態で開きました
store-boxed-no-bus-why = ファイル選択の画面、トレイアイコン、通知は使えません。
store-boxed-launchers-left = 別のプログラムと名前が同じか、箱の中で実行できないため、アプリに追加しませんでした: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } はリンクを開けませんでした
store-link-no-browser = ブラウザーが選択されていません。「設定」の「既定のアプリ」で選択できます。
store-link-no-mail = メールアプリが選択されていません。「設定」の「既定のアプリ」で選択できます。
store-link-no-app = { $kind } リンクを開くアプリがありません。
store-link-not-started = { $opener } は起動しませんでした。
store-link-kind = その種類のリンクはサンドボックスから開けません。
store-link-many = 一度に開くリンクが多すぎます。
store-link-asks = { $app } が { $opener } を開こうとしています
store-link-open = 開く
