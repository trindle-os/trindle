
# machine translated (Vietnamese), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Mật khẩu quản trị viên

# Under the heading: whose password the box is for; the person's name comes in.
# SAFETY: needs a human review before it ships
polkit-password-for = Mật khẩu của { $user }

# Button that lets the step go ahead once the password is typed.
# SAFETY: needs a human review before it ships
polkit-allow = Cho phép

# Button that stops the step and closes the question.
# SAFETY: needs a human review before it ships
polkit-cancel = Huỷ

# Said when the password typed is not accepted, and the question is asked again.
# SAFETY: needs a human review before it ships
polkit-not-accepted = Mật khẩu không đúng. Hãy thử lại.

# Name a screen reader speaks for the password question window.
polkit-spoken = Mật khẩu

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
       *[other] Còn { $n } yêu cầu khác đang chờ.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Ổ đĩa cần mật khẩu của quản trị viên để chụp ảnh nhanh trước khi tạo chỗ trống.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Ổ đĩa cần mật khẩu của quản trị viên để tắt tệp hoán đổi trong lúc tạo chỗ trống.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Ổ đĩa cần mật khẩu của quản trị viên để bật lại tệp hoán đổi.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Bật cập nhật tự động

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Tắt cập nhật tự động

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Thêm người dùng { $name }
polkit-step-password = Đổi mật khẩu của { $name }
polkit-step-admin-on = Đặt { $name } làm quản trị viên
polkit-step-admin-off = Bỏ quyền quản trị viên của { $name }
polkit-step-delete = Xóa người dùng { $name } và các tệp
polkit-step-face = Đổi ảnh của { $name }
polkit-step-face-remove = Gỡ ảnh của { $name }
polkit-step-hands-clicker = Luôn bật hỗ trợ nhấp chuột khi đăng nhập
polkit-step-hands-plugin = Giữ lựa chọn chuột và bàn phím cho { $name }
polkit-step-chip-reseal = Làm mới mở khóa đĩa bằng chip
polkit-step-locale = Thêm ngôn ngữ { $name }
polkit-step-locale-remove = Gỡ ngôn ngữ { $name }
polkit-step-hostname = Đổi tên máy tính thành { $name }
polkit-step-apt-refresh = Kiểm tra bản cập nhật Debian
polkit-step-apt-upgrade = Cập nhật gói Debian và Trindle
polkit-step-apt-upgrade-named =
    { $count ->
       *[other] Cập nhật { $count } gói Debian và Trindle: { $names }
    }
polkit-step-apt-upgrade-debian = Cập nhật gói Debian
polkit-step-apt-upgrade-debian-named =
    { $count ->
       *[other] Cập nhật { $count } gói Debian: { $names }
    }
polkit-step-apt-upgrade-trindle = Cập nhật Trindle
polkit-step-source-add = Cài { $name }
polkit-step-source-custom = Thêm nguồn phần mềm { $name }
polkit-step-source-remove = Gỡ { $name }
polkit-step-charge-limit-on = Giới hạn sạc ở 80%
polkit-step-charge-limit-off = Cho phép sạc đến 100%
polkit-step-boot-menu-shown = Hiện menu khởi động
polkit-step-boot-menu-hidden = Ẩn menu khởi động
polkit-step-update-checks-on = Bật kiểm tra cập nhật
polkit-step-update-checks-off = Tắt kiểm tra cập nhật
polkit-step-security-updates-on = Bật cập nhật bảo mật tự động
polkit-step-security-updates-off = Tắt cập nhật bảo mật tự động
polkit-step-radio-wifi = Bật Wi-Fi
polkit-step-radio-bluetooth = Bật Bluetooth
polkit-step-bluetooth-off = Tắt Bluetooth
polkit-step-bluetooth-hide = Ẩn máy tính khỏi thiết bị khác
polkit-step-firewall-sharing-on = Cho phép máy tính khác truy cập thư mục chia sẻ
polkit-step-firewall-sharing-off = Chặn máy tính khác truy cập thư mục chia sẻ
polkit-step-firewall-on = Bật tường lửa
polkit-step-firewall-off = Tắt tường lửa
polkit-step-firewall-plugin = Mở cổng tường lửa cho plugin { $name }
polkit-step-firewall-plugin-close = Đóng cổng tường lửa của plugin { $name }
polkit-step-firewall-port-open = Mở cổng tường lửa { $name }
polkit-step-firewall-port-close = Đóng cổng tường lửa { $name }
polkit-step-firmware-update = Cập nhật firmware
polkit-step-firmware-update-named = Cập nhật firmware của { $names }
polkit-step-tailscale-on = Bật Tailscale
polkit-step-tailscale-off = Tắt Tailscale
polkit-step-remove = Gỡ { $name }
polkit-step-install = Cài { $name }
polkit-step-flatpak-on = Cài Flatpak
polkit-step-flatpak-off = Gỡ Flatpak và các ứng dụng của nó
polkit-step-wifi-driver-install = Cài trình điều khiển Wi-Fi
polkit-step-dns-on = Bật DNS riêng tư
polkit-step-dns-off = Tắt DNS riêng tư
polkit-step-dns-allow = Không bao giờ chặn { $name }
polkit-step-dns-block = Chặn lại { $name }
polkit-step-dns-provider = Dùng { $name } cho DNS riêng tư
polkit-step-plugin-catalogue-restart = Khởi động lại danh mục plugin
polkit-step-snapshot-create = Tạo bản chụp
polkit-step-snapshot-delete = Xóa bản chụp { $name }
polkit-step-snapshot-restore = Khôi phục bản chụp { $name }
polkit-step-snapshot-forget = Xóa hệ thống được giữ lại sau khi khôi phục
polkit-step-zram-on = Bật bộ nhớ nén
polkit-step-zram-off = Tắt bộ nhớ nén
polkit-step-home-snapshots-on = Bật bản chụp thư mục chính
polkit-step-home-snapshots-off = Tắt bản chụp thư mục chính
polkit-step-home-snapshots-keep = Đổi thời gian giữ bản chụp thư mục chính
polkit-step-home-snapshots-clear = Xóa mọi bản chụp thư mục chính
polkit-step-split-lock-on = Bật làm chậm khóa tách
polkit-step-split-lock-off = Tắt làm chậm khóa tách
polkit-step-games-drive = Dùng ổ đĩa cho trò chơi
polkit-step-games-drive-forget = Ngừng dùng ổ đĩa cho trò chơi
polkit-step-voice-install = Cài Voice
polkit-step-voice-remove = Gỡ Voice
polkit-step-voice-tools-remove = Gỡ công cụ Voice
polkit-step-mount = Gắn kết thư mục chia sẻ { $name }
polkit-step-unmount = Ngắt kết nối thư mục chia sẻ { $name }
polkit-step-unmount-all = Ngắt kết nối mọi thư mục chia sẻ
polkit-step-sharing-setup = Thiết lập chia sẻ thư mục
polkit-step-sharing-password = Đổi mật khẩu chia sẻ
polkit-step-read-only-on = Bật bảo vệ hệ thống
polkit-step-read-only-off = Tắt bảo vệ hệ thống
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Thay đổi cài đặt hệ thống
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } và { $n } mục khác

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = Chạy { $name } với quyền quản trị
# The live system's installer asking for the password.
polkit-run-installer = Cài Trindle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Chạy plugin { $name } với quyền quản trị
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } ({ $asker } yêu cầu)
# When only the program that asked is known.
polkit-asked-only-by = Quyền quản trị cho { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = Tự động đăng nhập { $name }

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = Ngừng tự động đăng nhập { $name }

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Chuyển mở khóa đĩa sang chip

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Đặt mật khẩu ổ đĩa

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Hiện mã cho điện thoại
polkit-step-chip-repair = Sửa tệp khởi động
polkit-step-smb-new = Mở thư mục dùng chung trên máy tính chưa từng dùng
polkit-step-smb-outside = Mở thư mục dùng chung ngoài mạng cục bộ
polkit-step-hands-clicker-off = Tắt hỗ trợ nhấp chuột
polkit-step-hands-plugin-drop = Xóa lựa chọn chuột và bàn phím cho { $name }

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Bật đọc to
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Bật bàn phím ảo
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = Coi { $name } là bàn phím hoặc chuột thật
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = Ghép đôi { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Ghép đôi bàn phím { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Ghép đôi chuột { $name }
polkit-ask-forget = Gỡ { $name }
polkit-pair-code = Gõ trên bàn phím rồi nhấn Enter
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Cho thiết bị khác thấy máy tính
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = Cho { $name } điều khiển bàn phím, chuột và bảng tạm
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = Cho { $name } dùng chung chuột và bàn phím với máy tính khác
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = Chia sẻ { $name } với chương trình AI
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Mật khẩu
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = Chưa nhập mật khẩu
