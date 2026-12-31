
# machine translated (Vietnamese), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = Không dùng được tên đăng nhập đó.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = Tên đăng nhập này quá dài.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = Không có ai tên { $name }.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } là tài khoản hệ thống, nên Trindle không thay đổi nó.

# Red words in Settings when no password reached the helper that sets it.
# SAFETY: needs a human review before it ships
admin-password-none = Chưa có mật khẩu nào được đưa ra.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
# SAFETY: needs a human review before it ships
admin-password-short =
    { $n ->
       *[other] Mật khẩu cần có ít nhất { $n } ký tự.
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = Mật khẩu không được có dấu xuống dòng.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } đã tồn tại.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-only-admin = { $name } là quản trị viên duy nhất, nên phải vẫn là quản trị viên.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = Không thể xoá tài khoản đang đăng nhập.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-delete-picture-kept = Trindle đã xoá tài khoản của { $name }, nhưng không gỡ được ảnh của họ trên màn hình đăng nhập: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = Ảnh này quá lớn.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = Đây không phải ảnh do Trindle tạo.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle không cấp được cho màn hình đăng nhập quyền truy cập thư mục ảnh: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = Đây không phải tên một ngôn ngữ.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle không đọc được danh sách ngôn ngữ của Debian: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian không nhận ra ngôn ngữ { $code }.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = Tên máy chỉ được dùng chữ cái, chữ số và dấu gạch ngang. Tên dài tối đa 63 ký tự và không được bắt đầu hay kết thúc bằng dấu gạch ngang.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = Giới hạn sạc đang bật lúc này, nhưng sẽ mất khi tắt máy: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = Sạc đầy đang bật lúc này, nhưng giới hạn sạc sẽ trở lại ở lần khởi động máy sau: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-sharing-still-on = Các máy khác vẫn có thể kết nối, vì Trindle không tắt được chia sẻ: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = Đây không phải mã plugin.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = Không có người này.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = Không có thư mục của người này.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-plugins-list-not-kept = Trindle không lưu được danh sách plugin được phép: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = Không có plugin đó.

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = Chưa cập nhật gì. Trindle không biết mình đang cài phiên bản nào, nên không thể bỏ qua bản cập nhật của chính nó.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = Đang cài các bản cập nhật

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = Đang chờ vài phút sau lần cập nhật gần nhất

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = Đang dọn dẹp

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Đang cài Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = Đây không phải tên một gói.

# Red words when the package to remove is not installed.
admin-package-not-installed = Gói này chưa được cài.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = Đây không phải thiết bị mà fwupd biết.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle không biết ai đã yêu cầu bật Tailscale.

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = Việc chặn trang không khởi động kịp.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = Việc chặn trang chưa tắt hoàn toàn: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle không đặt lại được { $path }: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = Đây không phải tên một trang web.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = Không có máy chủ như vậy.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } đã dừng trước khi có đủ thứ cần thiết, nên công việc chưa xong: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } đã thất bại.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
admin-file-not-removed = Trindle không xoá được { $path }: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = Chưa thay đổi gì, vì Trindle không đọc được { $path }: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle cũng không đưa mọi thứ về như cũ được: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = Khoảng thời gian đó không nằm trong các lựa chọn.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle không tìm thấy các ảnh chụp thư mục nhà.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = Có một tệp ở chỗ đáng lẽ là thư mục chứa ảnh chụp thư mục nhà.

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle không biết ai đã yêu cầu.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = Việc đó chỉ chạy được qua pkexec.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = Đây không phải tên một máy tính.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = Đây không phải tên một thư mục chia sẻ.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = Đây không phải địa chỉ một máy tính.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = Đây không phải đường dẫn của một thư mục chia sẻ.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = Ở đây chỉ đóng được các thư mục chia sẻ của chính người dùng.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = Không có thư mục chia sẻ nào đang mở ở đó.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Có gì đó đã thay đổi { $path } kể từ khi Trindle thiết lập, nên chưa có gì được kết nối ở đó.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } không còn như Trindle để lại.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = Đang mở quá nhiều thư mục chia sẻ.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } chưa được cài. Nó nằm trong gói { $package } của Debian.

# Red words in Folders when the login for a share could not be read.
# SAFETY: needs a human review before it ships
admin-login-unreadable = Trindle không đọc được thông tin đăng nhập.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle không đọc được những gì đã được gắn: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = Vẫn còn một chương trình đang dùng thứ gì đó trong thư mục. Đóng chương trình, rồi thử lại.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = Máy đó không trả lời. Thư mục chia sẻ sẽ đóng khi đăng xuất.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = Cần mật khẩu quản trị viên cho máy tính ngoài mạng cục bộ.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = Đây không phải mã người dùng.

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle không tạo được nhóm sambashare.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Đang tải Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = Đang thiết lập chia sẻ

# Red words in Settings when a sharing password is set before sharing is set up.
# SAFETY: needs a human review before it ships
admin-sharing-not-set-up = Chưa thiết lập chia sẻ. Hãy chia sẻ một thư mục trước.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = Máy tính vẫn hiện trên mạng: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = Đây không phải số của một bản chụp.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = Chụp trong Cài đặt

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle không biết hệ thống nằm trên ổ đĩa nào.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = Hệ thống không nằm trong một subvolume Btrfs riêng, nên Trindle không thể đổi nó sang bản chụp.

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle không tải được khoá ký từ { $url }.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = Địa chỉ đó không trả về khoá ký.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = Khóa ký từ { $url } không khớp với khóa đã biết. Không có gì được thêm.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = Chưa thay đổi gì, vì Trindle không đọc được { $path }: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = Đang tải khoá ký của nguồn

# Second line of the progress while a source is added.
admin-step-adding-source = Đang thêm nguồn và đọc danh sách của nó

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle không dùng được nguồn này. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle không dùng được nguồn này, nên đã gỡ nó đi. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = { $user } chưa thể bật hay tắt nó: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle không khởi động được nó cho { $user }: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
admin-source-claude-kvm = Trindle không thể cho { $user } dùng máy ảo, thứ mà Cowork cần: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-docker = Trindle không thể cho { $user } dùng nó mà không cần mật khẩu: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } đã được cài, nhưng Trindle chưa thiết lập xong: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = Đang cài đặt

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = Đây không phải một trong các nguồn làm sẵn.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } không được làm cho loại máy tính đó ({ $arch }).

# Last line of the progress while a program is installed.
admin-step-setting-up = Đang thiết lập

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = Mỗi địa chỉ phải là địa chỉ web thường, bắt đầu bằng https://.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = Suite và components phải là chữ thường.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = Đây không phải tên một gói.

# First line of the progress while a source and its program are taken away.
admin-step-removing = Đang gỡ bỏ

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = Đang đọc lại các danh sách

# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = Ở đây chỉ gỡ được các nguồn do Trindle thêm.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = Nguồn vẫn còn đó: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = Bản chụp { $n } không có trên ổ đĩa.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
admin-restore-not-ready = Chưa thay đổi gì, vì Trindle không chuẩn bị được bản chụp. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
admin-restore-aside = Trindle không cất được hệ thống hiện tại sang một bên: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-stranded = Hệ thống hiện tại giờ có tên { $aside } thay vì { $sub }, và máy sẽ không khởi động được cho đến khi nó được đặt lại tên là { $sub }: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = Trindle không chuyển được các bản chụp sang chỗ mới: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
admin-restore-in-place = Trindle không đặt được bản chụp vào đúng chỗ: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle không cập nhật được danh sách các hệ thống đã cất sang một bên: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
admin-restore-not-removed = Trindle không xoá được { $names }.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = Đã gỡ, không còn cần đến: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = Chưa cài hết các bản cập nhật. Đã giữ lại: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = { $feature } đang tắt vì trình điều khiển của nó ({ $driver }, DKMS) chưa biên dịch được cho nhân Linux mới.

admin-driver-off = Trình điều khiển ({ $driver }, DKMS) chưa biên dịch được cho nhân Linux mới. Các tính năng cần nó đang tắt.

# Said once after the drivers that are off.
admin-driver-off-rest = Nhân và phần còn lại của bản cập nhật đã được cài.

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = camera ảo

admin-language-in-use = { $code } là ngôn ngữ máy tính dùng khi khởi động, nên không thể gỡ.

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = Không có tính năng làm chậm split-lock để tắt.

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle không tìm thấy ổ đĩa đó, hoặc đó là ổ đĩa hệ thống.

# The drive could not be closed where it was open.
admin-games-drive-busy = Ổ đĩa đang được dùng. Hãy đóng những gì đang mở trên đó, rồi thử lại: { $why }

# Another software change has the read-only system open.
admin-system-busy = Một thay đổi phần mềm khác đang diễn ra. Hãy thử lại khi nó kết thúc.

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = Chưa thay đổi gì, vì Trindle không mở khoá được hệ thống: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle không khoá lại được hệ thống. Hệ thống sẽ được khoá ở lần khởi động tới: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle không giữ được /usr/local ở trạng thái có thể ghi: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = Chỉ root mới chạy được lệnh đó, và không qua pkexec.

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Cần Btrfs.

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = Bản chụp đã vào đúng chỗ và máy tính khởi động từ đó. Trindle chưa dọn dẹp xong hệ thống cũ và sẽ thử lại khi máy khởi động lần sau: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = Chỉ có thể mở tối đa { $most } cổng.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle không lưu được danh sách cổng đang mở: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = Tường lửa vẫn đang bật: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = Plugin giờ xin các cổng mạng khác với những cổng đã được cho phép. Cho phép lại để mở chúng.

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = Chương trình chỉ có thể được thêm cho chính người yêu cầu.

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = Một lần khôi phục khác vừa dùng cùng tên cách đây ít giây. Hãy đợi vài giây rồi thử lại.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle không ngắt kết nối được { $path }: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
       *[other] { $n } thư mục chia sẻ không phản hồi, nên vẫn đang kết nối. Chúng sẽ được ngắt khi máy tính tắt.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle không tắt được tệp hoán đổi { $path }: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle không bật lại được tệp hoán đổi { $path }: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } không phải tệp hoán đổi của hệ thống.

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle không dùng tệp hoán đổi { $path }, vì người khác có thể đổi hoặc đọc { $why }.

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle không tìm thấy vị trí hiện tại của tệp hoán đổi. Việc thức dậy từ chế độ ngủ đông có thể không hoạt động.

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = Ngủ đông dùng được lại sau khi khởi động lại.

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = Chip đang được thiết lập. Hãy đợi xong.

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = Mật khẩu ổ đĩa không đúng.

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = Sai mật khẩu quá nhiều lần. Đợi một phút rồi thử lại.

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = Lần khởi động trước chip đã mở khóa ổ đĩa, nên không cần làm gì.

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = Ổ đĩa đã đổi từ khi máy khởi động. Hãy khởi động lại rồi thử lại.

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = Không tìm thấy chip bảo mật. Hãy bật nó trong BIOS rồi thử lại.

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = Công cụ thiết lập chip, clevis, chưa được cài.

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = Ổ đĩa không còn chỗ cho thêm khóa.

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = Không thiết lập được chip. Ổ đĩa vẫn mở bằng mật khẩu.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = Tệp khởi động đã thay đổi ngoài một bản cập nhật nên chip chưa được thiết lập.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = Lần khởi động này không dùng các tệp khởi động hiện tại. Khởi động lại, rồi thử lại.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS tải trình điều khiển hoặc chương trình từ ổ đĩa trước Trindle, nên chip chưa được thiết lập. Tắt điều đó trong BIOS, rồi khởi động lại.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = Đây không phải lần khởi động thường lệ của Trindle, nên chip chưa được thiết lập. Ổ đĩa vẫn mở bằng mật khẩu của nó.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Secure Boot đang tắt, nên chip chưa được thiết lập. Bật nó trong BIOS, rồi khởi động lại.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Khóa Secure Boot đã thay đổi nên chip chưa được thiết lập.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = Chip không còn mở ổ đĩa nữa, nên không thể thay mật khẩu đã quên.


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = Không thể đổi menu khởi động khi máy đang chạy từ một ảnh chụp hệ thống. Hãy khởi động lại máy bình thường trước.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = Không có menu khởi động mà Trindle đổi được.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = Menu khởi động đang được thay đổi. Hãy thử lại sau giây lát.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle không lưu được lựa chọn menu khởi động: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = Việc tạo menu khởi động mất quá lâu, nên nó được giữ nguyên như cũ.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle không tạo được menu khởi động: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = Chưa cài, vì sẽ gỡ { $list }.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = Đó không phải một trong các phần bổ sung.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = Chưa gỡ, vì sẽ gỡ cả { $list }.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = Không thể xóa { $place }: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = Thư mục chính của { $name } không phải của tài khoản này, nên dữ liệu Flatpak trong đó được giữ nguyên.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = Không thể mở thư mục chính của { $name }, nên dữ liệu Flatpak trong đó được giữ nguyên: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = Bản sao trình điều khiển Wi-Fi không có trên máy tính.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = Chưa cài, vì { $path } có thể đã bị thay đổi.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = Chưa cài, vì bản sao của trình điều khiển Wi-Fi bị hỏng.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = Chưa cài, vì còn cần { $list } từ internet.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Bản sao của trình điều khiển Wi-Fi dành cho một nhân Linux khác. Hãy cắm cáp mạng, hoặc điện thoại qua USB, rồi mở Thêm.

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Không biên dịch được trình điều khiển Wi-Fi cho nhân hiện tại, nên nó đã được gỡ ra.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = Khi Secure Boot bật, trình điều khiển chỉ hoạt động sau khi cài Trindle. Cài Trindle, rồi cài trình điều khiển ở đó.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = Chỉ dùng chữ cái và chữ số, tối đa 64 ký tự.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = Khóa của trình điều khiển không có trên máy tính. Cài trình điều khiển trước.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = Không có bộ nhớ nén mà Trindle đổi được.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = Không bật được bộ nhớ nén: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = Không tắt được bộ nhớ nén: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = Một bản cập nhật bảo mật vẫn đang được cài sau { $seconds } giây, nên máy tính đã tắt mà không chờ thêm.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Các ứng dụng Flatpak đang mở: { $list }. Hãy đóng chúng trước, rồi tắt Flatpak.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Những gói này không có trên máy trước khi Flatpak được bật, và vẫn còn đó: { $list }.

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Không thể đọc danh sách gói được giữ từ trước khi Flatpak được bật, nên phần còn sót lại chưa được kiểm tra: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = có một ổ đĩa hoặc thư mục dùng chung được gắn bên trong

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = Chưa cập nhật gì. Không đọc được nguồn của các bản cập nhật.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN phải gồm 6 đến 12 chữ số.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } không thể đăng nhập nên Trindle không thay đổi gì.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = Không thể đặt đăng nhập tự động. Thiếu cài đặt của màn hình đăng nhập.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = Đăng nhập tự động đã được đặt theo cách khác nên Trindle không thay đổi gì.

admin-cache-changed = Các tệp trong { $path } đã thay đổi trong lúc sao chép nên không có gì được chuyển.
admin-cache-kept = { $path } được giữ lại: không phải mọi thứ trong đó đều có ở thư mục mới.
admin-cache-refused = { $path } được để nguyên: đó là một liên kết, một điểm gắn kết hoặc không phải thư mục của chính người đó.
admin-cache-failed = Bộ nhớ đệm của { $name } chưa được chuyển thành subvolume: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = PIN không đúng.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = Mật khẩu mới dùng được. Không thể xóa mật khẩu cũ.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = Tệp khởi động không khớp với các gói đã cài, nên không sửa gì cả.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = Thư mục khởi động dự phòng chứa trình nạp khởi động của hệ điều hành khác, nên không sửa gì cả.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS khởi động thứ khác trước Trindle, nên không sửa gì cả.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS nạp một trình điều khiển hoặc chương trình từ đĩa trước Trindle, nên không sửa gì cả.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = Không thể sửa tệp khởi động từ một ảnh chụp hệ thống. Hãy khởi động lại bình thường trước.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = Cần mật khẩu quản trị viên cho máy tính chưa từng dùng.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = Thiết bị đã thay đổi kể từ khi được hiển thị. Chưa ghép đôi gì.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = Bàn phím duy nhất đang kết nối. Hãy kết nối bàn phím khác trước.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = Hãy đưa thiết bị vào chế độ ghép đôi trước. Chưa xóa gì.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = Không có màn hình để hiện mã ghép đôi. Chưa xóa gì.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = Bluetooth đang mở cho các chương trình khác. Chưa ghép đôi gì.
