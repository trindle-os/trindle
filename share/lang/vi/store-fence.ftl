
# machine translated (Vietnamese), not yet reviewed by a person.

# Red words under the box that names a program for the fence when the name cannot be used.
store-fence-bad-name = Trindle không dùng được tên chương trình đó.

# Red words when a fence setting could not be written to its file.
store-fence-not-saved = Mục đó chưa được lưu.

# Red words when the folder chosen to share does not exist.
store-fence-no-folder = Hãy chọn một thư mục có thật.

# Red words when the whole home folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-whole-home = Toàn bộ thư mục chính luôn được giữ riêng tư.

# Red words when a folder that holds the home folder is chosen to share.
store-fence-holds-home = Thư mục chứa thư mục chính, nên được giữ riêng tư.

# Red words when a folder outside the home folder is chosen to share.
store-fence-outside-home = Chỉ có thể chia sẻ thư mục nằm trong thư mục chính.

# Red words when a hidden folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-hidden = Thư mục ẩn luôn được giữ riêng tư.

# Red words when a folder that keeps passwords or mail is chosen to share.
store-fence-passwords = Thư mục chứa mật khẩu hoặc thư, nên được giữ riêng tư.

# Red words when a program has no folder of settings of its own to use.
store-fence-no-settings = Chương trình đó không có thư mục cài đặt nào để dùng.

# Red words under the box that names a site AI programs may reach, when the name is not one.
store-fence-bad-site = Hãy gõ tên một trang web, như api.example.com, hoặc *.example.com cho mọi trang web dưới tên đó.

# Red words under the box that names a computer AI programs may reach by ssh, when the name is not one.
store-fence-bad-computer = Hãy gõ tên một máy tính, như nas.local.

# Red words under the box of settings for AI programs, when a line is not NAME=value.
store-fence-bad-env = Hãy viết mỗi dòng dạng NAME=value.

# Red words under the box of settings for AI programs, when a name has no capitals.
store-fence-bad-env-capitals = Hãy viết mỗi dòng dạng NAME=value, với chữ in hoa.

# Words above the question when an AI program asks to use a folder.
store-fence-ask-share = Một chương trình AI đang xin dùng thư mục. Hiện giờ nó chưa thấy được thư mục.

# Words above the question when an AI program asks to run something as the administrator.
store-fence-ask-admin = Một chương trình AI đang xin chạy lệnh với quyền quản trị. Lệnh sẽ chạy ngoài hàng rào và có thể thấy mọi thứ tài khoản thấy được.

# Small heading of the window that asks about an AI program.
store-fence-ai-program = Chương trình AI

# Words beside the switch that lets an AI program only read a folder, and the switch's spoken name.
store-fence-read-only = Chỉ đọc

# Note under the question about a folder.
store-fence-sees-next = Chương trình thấy thư mục từ lần khởi động tiếp theo.

# Tip of the round button that refuses a folder.
# SAFETY: needs a human review before it ships
store-fence-no = Hủy

# Tip of the round button that shares a folder until the session ends.
store-fence-share-session = Chia sẻ trong phiên

# Main button that shares a folder for good.
# SAFETY: needs a human review before it ships
store-fence-share-always = Luôn chia sẻ

# Tip of the round button that refuses to run something as the administrator.
# SAFETY: needs a human review before it ships
store-fence-dont-allow = Không cho phép

# Main button that lets something run as the administrator.
# SAFETY: needs a human review before it ships
store-fence-allow = Cho phép

# Said to an AI program: the command it asked to run as administrator is too long to show in full.
store-fence-ask-too-long = Lệnh đó quá dài để hiện đầy đủ, nên Trindle không chạy nó.

# Said to an AI program: another request is waiting for the person to answer.
store-fence-ask-busy = Một yêu cầu khác đang chờ trả lời.

# Said to an AI program: the person did not allow its command.
store-fence-ask-refused = Yêu cầu không được cho phép.

# Said to an AI program that asked for a program the fence does not offer. { $name } is its name.
store-fence-not-here = { $name } không có trong hàng rào.

# Said to an AI program: the command it asked for could not be started outside the fence.
store-fence-not-started = Trindle không khởi động được nó ở ngoài hàng rào.

# Said to an AI program that asked to share a folder without giving its full path.
store-fence-share-path = Hãy cho biết đường dẫn đầy đủ của thư mục.

# Said to an AI program: the person did not share the folder it asked for.
store-fence-share-refused = Thư mục không được chia sẻ.

# Said to an AI program: the folder it asked for is shared.
store-fence-shared = Đã chia sẻ. Thư mục có ở đó từ lần khởi động tiếp theo của chương trình.

# Said to an AI program that asked for ssh without naming a computer.
store-fence-ssh-name = Hãy nêu tên máy tính cần kết nối.

# Said to an AI program that asked for ssh to a name that is not a computer ssh may reach from the fence.
store-fence-ssh-bad = Các chương trình AI trong hàng rào không thể kết nối tới máy tính đó bằng ssh.

# Said to an AI program: the ssh key for AI programs could not be made. { $why } is the reason.
store-fence-key-failed = Trindle không tạo được khoá cho các chương trình AI: { $why }

# Said to an AI program that asked to run something as administrator without naming a command.
store-fence-sudo-name = Hãy nêu tên lệnh cần chạy.

# Printed by a stand-in command inside the fence when the fence cannot reach the outside. { $name } is the command.
store-fence-stand-in-gone = { $name } không khả dụng.

# Printed by a stand-in command inside the fence for a command it does not offer. { $name } is the command.
store-fence-stand-in-outside = { $name } không có trong hàng rào. Hãy yêu cầu chạy nó ở bên ngoài.

# Printed by a stand-in command inside the fence when its line to the outside is missing. { $name } is the command.
store-fence-stand-in-line = { $name }: Trindle không liên lạc được với hàng rào để gửi yêu cầu.

# Printed by a stand-in command inside the fence when its request could not be sent. { $name } is the command.
store-fence-stand-in-unsent = { $name }: yêu cầu chưa được gửi.

# Printed when the kernel refused the fence's file limits. { $why } is the kernel's reason.
store-fence-landlock = Hàng rào không khoá được các thư mục của nó: { $why }

# Printed when the fence could not start. { $why } is the reason.
store-fence-start-sockets = Hàng rào không khởi động được: { $why }.

# Printed when the fence could not make a private home. { $path } is the folder, { $why } the reason.
store-fence-start-home = Hàng rào không khởi động được: { $path }: { $why }

# Printed when an AI program starts in a folder it cannot see.
store-fence-private = Các thư mục được giữ riêng tư với chương trình AI. Để một chương trình làm việc trong một thư mục, chia sẻ thư mục đó trong Cài đặt, mục Chương trình AI.

# Printed when the fence could not start because its system call filter could not be made.
store-fence-start-filter = Hàng rào không khởi động được vì Trindle không thiết lập được bộ lọc an toàn của nó.

# Printed when the fence could not start because its network limit could not be set up.
store-fence-start-net = Hàng rào không khởi động được: không thiết lập được giới hạn mạng.

# Printed when the fence could not start because bubblewrap would not run. { $why } is the reason.
store-fence-start-bwrap = Hàng rào không khởi động được vì bubblewrap không chạy được: { $why }

# Printed when the program asked for is not found outside the fence. { $name } is its name.
store-fence-not-found = { $name } không có trên máy tính ở ngoài hàng rào.
# Printed when the fence could not start because the kernel is too old.
store-fence-kernel-old = kernel cũ hơn Linux 6.12
# Reply to an AI program whose request header is too long.
store-fence-head-long = Phần đầu yêu cầu quá dài.
# Reply to an AI program that asks for anything but a secure connection.
store-fence-https-only = Hàng rào chỉ cho phép kết nối an toàn (https) tới các máy chủ trong danh sách.
# Reply to an AI program whose host and port cannot be read.
store-fence-bad-target = Máy chủ và cổng không hợp lệ.
# Reply to an AI program asking for a host that is not on the list. { $host } is the host.
store-fence-host-refused = { $host } không có trong danh sách máy chủ được phép. Thêm trong Cài đặt, mục Chương trình AI.
# Reply to an AI program when a listed host cannot be reached. { $host } is the host.
store-fence-host-unreachable = Trindle không kết nối được tới { $host }.
# Reply to an AI program using an ssh option the fence does not allow. { $name } is the option.
store-fence-ssh-option = Tùy chọn ssh { $name } không được phép trong hàng rào.
# Reply to an AI program using an ssh flag with no value. { $flag } is the letter.
store-fence-ssh-needs-value = Cờ ssh -{ $flag } cần một giá trị.
# Reply to an AI program using an ssh flag with a value that is not allowed.
store-fence-ssh-flag-value = Cờ ssh -{ $flag } { $value } không được phép trong hàng rào.
# Reply to an AI program using an ssh flag that is not allowed. { $flag } is the letter.
store-fence-ssh-flag = Cờ ssh -{ $flag } không được phép trong hàng rào.
# Reply to an AI program asking ssh to reach a computer that is not on the list.
store-fence-ssh-host-refused = { $host } không có trong danh sách máy tính được phép. Thêm trong Cài đặt, mục Chương trình AI.
# Reply to an AI program using a sudo option the fence does not allow. { $kind } is the command, { $option } the option.
store-fence-sudo-option = { $kind } { $option } không khả dụng trong hàng rào.

# Printed once for each shared folder that is gone, or has a link on the way, when an AI program starts.
store-fence-share-left-out = Không thể mở an toàn một thư mục được chia sẻ, nên thư mục đó bị bỏ qua.
