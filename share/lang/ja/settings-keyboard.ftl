# machine translated (Japanese), not yet reviewed by a person.

# Settings page "Keyboard and mouse": layouts, Caps Lock, changed keys, programs' keyboards, game controllers, mouse and touchpad. The names of keys that a person types (Escape, Ctrl, Caps Lock) are read by the program and are not here.

## Page (src/settings/panels/keyboard.rs)

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = キーボードとマウス
# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = キーボード マウス 配列 言語 入力 キャップスロック 画面キーボード ボタン リング タッチパッド ポインタ 速度 タップ クリック スクロール ホイール 遅く 速く ナチュラル 左利き プラグイン ショートカット キー 割り当て 変更 入れ替え Ctrl Escape Super Alt Mac サイドボタン プログラム keyd layout caps lock keyboard mouse touchpad
## Top sentence

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = { $layout } で入力しています。
# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt と Shift で { $layout } に切り替わります。
# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Caps Lock は何もしません。
# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Caps Lock は { $key } として動きます。
# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = もう 1 つの Ctrl
# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape
# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace
# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = キーボード配列の一覧がありません。
# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = キーボード
# Heading of the line in that card.
settings-keyboard-no-list-heading = キーボード配列の一覧を使えません
# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = 入れるには、次を実行してください: sudo apt install xkb-data
# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
       *[other] { $n } 個のキーとボタンを変更しています。
    }

## Layout

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = 配列
# Heading of the layout line, and the name of its list.
settings-keyboard-layout = 配列
# Heading of the variant line, and the name of its list.
settings-keyboard-variant = バリアント
# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = 標準
# First choice in the list of second layouts: no second layout.
settings-keyboard-none = なし
# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = 切り替え先
# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = 使用中

## Other keys

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Caps Lock
# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = もう 1 つの Ctrl
# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape
# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace
# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = 何もしない
# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Caps Lock キー
# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = リングのキーボードボタン
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = バーのキーボードボタン
# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = その他のキー
## Keys and buttons

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = プログラムは変更できません。
# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = 変更するキーかマウスボタンを押してください。
# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = キーが押されなかったので、何も追加していません。
# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = 代わりに使うキーを入力してください。たとえば Escape や Ctrl+C です。何もしないなら Nothing と入力します。
# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle はどのキーか判別できませんでした。代わりに一覧からキーを選んでください。
# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = すべてのキーボードとマウス
# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = 下の変更が優先されます
# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = { $key } を変更する対象
# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = { $key } の変更後
# Name of the bin button that takes a change away.
settings-keyboard-take-away = 変更を取り消す
# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = { $n } 行目は無視しました: { $why }
# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = 変更したキーを読み取れませんでした
# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = Trindle が変更を読み取れるまで、キーは通常どおり動きます。{ $why }
# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = 変更したキーを読み取れなかったため、保存できませんでした。何も変更していません。
# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = キーかボタン
# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = キーかボタンを押す
# Heading of the line for changing a key or button.
settings-keyboard-keys-add = キーを変更
# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = { $key } はすでに変更しています。
# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = キーとボタン
# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = どのキーやマウスボタンにも、別の働きを持たせられます。別のキーやボタンにしたり、Ctrl+C のように同時に押すキーにしたり、H、I のように順に押すキーにしたりできます。何もしないようにもできます。軽く押したときと長押ししたときで別の働きにもできます。たとえば、軽く押すと Escape、長押しすると Ctrl です。ログイン画面からどこでも使えます。Ctrl、Alt と F キーを同時に押すと、いつでもテキストコンソールが開きます。そこで trindle-settings --keys default と入力すると、すべてのキーが元に戻ります。

## Ready-made swaps

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = Ctrl と Caps Lock を入れ替える
# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Caps Lock: 軽く押すと Escape、長押しで Ctrl
# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = Escape と Caps Lock を入れ替える
# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = Alt と Super を入れ替える (Mac のキーボードと同じ)
# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = マウスのサイドボタンでコピーと貼り付け

## Programs' keyboards and mice

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
settings-keyboard-made-switch = { $name } を信頼する
# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = 今のところありません
# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = プログラムが作ったデバイス
# Words behind the i of that card.
settings-keyboard-made-about = キー割り当てツールやゲームランチャーは、独自のキーボードやマウスを作ることがあります。そのキーやクリックで入力や操作はできますが、シャットダウンや許可のような保護されたボタンは押せず、コンピューターの前の人に向けた質問にも答えられません。オンにすると、保護されたボタンも押せるようになります。パスワードやスマートフォンでの承認を求める質問は、引き続きコンピューター自体のキーボード、マウス、タッチパッド（有線または Bluetooth）だけを受け付けます。

## Game controllers

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = コントローラー { $vendor }:{ $product }
# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $title } の { $name }
# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = { $title } の動作
# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = A と B を入れ替える
# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = X と Y を入れ替える
# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = 右スティックを反転

## Plugin shortcuts

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = プラグインのショートカット
# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } は使っていません: { $why }
# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = { $label } のキー
## The screenshot and the shortcut list

# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = スクリーンショット、報告、ショートカット
# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = スクリーンショットを撮る
# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = ショートカットを表示
# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = 今すぐスクリーンショットを撮る
# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = 問題の報告・フィードバック
# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = 今すぐ問題の報告・フィードバック
# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = 今すぐ一覧を表示

## Restarting the desktop

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = デスクトップを再起動
# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = リングと補助部分を再起動
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = バーと補助部分を再起動
# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = すべて再起動
# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = { $label } のキー
# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = 開いているウィンドウはそのままで今すぐ再起動
# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = 確認してから、すべて再起動
# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = 再起動しました
# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = { $keys } は、すでに別のショートカットが使っています。
# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = 保存できませんでした。{ $why }

## Mouse and touchpad

# Title of the mouse card.
settings-keyboard-mouse-title = マウス
# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = ポインタの速さ
# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = スクロールの速さ
# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = ナチュラルスクロール
# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = 左利き用
# Heading and switch name for the clicking helper.
settings-keyboard-clicker = クリック補助
# Title of the touchpad card.
settings-keyboard-touchpad-title = タッチパッド
# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = タップでクリック
settings-keyboard-tap-drag = タップ後にドラッグ
# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = 入力中はオフ
# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = 遅く
# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = 標準
# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = 速く

## USB ports

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = USB ポート
# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle は変更を元に戻すこともできませんでした: { $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = マイナス
settings-keyboard-key-equals = イコール
settings-keyboard-key-backspace = Backspace
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = 左角かっこ
settings-keyboard-key-right-bracket = 右角かっこ
settings-keyboard-key-enter = Enter
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = セミコロン
settings-keyboard-key-apostrophe = アポストロフィ
settings-keyboard-key-grave = グレーブアクセント
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = バックスラッシュ
settings-keyboard-key-comma = カンマ
settings-keyboard-key-full-stop = ピリオド
settings-keyboard-key-slash = スラッシュ
settings-keyboard-key-right-shift = 右 Shift
settings-keyboard-key-keypad-star = テンキーのアスタリスク
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = スペース
settings-keyboard-key-caps-lock = Caps Lock
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Scroll Lock
settings-keyboard-key-keypad-minus = テンキーのマイナス
settings-keyboard-key-keypad-plus = テンキーのプラス
settings-keyboard-key-keypad-full-stop = テンキーのピリオド
settings-keyboard-key-extra-backslash = 追加のバックスラッシュ
settings-keyboard-key-keypad-enter = テンキーの Enter
settings-keyboard-key-right-ctrl = 右 Ctrl
settings-keyboard-key-keypad-slash = テンキーのスラッシュ
settings-keyboard-key-print-screen = Print Screen
settings-keyboard-key-right-alt = 右 Alt
settings-keyboard-key-home = Home
settings-keyboard-key-up = 上矢印
settings-keyboard-key-page-up = Page Up
settings-keyboard-key-left = 左矢印
settings-keyboard-key-right = 右矢印
settings-keyboard-key-end = End
settings-keyboard-key-down = 下矢印
settings-keyboard-key-page-down = Page Down
settings-keyboard-key-insert = Insert
settings-keyboard-key-delete = Delete
settings-keyboard-key-mute = ミュート
settings-keyboard-key-volume-down = 音量を下げる
settings-keyboard-key-volume-up = 音量を上げる
settings-keyboard-key-power = 電源
settings-keyboard-key-keypad-equals = テンキーのイコール
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = 右 Super
settings-keyboard-key-menu = メニュー
settings-keyboard-key-stop = 停止
settings-keyboard-key-undo = 元に戻す
settings-keyboard-key-copy = コピー
settings-keyboard-key-paste = 貼り付け
settings-keyboard-key-find = 検索
settings-keyboard-key-cut = 切り取り
settings-keyboard-key-help = ヘルプ
settings-keyboard-key-calculator = 電卓
settings-keyboard-key-sleep = スリープ
settings-keyboard-key-mail = メール
settings-keyboard-key-back = 戻る
settings-keyboard-key-forward = 進む
settings-keyboard-key-next-track = 次のトラック
settings-keyboard-key-play-pause = 再生/一時停止
settings-keyboard-key-previous-track = 前のトラック
settings-keyboard-key-stop-playing = 再生停止
settings-keyboard-key-home-page = ホームページ
settings-keyboard-key-brightness-down = 明るさを下げる
settings-keyboard-key-brightness-up = 明るさを上げる
settings-keyboard-key-left-click = 左クリック
settings-keyboard-key-right-click = 右クリック
settings-keyboard-key-middle-click = 中クリック
settings-keyboard-key-back-button = 戻るボタン
settings-keyboard-key-forward-button = 進むボタン
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = テンキーの { $digit }
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = ボタン { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = キー { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = 軽く押すと { $tap }、長押しすると { $hold }