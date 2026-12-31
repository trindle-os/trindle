# machine translated (Japanese), not yet reviewed by a person.

# Settings page "Ring": how the ring opens, notifications, the clipboard and voice control.

## Page (src/settings/panels/ring.rs)

# Name of the Settings page about the ring, in the list and as its heading, while the desktop has the ring.
settings-ring-title = リング
# Words a person might type into the Settings search to find the ring page; separate them with spaces.
settings-ring-keywords = リング バー 下 タスクバー パネル メニュー お気に入り ランチャー 端 クリック ホットコーナー 音声 ウィンドウ クリップボード コピー 貼り付け 履歴 忘れる 通知 favourites favorites launcher edge click hot corner voice speech windows open windows clipboard copy paste history forget notifications デスクトップ ワークスペース 仮想 desktops workspaces virtual
## Opening the ring

# Line saying how many favourites the ring has; { $n } is the number.
settings-ring-favourites =
    { $n ->
       *[other] お気に入り { $n } 個
    }
# Title of the card about opening the ring.
settings-ring-opening = リングを開く
## Notifications

# Heading of the switch line, and the spoken name of the switch, for showing notifications as they arrive.
settings-ring-notify-show = 届いたらすぐ表示
# Heading of the list line, and the name of the list, for how long a notification stays.
settings-ring-notify-long = 表示時間
# Heading of the list line, and the name of the list, for which corner notifications appear in.
settings-ring-notify-where = 表示位置
# Title of the card about notifications.
settings-ring-notify-title = 通知
## Clipboard

# Heading of the list line, and the name of the list, for when copied lines are forgotten.
settings-ring-clip-forget = コピーを外す
# Heading of the line saying how many lines the clipboard holds now.
settings-ring-clip-now = 今コピーしているもの
# Small words under that line; { $n } is how many lines are kept and { $pinned } how many of them are pinned.
settings-ring-clip-count =
    { $n ->
       *[other] { $n } 行、固定 { $pinned } 行
    }
# Title of the card about desktops.
settings-ring-desktops-title = デスクトップ
# Heading of the line, and the name of the list, for how many desktops there are.
settings-ring-desktops-count = デスクトップの数
# Title of the card about the clipboard.
settings-ring-clip-title = クリップボード
## Voice

# Small words under the voice line while voice is being added.
settings-ring-voice-adding = 音声を追加中
# Small words under the voice line while its build tools are being removed.
settings-ring-voice-removing-tools = ビルドツールを削除中
# Small words under the voice line while voice is being removed.
settings-ring-voice-removing = 音声を削除中
# Heading of the voice line, and the spoken name of its switch.
settings-ring-voice-control = 音声操作
# Heading of the line, and the name of its button, that removes voice.
settings-ring-voice-remove = 音声を外す
# Words on the line offering to remove the build tools that stayed after voice was added.
settings-ring-voice-tools-left = 準備ができました。ビルドツールはインストールされたままです。
# Name of the button that removes the build tools voice left behind.
settings-ring-voice-tools-remove = ビルドツールを外す
# Name of the button that adds voice control to the computer.
settings-ring-voice-add = 音声操作を追加
# Title of the card about voice.
settings-ring-voice-title = 音声
# Words beside the round progress dial while voice is being added.
settings-ring-voice-working-add = 音声を追加中
# Words beside the round progress dial while voice build tools are being removed.
settings-ring-voice-working-tools = ビルドツールを削除中
# Words beside the round progress dial while voice is being removed.
settings-ring-voice-working-remove = 音声を削除中

## Clipboard history choices (src/common/clipboard.rs)

# Choice in the list of when copied lines are forgotten: every time the computer restarts.
settings-ring-forget-reboot = コンピューターを再起動するたび
# Choice in the list of when copied lines are forgotten: after a day.
settings-ring-forget-day = 1日後
# Choice in the list of when copied lines are forgotten: after a week.
settings-ring-forget-week = 1週間後
# Choice in the list of when copied lines are forgotten: after two weeks.
settings-ring-forget-fortnight = 2週間後
# Choice in the list of when copied lines are forgotten: never.
settings-ring-forget-never = 忘れない

# Heading of the switch line, and the spoken name of the switch, for showing a window's title under its picture when pointing at it in the ring.
settings-ring-names = ポイント時にタイトルを表示
# Red words when voice could not be added.
settings-ring-voice-not-added = Trindleは音声を追加できませんでした。
# Red words when voice could not be removed.
settings-ring-voice-not-removed = Trindleは音声を削除できませんでした。
# Red words when the build tools left after adding voice could not be removed.
settings-ring-voice-tools-not-removed = Trindleはビルドツールを削除できませんでした。

# Heading of the card that chooses between the ring and the bar.
settings-ring-where-title = リングかバーか

# Name of the choice between the ring and the bar.
settings-ring-where = 開き方

# A choice in the list of Opens as: the round ring.
settings-ring-where-ring = リング

# A choice in the list of Opens as: the bar.
settings-ring-where-bar = バー

# Heading of the switch line, and the spoken name of the switch, for showing window titles beside the icons on the bar.
settings-ring-bar-names = バーにタイトルを表示

# Heading of the line, and the spoken name of its list, that chooses which screens have the bar; shown only with more than one screen.
settings-ring-bar-screens = バーを表示する画面

# A choice in the list of Show the bar on: a bar along the foot of every screen.
settings-ring-bar-screens-every = すべての画面

# A choice in the list of Show the bar on: one bar, on the main screen (Settings, Display). The other choices are the other screens by name.
settings-ring-bar-screens-main = メイン画面のみ
