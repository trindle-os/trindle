# machine translated (Japanese), not yet reviewed by a person.

## The installer (src/installer): puts Trindle on a disk, and the welcome shown when it runs from a stick

## Window and steps along the top (src/installer/mod.rs)

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = { $name }をインストール
# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = ようこそ
# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = ディスク
# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = プライバシー
# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = パスワード
# Name of the fifth stop on that line, the page about the person.
installer-stop-you = アカウント
# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = 準備完了
# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = インストール中
# Name of the last stop on that line, shown when the install is done.
installer-stop-done = 完了
# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = 準備しています
# Red line at the foot when the installer's helper could not be started.
installer-no-start = インストーラーを開始できませんでした: { $why }
# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = プランを読み込めませんでした。
# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = プランを読み込めませんでした: { $why }
# Red line at the foot when the helper stopped without saying why.
installer-stopped = インストールが止まりました。これ以上は何も書き込まれていません。

## Foot of every page

# Name of the round button at the foot that goes back a page.
installer-back = 戻る
# Name of the main button at the foot that goes to the next page.
installer-next = 次へ
# Name of the main button at the foot of the Ready page that starts the install.
installer-install = インストール
# Name of that button after one press, when a second press goes ahead.
installer-sure = インストールを確定
# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = 今すぐ再起動
# Beside the keyboard test box on the first page.
installer-try-keyboard = キーボードを試す
# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = 入力してキーボードを試す
# Note beside Install after one press, when the second press writes beside another system.
installer-arm = もう一度クリックするとインストールします
# Note beside Install after one press, when the second press erases a whole disk.
installer-arm-erase = もう一度クリックすると消去してインストールします
# Note beside Next on the first page while no language is chosen.
installer-missing-language = 言語を選んでください
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Trindleの言語を選んでください
# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = キーボードを選んでください
# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = タイムゾーンを設定してください
# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = ディスクを選ぶ
# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = ドライブを読み直しています
# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = 同じディスクのパスワードを2回入力
# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = ログイン名を入力してください
# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = コンピューターの名前を入力
# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = パスワードを2回入力

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = リングかバーを選ぶ

installer-flatpak-no-browser = ウェブブラウザーはインストールされません

## First page: language, keyboard and time

# Title of the first page.
installer-welcome-title = { $name }へようこそ
# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = 言語
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Trindleの言語
# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = キーボード
# Head of the card for choosing the time zone, and the name of its search box.
installer-time = 時刻
# Under a card's head while nothing has been chosen in its list.
installer-select = 選択

## Disk page

# Title of the disk page.
installer-disks-title = { $name }のディスク
# Sentence under the title of the disk page.
installer-disks-help = 選んだディスクの中身はすべて置き換わります。すでにあるものと並べてインストールする場合を除きます。
# Shown when the chosen disk is too small for the install.
installer-disks-none = 十分な大きさのディスクが見つかりませんでした。20 GBが必要です。
# Name and words of the choice to erase a whole disk.
installer-disks-whole = ディスク全体を消去
# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = { $what }とディスクを共有
# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = 今あるものに{ $kept }を残し、Trindleに{ $mine }を使います
# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }、{ $size }
# Name of a partition with nothing on it.
installer-empty-space = 空き領域
# Names run together in a list, the last one after the word and.
installer-list-and = { $rest }と{ $last }
# Under a disk's name: what is on it.
installer-disk-has = { $list }が入っています
# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = { $list }が入っています(暗号化済み)
# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = 暗号化されたシステムが入っています
# Under a disk's name: there is nothing on it.
installer-disk-empty = 空
# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = ファイルが入っていますが、Trindleが認識できるシステムはありません
# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = スワップファイル、{ $gb } GB
# Name of the switch that makes a swap file.
installer-swap-switch = スワップファイルを作る

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Flatpak をインストール

# The two answers to that card's question.
installer-flatpak-yes = はい
installer-flatpak-no = いいえ

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Secure Bootが有効なため休止状態にはできませんが、メモリが足りないときにスワップファイルは役に立ちます。ディスクに十分な空きがある場合だけ作られます。
# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = 領域がスワップファイルには小さすぎます。

## Privacy page

# Title of the page about encrypting the disk.
installer-privacy-title = ディスクの暗号化
# Head of the card with the three choices.
installer-privacy-locked = ディスクのロック
# Name and words of the choice not to encrypt the disk.
installer-privacy-none = 暗号化しない
# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = 暗号化し、起動時にパスワードを入力
# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = 暗号化し、TPMチップでロックを解除
# Head of the card about the TPM chip.
installer-privacy-about = TPMチップ
# In the card about the chip, on a computer that has one.
installer-privacy-chip = コンピューターにはTPMチップがあります。インストール後の最初の起動では、チップを設定するあいだにパスワードを1回聞かれます。その後はチップがディスクのロックを解除します。パスワードは保管してください。チップを交換したときや、ディスクを別のコンピューターに移したときに必要です。
# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = コンピューターにはTrindleが使えるTPMチップがないので、起動のたびにパスワードを聞かれます。

## Disk password page

# Title of the disk password page.
installer-disk-title = ディスクのパスワード
# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = ディスクのパスワード
# Name of the round button that makes up a passphrase.
installer-disk-suggest = パスフレーズを提案
# Label and name of the second box of a password, where it is typed again.
installer-same-again = パスワードを再入力
# Red line under the password boxes when the two do not match.
installer-mismatch = 2つのパスワードが一致しません。
# Head of the card that tells the person to write the password down.
installer-disk-write-down = 紙の控え
# Words in that card.
installer-disk-write-down-text = パスワードを紙に書いて、コンピューターから離れた安全な場所に保管してください。なくすと、誰もディスクを開けられません。元に戻す方法はありません。ふつうの単語4つのパスフレーズは、入力しやすく、推測されにくいです。

## Account page

# Title of the account page.
installer-you-title = ユーザーアカウント
# Head of the card with the name boxes.
installer-account = 名前
# Label and name of the box for the person's name.
installer-your-name = 氏名

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = 山田 太郎
installer-user-name-example = taro
installer-host-name-example = laptop
# Label and name of the box for the sign-in name.
installer-user-name = ログイン名
# Label and name of the box for the computer's name.
installer-host-name = コンピューター名
# Head of the card with the password boxes.
installer-your-password = パスワード
# Label and name of the first password box.
installer-password = パスワード
# Label of the strength meter and the name a screen reader gives it.
installer-strength = パスワードの強度
# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = ログイン名を入力してください。
# Red line under the account boxes: a name is too long.
installer-name-too-long = その名前は長すぎます。
# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = a-zの文字で始めてください。
# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = a-z、0-9、-、_だけを使ってください。
# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = その名前はすでにシステムが使っています。
# Red line under the account boxes: the computer's name is empty.
installer-host-needed = コンピューターに名前を付けてください。
# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = 使えるのは文字、数字、-だけです。
# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = すぐに推測されます。
# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
       *[other] 約{ $n }分で推測されます。
    }
# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
       *[other] 約{ $n }時間で推測されます。
    }
# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
       *[other] 約{ $n }日で推測されます。
    }
# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
       *[other] 推測には約{ $n }年かかります。
    }
# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = 推測には有史以来の時間より長くかかります。

## Ready page

# Title of the Ready page.
installer-ready-title = インストールの準備ができました
# Head of the card about security updates.
installer-ready-security = セキュリティ更新
# In the card about security updates.
installer-ready-security-text = { $name }は、Debianのセキュリティ修正を毎日インストールします。設定の「コンピューターについて」でオフにできます。
installer-ready-notice = GNU GPL バージョン 3 の下で提供される無料のオープンソースソフトウェアで、保証はありません。
# Sentence under the title when a whole disk will be replaced.
installer-ready-replaced = { $disk }の中身はすべて置き換わります。
# Sentence under the title when the install goes beside what is there.
installer-ready-kept = { $part }の中身は残りますが、先にバックアップを取ってください。縮小中に停電すると、ファイルを失うことがあります。
# Sentence under the title when no disk has been chosen.
installer-ready-none = ディスクが選ばれていません
# Name of a row in the list: the whole disk will be used.
installer-ready-whole = { $disk }の全体
# Words of that row.
installer-ready-whole-text = 中身はすべて{ $name }に置き換わります。
# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = { $part }の隣
# Words of that row.
installer-ready-beside-text = { $part }を{ $size }に縮小し、空いた領域に{ $name }をインストールします。
# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = ディスクなし
# Words of that row.
installer-ready-no-disk-text = ディスクを選んでください。
# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = 暗号化なし
# Words of that row.
installer-ready-plain-text = ディスクを取り外した人は、誰でも読めます。
# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = 暗号化あり
# Words of that row when a password is typed at each start.
installer-ready-locked-password = 起動のたびにパスワードを入力します。
# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = パスワードを1回入力すると、以後はTPMチップがディスクのロックを解除します。
# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = さらに{ $gb } GBのスワップファイルを作ります。
# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Trindleが使えるTPMチップが必要です。
# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = コンピューターにはTPMチップがあり、暗号化したディスクのロックを解除できます。
# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = コンピューターにはTrindleが使えるTPMチップがありません。
# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindleの言語は{ $trindle }、キーボードは{ $keyboard }、時刻は{ $zone }です。

## Install page

# Title of the page shown while the install runs.
installer-installing-title = { $name }をインストールしています
# Head of the card that holds the short tour.
installer-tour = かんたんな紹介

## Done page

# Title of the last page.
installer-done-title = { $name }をインストールしました
# Head of the card that repeats the warning about the disk password.
installer-done-keep = ディスクのパスワード
# In that card when the TPM chip unlocks the disk.
installer-keep-chip = ディスクは暗号化されています。最初の起動では、チップを設定するあいだにディスクのパスワードを1回聞かれ、その後は自動でディスクが開きます。パスワードを紙に書いて、コンピューターから離れた安全な場所に保管してください。なくすと、誰もディスクを開けられません。
# In that card when the password is typed at each start.
installer-keep-password = ディスクは暗号化されています。まだなら、ディスクのパスワードを紙に書いて、コンピューターから離れた安全な場所に保管してください。なくすと、誰もディスクを開けられません。

## Slides shown while the disk is written (src/installer/brand.rs)

# Title of the first slide.
installer-slide-ring = すべてをひとつの輪に
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = すべてをひとつのメニューに
# Words of the first slide.
installer-slide-ring-text = ポインターを画面の端に動かしてクリックすると、輪が開きます。プログラムは外側に並び、時刻とスイッチは中央にあります。
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = バーの左端のボタンか Super キーを押すと、メニューが開きます。プログラムはメニューにあり、サウンドと明るさのスライダーやスイッチもその横にあります。
# Title of the second slide.
installer-slide-snapshots = 失敗した更新を取り消す
# Words of the second slide.
installer-slide-snapshots-text = Trindleは、ソフトウェアを変更する前と後に、システムのスナップショットを取ります。設定から、システムをどのスナップショットにも戻せます。コンピューターが起動しないときは、ブートメニューから戻せます。
# Title of the third slide.
installer-slide-apps = じゃまにならないアプリ
# Words of the third slide.
installer-slide-apps-text = Flathubのアプリ、Debian標準のアプリ、AppImage、ソフトウェアの入手元がひとつの場所に集まり、バックアップは別のコンピューターへ持ち運べます。
# Title of the fourth slide.
installer-slide-yours = 自分好みに
# Words of the fourth slide.
installer-slide-yours-text = ライトかダークを選び、音を選び、コピーしたものを覚えるクリップボードを使えます。
# Title of the fifth slide.
installer-slide-small = 小さくて静か
# Words of the fifth slide.
installer-slide-small-text = デスクトップは使うメモリが少なく、数秒で起動するので、古いノートパソコンも新品のように使えます。

## The tour with pictures (src/installer/tour.rs)

# Title of the tour slide about the ring.
installer-tour-ring = 輪がデスクトップのすべて
# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = 画面の端をクリックすると輪が開きます
# Note on the ring picture, at the time.
installer-tour-ring-time = 時刻と日付は中央にあります
# Note on the ring picture, at the programs.
installer-tour-ring-programs = プログラムは外側に並びます
# Note on the ring picture, at the switches.
installer-tour-ring-switches = 音、画面、すべてのアプリ、スリープ防止、電源オフのスイッチ
# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = 開いているものの確認、クリップボードの利用、ボタンひとつでデスクトップの表示
# Title of the tour slide about Settings.
installer-tour-settings = 設定を、やさしい言葉で
# Note on the Settings picture, at Network.
installer-tour-settings-network = ネットワークでWi-Fiに接続
# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = ライトかダークを、いつでも
# Note on the Settings picture, at the colours.
installer-tour-settings-colours = 20色、または別の色を入力
# Title of the tour slide about Apps.
installer-tour-apps = そのほかはアプリで
# Note on the Apps picture, at the list.
installer-tour-apps-many = FlathubとDebianの無料プログラムが何千もあります
# Note on the Apps picture, at updates.
installer-tour-apps-updates = Trindle自体も含め、すべての更新ができます
# Title of the tour slide about voice control.
installer-tour-voice = コンピューターに話しかける
# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = 音声操作は、設定の「輪」にあります
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = 音声操作は、設定の「バー」にあります
# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = 「音声操作を追加」を1回押します。ダウンロードは約150 MBで、数分かかります
# Note on the voice picture, about what to say.
installer-tour-voice-say = 輪の中央をタップして、アプリの名前、「もっと大きく」、「Wi-Fiの設定」などと話します
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = メニューボタンを押し続けて、アプリの名前、「もっと大きく」、「Wi-Fiの設定」などと話します
# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = 音声はコンピューターの中で理解され、他へは送られません
# Title of the tour slide about snapshots.
installer-tour-snapshots = 変更の前に戻る
# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindleは更新のたびに、先にスナップショットを取ります
# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = 問題が起きたら、ブートメニューから戻せます

## The welcome shown when running from a stick (src/installer/welcome.rs)

# Name of the picture of the ring, and the head of its card.
installer-live-caption = すべてが入った輪
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = メニューを開いたバー
# Head of the card with the three first things to do.
installer-live-begin = はじめに
# Name of the first thing to do.
installer-live-open = 輪を開く
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = メニューを開く
# Name of the second thing to do.
installer-live-speak = 音声操作を使う
# Name of the third thing to do.
installer-live-tab = すべて輪の中に
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = すべてメニューの中に
# The choice of the dark look.
installer-live-dark = ダーク
# The choice of the light look.
installer-live-light = ライト
# Name the screen reader gives to the choice between dark and light.
installer-live-look = ライトかダーク
# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = 先に見て回る
# Name of the main button that opens the installer.
installer-live-install = { $name }をインストール

## Words the root half sends to the window (src/installer/steps.rs)

# Foot of the install page while room is made on the disk.
installer-step-room = ディスクをパーティション分割しています
# Foot of the install page while the disk is prepared.
installer-step-prepare = ディスクを準備しています
# Foot of the install page while a place is made beside another system.
installer-step-place = Trindle 用のパーティションを作成しています
# Foot of the install page while the disk is looked at.
installer-step-check = ディスクにすでにあるものを確認しています
# Foot of the install page while another system is made smaller.
installer-step-smaller = ほかのシステムを縮小しています
# Foot of the install page while the disk is encrypted.
installer-step-lock = ディスクを暗号化しています
# Foot of the install page while the TPM chip is set up.
installer-step-chip = TPMチップを設定しています
# Foot of the install page while the system is copied.
installer-step-copy = Trindleをディスクにコピーしています
# Foot of the install page while settings are written.
installer-step-settings = 設定を書き込んでいます
# Foot of the install page while the person's account is made.
installer-step-account = アカウントを作っています
# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = USBメモリーでしか使わないファイルを削除しています

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Flatpak を追加しています

# Foot of the install page while the start-up files are made.
installer-step-startup = 起動用のファイルを作っています
# Foot of the install page while the boot menu is set up.
installer-step-boot = ブートメニューを設定しています
# Foot of the install page while snapshots are set up.
installer-step-snapshots = スナップショットを設定しています
# Foot of the install page at the very end.
installer-step-finishing = 仕上げています
# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program }を開始できませんでした: { $why }
# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program }が完了しませんでした。{ $why }
# Red line at the foot: a file could not be written.
installer-write-failed = { $path }を書き込めませんでした: { $why }
# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev }はディスクではありません。
# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev }はディスクではありません。
# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev }は、Trindleが実行されているUSBメモリーです。
# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev }は使用中です。使っているものを閉じてから、もう一度選んでください。
# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = ディスクが選ばれていません。
# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindleはそのログイン名を使えません。
# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Trindleはそのコンピューター名を使えません。
# Red line at the foot: the language cannot be used.
installer-bad-language = Trindleはその言語を使えません。
# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Trindleはそのキーボードを使えません。
# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Trindleはそのタイムゾーンを使えません。
# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = その名前にはTrindleが使えない文字が含まれています。
# Red line at the foot: a password has a line break in it.
installer-bad-password = パスワードに改行は使えません。
# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = インストーラーの後半は、rootとして実行する必要があります。
installer-already-running = 別のインストーラーがすでに実行中です。
# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = ディスクに共有できるブートパーティションがないので、すでにあるものと並べてTrindleをインストールできません。
# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindleは新しいパーティションを見つけられませんでした。
# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = { $part }のサイズを読み取れませんでした。
# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindleは{ $fs }パーティションを縮小できません。
# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindleは種類が不明なパーティションを縮小できません。
# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = ディスクを暗号化するにはパスワードが必要です。
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = 4桁から12桁の数字だけのパスワードはPINとして読み取られます。
# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = システムをコピーできませんでした: { $why }
# Red line at the foot: the copy of the system failed.
installer-copy-failed = システムをコピーできませんでした。{ $why }
# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = スワップファイルの空きがありません。
# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindleはスワップファイルがディスクのどこにあるか読み取れませんでした。
# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindleは新しいパーティションを識別できませんでした。
# Red line at the foot: the time zone could not be set.
installer-timezone-failed = タイムゾーンを設定できませんでした: { $why }
# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindleはブートメニューをインストールできませんでした。
# Said beside how far the install has got, once it has started.
installer-started = インストール中
# The button that ends an install under way.
installer-halt = 中止
# Beside Stop after its first press.
installer-halt-sure = インストールを中止しますか? ディスクの元の中身はすでに消えています。
# While an install is being stopped.
installer-halting = 中止しています
# When Stop could not let go of the disk.
installer-halt-stuck = Trindleはディスクを解放できませんでした。コンピューターを再起動して、もう一度試してください。
# The copy is done and the person is still answering.
installer-step-waiting = コピーしました。入力を待っています。

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindleには1 GB以上のメモリが必要ですが、コンピューターのメモリはそれより少ないです。

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = ディスクの暗号化にはUEFIでの起動が必要ですが、コンピューターはUEFIで起動していません。

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = { $part }のWindowsは、休止状態か高速スタートアップで終了されています。今縮小すると、ファイルを失うことがあります。Windowsを起動し、「再起動」を選んでから、もう一度試してください。

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindleはインストールされましたが、スナップショットを設定できませんでした: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindleはインストールされましたが、スナップショットをブートメニューに追加できませんでした: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = 設定できなかったものがあります
# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindleはパスフレーズを作れませんでした。代わりに入力してください。
# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev }は、表示されていたディスクではありません。ディスクをもう一度選んでください。

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = ファームウェアが 32 ビットのため、Trindle にはディスク全体が必要です。
# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev }はGPTパーティションテーブルを使っていないので、すでにあるものと並べてTrindleをインストールできません。
# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = ディスクのブートパーティションは共有するには小さすぎるので、すでにあるものと並べてTrindleをインストールできません。
# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindleはインストールされましたが、スワップファイルを作れませんでした: { $why }
# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindleは設定後の{ $dev }を識別できませんでした。
# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = { $disk }の中身はすべて置き換わります({ $holds })。
# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }、{ $dev }
# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program }は必要なものがそろう前に止まりました: { $why }
# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = TPMチップを設定できなかったので、コンピューターの起動のたびにディスクのパスワードを聞かれます。
# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindleはインストールされましたが、ディスクのパスワード画面は英語配列のキーボードになる場合があります。
# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindleはインストールされましたが、ログイン画面をオンにできませんでした: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle はインストールされましたが、Flatpak を追加できませんでした: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak は追加されましたが、オフにしても Flatpak の一部は残ります: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindleはインストールされましたが、まだ自分の更新を受け取れません: { $why }
# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle はインストールされましたが、ホームフォルダーの毎日のスナップショットはオフです。「設定」の「スナップショット」でオンにしてください。
# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindleはインストールされましたが、コンピューター自体の起動リストに追加できませんでした: { $why }
# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = USBメモリーのアカウント{ $user }を新しいシステムから削除できませんでした。

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = コンピューターのメモリより小さいため、休止状態にできません。

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB、休止状態にできる大きさ

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = スワップファイルのサイズ

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle をインストールしています

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle が使えるディスクが見つかりませんでした。20 GB が必要です。ノートパソコンによってはディスクが隠れます。BIOS のストレージモードを AHCI にしてください。Windows が入っている場合は、先に Windows を AHCI 用に設定しないと、起動しなくなります。

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = USB メモリ内の Flatpak 用パッケージを読み取れません

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle はインストールされましたが、USB メモリの Flatpak のコピーがディスクに残っています: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = 暗号化し、TPMチップとPINでロックを解除

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = コンピューターにはTPMチップがあります。インストール後の最初の起動では、チップを設定するあいだにパスワードを1回聞かれます。その後はPINを入力するとチップがディスクのロックを解除し、PINを何回か間違えるとチップは自動でロックされます。パスワードは保管してください。PINを忘れたとき、チップを交換したとき、ディスクを別のコンピューターに移したときに必要です。

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = PINをもう一度入力

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PINは6桁から12桁の数字にしてください。

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = 2つのPINが一致しません。

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = 同じPINを2回入力してください

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = チップには6桁から12桁のPINが必要です。

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = パスワードを1回入力すると、以後はTPMチップがPINでディスクのロックを解除します。

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = ディスクは暗号化されています。最初の起動では、チップを設定するあいだにディスクのパスワードを1回聞かれ、その後はチップがPINでディスクのロックを解除します。パスワードを紙に書いて、コンピューターから離れた安全な場所に保管してください。なくすと、誰もディスクを開けられません。

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Flatpakあり。

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Flatpakなし。

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle ベータ版
# Line under the beta heading.
installer-beta-line = フィードバックを大歓迎します。
# Button in the beta note that opens the report window.
installer-beta-send = 問題の報告・フィードバック
installer-privacy-chip-bios = UEFI 起動が必要です。
installer-privacy-chip-32 = 64 ビット UEFI 起動が必要です。
installer-chip-needs-64 = TPM チップには 64 ビット UEFI 起動が必要ですが、このコンピューターにはありません。
