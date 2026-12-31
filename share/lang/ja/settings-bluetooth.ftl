# machine translated (Japanese), not yet reviewed by a person.

# Settings, Bluetooth page: the adapter, pairing, connecting and forgetting devices.

## Bluetooth page (src/settings/panels/bluetooth.rs)

# Said in red under the Bluetooth switch when switching it on failed for no known reason.
settings-bluetooth-on-failed = Bluetooth をオンにできませんでした。もう一度お試しください。
# Said in red under the Bluetooth switch when switching it off failed for no known reason.
settings-bluetooth-off-failed = Bluetooth をオフにできませんでした。もう一度お試しください。
# Said in red when Bluetooth refuses something because it is not switched on; the first sentence says what could not be done.
settings-bluetooth-cause-not-ready = { $could_not } Bluetooth がオンになっていません。
# Said in red when the PIN or number typed was wrong; the first sentence says what could not be done.
settings-bluetooth-cause-auth-failed = { $could_not } PIN または数字が受け付けられませんでした。もう一度試してください。
# Said in red when the pairing was turned down; the first sentence says what could not be done.
settings-bluetooth-cause-turned-down = { $could_not } コンピューターか相手のデバイスでペアリングが断られました。
# Said in red when the other device did not answer in time; the first sentence says what could not be done.
settings-bluetooth-cause-timeout = { $could_not } 相手のデバイスが時間内に応答しませんでした。ペアリングモードにしてから、もう一度試してください。
# Said in red when the same thing is already being done; the first sentence says what could not be done.
settings-bluetooth-cause-in-progress = { $could_not } Trindle はすでにその処理をしています。少し待ってください。
# Said in red when the device did not answer; the first sentence says what could not be done.
settings-bluetooth-cause-no-answer = { $could_not } デバイスが応答しませんでした。電源が入っていて近くにあるか確かめてから、もう一度試してください。
# Said in red when the device is not ready to be used; the first sentence says what could not be done.
settings-bluetooth-cause-not-available = { $could_not } デバイスを使える状態ではありません。ペアリングモードにしてから、もう一度試してください。
# The word for the system bus in "The system bus is not available".
settings-bluetooth-the-bus = システムバス
# Headline of the page while Bluetooth is looked for.
settings-bluetooth-top-looking = Bluetooth を確認しています…
# Headline of the page when the Bluetooth service is not running.
settings-bluetooth-top-gone = Bluetooth が動いていません。
# Headline of the page when Bluetooth is off.
settings-bluetooth-top-off = Bluetooth はオフです。
# Headline of the page when Bluetooth is off at a switch or key on the computer itself.
settings-bluetooth-top-hard = コンピューターのスイッチまたはキーで Bluetooth がオフになっています。
# Headline of the page when the computer has no Bluetooth.
settings-bluetooth-top-none = Bluetooth がありません。
# Headline of the page when the computer has an adapter that Bluetooth has not finished setting up.
settings-bluetooth-top-starting = Bluetooth を起動しています…
# Headline of the page when the adapter was there a moment ago and has gone.
settings-bluetooth-top-lost = Trindle は Bluetooth アダプターを見つけられません。
# Headline of the page when Bluetooth is on and searching.
settings-bluetooth-top-searching = オンです。デバイスを探しています…
# Headline of the page when Bluetooth is on and nothing is connected.
settings-bluetooth-top-idle = オンですが、何も接続されていません。
# Headline of the page when Bluetooth is on and devices are connected; the names are already joined into a list.
settings-bluetooth-top-connected =
    { $n ->
       *[other] オンです。{ $names } が接続されています。
    }
# Heading of the Bluetooth card, of its switch's line, and the name of its switch.
settings-bluetooth-title = Bluetooth
# Heading of the line with the switch that makes this computer visible, and the name of that switch.
settings-bluetooth-visible = 他のデバイスから見える
# Heading of the card when Bluetooth is off at a switch on the computer itself.
settings-bluetooth-hard-line = コンピューター本体でオフ
# Heading of the card when the computer has no Bluetooth adapter.
settings-bluetooth-no-adapter = Bluetooth アダプターがありません
# Help text (i button) of that card.
settings-bluetooth-no-adapter-about = Trindle は Bluetooth アダプターを見つけられませんでした。USB ポートに差し込んだアダプターは、すぐに表示されます。
# Line in that card.
settings-bluetooth-none-found = 見つかりません
# Line in the no-adapter card while Bluetooth finishes setting up the adapter.
settings-bluetooth-starting = 起動中
# Line in the no-adapter card when the adapter was there a moment ago.
settings-bluetooth-lost = アダプターが見つかりません
# Small line under it.
settings-bluetooth-lost-sub = Trindle は探し続けます。アダプターが戻らないときは、コンピューターを再起動してください。
# Said in red when this computer could not be made visible to other devices.
settings-bluetooth-visible-failed = コンピューターを他のデバイスから見えるようにできませんでした。もう一度お試しください。
# Said in red when this computer could not be hidden from other devices.
settings-bluetooth-hidden-failed = コンピューターを他のデバイスから隠せませんでした。もう一度お試しください。
# Shown on the two device lists while Bluetooth is off.
settings-bluetooth-switch-on-first = 先に Bluetooth をオンにしてください。
# Line in the My devices card when nothing is paired.
settings-bluetooth-none-paired = まだペアリングしたものはありません
# Heading of the card that lists paired devices.
settings-bluetooth-mine = ペアリング済みのデバイス
# Line in the Nearby card while the search runs.
settings-bluetooth-looking = デバイスを探しています…
# Tip of the button that stops the search.
settings-bluetooth-stop-looking = 検索を中止
# Heading of the line that starts the search, and tip of its button.
settings-bluetooth-look = デバイスを検索
# Heading of the card that lists devices nearby.
settings-bluetooth-nearby = 近くのデバイス
# Said in red when the search could not be stopped.
settings-bluetooth-stop-failed = デバイスの検索を止められませんでした。もう一度お試しください。
# Said in red when the search could not be started.
settings-bluetooth-start-failed = デバイスを検索できませんでした。もう一度お試しください。
# Small line of a device that is connected.
settings-bluetooth-connected = 接続済み
# Small line of a paired device that is not connected.
settings-bluetooth-not-connected = 未接続
# Part of a device's small line: its battery level in per cent.
settings-bluetooth-battery = バッテリー { $n }%
# Tip of the button that pairs a device, and the button of the same name in the pairing question.
settings-bluetooth-pair = ペアリング
# Tip of the button that disconnects a device.
settings-bluetooth-disconnect = 切断
# Tip of the button that connects a device.
settings-bluetooth-connect = 接続
# Tip of the bin button that forgets a device.
settings-bluetooth-forget = デバイスを外す
# Said in red when a device could not be disconnected.
settings-bluetooth-disconnect-failed = デバイスを切断できませんでした。もう一度お試しください。
# Said in red when a device could not be forgotten.
settings-bluetooth-forget-failed = デバイスを削除できませんでした。もう一度お試しください。
# Shown under a device while it is being paired.
settings-bluetooth-pairing = ペアリング中…
# Said in red when a device could not be paired.
settings-bluetooth-pair-failed = デバイスとペアリングできませんでした。もう一度お試しください。
# Shown under a device while it is being connected.
settings-bluetooth-connecting = 接続中…
# Said in red when a device could not be connected.
settings-bluetooth-connect-failed = デバイスに接続できませんでした。もう一度お試しください。
# Said under a device that paired but could not be set to connect by itself.
settings-bluetooth-not-trusted = 接続しましたが、次回からデバイスは自動で接続しません。使うときは、もう一度接続してください。
# Words the settings search looks for on this page (not shown).
settings-bluetooth-keywords = ヘッドホン マウス キーボード ペアリング デバイス ワイヤレス bluetooth
# Said in red under the Bluetooth switch when restarting the sound service after Bluetooth came back on failed; $why is the system's own reason.
settings-bluetooth-sound-failed = Bluetooth の音声を再起動できなかったため、次にログインするまでヘッドホンの音が悪くなることがあります。{ $why }
# Tooltip of the help button beside the Bluetooth switch.
settings-bluetooth-sound-help = ヘッドホンの音質
# Said in red when a device is no longer in BlueZ's list; the first sentence says what could not be done.
settings-bluetooth-cause-gone = { $could_not } デバイスはもう保存されていません。もう一度探してください。
# Said in red when a paired device's saved pairing is refused; the first sentence says what could not be done.
settings-bluetooth-cause-old-pairing = { $could_not } デバイスが、保存されたペアリングを受け付けなくなりました。デバイスを削除して、もう一度ペアリングしてください。
# Said in red under a device that connected and then dropped at once.
settings-bluetooth-dropped = 接続しましたが、すぐに切れました。保存されたペアリングが古い可能性があります。
# Tooltip of the button that forgets a paired device and looks for it afresh.
settings-bluetooth-pair-again = 外して、もう一度ペアリング
# Tooltip of the button that opens Help from a failed connection.
settings-bluetooth-more = 詳しい情報
