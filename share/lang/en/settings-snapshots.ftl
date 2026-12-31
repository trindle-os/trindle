# Settings: the Snapshots page (src/settings/panels/snapshots.rs).

## The Snapshots page (src/settings/panels/snapshots.rs)

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Snapshots
# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = snapshots snapshot restore undo rollback roll back backup update broke btrfs snapper boot menu grub earlier versions keep earlier versions older version previous deleted file put back recover home copies home folder daily snapshot hidden dot files
# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Trindle didn't take a snapshot because the disk is nearly full.
# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = today at { $time }
# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = yesterday at { $time }
# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = on { $date }
# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Couldn't restart the computer. Restart it from the ring instead.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Couldn't restart the computer. Restart it from the bar instead.
# Said beside the Take a snapshot line while it works.
settings-snap-taking = Taking a snapshot
# Said beside the set aside line while the space is freed.
settings-snap-freeing = Freeing…
# Said beside the set aside line once the space is freed.
settings-snap-freed = Freed
# Said beside a snapshot while it is restored.
settings-snap-restoring = Restoring
# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = After the next restart, the system is restored to snapshot { $n }. Changes since then are set aside, not lost.
# Said beside a snapshot while it is deleted.
settings-snap-deleting = Deleting
# Said beside a snapshot once it is deleted.
settings-snap-deleted = Deleted
# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Waiting for the password…
# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = A snapshot is taken each day
# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = No more snapshots
# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Kept
# Said beside the home folder snapshots while they are cleared.
settings-snap-clearing = Deleting
# Said beside the home folder snapshots once they are cleared.
settings-snap-cleared = Deleted
# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] No snapshots yet
        [one] One snapshot
       *[other] { $n } snapshots
    }
# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = The first is taken within a day.
# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = They take { $size }, measured { $when }.
# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Delete all
# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Home folder snapshots
# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Takes one snapshot a day of the whole home folder of everyone on the computer, hidden folders such as .config included. Each snapshot is kept for the days chosen, then removed. Folders can restore an older version of any file, or one deleted by mistake: right-click it and choose Earlier versions. Each person only sees what they could see that day, so private home folders stay private. A file others could open stays open to them in that snapshot until it is removed. A home folder on a disk of its own is not included. These snapshots are separate from the system's. They use disk space: a deleted or changed file takes up space until the last snapshot holding it is removed. Deleting them frees the space straight away for everyone and can't be undone. No snapshot is taken while the disk is nearly full. An administrator's password is needed to change anything here.
# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Daily snapshot of home folder
# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Every home folder in full, hidden folders too, once a day. Kept for { $time }.
# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Keep snapshots for
# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Keeping time
# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Checking the snapshots…
# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Couldn't read the snapshots.
# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Started from snapshot { $n }, so nothing done now is kept.
# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } snapshot, made { $when }.
       *[other] { $n } snapshots. The newest was made { $when }.
    }
# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = No snapshots yet. One is taken before every software change.
# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, kept until deleted
# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Restore snapshot
# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Delete snapshot
# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Restart now
# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = They aren't set up yet.
# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Snapshots are not set up. Reinstalling the trindle package sets them up: sudo apt install --reinstall trindle.
# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = another kind
# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Snapshots need Btrfs. The system uses { $fs }.
# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Snapshots need Btrfs. The system uses { $fs }. Choose Btrfs for the system when installing Debian.
# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = No snapshots
# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = No snapshots
# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = No snapshots
# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Loading…
# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Couldn't read the snapshots
# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = None yet
# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Take snapshot now
# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Restart normally first.
# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] One old system kept aside after a restore
       *[other] { $n } old systems kept aside after restores
    }
# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Delete
# Heading of the card for taking a snapshot.
settings-snap-take-one = New snapshot
# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = System files locked
# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Locked
# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Unlocked
# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Started from snapshot { $n }
# Under the Started from snapshot heading.
settings-snap-nothing-kept = Changes won't be kept.
# Heading of a line on the Before restoring card.
settings-snap-files-too = Personal files in snapshots
# Heading of the card about what to know before restoring.
settings-snap-before = Before restoring
# Help text of the Before restoring card (the information button).
settings-snap-before-about = Started from a snapshot, so nothing done now is kept. To keep the system as it is, click Restore snapshot beside it in the list, then restart. The home folder may be part of the system. If so, restoring also restores personal files as they were, so copy anything new somewhere safe first.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }
