# machine translated (Japanese), not yet reviewed by a person.

## What an app can be allowed to do. Each permission has a name (said after
## "asks for", as in "Weather asks for the internet and sound"), a title, and
## for some a warning.

access-network-name = インターネット
access-sound-name = サウンド
access-microphone-name = マイク
access-camera-name = カメラ
access-sound-and-microphone-name = サウンドとマイク
access-files-name = ドキュメント、ダウンロード、ピクチャ、ミュージック、ビデオ、デスクトップの各フォルダー

access-home-name = ホームフォルダー内のすべて(隠し設定ファイルを含む)
access-devices-name = カメラと、つないだその他の機器
access-bluetooth-name = ヘッドホンなどの Bluetooth 機器
access-notifications-name = 通知
access-background-name = ログイン時の自動起動
access-screen-name = 画面の画像、コピーした内容、キーボードとしての入力
access-x11-name = 古い方式でのウィンドウ表示(他の古いアプリや、その中の入力を見られるようになります)
access-computer-name = 枠の外での動作(アカウントが使えるものすべてに触れられます)
access-control-name = キーボード、マウス、クリップボードの操作
access-capture-name = マウスとキーボードを別のコンピューターと共有すること
access-copied-name = コピーしたファイル
access-summon-name = キーを押したときのように、全画面ウィンドウの上にリングを開くこと
# Shown instead of access-summon-name when the desktop has the bar.
access-summon-name-bar = キーを押したときのように、全画面ウィンドウの上にバーのメニューを開くこと
access-listen-name = ローカルネットワーク上の他のコンピューターからのアクセス
access-home-network-name = ローカルネットワーク上の機器だけ
access-usb-devices-name = スキャナーと USB 機器
access-expand-name = 入力中の短縮コードの展開
access-accessibility-name = すべてのウィンドウの読み上げ
access-float-name = 画面上でウィンドウより手前にボタンを表示し続けること
access-type-name = ボタンかショートカットが押された後、使用中のウィンドウへの言葉の入力とコピー
access-selection-name = ショートカットかボタンが押された直後に、一度だけ行う選択中の文字の読み取り
access-unnamed-name = 名前のないもの
access-flathub-everything-name = Flatpak が許可できるすべて
access-flathub-everything-warning = Flatpak が許可できるすべてを与えると、このアカウント内のすべてを読み取り、変更、削除でき、ほかのアプリに許可されている内容も変更できます。サンドボックスなしと同じではありません。
access-sandbox-off-name = サンドボックスをオフにして開くこと
access-sandbox-off-warning = サンドボックスをオフにすると、このアカウント内のすべてを読み取り、変更、削除でき、ほかのアプリに許可されている内容も変更できます。その場合、設定はサンドボックスではなくホームフォルダーに保存されます。

access-control-warning = キーボードの前にいる人と同じように、入力、クリック、コピーした内容の読み取りを行います。信頼できるプラグインにだけ許可してください。
# Said under control in the permission window for a plugin with a part that runs from login.
# SAFETY: needs a human review before it ships
access-control-background = バックグラウンドで動く部分は、いつでもマウスを動かして入力できます。
access-capture-warning = ポインターが別のコンピューターにある間、入力やクリックはすべてプラグインに送られます。信頼できるプラグインにだけ許可してください。
access-copied-warning = 許可されている間、コピーされたファイルだけを読み取り、ほかは読み取りません。信頼できるプラグインにだけ許可してください。
access-summon-warning = 入力をすべて受け取るリングを、キー操作なしでゲームや映画の上に重ねます。信頼できるプラグインにだけ許可してください。
# Shown instead of access-summon-warning when the desktop has the bar.
access-summon-warning-bar = 入力をすべて受け取るバーのメニューを、キー操作なしでゲームや映画の上に重ねます。信頼できるプラグインにだけ許可してください。
access-home-network-warning = ルーターを含め、ローカルネットワーク上のすべての機器と通信しますが、インターネットとは通信しません。信頼できるプラグインにだけ許可してください。
access-usb-devices-warning = 起動時につながっているスキャナーと画像機器を使い、他の USB 機器は使いません。信頼できるプラグインにだけ許可してください。
access-expand-warning = Trindle が入力を見てプラグインの短縮コードを探し、その言葉を入力します。プラグインに入力内容は見えません。信頼できるプラグインにだけ許可してください。
access-accessibility-warning = 画面にあるものをすべて読み取ります。他のスクリーンリーダーと同じく、他のウィンドウのボタンを押したり文字を入力したりもしますが、専用のキーボードやマウスはありません。信頼できるプラグインにだけ許可してください。
# SAFETY: needs a human review before it ships
access-type-warning = ボタンまたはショートカットを押してから十分間、使用中のウィンドウに入力し、コピーした内容を置き換えます。入力やコピーの内容は一切見ません。信頼できるプラグインにだけ許可してください。
# SAFETY: needs a human review before it ships
access-selection-warning = ボタンまたはショートカットを押すたびに、五秒以内に一度だけ、あらゆるウィンドウの選択中の文字を読み取ります。内容は非公開の場合があります。変更はできません。信頼できるプラグインにだけ許可してください。

## Titles (for a tooltip) and the line under a switch, which says what switching it off means.
access-network-title = インターネット
access-sound-title = サウンドを再生
access-microphone-title = マイク
access-camera-title = カメラ
access-sound-and-microphone-title = サウンドを再生し、マイクを使う
access-files-title = ドキュメント、ダウンロード、ピクチャ、ミュージック、ビデオ、デスクトップの各フォルダー
access-home-title = ホームフォルダー内のすべて(隠し設定ファイルを含む)
access-devices-title = カメラとその他の機器
access-bluetooth-title = Bluetooth 機器
access-notifications-title = 通知を表示
access-background-title = ログイン時に起動
access-screen-title = 画面の画像を撮り、コピーした内容を読み、キーボードとして入力する
access-x11-title = 古い方式でウィンドウを表示する(他の古いアプリや、その中の入力を見られるようになります)
access-computer-title = 枠の外で動作する(アカウントが使えるものすべてに触れられます)
access-sandbox-off-title = サンドボックスをオフにして開く
access-flathub-everything-title = Flatpak が許可できるすべて
access-control-title = キーボード、マウス、クリップボードを操作する
access-capture-title = マウスとキーボードを共有
access-copied-title = コピーしたファイルを読む
access-summon-title = キーを押したときのように、全画面ウィンドウの上にリングを開く
# Shown instead of access-summon-title when the desktop has the bar.
access-summon-title-bar = キーを押したときのように、全画面ウィンドウの上にバーのメニューを開く
access-listen-title = ローカルネットワークから到達可能
access-home-network-title = ローカルネットワークへのアクセス
access-usb-devices-title = スキャナーと USB 機器を使う
access-expand-title = 短縮コードを展開
access-accessibility-title = ウィンドウを読み上げる
# SAFETY: needs a human review before it ships
access-float-title = 画面にボタンを表示し続ける
# SAFETY: needs a human review before it ships
access-type-title = 使用中のウィンドウに言葉を入力してコピー
# SAFETY: needs a human review before it ships
access-selection-title = 選択中の文字を読み取る
access-unnamed-title = 名前のないアクセス

## The few words on a plugin's row of the Permissions page.
access-note-acts-as-you = キーボードの前にいる人として操作
access-note-home-network = ローカルネットワーク上のすべての機器に接続
access-note-usb-devices = スキャナーと画像機器を使用
access-note-expand = ウィンドウに入力
access-note-sandbox-off = サンドボックスはオフ
access-note-flathub-everything = Flatpak が許可できるすべて
access-note-selection = 選択中の文字を読み取り
access-note-accessibility = 画面にあるものをすべて読み取り

access-listen-detail = { $ports }。ローカルネットワーク上のコンピューターからのみ。インターネットの許可も必要です。

## A request that is unusual for the kind of app that makes it.
access-unusual = { $kind }としては珍しい要求です。アプリの入手元を信頼できる場合だけ許可してください。
access-kind-terminal = ターミナル
access-kind-calculator = 電卓
access-kind-photo = 写真アプリ
access-kind-text-editor = テキストエディター
access-kind-browser = ウェブブラウザー
access-kind-office = オフィスアプリ
access-kind-graphics = グラフィックアプリ
access-kind-game = ゲーム
access-kind-sound-video = サウンドとビデオのアプリ
access-kind-programming = プログラミングツール
access-kind-utility = ユーティリティ
access-kind-other = そのようなアプリ
