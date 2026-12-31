
# machine translated (Vietnamese), not yet reviewed by a person.

# Title of the Drives window, the big title at the top of its page, and the title of the card shown when the drive service is missing.
disks-title = Ổ đĩa

# Tip of the round i button beside the title, which opens the longer words about the page.
disks-about-tip = Giới thiệu Ổ đĩa

# First paragraph of the longer words that open from the i beside the title.
disks-help-1 = Ổ đĩa cho thấy mọi ổ đĩa trong hoặc cắm vào máy tính, dưới dạng một thanh chia theo các phân vùng. Chiều rộng của phân vùng cho biết dung lượng, còn độ tô màu cho biết nó đã đầy đến đâu.

# Second paragraph of the longer words that open from the i beside the title.
disks-help-2 = Dưới hình vẽ, mỗi ổ đĩa có một thẻ. Thẻ dùng để mở, gắn hoặc bỏ gắn một phân vùng, tháo ổ đĩa ra an toàn hoặc tắt nó. Bút chì trên một phân vùng dùng để đổi tên, chọn thư mục, gắn khi khởi động, đổi kích thước, kiểm tra, sửa chữa, định dạng hoặc xóa nó. Dấu cộng trong vùng trống tạo một phân vùng mới.

# Third paragraph of the longer words that open from the i beside the title.
disks-help-3 = Ổ đĩa mà hệ thống chạy từ đó không thể thay đổi theo cách làm xóa hay dời dữ liệu. Mọi thay đổi với bất kỳ ổ đĩa nào đều hỏi mật khẩu quản trị viên. Con mắt ẩn một ổ đĩa hoặc phân vùng khỏi Folders và vòng tròn. Nó vẫn ở trong danh sách, màu xám, và không bị khóa.
# Third paragraph of the longer words that open from the i beside the title.
# Shown instead of disks-help-3 when the desktop has the bar.
disks-help-3-bar = Ổ đĩa mà hệ thống chạy từ đó không thể thay đổi theo cách làm xóa hay dời dữ liệu. Mọi thay đổi với bất kỳ ổ đĩa nào đều hỏi mật khẩu quản trị viên. Con mắt ẩn một ổ đĩa hoặc phân vùng khỏi Folders và Thanh. Nó vẫn ở trong danh sách, màu xám, và không bị khóa.

# Title of the main card, which draws every drive as a bar of its parts.
disks-your-drives = Mọi ổ đĩa

# Red sentence at the top of the page when the list of drives could not be read at all.
disks-cannot-read = Lúc này không đọc được các ổ đĩa.

# Tip of the round button that asks for the list of drives again, on the card shown when the drive service is missing.
disks-try-again = Thử lại

# Tip of the round button that asks for the list of drives again, shown with the line that says no drives were found.
disks-look-again = Thử lại

# Line shown on the main card when the computer lists no drive at all.
disks-no-drives = Không tìm thấy ổ đĩa nào

# Name of the program that is missing, in the red words when the drive service cannot be reached.
disks-missing-service = Dịch vụ ổ đĩa

# Name of the program that is missing, in the red words when the system bus cannot be reached.
disks-missing-bus = Bus hệ thống

# Red words on the card shown when what Drives needs is not there. { $what } is the name of the missing program; { $package } is the package to install.
disks-missing = { $what } không khả dụng. Hãy cài bằng lệnh: sudo apt install { $package }

# Sentence at the top of the page while the first look at the drives is being taken.
disks-headline-loading = Đang xem các ổ đĩa…

# Red sentence at the top of the page when a drive says it is failing. { $name } is the drive's name.
disks-headline-failing = { $name } đang hỏng. Sao chép ngay các tệp cần thiết sang ổ đĩa khác.

# Sentence at the top of the page when a drive has worn-out or damaged spots. { $name } is the drive's name; { $troubles } lists what is wrong.
disks-headline-look = { $name } cần được xem xét: { $troubles }.

# Red sentence at the top of the page when the computer's own disk is almost full. { $free } is the free space; { $plugged } is how many drives are plugged in from outside.
disks-headline-full =
    { $plugged ->
        [0] Máy tính gần đầy, chỉ còn trống { $free }. Sớm xóa hoặc dời bớt tệp.
       *[other] Máy tính gần đầy, chỉ còn trống { $free }. Có { $plugged } ổ đĩa đang cắm vào. Sớm xóa hoặc dời bớt tệp.
    }

# Sentence at the top of the page when the computer's own disk is filling up. { $free } is the free space; { $plugged } is how many drives are plugged in from outside.
disks-headline-getting-full =
    { $plugged ->
        [0] Máy tính sắp đầy, còn trống { $free }.
       *[other] Máy tính sắp đầy, còn trống { $free }. Có { $plugged } ổ đĩa đang cắm vào.
    }

# Sentence at the top of the page when the computer's own disk has plenty of room. { $free } is the free space; { $plugged } is how many drives are plugged in from outside.
disks-headline-plenty =
    { $plugged ->
        [0] Máy tính còn nhiều chỗ, trống { $free }.
       *[other] Máy tính còn nhiều chỗ, trống { $free }. Có { $plugged } ổ đĩa đang cắm vào.
    }

# Title of the card with the ring for the disk the system is on.
disks-ring-system = Máy tính

# Title of the card with the ring for the place that holds your own files.
disks-ring-files = Tệp cá nhân

# Sentence on a ring's card. { $free } is the free space; { $place } is system for the disk the system is on, or files for the place that holds your own files.
disks-ring-still-free =
    { $place ->
        [system] Còn trống { $free } trên ổ đĩa hệ thống
       *[files] Còn trống { $free } cho tệp cá nhân
    }

# What a screen reader says for a ring. { $name } is the place; { $full } is how full it is as a percentage; { $free } and { $whole } are sizes.
disks-ring-tip = { $name }: đầy { $full }, trống { $free } trên { $whole }

# Words beside a ring, after how full it is. { $whole } is the size of the place.
disks-ring-of = trên { $whole }

# Health reading in the line under the picture when no drive has taken a reading yet.
disks-health-none = Các ổ đĩa chưa gửi số liệu tình trạng nào

# Health reading in the line under the picture when the one drive that has taken a reading is fine.
disks-health-one = Khỏe mạnh, theo kiểm tra của chính ổ đĩa

# Health reading in the line under the picture when every drive is fine. { $n } is how many drives say so.
disks-health-all =
    { $n ->
       *[other] Cả { $n } ổ đĩa đều đạt kiểm tra riêng của chúng
    }

# Health reading in the line under the picture when some drives need a look. { $n } is how many.
disks-health-look =
    { $n ->
       *[other] { $n } ổ cần được xem xét: xem thẻ của chúng
    }

# Line under the picture of the drives. { $n } is how many drives there are; { $total } is their size together; { $health } says how healthy they are.
disks-together =
    { $n ->
       *[other] { $n } ổ đĩa, tổng cộng { $total }. { $health }.
    }

# Line under a part of a drive, in the picture and in its row. { $size } is how much is free.
disks-free = trống { $size }

# Line under a part of a drive in the picture when it holds files but is not mounted.
disks-map-not-mounted = Chưa gắn

# Name of the free space between parts, in the picture and as the label of its row.
disks-free-space = Vùng trống

# Name of the only block drawn for a drive that has no disc or card in it.
disks-map-no-disc = Không có đĩa hay thẻ

# Name of the only block drawn for a drive that has nothing on it yet.
disks-map-empty = Trống

# Line beside a drive's name in the picture, and under its name on its card, for a drive that plugs in. { $size } is the drive's size.
disks-drive-removable = { $size }, USB hoặc tháo rời được

# Line beside a drive's name in the picture, and under its name on its card, for a drive inside the computer. { $size } is the drive's size.
disks-drive-internal = { $size }, bên trong máy tính

# Line beside a drive's name in the picture for a drive that plugs in and that has been hidden. { $size } is the drive's size.
disks-drive-removable-hidden = { $size }, USB hoặc tháo rời được, đã ẩn

# Line beside a drive's name in the picture for a drive inside the computer that has been hidden. { $size } is the drive's size.
disks-drive-internal-hidden = { $size }, bên trong máy tính, đã ẩn

# What a screen reader says for a part in the picture that is filled. { $name } is the part; { $full } is how full it is as a percentage; { $words } is what is free.
disks-spoken-part-full = { $name }, đầy { $full }, { $words }

# What a screen reader says for a part in the picture. { $name } is the part; { $words } says what it is or how much is free.
disks-spoken-part = { $name }, { $words }

# What a screen reader says for a drive in the picture. { $name } is the drive; { $words } is its size and where it is; { $parts } is the list of its parts.
disks-spoken-drive = { $name }, { $words }: { $parts }.

# Name given to a part that has no label and no device name.
disks-part-name = Phân vùng

# Name given to a drive that gives no maker or model.
disks-drive-name = Ổ đĩa

# A drive's name with its size, used in the warnings and under the floating boxes. { $name } is the drive; { $size } is its size.
disks-drive-words = { $name }, { $size }

# Kind of a part that is swap space.
disks-kind-swap = Swap

# Kind of an encrypted part that is unlocked.
disks-kind-crypto-open = Đã mã hóa, đã mở khóa

# Kind of an encrypted part that is locked.
disks-kind-crypto-locked = Đã mã hóa, đã khóa

# Kind of a part that holds other parts.
disks-kind-container = Chứa các phân vùng

# Kind of a part that has no filesystem on it.
disks-kind-none = Không có hệ thống tệp

# A part's kind with what the computer uses it for. { $kind } is the kind; { $role } is efi, legacy or loader.
disks-kind-role =
    { $role ->
        [efi] { $kind }, EFI, phân vùng mà máy tính khởi động từ đó
        [legacy] { $kind }, phân vùng mà máy tính đời cũ khởi động từ đó
       *[loader] { $kind }, phân vùng riêng của trình khởi động
    }

# One line in the list of kinds a part can be formatted as. { $name } is the name of the kind of file system; { $what } says what it is for.
disks-kind-line = { $name }: { $what }

# What the exFAT kind is for, in the list of kinds.
disks-kind-exfat-for = mọi máy tính

# What the ext4 kind is for, in the list of kinds.
disks-kind-ext4-for = chỉ Linux

# What the NTFS kind is for, in the list of kinds.
disks-kind-ntfs-for = Windows

# What the FAT kind is for, in the list of kinds.
disks-kind-vfat-for = thiết bị cũ

# Trouble a drive reports about its spare space.
disks-trouble-spare = sắp hết dung lượng dự phòng

# Trouble a drive reports about its heat.
disks-trouble-temperature = quá nóng

# Trouble a drive reports about wearing out, and what a drive says when some of its readings are failing.
disks-trouble-wearing-out = đang bị mòn

# Trouble a drive reports when it has made itself read-only.
disks-trouble-readonly = đã chuyển sang chỉ đọc

# Trouble a drive reports about the memory it uses to back up its work.
disks-trouble-volatile = bộ nhớ sao lưu của nó đã hỏng

# Trouble a drive reports when part of it has made itself read-only.
disks-trouble-pmr = một phần đã chuyển sang chỉ đọc

# Trouble a drive reports when it has been used past what its maker expects.
disks-trouble-worn = đã mòn quá tuổi thọ dự kiến

# Trouble a drive reports about damaged spots. { $n } is how many.
disks-health-damaged =
    { $n ->
       *[other] { $n } vùng hỏng
    }

# A drive's reading of its heat. { $degrees } is the number of degrees.
disks-health-temperature = { $degrees } °C

# A drive's reading of how long it has been used. { $n } is the number of hours; { $hours } is the same number written with its thousands marks.
disks-health-hours =
    { $n ->
       *[other] đã dùng { $hours } giờ
    }

# How a drive says it is when it is failing, on its card.
disks-health-failing = Đang hỏng. Sao chép ngay các tệp cần thiết sang ổ đĩa khác

# How a drive says it is when something is wrong, on its card. { $troubles } lists what is wrong.
disks-health-attention = Cần chú ý: { $troubles }

# How a drive says it is when all is well, on its card.
disks-health-ok = Khỏe mạnh

# The line on a drive's card about its health. { $state } is how it is; { $readings } are the readings that go with it.
disks-health-line = { $state }, { $readings }

# Line under a drive's name when its case answers but the drive inside it does not.
disks-no-answer = Không trả lời

# Red words on a drive's card when its case answers but the drive inside it does not.
disks-no-answer-help = Vỏ của ổ đĩa đã kết nối, nhưng ổ đĩa bên trong không phản hồi. Rút ra, chờ mười giây, rồi cắm vào cổng màu xanh hoặc cổng USB-C bằng cáp riêng của nó. Nếu vẫn vậy, ổ đĩa bên trong có thể đã lỏng hoặc hỏng.

# Tip of the round button on a drive's card that takes the drive out safely.
disks-remove-safely = Tháo an toàn

# Tip of the round button on a drive's card that powers the drive off.
disks-power-off-tip = Tắt nguồn

# Tip of the round button on a drive's card that opens the box for erasing the whole drive, and the name of that box's row and its button.
disks-erase-whole = Xoá tất cả

# Tip of the eye that shows a hidden drive or part again. { $what } is drive or part.
disks-eye-show =
    { $what ->
        [drive] Bỏ ẩn ổ đĩa
       *[partition] Bỏ ẩn phân vùng
    }

# Tip of the eye that hides a drive or part. { $what } is drive or part; { $lock } is the note that hiding does not protect it.
disks-eye-hide =
    { $what ->
        [drive] Ẩn ổ đĩa. { $lock }
       *[partition] Ẩn phân vùng. { $lock }
    }

# Note on the card of a hidden drive. { $lock } is the note that hiding does not protect it.
disks-hidden-note = Đã ẩn khỏi Folders và vòng tròn. { $lock }
# Note on the card of a hidden drive. { $lock } is the note that hiding does not protect it.
# Shown instead of disks-hidden-note when the desktop has the bar.
disks-hidden-note-bar = Đã ẩn khỏi Folders và Thanh. { $lock }

# Note on the card of the drive the system runs from.
disks-system-note = Hệ thống chạy từ ổ đĩa đó, nên không thể xóa nó.

# Note on the card of a drive that has no partition table.
disks-no-table = Ổ đĩa không có bảng phân vùng, nên toàn bộ ổ còn trống.

# Part of the line under a part's name, when it holds files but is not mounted.
disks-part-not-mounted = chưa gắn

# Part of the line under a part's name, when it is mounted at start-up. { $dir } is the folder.
disks-part-startup = gắn khi khởi động trong { $dir }

# Part of the line under a part's name, when it is not mounted at start-up but has a folder. { $dir } is the folder.
disks-part-appears = xuất hiện trong { $dir }

# Part of the line under a part's name, when it is mounted somewhere. { $dir } is the folder.
disks-part-in = trong { $dir }

# Tip of the round button that opens the folder a part is mounted in.
disks-open = Mở

# Tip of the round button that mounts a part.
disks-mount = Gắn

# Tip of the round button that unmounts a part.
disks-unmount = Bỏ gắn

# Tip of the round button on a part that opens the box of changes.
disks-change-it = Sửa

# Placeholder of the typing boxes for a part's name, and label of its row.
disks-name = Tên

# Placeholder of the typing box for the name a new or formatted part is given; it may be left empty.
disks-name-optional = Tên (tùy chọn)

# Tip of the button that saves a part's new name.
disks-rename-tip = Đổi tên

# Placeholder of the typing box for a part's folder.
disks-folder-name = Tên thư mục

# Tip of the button that saves a part's folder.
disks-use-folder = Dùng thư mục

# Label of the row where a part's folder is chosen.
disks-folder = Thư mục

# Label of the row with the switch for mounting a part at start-up, and the spoken name of that switch.
disks-mount-startup = Gắn khi khởi động

# Spoken name of the sliders that choose a size in gigabytes, for resizing a part and for making a new one.
disks-size-gb = Kích thước tính bằng GB

# Note under the Size row. { $least } and { $most } are the smallest and largest sizes.
disks-resize-range = Từ { $least } đến { $most }

# Note under the Size row when the smallest size is not known until the part is mounted. { $least } and { $most } are the smallest and largest sizes.
disks-resize-range-mount = Từ { $least } đến { $most }. Hãy gắn nó để xem nó nhỏ được đến đâu.

# Tip of the button that resizes a part.
disks-resize-tip = Đổi kích thước

# Label of the row where a part is resized.
disks-size = Kích thước

# Said above the Format and Erase buttons at all times. { $words } names what is erased.
disks-format-erases = Xóa mọi thứ trên { $words }. Không thể hoàn tác.

# Warning shown after the first press of the resize button. { $name } is the part; { $drive } is the drive; { $from } is its size now; { $to } is the size asked for.
# SAFETY: needs a human review before it ships
disks-resize-warning = Nhấp lần nữa để đổi { $name } trên { $drive } từ { $from } thành { $to }

# Label of the row where room is made for a new part under a part that is in use.
disks-room-label = Dung lượng cho phân vùng

# Spoken name of the slider that chooses how much room to make.
disks-room-gb = Chỗ tính bằng GB

# Tip of the button that makes room under a part that is in use.
disks-room-tip = Giải phóng dung lượng

# Warning shown after the first press of the make room button. { $name } is the part; { $drive } is the drive; { $size } is the room asked for.
# SAFETY: needs a human review before it ships
disks-room-warning = Nhấp lần nữa để lấy { $size } từ { $name } trên { $drive }. Trindle sẽ chụp ảnh nhanh trước.

# Tip of the button that checks a part for faults.
disks-check-tip = Kiểm tra lỗi

# Tip of the button that repairs a part.
disks-repair-tip = Sửa chữa

# Label of the row where a part is checked and repaired.
disks-faults = Lỗi

# Warning shown after the first press of the repair button. { $name } is the part; { $drive } is the drive.
# SAFETY: needs a human review before it ships
disks-repair-warning = Nhấp lần nữa để sửa { $name }, trên { $drive }

# Spoken name of the choice of the kind of file system when formatting or making a part.
disks-kind = Loại

# Label of the row where a part is formatted.
# SAFETY: needs a human review before it ships
disks-format = Định dạng

# Tip of the button that formats a part.
disks-format-tip = Định dạng

# Warning shown after the first press of the format or erase button. { $words } names what is erased.
# SAFETY: needs a human review before it ships
disks-format-warning = Nhấp lần nữa để xóa mọi thứ trên { $words }

# Names a part in the warning before it is formatted. { $name } is the part; { $size } is its size; { $drive } is the drive.
disks-part-where = { $name }, { $size }, trên { $drive }

# Spoken name of the button that deletes a part, which is also what it says after the first press. { $name } is the part; { $size } is its size; { $drive } is the drive.
# SAFETY: needs a human review before it ships
disks-delete-name = Xóa { $name }, { $size }, trên { $drive }

# Label of the row where a part is deleted.
# SAFETY: needs a human review before it ships
disks-delete-label = Xóa phân vùng

# Tip of the round button on free space that opens the box for making a new part.
disks-new-part-tip = Phân vùng mới

# Label of the row where a new part is made.
disks-new-part = Phân vùng mới

# Tip of the button that makes a new part.
disks-make-tip = Tạo

# Warning shown after the first press of the button that makes a new part. { $size } is the size asked for; { $drive } is the drive.
# SAFETY: needs a human review before it ships
disks-make-warning = Nhấp lần nữa để tạo phân vùng mới { $size } trên { $drive }

# Title of the box for erasing a whole drive. { $name } is the drive.
# SAFETY: needs a human review before it ships
disks-sheet-erase = Xóa { $name }

# Line under the title of the box for a part. { $size } is the part's size; { $drive } is the drive.
disks-sheet-part = { $size }, trên { $drive }

# Title of the box for making a new part in free space.
disks-sheet-new = Phân vùng mới

# Line under the title of the box for making a new part. { $size } is the free space; { $drive } is the drive.
disks-sheet-gap = trống { $size }, trên { $drive }

# Tip of the round button that closes the box of changes.
disks-close = Đóng

# Words on a row while a part is being mounted.
disks-mounting = Đang gắn

# Words on a row when a part has been mounted.
disks-mounted = Đã gắn

# Words on a row while a part is being unmounted.
disks-unmounting = Đang bỏ gắn

# Words on a row when a part has been unmounted.
disks-unmounted = Đã bỏ gắn

# Words on a drive's row while it is being closed so it can be removed.
disks-closing-it = Đang đóng

# Words on a drive's row when it is safe to remove.
disks-safe-remove = An toàn để tháo

# Words on a drive's row while it is being powered off.
disks-powering-off = Đang tắt nguồn

# Words on a drive's row when it has been powered off.
disks-off-safe = An toàn để rút ra

# Words on a row while a part is being renamed.
disks-renaming = Đang đổi tên

# Words on a row when a part has been renamed.
disks-renamed = Đã đổi tên

# Words on a row when the person emptied the folder box, so the computer chooses the folder.
disks-folder-auto = Thư mục được chọn tự động

# Words on a row when a part has been given a folder. { $dir } is the folder.
disks-folder-appears = Nó xuất hiện trong { $dir }

# Words on a row when a part is set to mount at start-up. { $dir } is the folder.
disks-startup-on = Gắn khi khởi động trong { $dir }

# Words on a row when a part is set not to mount at start-up.
disks-startup-off = Không gắn khi khởi động

# Words on a row while a folder or start-up choice is being saved.
disks-saving = Đang lưu

# Words on a row while a part is being resized.
disks-resizing = Đang đổi kích thước

# Words on a row when a part has been resized. { $size } is its new size.
disks-resized = Đã đổi kích thước thành { $size }

# Red words on the row that makes room, when the files to make smaller cannot be found.
disks-room-files-missing = Trindle không tìm thấy tệp, nên không thể tạo chỗ.

# Words on a row while the snapshot is taken before room is made.
disks-snapshot-taking = Đang chụp ảnh nhanh

# Red words when the snapshot taken before making room could not be found afterwards.
disks-snapshot-missing = Sau đó Trindle không tìm thấy ảnh nhanh.

# Red words when the snapshot, or switching off the swap file, before making room failed. { $why } is why, as a sentence.
disks-snapshot-failed = { $why } Chưa đổi kích thước gì.

# Red words when things changed while the snapshot was being taken.
disks-snapshot-changed = Có gì đó đã thay đổi trong lúc Trindle chụp ảnh nhanh, nên không có gì được đổi kích thước.

# Words on a row while room is being made.
disks-making-room = Đang giải phóng dung lượng

# Words on a row while the swap file is switched off before room is made.
disks-swap-off-doing = Đang tắt tệp hoán đổi

# Words on a row while the swap file is switched back on after room is made.
disks-swap-on-doing = Đang bật lại tệp hoán đổi

# Red words when the swap file couldn't be switched back on after making room. { $done } is how making room went, { $why } why the swap file is still off, both as sentences.
disks-swap-still-off = { $done } Tệp hoán đổi vẫn tắt cho đến khi khởi động lại. { $why }

# Words on a row when room has been made. { $size } is how much.
disks-room-made = Đã tạo { $size } chỗ

# Words on a row while a part is being repaired.
disks-repairing = Đang sửa chữa

# Words on a row when a part has been repaired.
disks-repaired = Đã sửa chữa

# Red words when some faults could not be put right.
disks-repair-failed = Trindle không sửa được một số lỗi. Sao chép các tệp cần thiết sang ổ đĩa khác.

# Words on a row while a part is being checked.
disks-checking = Đang kiểm tra

# Words on a row when the check found no faults.
disks-no-faults = Không thấy lỗi

# Red words when the check found faults.
disks-faults-found = Đã thấy lỗi. Nhấp vào cờ lê để sửa.

# Words on a row while a part or drive is being formatted.
# SAFETY: needs a human review before it ships
disks-formatting = Đang định dạng

# Words on a row when a part has been formatted.
# SAFETY: needs a human review before it ships
disks-formatted = Đã định dạng

# Words for the step of erasing a whole drive, in the account of a change that stopped part-way.
# SAFETY: needs a human review before it ships
disks-erasing-whole = xóa toàn bộ ổ đĩa

# Red words when a freshly formatted part could not be found to give it its folder again.
disks-new-part-missing = Không tìm thấy phân vùng mới.

# Red words when the drive service could not be reached to give a formatted part its folder again.
disks-service-unreachable = Không kết nối được dịch vụ ổ đĩa.

# Red words when the identifier of a freshly formatted part could not be read.
disks-uuid-unread = Trindle không đọc được mã nhận dạng của phân vùng mới.

# Words on a row while a part is being deleted.
# SAFETY: needs a human review before it ships
disks-deleting = Đang xóa

# Words on a row when a part has been deleted.
# SAFETY: needs a human review before it ships
disks-deleted = Đã xóa

# Words on a row while a new part is being made.
disks-making-it = Đang tạo

# Words on a row when a new part has been made.
disks-made = Đã tạo

# Red words under an eye when hiding or showing could not be kept. { $why } is the system's reason.
disks-hide-failed = Không lưu được thay đổi: { $why }

# Words on a row while a change is being made. { $doing } says what is being done.
disks-working = { $doing }…

# Words on a row while a change is being made, after the window was asked to close. { $doing } says what is being done; { $closing } says the window stays open.
disks-working-stays = { $doing }… { $closing }

# Red words when the password could not be checked for. { $words } is that sentence; { $why } is the reason.
disks-not-sure-why = { $words } ({ $why })

# Red words under the folder name box when it is empty.
disks-name-empty = Nhập tên trước.

# Red words under the folder name box when it is too long. { $max } is the most letters allowed.
disks-name-too-long =
    { $max ->
       *[other] Tên đó quá dài. Hãy giữ trong { $max } ký tự.
    }

# Red words under the folder name box when it has letters that are not allowed.
disks-name-letters = Chỉ dùng chữ cái, chữ số, - và _ (không có dấu cách).

# Red words under the folder name box when it starts with a dash.
disks-name-start = Hãy bắt đầu bằng một chữ cái hoặc chữ số.

# Red words under the folder name box when the folder is taken. { $dir } is the folder.
disks-name-taken = { $dir } đã được dùng.

# Red words under a part's name box when the name is too long for its kind of file system. { $max } is the most letters allowed.
disks-label-too-long =
    { $max ->
       *[other] Tên đó quá dài cho phân vùng. Giữ trong { $max } ký tự.
    }

# Red words under a part's name box when a FAT name has marks that are not allowed.
disks-label-fat-marks = Tên FAT không được chứa * ? . , ; : / \ | + = < > [ ] hoặc ".

# Red words under the Size row when the kind of part must be mounted before it can be resized. { $way } is larger or smaller.
disks-resize-mount-first =
    { $way ->
        [larger] Gắn nó trước. Loại phân vùng đó chỉ có thể làm lớn hơn khi đang gắn.
       *[smaller] Gắn nó trước. Loại phân vùng đó chỉ có thể làm nhỏ hơn khi đang gắn.
    }

# Red words under the Size row when the kind of part cannot be resized. { $way } is larger or smaller.
disks-resize-cannot =
    { $way ->
        [larger] Loại đó không thể làm lớn hơn.
       *[smaller] Loại đó không thể làm nhỏ hơn.
    }

# Red words when the password box was closed with no password. Said whole, as a sentence.
disks-no-password = Chưa nhập mật khẩu, nên không có gì thay đổi.

# Red words when the password box was closed with no password, after some steps of a change were already done.
disks-no-password-part-way = Chưa nhập mật khẩu, nên công việc đã dừng giữa chừng.

# Red words when another change is pressed while one is still being made.
disks-change-going = Một thay đổi đang được thực hiện.

disks-one-at-a-time = Một thay đổi khác vẫn đang được thực hiện. Hãy thử lại khi nó xong.

# Red words when it could not be made sure that the password would be asked for.
disks-not-sure = Trindle không thể bảo đảm sẽ hỏi mật khẩu, nên không có gì thay đổi.

# Red words after how a change ended, when the password just given could not be taken back.
disks-standing = Trindle không hủy được mật khẩu. Trong vài phút, một thay đổi khác với ổ đĩa có thể không hỏi mật khẩu. Trindle đang thử lại.

# Words after how a change ended, when the password just given has been taken back after all.
disks-taken-back = Mật khẩu đã được hủy, nên thay đổi tiếp theo sẽ hỏi mật khẩu.

# Red words when a change could not be started because there is no drive service to ask.
disks-no-service = Trindle không thể kết nối tới dịch vụ ổ đĩa, nên không có gì thay đổi.

# Red words said the next time Drives opens, about a change it was closed or ended in the middle of.
disks-closed = Ổ đĩa đã bị đóng trong lúc thay đổi.

# Words on the row of a change still being made when the window is asked to close.
disks-stays-open = Ổ đĩa vẫn mở cho đến khi thay đổi xong.

# Red words for a refusal. { $reason } says why, without a full stop.
disks-nothing-changed = { $reason }, nên không có gì thay đổi.

# Red words for a refusal that came after some steps of a change were done. { $reason } says why, without a full stop.
disks-part-way = { $reason }, nên công việc đã dừng giữa chừng.

# Reason given when the drive service could not be asked, without a full stop.
disks-service-not-asked = Không hỏi được dịch vụ ổ đĩa

# Red words when a change stopped part-way for a reason that was not a refusal. { $why } is the reason, as a sentence.
disks-failed-part-way = { $why } Công việc đã dừng giữa chừng.

# Full stop put after words that end without one. { $words } are the words.
disks-sentence = { $words }.

# List of steps in the account of a change that stopped part-way, for the steps that were done. { $steps } lists them.
disks-list-done = Đã xong: { $steps }.

# List of steps in the account of a change that stopped part-way, for the step that failed. { $steps } lists it.
disks-list-failed = Thất bại: { $steps }.

# List of steps in the account of a change that stopped part-way, for the steps that were not done. { $steps } lists them.
disks-list-not-done = Chưa làm: { $steps }.

# List of steps in the account of a change that was cut off, for the step that may or may not have been done. { $steps } lists it.
disks-list-not-known = Không rõ: { $steps }.

# Red words about a part that was unmounted for a change that did not mount it again. { $dev } is the part.
disks-left-unmounted = { $dev } đã được bỏ gắn cho thay đổi và vẫn chưa gắn.

# Red words about a part that was unmounted for a change that did nothing to the drive. { $dev } is the part.
disks-still-unmounted = { $dev } vẫn chưa gắn sau thay đổi. Gắn nó từ hàng của nó.

# Red words about a part that the step that stopped may have unmounted. { $dev } is the part.
disks-may-be-unmounted = { $dev } có thể đã bị bỏ gắn. Hãy xem hàng của nó.

# Red words about a part that could not be mounted again because that needs a password. { $dev } is the part.
disks-put-back-password = { $dev } đã được bỏ gắn cho thay đổi. Gắn lại từ hàng của nó và nhập mật khẩu của nó khi được hỏi.

# Red words about a part that could not be mounted again. { $dev } is the part; { $why } is why.
disks-put-back-failed = { $dev } đã được bỏ gắn cho thay đổi và không gắn lại được ({ $why }). Gắn nó từ hàng của nó.

# Red words under a freshly formatted part whose folder could not be kept. { $dir } is the folder; { $why } is why, as a sentence.
disks-folder-not-kept = Đã định dạng xong, nhưng Trindle không thể trả lại thư mục { $dir } cho nó. { $why } Hãy chọn lại thư mục từ hàng của nó.

# Red words when a drive is in use and cannot be unmounted.
disks-busy = Có thứ gì đó vẫn đang dùng nó. Hãy đóng mọi cửa sổ hoặc chương trình đang hiện tệp của nó, rồi thử lại.

# Red words when there is not enough room for what is on a part at the size asked for.
disks-no-room = Kích thước đó quá nhỏ so với các tệp đang có trên nó.

# Step of a change. { $dev } is the part.
disks-step-unmount = bỏ gắn { $dev }

# Step of a change. { $dev } is the part.
disks-step-mount = gắn lại { $dev }

# Step of a change.
disks-step-eject = chuẩn bị ổ đĩa để tháo ra

# Step of a change.
disks-step-power-off = tắt nguồn ổ đĩa

# Step of a change. { $dev } is the part.
# SAFETY: needs a human review before it ships
disks-step-format = định dạng { $dev }

# Step of a change.
disks-step-create = tạo phân vùng

# Step of a change. { $dev } is the part.
# SAFETY: needs a human review before it ships
disks-step-delete = xóa { $dev }

# Step of a change. { $dev } is the part.
disks-step-resize-part = đổi kích thước { $dev }

# Step of a change. { $dev } is the part.
disks-step-resize = đổi kích thước nội dung trên { $dev }

# Step of a change. { $dev } is the part.
disks-step-repair = sửa chữa { $dev }

# Step of a change. { $dev } is the part.
disks-step-check = kiểm tra { $dev }

# Step of a change. { $dev } is the part.
disks-step-rename = đổi tên { $dev }

# Step of a change. { $dev } is the part.
disks-step-fstab = lưu thiết lập thư mục và khởi động cho { $dev }

# Step of a change that has no words of its own. { $method } is what the drive service was asked; { $dev } is the part.
disks-step-other = bước { $method } trên { $dev }

# Red words under the Make room row for a part of a kind that cannot be made smaller in use, and that can when it is not in use. { $kind } is the kind of file system.
disks-room-ext-offline = Phân vùng { $kind } chỉ có thể thu nhỏ khi không dùng, nên Trindle không tạo chỗ từ nó được.

# Red words under the Make room row for an xfs part.
disks-room-xfs-fixed = Phân vùng XFS không thể thu nhỏ.

# Red words under the Make room row for any other kind of part in use. { $kind } is the kind of file system.
disks-room-other-kind = Phân vùng { $kind } không thể thu nhỏ khi đang dùng.

# Red words under the Make room row when a snapshot cannot be taken of the part.
disks-room-no-snapshot = Trindle chỉ chụp ảnh nhanh được ổ đĩa của chính hệ thống, nên không tạo chỗ được.

# Red words under the Make room row.
disks-room-not-in-table = Nó không phải một phân vùng trong bảng phân vùng của ổ đĩa, nên Trindle không thể tạo chỗ từ nó.

# Red words under the Make room row.
disks-room-no-online-shrink = Dịch vụ ổ đĩa không thu nhỏ được Btrfs khi đang dùng, nên Trindle không tạo chỗ được.

# Red words under the Make room row.
disks-room-holds-parts = Bên trong nó có các phân vùng khác, nên Trindle không thể tạo chỗ từ nó.

# Red words under the Make room row.
disks-room-not-gpt = Ổ đĩa của nó không có bảng phân vùng GPT, nên Trindle không thể tạo chỗ từ nó.

# Red words under the Make room row.
disks-room-mount-first = Hãy gắn nó trước: Btrfs được thu nhỏ khi đang gắn.

# Red words under the Make room row.
disks-room-mounts-not-one = Nó chưa được gắn, nên Trindle không thể tạo chỗ.

# Red words under the Make room row.
disks-room-read-only = Nó được gắn ở chế độ chỉ đọc, nên Trindle không thể tạo chỗ.

# Red words under the Make room row.
disks-room-read-only-unknown = Trindle không xác định được nó có chỉ đọc hay không, nên không thể tạo chỗ.

# Red words under the Make room row.
disks-room-many-drives = Các tệp trải trên nhiều hơn một ổ đĩa, nên Trindle không thể tạo chỗ.

# Red words under the Make room row.
disks-room-drives-unknown = Trindle không xác định được các tệp trải trên bao nhiêu ổ đĩa, nên không thể tạo chỗ.

# Red words under the Make room row.
disks-room-swap-unknown = Trindle không xác định được có tệp swap trên nó hay không, nên không thể tạo chỗ.

# Red words under the Make room row.
disks-room-used-unknown = Trindle không đọc được mức đang dùng của nó, nên không thể tạo chỗ.

# Red words under the Make room row.
disks-room-area-unknown = Dịch vụ ổ đĩa không cho biết hệ thống tệp lớn bao nhiêu, nên Trindle không thể kiểm tra hay tạo chỗ.

# Red words under the Make room row.
disks-room-open-missing = Trindle không tìm thấy bản đã mở khóa của nó, nên không thể tạo chỗ.

# Red words under the Make room row.
disks-room-encryption-sizes = Các kích thước ghi nhận cho lớp mã hóa không khớp nhau, nên Trindle không thể tạo chỗ.

# Red words under the Make room row.
disks-room-sizes = Các kích thước ghi nhận cho nó không khớp nhau, nên Trindle không thể tạo chỗ.

# Red words under the Make room row. { $used } is how much the files use.
disks-room-too-little = Nó có { $used } dữ liệu và cần giữ nhiều hơn mức đó, nên có quá ít chỗ để giải phóng.

# Red words under the Make room row.
disks-room-sizes-unread = Không đọc được kích thước của nó.

# Red words under the Make room row when the room asked for is out of range. { $least } and { $most } are the smallest and largest room.
disks-room-range = Có thể tạo chỗ từ { $least } đến { $most }.

# Red words when making room was stopped. { $what } says what was found wrong, without a full stop.
disks-room-stopped = { $what }, nên Trindle đã dừng.

# What was found wrong while making room.
disks-room-check-unmounted = Các tệp không còn được gắn

# What was found wrong while making room. { $is } is the size the part has; { $should } is the size it should have.
disks-room-check-part = Phân vùng là { $is } và lẽ ra phải là { $should }

# What was found wrong while making room.
disks-room-check-open = Bản đã mở khóa của lớp mã hóa không đúng kích thước cần có

# What was found wrong while making room. { $is } is the size the files' area has; { $should } is the size it should have.
disks-room-check-area = Hệ thống tệp là { $is } và lẽ ra phải là { $should }

# What was found wrong while making room.
disks-room-check-area-small = Hệ thống tệp nhỏ hơn mức đang dùng

# What was found wrong while making room.
disks-room-check-fit = Hệ thống tệp không còn vừa

# Red words when making room was stopped because the drive service no longer lists something. { $what } is part, copy or files.
disks-room-gone =
    { $what ->
        [partition] Dịch vụ ổ đĩa không còn liệt kê phân vùng này, nên công việc đã bị dừng.
        [copy] Dịch vụ ổ đĩa không còn liệt kê bản đã mở khóa, nên công việc đã bị dừng.
       *[files] Dịch vụ ổ đĩa không còn liệt kê hệ thống tệp, nên công việc đã bị dừng.
    }

# Step of making room, in the account of one that stopped part-way.
disks-room-step-files = thu nhỏ hệ thống tệp

# Step of making room, in the account of one that stopped part-way.
disks-room-step-open = thu nhỏ bản đã mở khóa của lớp mã hóa

# Step of making room, in the account of one that stopped part-way.
disks-room-step-part = thu nhỏ phân vùng

# Step of making room, in the account of one that stopped part-way.
disks-room-step-check = kiểm tra các kích thước

# Description the snapshot taken before making room is saved under, which Settings lists. { $dev } is the part; { $at } is a number that tells it from another.
disks-room-snapshot-note = Trước khi tạo chỗ trên { $dev } ({ $at })

# Red words when the swap file is back on after making room, but Trindle met a problem doing it. { $done } is how making room went, { $why } the problem, both as sentences.
disks-swap-on-but = { $done } { $why }
# Name of a drive in the list of drives when the drive gives none.
common-volumes-drive = Ổ đĩa

# Warning shown after the first press of the resize button when the part gets smaller. { $name } is the part; { $drive } is the drive; { $from } is its size now; { $to } is the size asked for.
disks-resize-warning-shrink = Nhấp lần nữa để đổi { $name } trên { $drive } từ { $from } xuống { $to }. Hãy sao lưu tệp của nó trước, vì mất điện khi đang thu nhỏ có thể làm mất chúng.

# Red words under the size when a Windows part was hibernated or left in fast start-up and so is not made smaller. { $name } is the part.
disks-windows-asleep = Windows trên { $name } đã được ngủ đông hoặc để ở chế độ khởi động nhanh, nên thu nhỏ phân vùng có thể làm mất tệp của nó. Hãy khởi động Windows, chọn Khởi động lại, rồi thử lại.
