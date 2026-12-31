# machine translated (Korean), not yet reviewed by a person.

# Settings: the Snapshots page (src/settings/panels/snapshots.rs).

## The Snapshots page (src/settings/panels/snapshots.rs)

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = 스냅샷
# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = 스냅샷 복원 되돌리기 롤백 백업 업데이트 고장 btrfs snapper 부팅 메뉴 grub 이전 버전 예전 버전 삭제한 파일 되돌려 놓기 복구 홈 복사본 폴더 일일 숨김 점
# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = 디스크가 거의 가득 차서 Trindle이 스냅샷을 만들지 않았어요.
# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = 오늘 { $time }
# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = 어제 { $time }
# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = { $date }
# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = 컴퓨터를 다시 시작하지 못했어요. 링에서 다시 시작하세요.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = 컴퓨터를 다시 시작하지 못했어요. 바에서 다시 시작하세요.
# Said beside the Take a snapshot line while it works.
settings-snap-taking = 스냅샷 만드는 중
# Said beside the set aside line while the space is freed.
settings-snap-freeing = 공간 비우는 중…
# Said beside the set aside line once the space is freed.
settings-snap-freed = 비웠어요
# Said beside a snapshot while it is restored.
settings-snap-restoring = 복원하는 중
# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = 다음에 다시 시작하면 시스템이 스냅샷 { $n }번으로 돌아가요. 그 뒤의 변경 사항은 따로 보관되고 사라지지 않아요.
# Said beside a snapshot while it is deleted.
settings-snap-deleting = 삭제하는 중
# Said beside a snapshot once it is deleted.
settings-snap-deleted = 삭제했어요
# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = 비밀번호를 기다리는 중…
# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = 매일 스냅샷을 만들어요
# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = 더 이상 스냅샷을 만들지 않아요
# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = 보관 기간
# Said beside the home folder snapshots while they are cleared.
settings-snap-clearing = 삭제하는 중
# Said beside the home folder snapshots once they are cleared.
settings-snap-cleared = 삭제했어요
# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] 스냅샷이 아직 없어요
       *[other] 스냅샷 { $n }개
    }
# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = 첫 복사본은 하루 안에 만들어져요.
# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = { $size }을 차지해요. { $when }에 쟀어요.
# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = 모두 삭제
# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = 홈 폴더 스냅샷
# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = 이 컴퓨터의 모든 사용자의 홈 폴더 전체를 .config 같은 숨김 폴더까지 하루에 한 번 스냅샷으로 만들어요. 각 스냅샷은 선택한 일수만큼 보관한 뒤 제거해요. Folders에서 어떤 파일이든 이전 버전이나 실수로 삭제한 파일을 되살릴 수 있어요. 파일을 마우스 오른쪽 버튼으로 누르고 이전 버전을 선택하세요. 각 사람은 그날 볼 수 있던 것만 보므로 개인 홈 폴더는 계속 비공개예요. 다른 사람이 열 수 있던 파일은 그 스냅샷이 제거될 때까지 그 안에서 계속 열 수 있어요. 별도의 디스크에 있는 홈 폴더는 포함되지 않아요. 이 스냅샷은 시스템 스냅샷과 별개예요. 디스크 공간을 차지해요. 삭제하거나 바꾼 파일은 그 파일이 든 마지막 스냅샷이 제거될 때까지 공간을 차지해요. 삭제하면 모든 사용자의 공간이 바로 비워지고, 되돌릴 수 없어요. 디스크가 거의 가득 차면 스냅샷을 만들지 않아요. 여기에서 무엇이든 바꾸려면 관리자 비밀번호가 필요해요.
# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = 홈 폴더 일일 스냅샷
# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = 모든 홈 폴더 전체를 숨김 폴더까지 하루에 한 번. { $time } 동안 보관해요.
# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = 스냅샷 보관 기간
# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = 보관 기간
# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = 스냅샷을 확인하는 중…
# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = 스냅샷을 읽지 못했어요.
# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = 스냅샷 { $n }번으로 시작해서 지금 하는 일은 저장되지 않아요.
# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
       *[other] 스냅샷 { $n }개. 가장 최근 것은 { $when }에 만들었어요.
    }
# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = 아직 스냅샷이 없어요. 소프트웨어를 바꾸기 전에 하나씩 만들어져요.
# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, 삭제할 때까지 보관
# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = 스냅샷 복원
# Tip of the button that deletes a snapshot.
settings-snap-delete-this = 스냅샷 삭제
# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = 지금 다시 시작
# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = 아직 설정되지 않았어요.
# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = 스냅샷이 설정되지 않았어요. trindle 패키지를 다시 설치하면 설정돼요: sudo apt install --reinstall trindle.
# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = 다른 종류
# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = 스냅샷에는 Btrfs가 필요해요. 시스템은 { $fs }를 써요.
# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = 스냅샷에는 Btrfs가 필요해요. 시스템은 { $fs }를 써요. Debian을 설치할 때 시스템에 Btrfs를 고르세요.
# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = 스냅샷 없음
# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = 스냅샷 없음
# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = 스냅샷 없음
# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = 불러오는 중…
# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = 스냅샷을 읽지 못했어요
# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = 아직 없어요
# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = 지금 스냅샷 만들기
# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = 먼저 평소처럼 다시 시작하세요.
# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
       *[other] 복원 뒤 따로 보관한 옛 시스템 { $n }개
    }
# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = 삭제
# Heading of the card for taking a snapshot.
settings-snap-take-one = 새 스냅샷
# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = 시스템 파일 잠금
# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = 잠김
# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = 풀림
# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = 스냅샷 { $n }번으로 시작함
# Under the Started from snapshot heading.
settings-snap-nothing-kept = 바뀐 내용은 저장되지 않아요.
# Heading of a line on the Before restoring card.
settings-snap-files-too = 스냅샷의 개인 파일
# Heading of the card about what to know before restoring.
settings-snap-before = 복원하기 전에
# Help text of the Before restoring card (the information button).
settings-snap-before-about = 스냅샷으로 시작해서 지금 하는 일은 저장되지 않아요. 시스템을 이대로 두려면 목록에서 그 옆의 스냅샷 복원을 누른 다음 다시 시작하세요. 홈 폴더가 시스템의 일부일 수 있어요. 그렇다면 복원할 때 개인 파일도 그때 모습으로 돌아가니, 새 파일은 먼저 안전한 곳에 복사하세요.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }
