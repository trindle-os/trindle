
# machine translated (Vietnamese), not yet reviewed by a person.

# Name of the Your plugins page, in the page list and as its heading.
settings-plugins-title = Plugin

# Words people may search for to find the Your plugins page, separated by spaces.
settings-plugins-keywords = plugin tiện ích bổ sung tiện ích mở rộng đã cài gỡ cài đặt

# Red words when the window that asks what a plugin may use could not be opened.
settings-plugins-window-failed = Trindle không mở được cửa sổ hỏi plugin được dùng những gì.

# Under About it: the plugin's version number is { $v }.
settings-plugins-version = Phiên bản { $v }

# Under About it when the plugin is allowed all it asks: the version is { $v } and { $settled } says what is allowed.
settings-plugins-version-settled = Phiên bản { $v }. { $settled }

# Help text of a plugin's card when it asks for nothing: the plugin's name is { $name }.
# SAFETY: needs a human review before it ships
settings-plugins-asks-nothing = { $name } không xin gì cả, nên nó chạy riêng biệt và không được phép gì.

# Help text of a plugin's card: its name is { $name }, { $list } is what it asks for, { $allowed } of { $asks } are allowed.
settings-plugins-asks-for =
    { $asks ->
       *[other] { $name } xin { $list }. Đã cho phép { $allowed } trên { $asks }.
    }

# Heading of the line about a plugin on its card.
settings-plugins-about-it = Giới thiệu

# Tip of the button that changes what a plugin may use.
settings-plugins-change = Đổi quyền

# Tip of the button that removes a plugin.
settings-plugins-remove = Gỡ cài đặt plugin

# Red words when a plugin could not be removed.
settings-plugins-not-removed = Không gỡ được.

# Faint words in an empty typing box whose label is too long to show.
settings-plugins-type-here = Nhập ở đây

# Note on a plugin's card when the plugin has no settings: its name is { $name }.
settings-plugins-no-settings = { $name } không có cài đặt.

# Note on a plugin's card when none of its settings show now: its name is { $name }.
settings-plugins-no-settings-now = { $name } hiện không có cài đặt nào để hiện.

# Headline of the Your plugins page: how many plugins are installed and { $list } their names.
settings-plugins-installed =
    { $n ->
        [0] Chưa cài plugin nào.
       *[other] Đã cài { $n } plugin: { $list }.
    }

# Heading of the card shown when no plugin is installed.
settings-plugins-group = Đã cài

# Heading of the line shown when no plugin is installed.
settings-plugins-none = Chưa cài gì

# Tip of the button at the end of the page's title that opens the Permissions page.
settings-plugins-open-permissions = Mở Quyền

# Said at the top of a plugin's card while its service has not yet answered; the plugin's name is {$name}.
settings-plugins-rows-asking = Đang hỏi { $name }…

# Said at the top of a plugin's card, and in red under a row, when its service does not answer; the plugin's name is {$name}.
settings-plugins-rows-silent = { $name } không phản hồi. Dịch vụ của nó có thể đã dừng.

# Said beside a row after the plugin kept the change.
settings-plugins-rows-saved = Đã lưu

# Red words under a row when the plugin's service would not take the change; the plugin's name is {$name}.
settings-plugins-rows-refused = { $name } không chấp nhận điều đó.

# Red words under a row when the change failed and the plugin gave no reason; the plugin's name is {$name}.
settings-plugins-rows-failed = { $name } không làm được việc đó.

# Red words under a row when the change failed; the plugin's name is {$name} and the reason it gave is {$why}.
settings-plugins-rows-failed-why = { $name } không làm được việc đó: { $why }.
settings-plugins-field-failed = Trindle không khởi động được chương trình của plugin.
settings-plugins-list-copy = Sao chép
settings-plugins-list-remove = Gỡ bỏ
settings-plugins-list-add = Thêm
settings-plugins-list-edit = Sửa
settings-plugins-list-save = Lưu
settings-plugins-list-cancel = Hủy
settings-plugins-list-not-taken = Plugin không nhận nội dung này.
settings-plugins-window-open = Mở
settings-plugins-window-close = Đóng
settings-plugins-window-search = Tìm kiếm
settings-plugins-window-empty = Chưa có gì
settings-plugins-window-no-match = Không có kết quả
settings-plugins-window-count = { $shown } trên { $all }
