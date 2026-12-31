# machine translated (Japanese), not yet reviewed by a person.

## The disk-password screen (src/unlock): shown while the computer starts, before any desktop. Its words are built into that small program on their own.

# Heading of the box when the question that came with it was empty.
unlock-title-default = ディスクのパスワード
# Heading of the box in place of cryptsetup's own wording ("Please unlock disk ...", "Enter passphrase").
unlock-title-encryption = ディスクのパスワードを入力
# Key hint under the box: Tab, or the eye, shows the typed password.
unlock-show = 表示
# Key hint under the box: Tab, or the eye, hides the typed password again.
unlock-hide = 隠す
# Key hint under the box: F1 restarts the computer.
unlock-restart = 再起動
# Key hint under the box: F2 turns the computer off.
unlock-turn-off = 電源を切る
# Red line inside the card when Enter is pressed with nothing typed.
unlock-type-first = パスワードを入力してから Enter を押してください
# Line under the box when the disk is set up to be opened by the computer's TPM security chip and the chip did not open it this start (a firmware update, a BIOS reset or a changed Secure Boot setting can cause it).
unlock-chip-refused = セキュリティチップがディスクのロックを解除しませんでした。BIOS の更新が原因のことがあります。
# Second line under unlock-chip-refused: how to have the chip unlock the disk again. "Settings", "Hardware" and "Use the chip again" must match the names in Settings.
unlock-chip-refused-fix = 元に戻すには、設定、ハードウェア、チップをもう一度使う、の順に進みます。
# Line under the box when the disk is set up to be opened by the computer's TPM security chip and no chip could be found this start.
unlock-chip-missing = セキュリティチップが見つかりません。BIOS でオフになっている可能性があります。
# Second line under unlock-chip-missing: how to have the chip unlock the disk again.
unlock-chip-missing-fix = BIOS でオンに戻すと、パスワードなしで起動できます。

# Heading of the box on a disk the TPM security chip opens with a PIN; the disk password works in the same box.
unlock-title-pin = PINまたはディスクのパスワードを入力

# Red line inside the card when the PIN typed was wrong.
unlock-pin-wrong = PINが違います

# Line under the box once three wrong PINs were typed at this start; the box now asks for the disk password.
unlock-pin-too-many = PINの間違いが多すぎます。

# Line under the box when the TPM security chip refuses every PIN for a while, after too many wrong ones; the box now asks for the disk password.
unlock-pin-locked = PINの間違いが多すぎたため、セキュリティチップがロックされました。

# Line under the box when the security chip did not unlock the disk because the start-up files (kernel, boot loader, boot menu) changed since Trindle last approved them; the disk password is asked instead.
unlock-start-changed = 起動ファイルが変わったため、チップはディスクを解除しませんでした。

# Second line under unlock-start-changed.
unlock-start-changed-fix = 更新の後は通常どおりです。

# Line under the box while the 6-digit code shows at the top of the screen: the code is checked against the person's phone authenticator app before the password is typed. A start screen that is not Trindle's cannot show it.
unlock-code-check = まずスマートフォンでコードを確認します。

# Line under the box when the phone code is set up but the chip withheld it, because the start-up files changed.
unlock-code-missing = コードなし: 起動ファイルが変わりました。

# Second line under unlock-code-missing: the desktop says before a restart when the next start asks for the disk password.
unlock-code-missing-fix = Trindle が事前に知らせた場合のみパスワードを入力します。

# Heading of the box at the first start after the update, when the PIN just typed opened the disk the older way but is shorter than 6 digits: a new PIN for the chip's new way is typed here. Never shown on screen.
unlock-new-pin = 新しい PIN（6〜12 桁）

# Heading of the box when the new PIN is typed a second time, to be sure of it.
unlock-new-pin-again = 新しい PIN を再入力

# Line under the box while a new PIN is asked for. Esc is the key on the keyboard; pressing it on an empty box starts the computer as before, and the new PIN is asked for again at the next start.
unlock-new-pin-why = より長い PIN が必要です。Esc でスキップ。
