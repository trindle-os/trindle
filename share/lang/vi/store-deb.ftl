
# machine translated (Vietnamese), not yet reviewed by a person.

# Window title of the window opened for a .deb file.
store-deb-title = Cài gói

# Words at the top of the window while the package is read.
store-deb-reading = Đang đọc gói…

# Red words when the file is not a Debian package and may not have finished downloading.
store-deb-not-finished = Tệp không phải là gói Debian có thể cài. Có thể tệp chưa tải xong.

# Words at the top of the window for a package that can be installed.
store-deb-ready = { $name } sẵn sàng để cài trong thư mục riêng của nó.

# Red words at the top of the window for a package made for another kind of computer.
store-deb-elsewhere = Gói dành cho máy tính { $arch }, nên không cài được.

# Red words at the top of the window when the package is Trindle itself.
store-deb-trindle = Gói chính là Trindle. Cập nhật từ mục Cập nhật trong Ứng dụng, không phải từ tệp.


# Words on the caution card above every package.
store-deb-caution = Gói từ bên ngoài Debian và Trindle được cài trong thư mục riêng. Gói bị hạn chế ở đó, nhưng chưa bị cách ly hoàn toàn. Chỉ cài gói của những nhà phát hành đáng tin cậy.

# Words at the top of the window once the package is installed.
store-deb-installed = { $name } đã được cài trong thư mục riêng của nó.

# In the card that says where the file came from, while it is checked.
store-deb-checking-origin = Đang kiểm tra nguồn tải về…

# Heading in the card that says where the file came from.
store-deb-where = Nguồn

# Tip and spoken name of the round button that removes the package and what it saved.
store-deb-remove = Gỡ cài đặt cùng dữ liệu

# Word beside the ring while the package goes in.
store-deb-installing = Đang cài

# Main button that installs the package.
store-deb-install = Cài đặt

# Main button that installs the same version again.
store-deb-reinstall = Cài lại

# Main button that brings the installed package up to this version.
store-deb-update = Cập nhật

# Heading of the card for a package not installed yet.
store-deb-goes-in = Cài trong thư mục riêng bị hạn chế

# Heading of the card for a package installed at this version.
store-deb-same-version = Đã cài phiên bản { $version } trong thư mục riêng

# Heading of the card for a package installed at another version.
store-deb-other-version = Đã cài phiên bản { $version } trong thư mục riêng

# Facts line: how big the package is once installed.
store-deb-fact-size = Dung lượng sau khi cài

# Facts line: the computer kind it is made for.
store-deb-fact-arch = Dành cho

# Text of the About card when the package has no description.
store-deb-no-description = Không có mô tả

# Words at the top of the window while the package goes in.
store-deb-installing-note = Đang cài trong thư mục riêng của nó. Tải các phần nó cần có thể mất vài phút.


# Red words at the top of the window when parts the package needs could not be found; the parts follow.
store-deb-missing = Đã cài trong thư mục riêng, nhưng thiếu một số phần, nên có thể không khởi động: { $parts }.

# Words at the top of the window once the package is removed.
# SAFETY: needs a human review before it ships
store-deb-removed = Đã gỡ khỏi thư mục riêng của nó, cùng mọi thứ nó đã lưu.

# Red words when a file is not a Debian package.
store-boxed-not-deb = Tệp không phải là gói Debian có thể cài.

# Step shown while a package is unpacked.
store-boxed-unpacking = Đang giải nén { $name }

# Step shown while a part a package needs is added.
store-boxed-adding = Đang thêm { $part }

# Red words when a file is not a Debian package.
store-parts-not-deb = { $path } không phải là gói Debian có thể cài.

# Red words when a package could not be unpacked.
store-parts-not-unpacked = Không thể giải nén { $path }.

# Red words when the program is not one kept in a box.
store-loose-not-boxed = Chương trình đó không chạy trong hộp.

# Name of Trindle's own terminal in the ring.
store-boxed-terminal = Terminal

# Title of the notice when older programs are off.
store-boxed-x-off = Chương trình cũ đang tắt

# Body of that notice: where to turn them on.
store-boxed-x-off-where = Cài đặt, Quyền

# Title of the notice when too many older programs are open.
store-boxed-x-many = Quá nhiều chương trình cũ

# Body of that notice.
store-boxed-x-many-close = Hãy đóng một cái rồi thử lại

# Body of the notice that a program could not open because its Xwayland would not start.
store-boxed-x-could-not-open = { $app } không mở được

# Body of the notice the first time a terminal opens outside its box.
store-boxed-terminal-told = Terminal truy cập được nhiều phần của máy tính hơn các ứng dụng khác. Chỉ gõ lệnh từ người đáng tin cậy, và chỉ sau khi đã hiểu lệnh.

# Title of the notice when a plugin allowed the local network has none.
store-boxed-home-off = Không có mạng cục bộ

# Body of that notice: the plugin's name and why.
store-boxed-home-off-why = { $app } không có mạng: { $why }

# Why a plugin allowed the local network has none: Trindle could not find its own program.
store-boxed-home-why-self = thiếu chương trình của Trindle

# The same: the unshare program is missing.
store-boxed-home-why-unshare = unshare chưa được cài

# The same: the pasta program is missing.
store-boxed-home-why-pasta = pasta chưa được cài

# The same: the network room was not made.
store-boxed-home-why-not-made = mạng của nó chưa được thiết lập

# The same: the room was not a new one, so it was left alone.
store-boxed-home-why-not-new = mạng của nó đã tồn tại từ trước

# The same: the filter that keeps a box from making a room of its own could not be made.
store-boxed-home-why-filter = Trindle không thể thiết lập bộ lọc an toàn

# The same: the room's rules would not load.
store-boxed-home-why-rules = các quy tắc mạng của nó không nạp được

# The same: a program would not start, with its name and the reason.
store-boxed-home-why-would-not-start = { $program } không khởi động được: { $why }

# The same: pasta refused, with what it said.
store-boxed-home-why-pasta-said = pasta báo: { $why }

# The same: pasta could not join the room and said nothing.
store-boxed-home-why-pasta-no-join = pasta không kết nối nó được

# Said when an app can't be installed because its package has a link as a top folder. { $name } is the folder.
store-parts-link = Thư mục trên cùng { $name } là một liên kết, nên không dùng được gói này.

# Said when an app can't be installed in a box because it is a driver or a background service. { $name } is the app.
store-boxed-driver = { $name } là trình điều khiển hoặc dịch vụ chạy nền. Loại này không chạy được từ thư mục riêng của nó, nên chưa được cài.
# Reason a program's own network room could not be set up: the firewall tool is missing.
store-home-nft-missing = Công cụ tường lửa nft chưa được cài.
# Reason a program's own network room could not be set up: nft's input could not be opened.
store-home-nft-took-nothing = Công cụ tường lửa nft không nhận các quy tắc.
# Reason a program's own network room could not be set up: nft could not be started. { $why } is the system's reason.
store-home-nft-no-start = Công cụ tường lửa nft không khởi động: { $why }
# Reason a program's own network room could not be set up: nft gave no reason of its own.
store-home-nft-refused = Công cụ tường lửa nft đã từ chối các quy tắc.
store-deb-devices = Tay cầm và các thiết bị khác có thể không hoạt động trong đó.

# Title of the notice when a program was given a downloaded file and run in a box with no internet.
store-downloaded-opened = Đã mở mà không có internet

# Body of that notice: why, and what the program was given.
store-downloaded-why = Vì nó được tải về, chương trình chỉ đọc được đúng tệp đó.

# Title of the notice when the desktop could not be asked for a display for an older program.
store-boxed-x-unasked = Chương trình cũ không mở được cửa sổ

# Body of that notice: what to do.
store-boxed-x-unasked-why = Hãy đăng xuất rồi đăng nhập lại, sau đó thử lại.
