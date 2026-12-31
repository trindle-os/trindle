store-driver-head = { $name } chứa trình điều khiển hoặc dịch vụ chạy nền, nên không thể chạy trong hộp cát.
store-driver-install = Cài đặt
store-driver-ask = Cài { $name } cho toàn bộ máy tính?
store-driver-warning-driver = Gói chứa trình điều khiển, nên không thể chạy trong hộp cát. Nó trở thành một phần của hệ thống và có thể đọc, thay đổi và xóa mọi thứ trên máy tính này. Trình điều khiển bị lỗi có thể khiến máy tính không khởi động được.
store-driver-warning-service = Gói chứa dịch vụ chạy nền, nên không thể chạy trong hộp cát. Nó trở thành một phần của hệ thống và có thể đọc, thay đổi và xóa mọi thứ trên máy tính này.
store-driver-warning-both = Gói chứa trình điều khiển và dịch vụ chạy nền, nên không thể chạy trong hộp cát. Nó trở thành một phần của hệ thống và có thể đọc, thay đổi và xóa mọi thứ trên máy tính này. Trình điều khiển bị lỗi có thể khiến máy tính không khởi động được.
store-driver-row-file = Tệp
store-driver-row-holds = Gồm có
store-driver-row-also = Cài thêm
store-driver-row-removes = Gỡ bỏ
store-driver-row-snapshot = Ảnh chụp hệ thống
store-driver-row-updates = Cập nhật
store-driver-updates-none = Không có
store-driver-updates-source = Từ nguồn riêng
store-driver-also =
    { $count ->
        [0] Không có gì
       *[other] { $count } gói từ Debian
    }
store-driver-nothing = Không có gì
store-driver-snapshot-made = Được tạo trước
store-driver-snapshot-none = Không có sẵn
store-driver-holds-driver = Trình điều khiển
store-driver-holds-service = Dịch vụ chạy nền
store-driver-holds-startup = Tập lệnh khởi động
store-driver-holds-kernel = Thành phần nhân
store-driver-holds-source = Nguồn phần mềm
store-driver-holds-key = Khóa ký
store-driver-holds-setuid = Chương trình quyền quản trị: { $file }
store-driver-holds-sudo = Quy tắc sudo: { $file }
store-driver-holds-polkit = Quy tắc quyền: { $file }
store-driver-holds-cron = Tác vụ định kỳ: { $file }
store-driver-holds-more = { $count } mục nữa
store-driver-cancel = Huỷ
store-driver-go = Cài đặt
store-driver-reading = Đang đọc gói…
store-driver-installing = Đang cài
store-driver-installed = { $name } đã được cài cho toàn bộ máy tính.
store-driver-restart = Khởi động lại để hoàn tất.
store-driver-secure-key = Khi Secure Boot đang bật, trình điều khiển này sẽ không được tải cho đến khi khóa trình điều khiển của máy tính này được phê duyệt.
store-driver-secure-module = Khi Secure Boot đang bật, trình điều khiển này có thể không được tải.
store-driver-no-snapshot = Không tạo được ảnh chụp hệ thống. Cài mà không có ảnh chụp?
store-driver-changed = Nội dung cài đặt đã thay đổi. Hãy kiểm tra lại.
store-driver-row-driver = Trình điều khiển, cho toàn bộ máy tính
store-driver-row-service = Dịch vụ, cho toàn bộ máy tính
store-driver-row-both = Trình điều khiển và dịch vụ, cho toàn bộ máy tính
store-driver-row-half = Chưa xong
store-driver-uninstall = Gỡ cài đặt
store-driver-stays = Giữ lại: { $what }
store-driver-stays-headers = Tệp tiêu đề Linux
store-driver-removed = Đã gỡ: { $what }
store-driver-un-ask = Gỡ cài đặt { $name }?
store-driver-un-driver =
    { $count ->
        [0] Trình điều khiển sẽ bị gỡ. Sau đó cần khởi động lại máy tính.
       *[other] Trình điều khiển và { $count } gói cài cùng nó sẽ bị gỡ. Sau đó cần khởi động lại máy tính.
    }
store-driver-un-both =
    { $count ->
        [0] Trình điều khiển và dịch vụ chạy nền của nó sẽ bị gỡ. Sau đó cần khởi động lại máy tính.
       *[other] Trình điều khiển, dịch vụ chạy nền của nó và { $count } gói cài cùng nó sẽ bị gỡ. Sau đó cần khởi động lại máy tính.
    }
store-driver-un-service =
    { $count ->
        [0] Dịch vụ chạy nền sẽ bị gỡ.
       *[other] Dịch vụ chạy nền và { $count } gói cài cùng nó sẽ bị gỡ.
    }
store-driver-not-offered = Tệp không chứa trình điều khiển hay dịch vụ chạy nền nào.
store-driver-unreadable = Không đọc được gói.
store-driver-bad-path = Gói chứa một đường dẫn tệp dẫn ra ngoài vị trí của nó.
store-driver-arch = Gói này dành cho máy tính { $arch }.
store-driver-trindle = Gói này là một phần của Trindle.
store-driver-essential = Gói tự khai là thiết yếu.
store-driver-debian-name = Debian có một gói tên là { $name }.
store-driver-no-lists = Thiếu danh sách gói của Debian. Hãy kiểm tra cập nhật trước.
store-driver-removes-needed = Việc này sẽ gỡ { $name }, thứ máy tính cần.
store-driver-changes-needed = Gói cần { $name } mới hơn. Hãy cập nhật máy tính trước.
store-driver-replaces = Gói này thay chỗ { $name }.
store-driver-downgrade = Việc này sẽ cài phiên bản cũ hơn của một số gói.
store-driver-elsewhere = Gói cần { $name }, vốn không phải từ Debian.
store-driver-overwrites = Việc này sẽ ghi đè { $file }.
store-driver-diverts = Gói này dời tệp của gói khác sang một bên.
store-driver-apt = Không cài được: { $why }
store-driver-not-regular = Không chuyển giao được tệp.
store-driver-too-big = Gói quá lớn.
store-driver-not-same = Tệp không phải là tệp đã hiển thị.
store-driver-snapshot-failed = Không tạo được ảnh chụp hệ thống.
store-driver-failed = { $name } chưa được cài và đã được gỡ ra.
store-driver-build = Không biên dịch được trình điều khiển cho máy tính này, nên nó đã được gỡ ra.
store-driver-stuck = { $name } mới chỉ cài được một phần. Gỡ cài đặt nó trong mục Đã cài.
store-driver-diverted = { $name } đã dời tệp hệ thống sang một bên, nên nó đã được gỡ ra.
store-driver-not-listed = Thứ đó không được cài từ tệp.
store-driver-other-version = Phiên bản đã cài đã thay đổi, nên chưa được gỡ.
store-driver-takes-more = Gỡ nó cũng sẽ gỡ { $name }.
store-driver-left = Các bước gỡ riêng của gói đã thất bại và bị bỏ qua. Một số tệp của nó có thể còn lại.
polkit-step-driver-take = Đọc một gói trình điều khiển
polkit-step-driver-install = Cài { $name } cho toàn bộ máy tính từ { $file } ({ $code })
polkit-step-driver-remove = Gỡ cài đặt { $name } khỏi toàn bộ máy tính
store-driver-snapshot-name = Trước khi cài { $name }
