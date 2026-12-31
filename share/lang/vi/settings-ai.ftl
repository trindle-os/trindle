
# machine translated (Vietnamese), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = Chương trình AI

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ai chương trình claude codex cursor gemini aider tác nhân hàng rào cách ly sandbox riêng tư thư mục chia sẻ ssh khóa token sudo

# Headline of the AI programs page.
settings-ai-note = Hàng rào giữ các chương trình AI tránh xa tệp cá nhân. Ví dụ, hàng rào ngăn một chương trình bị lừa gom sao kê ngân hàng rồi gửi ra ngoài. Sự bảo vệ có giới hạn và không phải là lời đảm bảo. Vẫn có thể có thứ lọt qua nếu một chương trình quyết tâm, nếu phần mềm của máy tính có lỗi, hoặc nếu một yêu cầu được chấp thuận hay một thư mục được chia sẻ.

# Red words when a change to the fence could not be made.
settings-ai-not-changed = Không thay đổi được cài đặt. Thử lại.

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Đã lưu

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Chọn thư mục để chia sẻ

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = Không tạo được khóa. Thử lại.

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Chỉ các trang trong danh sách

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Bỏ trang

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Thêm trang

# Heading of the line for adding a site.
settings-ai-add-site = Thêm một trang

# Heading of the card that limits the network of AI programs.
settings-ai-network = Mạng

# Help text of the Network card (the information button).
settings-ai-network-about = Khi tắt, các chương trình AI dùng mạng như bình thường. Khi bật, chúng chỉ truy cập được các trang bên dưới, qua https, và hàng rào không có mạng riêng. Các công cụ của chương trình phải dùng thiết lập proxy được cấp cho chúng. Thêm trang của dịch vụ AI, và mọi nguồn gói mà việc cài đặt cần.

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Giữ trong hàng rào

# Under the fence switch when it is off.
settings-ai-fence-off = Hàng rào đang tắt. Các chương trình AI giờ thấy được mọi thứ người dùng thấy.

# Heading of the card with the fence switch.
settings-ai-the-fence = Hàng rào

# Help text of The fence card (the information button).
settings-ai-fence-about = Các chương trình AI vẫn dùng được hệ thống. Thay cho thư mục nhà, chúng có một thư mục riêng trống, được giữ lại giữa các lần chạy. Chỉ các thư mục được chia sẻ mới hiện trong đó. Chúng không thấy được các chương trình khác, phiên làm việc, khóa hay mật khẩu. Chương trình khởi động theo cách khác, không qua một tên trong danh sách, sẽ không bị rào.

# Label of the switch that fences one AI program: its name is { $name }.
# SAFETY: needs a human review before it ships
settings-ai-fence-name = Đặt { $name } trong hàng rào

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = Bỏ { $name }

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = Dùng thư mục hiện có cho { $name }

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Dùng thư mục hiện có

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Thêm một chương trình

# Help text of the AI programs card (the information button).
settings-ai-programs-about = Các chương trình khởi động trong hàng rào. Nếu Dùng thư mục hiện có đang tắt, chương trình bắt đầu với một thư mục riêng mới. Mỗi chương trình tự đăng nhập bên trong hàng rào.

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = Chưa chia sẻ gì

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Chỉ đọc

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Gỡ thư mục

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Chỉ đọc

# Tip of the button that shares a folder, and heading of its line.
# SAFETY: needs a human review before it ships
settings-ai-share-folder = Thêm thư mục

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Thư mục được chia sẻ

# Help text of the shared folders card (the information button).
settings-ai-shared-about = Các thư mục khác trong thư mục nhà vẫn riêng tư. Thư mục ẩn, và thư mục chứa khóa, mật khẩu hoặc thư, không bao giờ chia sẻ được. Thư mục được chia sẻ sẽ có sẵn vào lần chương trình khởi động tiếp theo.

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Bỏ máy tính

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Thêm máy tính

# Heading of the line for adding a computer.
settings-ai-add-computer = Thêm một máy tính

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Đặt khóa lên từng máy tính: { $key }

# Tip of the button that makes a key for AI programs.
settings-ai-make-key = Tạo khóa

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Tạo khóa

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Máy tính (ssh)

# Help text of the ssh card (the information button).
settings-ai-ssh-about = Bên trong hàng rào, ssh kết nối qua Trindle, dùng một khóa riêng và chỉ cho các máy tính trong danh sách. Các chương trình AI không bao giờ thấy khóa cá nhân.

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Bỏ khóa

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = TÊN=giá trị

# Tip of the button that gives AI programs a key.
settings-ai-give-key = Thêm khóa

# Heading of the line for adding a key.
settings-ai-add-key = Thêm một khóa

# Heading of the card listing keys given to AI programs.
settings-ai-keys = Khóa

# Help text of the keys card (the information button).
settings-ai-keys-about = Các chương trình AI không bao giờ nhận được khóa và token trong phiên làm việc, chỉ nhận khóa được thêm vào danh sách.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = Chưa cài chương trình AI nào
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = Chương trình chưa được cài. Kiểm tra lại tên.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Bản sao của Claude

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Lưu các thư mục và cài đặt của Claude, cùng mọi thư mục dự án đã thêm, vào một tệp có ghi ngày trong thư mục sao lưu Claude. Thông tin đăng nhập không được lưu. Claude không được đang chạy. Các tệp sẽ bị thay thế được giữ cạnh các tệp mới.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Lưu một bản sao

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = Khôi phục bản sao mới nhất

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Thêm thư mục dự án

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Gỡ bỏ

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Chọn một thư mục dự án

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = Đang làm

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = Không hoàn tất được. Thử lại.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Xong. { $count } tệp không được đưa vào.

# Red words when Claude is running.
settings-ai-backup-running = Claude đang chạy. Hãy đóng nó rồi thử lại.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Một bản sao khác đang được lưu hoặc khôi phục. Thử lại sau.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Không có gì để lưu hoặc khôi phục

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = Không dùng được bản sao đó. Chưa có gì bị thay đổi.

# Red words when there is too much to save.
settings-ai-backup-too-much = Có quá nhiều thứ để lưu. Bỏ bớt vài thư mục dự án, rồi thử lại.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = Không thêm được thư mục. Chọn thư mục khác.
