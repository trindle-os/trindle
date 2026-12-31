# machine translated (Japanese), not yet reviewed by a person.

# Settings, Hardware page: the computer's devices by kind and which ones have no working driver.

## The page (src/settings/panels/hardware.rs)

# Name of the Hardware page in the Settings side bar and its title.
settings-hardware-title = ハードウェア
# Words the Settings search matches the Hardware page by, in lower case.
settings-hardware-keywords = hardware devices drivers driver firmware pci usb graphics sound network bluetooth storage camera keyboard mouse missing problem chip ハードウェア デバイス ドライバー ファームウェア グラフィックス サウンド ネットワーク ストレージ カメラ キーボード マウス 不足 問題 チップ
# The sentence at the top when every device is fine; n is how many devices there are.
settings-hardware-all-well =
    { $n ->
       *[other] { $n } 台のデバイスすべてで、ドライバーが動作しています。
    }
# The sentence at the top when something is wrong; n is how many problems there are.
settings-hardware-trouble =
    { $n ->
       *[other] { $n } 台のデバイスに対応が必要です。
    }
# Card names, one for each kind of device.
settings-hardware-kind-graphics = グラフィックス
settings-hardware-kind-sound = サウンド
settings-hardware-kind-network = ネットワーク
settings-hardware-kind-bluetooth = Bluetooth
settings-hardware-kind-storage = ストレージ
settings-hardware-kind-input = キーボードとマウス
settings-hardware-kind-camera = カメラ
settings-hardware-kind-other = その他
# Under a device that works; name is the driver's name.
settings-hardware-driver = 動作中。ドライバー: { $name }
# Under a device that works when the driver's name is not known.
settings-hardware-working = 動作中
# Under a device that has no driver.
settings-hardware-no-driver = ドライバーなし
# Under a device whose driver is missing a firmware file.
settings-hardware-no-firmware = ファームウェアが不足しています
# Under a device with no driver, where none is expected, such as a bridge between two parts.
settings-hardware-idle = ドライバーは使われていません
# The name of a device that pci.ids and usb.ids do not know; id is its two hex numbers.
settings-hardware-unnamed = 不明なデバイス { $id }

## The security chip card, shown only after the TPM chip did not unlock the encrypted disk at start

# Card name.
settings-hardware-chip = セキュリティチップ
# The card's line: why the disk asked for its password at start.
settings-hardware-chip-refused = 起動時にチップがディスクのロックを解除しなかったため、パスワードが求められました。よくある原因は BIOS の更新です。
# The card's line: the disk has no chip key left, so it asks for the password.
settings-hardware-chip-lost = ディスクにチップの鍵がないため、パスワードが求められます。
# Button that seals the disk's key to the chip again. Must match unlock-chip-refused-fix.
settings-hardware-chip-again = もう一度チップを使う
# Placeholder in the box the disk password is typed in.
settings-hardware-chip-password = ディスクのパスワード
# Button that closes the password box without changing anything.
settings-hardware-chip-cancel = キャンセル
# Red words when the button is pressed with the box empty.
settings-hardware-chip-type = 先にディスクのパスワードを入力してください。
# Beside the line while it works.
settings-hardware-chip-waiting = チップを設定しています
# Once it worked.
settings-hardware-chip-done = 次の起動から、チップがディスクのロックを解除します。

# Card name.
settings-hardware-wl = Wi-Fi ドライバー

# The card's line.
settings-hardware-wl-line = Broadcom の Wi-Fi ドライバー

# Button that installs it from the copy on this computer, with no internet.
settings-hardware-wl-install = Wi-Fi ドライバーをインストール

# Beside the line while it installs.
settings-hardware-wl-working = Wi-Fi ドライバーをインストール中

# Once it is in. With some chips, the old driver lets go only at a restart.
settings-hardware-wl-done = インストールしました。ネットワークに Wi-Fi が表示されないときは、再起動してください。

# Red words when it wasn't installed and the reason is not one of Trindle's own.
settings-hardware-wl-not-done = Wi-Fi ドライバーはインストールされませんでした。

# Placeholder in the box for the password typed again at the blue screen (Secure Boot on).
settings-hardware-wl-password = 青い画面用のパスワード

# Beside the line while the driver's key is made ready for the blue screen.

# Once the key is ready: the steps below say what to do at the restart.
settings-hardware-wl-restart = 下の手順に従って再起動し、完了してください。

# One numbered step for the blue screen. { $n } is its number, { $step } the step.
settings-hardware-wl-step = { $n }. { $step }

# Name of the box for the new PIN the chip will ask for at start, on a disk the chip opens with a PIN.
settings-hardware-chip-pin = 新しいPIN
# Name of the box where the new PIN is typed again.
settings-hardware-chip-pin-again = PINをもう一度入力
# Red words when the two new PINs are not the same.
settings-hardware-chip-pin-mismatch = 2つのPINが一致しません。

# Line in Settings, Hardware, Security chip, while a computer waits to move the disk to the new chip lock. The chip keeps unlocking the disk the old way until the move is done.
settings-hardware-chip-move-line = ディスクのパスワードを待っています。それまでは、チップがこれまでどおり解除します。
# Second line under the waiting line beside Move, only while Move is offered: what changes after the move, said before the press, as the move cannot be undone. On the chip's new way a new kernel or boot loader is approved only after one start with the disk password.
settings-hardware-chip-move-after = 移行後は、カーネルやブートローダーが新しくなるたびに、一度だけディスクのパスワードを求められます。
# Line in Settings, Hardware, Security chip: the next start asks for the disk password once. On a disk still on the older way, in place of the waiting line, where an update could not keep the next start for the chip's move (the start after that is kept for the move; Forgotten password stays below). On a moved disk, and under the boot menu's switch in Settings, Power, after a new kernel, boot loader or boot menu, which the chip approves only after that start.
settings-hardware-chip-password-next = 次回の起動では一度だけディスクのパスワードを求められます。

# Button in Settings, Hardware, Security chip: moves the disk's unlock to the new chip lock once the disk password is typed; a PIN disk is asked for its new PIN at the start that moves it.
settings-hardware-chip-move = 移行

# Heading of the part of the Security chip card where a new disk password is set when the old one is forgotten.
settings-hardware-chip-forgotten = パスワードを忘れた場合

# Placeholder of the box for a new disk password (Settings, Hardware, Security chip, Forgotten password).
settings-hardware-chip-new-password = 新しいディスクのパスワード

# Placeholder of the box where the new disk password is typed again.
settings-hardware-chip-repeat = もう一度

# Button that sets the new disk password.
settings-hardware-chip-set-password = パスワードを設定

# Red words when the new disk password and its repeat are not the same.
settings-hardware-chip-password-mismatch = パスワードが一致しません。

# Red words when Set password is pressed with the new disk password box empty.
settings-hardware-chip-type-new = 新しいディスクのパスワードを入力してください。

# The Security chip card once the move is done, and the words beside the line when it worked. The card goes at the next start.
settings-hardware-chip-moved = 移行しました。次回の起動から、チップがディスクを解除します。

# Beside the Forgotten password line once the new disk password is set.
settings-hardware-chip-password-set = パスワードを設定しました。

# Placeholder of the box for the PIN the chip now asks for, typed with a new disk password on a disk opened with a PIN.
settings-hardware-chip-old-pin = PIN

# Line in Settings, Hardware, Security chip, when the start-up files changed outside an update, so the chip did not unlock the disk at the start. Use the chip again sits beside it.
settings-hardware-chip-changed = 更新以外で起動ファイルが変わりました。
# Line in Settings, Hardware, Security chip, beside Repair start-up files: the start-up files are the recorded ones, but this start is not the one they make (another menu entry, a changed menu, something GRUB loaded that no package put there).
settings-hardware-chip-unusual = これは Trindle の通常の起動ではありません。
# Line in Settings, Hardware, Security chip: this start is the one the recorded start-up files make, but Secure Boot's keys (db, KEK or PK) are not the ones kept at the last start the chip unlocked, so the disk asked for its password. A firmware or Secure Boot key update explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-secure-boot = Secure Boot の鍵が変更されました。ファームウェア更新がなければ、誰かがコンピューターを改ざんした可能性があります。
# Line in Settings, Hardware, Security chip: Secure Boot is off where it was on when the chip was set up, so the chip does not unlock the disk. Nothing sits beside it: only the BIOS can turn it on.
settings-hardware-chip-secure-boot-off = Secure Boot がオフです。チップを使うには BIOS でオンにしてください。
# Line in Settings, Hardware, Security chip: as the firmware line and the Secure Boot keys line together, at the same start. Use the chip again sits beside it.
settings-hardware-chip-both = ファームウェアと Secure Boot の鍵が変更されました。ファームウェア更新がなければ、誰かがコンピューターを改ざんした可能性があります。
# The Use the chip again button once pressed with a Secure Boot key change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-secure-boot-confirm = 鍵の変更を承認
# The Use the chip again button once pressed with both a firmware and a Secure Boot key change on the card: a second press approves both.
settings-hardware-chip-both-confirm = 変更を承認
# Line in Settings, Hardware, Security chip, for a disk on the older way whose chip key was sealed for a Secure Boot state that has since changed (a newer shim, a revoked key, a new MOK key). Use the chip again sits under it.
settings-hardware-chip-dead = チップはもうディスクを開きません。
# Line in Settings, Hardware, Security chip, above the move: the PIN key's record in the disk header no longer names the chip's recorded storage key, so the older way no longer unlocks the disk and the password does. Move sits below it.
settings-hardware-chip-header = Trindle の外でディスクのヘッダーが変更されました。
settings-hardware-chip-older-left = 古いキーを削除できませんでした

# Name of the row in Settings, Hardware, Security chip, where a code for a phone's authenticator app is shown. The start screen then shows the same changing code, so the person knows the start screen is Trindle's.
settings-hardware-chip-code = スマートフォン用コード

# Button that makes a new phone code and shows its QR code. Showing it again makes a new one and the old stops working.
settings-hardware-chip-code-show = コードを表示
# Button that makes the start-up files again from the installed packages, discarding any change made to them.
settings-hardware-chip-repair = 起動ファイルを修復
# Once the start-up files were made again: the next start uses them.
settings-hardware-chip-repaired = 修復しました。コンピューターを再起動してください。
# The card's line, in place of the move or using the chip again, on a computer that started the old BIOS way: the chip can never unlock the disk there.
settings-hardware-chip-bios = UEFI 起動が必要です。
# The card's line, in place of the move or using the chip again, on a computer whose UEFI firmware is 32-bit: the chip can never unlock the disk there.
settings-hardware-chip-32 = 64 ビット UEFI 起動が必要です。
# SAFETY: needs a human review before it ships
# Line in Settings, Hardware, Security chip, when the computer's firmware, or a driver it loads before Trindle starts (a card's own, or one planted on the disk that claims to be the firmware's), changed since the last start the chip unlocked, so the disk asks for its password at each start until Use the chip again is pressed with the disk password. A firmware update or a new card explains it; anything else is a warning sign. Use the chip again sits beside it.
settings-hardware-chip-firmware = ファームウェアまたはカードのドライバーが変更されました。ファームウェアの更新やカードの追加をしていなければ、誰かがこのコンピューターに手を加えた可能性があります。
# SAFETY: needs a human review before it ships
# The Use the chip again button once pressed with a firmware change on the card, filled while it waits: a second press approves the change.
settings-hardware-chip-firmware-confirm = ファームウェアの変更を承認する
