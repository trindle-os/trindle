
# machine translated (Vietnamese), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = Quyền của { $app }

# Under the list of switches in the permission window when all start off.
store-ask-above-off = Chưa cho phép gì

# Tip of the button that turns every switch on.
# SAFETY: needs a human review before it ships
store-ask-allow-all = Cho phép tất cả

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Giữ lựa chọn
store-first-title = { $app } được phép
store-first-asks = Hỏi trước
store-first-may-record = Có thể được dùng
store-first-next = Từ lần mở tiếp theo
store-first-close = Đóng
store-mic-asks = Cho phép { $app } dùng micrô?
store-mic-late = { $app } đã ngừng chờ. Sau khi cho phép, hãy thử lại trong { $app }.
store-mic-never = Không bao giờ cho phép
store-mic-allow = Cho phép
store-mic-always = Luôn cho phép
store-sandbox-did-not-open = { $app } không mở được trong hộp cát của nó
store-sandbox-off-can = Khi hộp cát bị tắt, { $app } có thể đọc, thay đổi và xóa mọi thứ trong tài khoản này, và thay đổi những gì các ứng dụng khác được phép làm.
store-sandbox-on-may-not = Khi hộp cát còn bật, { $app } có thể không mở được.
store-sandbox-turn-off = Tắt hộp cát?
store-sandbox-flathub-can = Khi được cấp mọi thứ Flatpak có thể cho phép, { $app } có thể đọc, thay đổi và xóa mọi thứ trong tài khoản này, và thay đổi những gì các ứng dụng khác được phép làm. Điều này không giống với không có hộp cát, và có thể vẫn chưa đủ.
store-sandbox-flathub-may-not = Nếu không, { $app } có thể không mở được.
store-sandbox-flathub-allow = Cho phép mọi thứ Flatpak có thể cho phép?
store-sandbox-from-flathub = { $app }, từ Flathub
store-sandbox-no = Không
store-sandbox-yes = Có
store-sandbox-not-saved = Chưa lưu được
store-sandbox-from-debian = { $package } { $version }, từ Debian
store-sandbox-from-github = { $package } { $version }, từ github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }, từ một tệp
store-sandbox-from-image = { $file }, từ một tệp
store-sandbox-where = Có thể tắt hộp cát của nó trong Cài đặt, Quyền.
store-sandbox-flathub-where = Có thể cho phép thêm trong Cài đặt, Quyền.
store-boxed-not-there = { $app } không có trên máy tính này
store-boxed-not-there-package = Nó đã bị gỡ cài đặt nhưng trình khởi chạy vẫn còn sót lại.
store-boxed-not-there-file = Tệp của nó không còn: { $file }
store-boxed-did-not-open = { $app } không mở được
store-boxed-part-missing = Thiếu một thành phần cần thiết.
store-boxed-older-off = { $app } có thể cần cửa sổ kiểu cũ
store-boxed-older-off-where = Cửa sổ kiểu cũ đang tắt cho ứng dụng này trong Cài đặt, Quyền.
store-boxed-files-refused = { $n ->
       *[other] { $app } không được nhận { $n } tệp
    }
store-boxed-files-refused-why = Liên kết và tệp hệ thống không bao giờ được giao cho nó.
store-boxed-no-bus = { $app } đã mở nhưng thiếu một số phần
store-boxed-no-bus-why = Cửa sổ chọn tệp, biểu tượng khay và thông báo của nó sẽ không hoạt động.
store-boxed-launchers-left = Không được thêm vào ứng dụng, vì một chương trình khác trùng tên hoặc không chạy được trong hộp: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } không mở được liên kết
store-link-no-browser = Chưa chọn trình duyệt. Có thể chọn trong Cài đặt, Ứng dụng mặc định.
store-link-no-mail = Chưa chọn ứng dụng thư. Có thể chọn trong Cài đặt, Ứng dụng mặc định.
store-link-no-app = Không có ứng dụng nào mở liên kết { $kind }.
store-link-not-started = { $opener } không khởi động được.
store-link-kind = Liên kết loại đó không mở được từ hộp cát.
store-link-many = Quá nhiều liên kết cùng lúc.
store-link-asks = { $app } muốn mở { $opener }
store-link-open = Mở
