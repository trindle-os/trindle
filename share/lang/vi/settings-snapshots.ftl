
# machine translated (Vietnamese), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Ảnh chụp hệ thống

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = ảnh chụp hệ thống khôi phục hoàn tác sao lưu cập nhật hỏng phiên bản cũ tệp đã xoá snapshots snapshot restore undo rollback backup update broke btrfs snapper boot menu grub earlier versions older version previous deleted file put back recover home copies thư mục nhà hằng ngày ẩn dấu chấm keep folder daily hidden dot files

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Trindle đã không chụp vì đĩa gần đầy.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = hôm nay lúc { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = hôm qua lúc { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = vào { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Không khởi động lại được máy tính. Hãy khởi động lại từ vòng tròn.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Không khởi động lại được máy tính. Hãy khởi động lại từ Thanh.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Đang chụp ảnh hệ thống

# Said beside the set aside line while the space is freed.
settings-snap-freeing = Đang giải phóng…

# Said beside the set aside line once the space is freed.
settings-snap-freed = Đã giải phóng

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = Đang khôi phục

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = Sau lần khởi động lại tới, hệ thống trở về ảnh chụp { $n }. Các thay đổi từ lúc đó được để riêng ra, không bị mất.

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = Đang xoá

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = Đã xoá

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Đang chờ mật khẩu…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Mỗi ngày chụp một lần

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = Không chụp thêm nữa

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Đã lưu

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Đang xoá

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Đã xoá

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Chưa có ảnh chụp nào
       *[other] { $n } ảnh chụp
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = Bản đầu tiên sẽ được tạo trong vòng một ngày.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = Chúng chiếm { $size }, đo lúc { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Xoá tất cả

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Ảnh chụp thư mục nhà

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Mỗi ngày tạo một ảnh chụp toàn bộ thư mục nhà của mọi người trên máy tính, gồm cả thư mục ẩn như .config. Mỗi ảnh chụp được giữ trong số ngày đã chọn, rồi bị xoá. Folders có thể lấy lại phiên bản cũ của bất kỳ tệp nào, hoặc tệp lỡ xoá: nhấp chuột phải vào tệp và chọn Các phiên bản cũ. Mỗi người chỉ thấy những gì họ thấy được vào ngày đó, nên thư mục nhà riêng tư vẫn riêng tư. Tệp người khác mở được vẫn mở được cho họ trong ảnh chụp đó cho đến khi nó bị xoá. Thư mục nhà nằm trên đĩa riêng không được gồm. Các ảnh chụp này tách biệt với ảnh chụp hệ thống. Chúng dùng dung lượng đĩa: tệp đã xoá hoặc đã sửa vẫn chiếm chỗ cho đến khi ảnh chụp cuối cùng giữ nó bị xoá. Xoá chúng giải phóng chỗ ngay cho mọi người và không thể hoàn tác. Không chụp khi đĩa gần đầy. Cần mật khẩu quản trị viên để đổi bất kỳ điều gì ở đây.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Chụp thư mục nhà hằng ngày

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Toàn bộ mọi thư mục nhà, cả thư mục ẩn, mỗi ngày một lần. Giữ { $time }.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Giữ ảnh chụp trong

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Thời gian giữ

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Đang kiểm tra các ảnh chụp hệ thống…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Không thể đọc các ảnh chụp hệ thống.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Đã khởi động từ ảnh chụp { $n }, nên mọi thứ làm bây giờ sẽ không được giữ lại.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
       *[other] { $n } ảnh chụp. Ảnh mới nhất được tạo { $when }.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Chưa có ảnh chụp nào. Một ảnh được chụp trước mỗi lần thay đổi phần mềm.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, giữ cho đến khi xoá

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Khôi phục ảnh chụp

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Xoá ảnh chụp

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Khởi động lại ngay

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Chúng chưa được thiết lập.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Ảnh chụp hệ thống chưa được thiết lập. Cài lại gói trindle sẽ thiết lập chúng: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = loại khác

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Ảnh chụp cần Btrfs. Hệ thống dùng { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Ảnh chụp cần Btrfs. Hệ thống dùng { $fs }. Chọn Btrfs cho hệ thống khi cài Debian.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = Không có ảnh chụp

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Không có ảnh chụp hệ thống

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Không có ảnh chụp

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Đang tải…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Không thể đọc các ảnh chụp hệ thống

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Chưa có

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Chụp ảnh ngay

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Hãy khởi động lại bình thường trước.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
       *[other] { $n } hệ thống cũ được để riêng sau khi khôi phục
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Xoá

# Heading of the card for taking a snapshot.
settings-snap-take-one = Ảnh chụp mới

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Đã khởi động từ ảnh chụp { $n }

# Under the Started from snapshot heading.
settings-snap-nothing-kept = Các thay đổi sẽ không được giữ lại.

# Heading of a line on the Before restoring card.
settings-snap-files-too = Tệp cá nhân trong ảnh chụp

# Heading of the card about what to know before restoring.
settings-snap-before = Trước khi khôi phục

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Đã khởi động từ một ảnh chụp, nên mọi thứ làm bây giờ sẽ không được giữ lại. Để giữ hệ thống như hiện tại, nhấp Khôi phục ảnh chụp bên cạnh nó trong danh sách, rồi khởi động lại. Thư mục nhà có thể là một phần của hệ thống. Nếu vậy, khôi phục cũng đưa tệp cá nhân về như lúc đó, nên hãy chép mọi thứ mới sang nơi an toàn trước.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = Tệp hệ thống đã khoá

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Đã khoá

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Đã mở khoá
