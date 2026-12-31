# machine translated (Japanese), not yet reviewed by a person.

# Settings: the Snapshots page (src/settings/panels/snapshots.rs).

## The Snapshots page (src/settings/panels/snapshots.rs)

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = スナップショット
# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = スナップショット 復元 元に戻す ロールバック バックアップ 更新 壊れた btrfs snapper ブートメニュー grub 以前のバージョン 古いバージョン 削除したファイル 戻す 復旧 ホーム コピー snapshots snapshot restore undo rollback roll back backup update broke boot menu earlier versions older version previous deleted file put back recover home copies ホームフォルダー 毎日のスナップショット 隠しファイル ドットファイル keep folder daily hidden dot files
# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = ディスクがほぼいっぱいのため、Trindle はスナップショットを取りませんでした。
# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = 今日 { $time }
# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = 昨日 { $time }
# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = { $date }
# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = コンピューターを再起動できませんでした。代わりにリングから再起動してください。
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = コンピューターを再起動できませんでした。代わりにバーから再起動してください。
# Said beside the Take a snapshot line while it works.
settings-snap-taking = スナップショットを取っています
# Said beside the set aside line while the space is freed.
settings-snap-freeing = 空けています…
# Said beside the set aside line once the space is freed.
settings-snap-freed = 空けました
# Said beside a snapshot while it is restored.
settings-snap-restoring = 復元しています
# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = 次に再起動すると、システムはスナップショット { $n } の状態に戻ります。それ以降の変更は消えずに別に取ってあります。
# Said beside a snapshot while it is deleted.
settings-snap-deleting = 削除しています
# Said beside a snapshot once it is deleted.
settings-snap-deleted = 削除しました
# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = パスワードを待っています…
# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = スナップショットを毎日取ります
# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = 今後スナップショットは取りません
# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = 保存しました
# Said beside the home folder snapshots while they are cleared.
settings-snap-clearing = 削除しています
# Said beside the home folder snapshots once they are cleared.
settings-snap-cleared = 削除しました
# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] スナップショットはまだありません
       *[other] スナップショット { $n } 個
    }
# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = 最初のコピーは1日以内に取ります。
# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = 使用量は { $size } です。測定日時: { $when }。
# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = すべて削除
# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = ホームフォルダーのスナップショット
# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = このコンピューターを使う全員のホームフォルダー全体を、.config などの隠しフォルダーも含めて 1 日 1 回スナップショットに取ります。各スナップショットは選んだ日数だけ残し、その後削除します。Folders では、どのファイルの古いバージョンも、間違えて削除したファイルも取り戻せます。右クリックして「以前のバージョン」を選びます。各自に見えるのはその日に見られたものだけなので、非公開のホームフォルダーは非公開のままです。ほかの人が開けたファイルは、そのスナップショットが削除されるまで、その中でも開けます。専用のディスクにあるホームフォルダーは含まれません。これらのスナップショットはシステムのものとは別です。ディスクの容量を使い、削除や変更をしたファイルも、それを含む最後のスナップショットが削除されるまで容量を使います。削除すると全員の容量がすぐに空きますが、元に戻せません。ディスクがほぼいっぱいの間は、スナップショットを取りません。ここの設定を変更するには、管理者のパスワードが必要です。
# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = ホームフォルダーの毎日のスナップショット
# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = すべてのホームフォルダー全体（隠しフォルダーも）を 1 日 1 回。{ $time } 残します。
# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = スナップショットを残す期間
# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = 保存期間
# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = スナップショットを確認しています…
# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = スナップショットを読み込めませんでした。
# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = スナップショット { $n } から起動したので、今することは保存されません。
# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
       *[other] スナップショット { $n } 個。いちばん新しいものは { $when } に作成。
    }
# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = スナップショットはまだありません。ソフトウェアを変える前に毎回取ります。
# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }、削除するまで保存
# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = スナップショットを復元
# Tip of the button that deletes a snapshot.
settings-snap-delete-this = スナップショットを削除
# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = 今すぐ再起動
# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = まだ設定されていません。
# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = スナップショットは設定されていません。trindle パッケージを再インストールすると設定されます: sudo apt install --reinstall trindle。
# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = 別の種類
# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = スナップショットには Btrfs が必要です。システムは { $fs } です。
# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = スナップショットには Btrfs が必要です。システムは { $fs } です。Debian をインストールするときに、システムに Btrfs を選んでください。
# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = スナップショットはありません
# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = スナップショットなし
# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = スナップショットはありません
# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = 読み込み中…
# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = スナップショットを読み込めませんでした
# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = まだありません
# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = 今すぐスナップショットを取る
# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = 先に通常どおり再起動してください。
# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
       *[other] 復元のあと別に取ってある古いシステム { $n } 個
    }
# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = 削除
# Heading of the card for taking a snapshot.
settings-snap-take-one = 新しいスナップショット
# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = システムファイルをロック
# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = ロック中
# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = ロック解除中
# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = スナップショット { $n } から起動しました
# Under the Started from snapshot heading.
settings-snap-nothing-kept = 変更は保存されません。
# Heading of a line on the Before restoring card.
settings-snap-files-too = スナップショット内の個人ファイル
# Heading of the card about what to know before restoring.
settings-snap-before = 復元する前に
# Help text of the Before restoring card (the information button).
settings-snap-before-about = スナップショットから起動したので、今することは保存されません。このままのシステムを残すには、一覧でその横の「スナップショットを復元」をクリックしてから、再起動してください。ホームフォルダがシステムの一部の場合があります。その場合、復元すると個人ファイルもそのときの状態に戻るので、新しいものは先に安全な場所にコピーしてください。
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }
