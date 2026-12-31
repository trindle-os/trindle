
# machine translated (Vietnamese), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = Mở cài đặt

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = Không khởi động lại được: { $why }

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = Bản cập nhật cần một quyền mới, nên đang chờ được cho phép.

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = Bản { $new } đã sẵn sàng. Đã cài bản { $mine }.

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = Đã cài phiên bản { $mine }. Phiên bản { $new } cần thêm quyền: { $more }. { $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = Các nút sẽ trở lại khi xong.

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = Đang tìm các plugin…

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = Chưa có plugin nào được cài hoặc để cài

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
        [1] Chưa cài plugin nào. Có 1 plugin sẵn sàng để cài.
       *[other] Chưa cài plugin nào. Có { $n } plugin sẵn sàng để cài.
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
        [1] đã cài 1 plugin
       *[other] đã cài { $n } plugin
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
        [1] 1 plugin có bản cập nhật
       *[other] { $n } plugin có bản cập nhật
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
        [1] 1 bản cập nhật đang bị giữ lại
       *[other] { $n } bản cập nhật đang bị giữ lại
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }. { $held }.

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }.

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }, tất cả đều mới nhất.

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed }, và { $have }.

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed }, và { $have }. { $held }.

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = Không xin gì

# On a plugin's card: what it asks for.
store-plugins-asks = Xin: { $list }

# Title of the Plugins page.
store-plugins-title = Plugin

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = Đã cài phiên bản { $mine }. Phiên bản { $new } đã sẵn sàng.

# On a plugin's card: its installed version.
store-plugins-version-installed = Đã cài phiên bản { $version }

# On a plugin's card: the version on offer.
store-plugins-version-offered = Phiên bản { $version }

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }.

# Tip of the round button that installs a plugin.
# SAFETY: needs a human review before it ships
store-plugins-install = Cài đặt { $name }

# Tip of the round button that releases a plugin whose updates are held back.
# SAFETY: needs a human review before it ships
store-plugins-release = Cho phép cập nhật { $name }

# Tip of the round button that updates a plugin to a version.
# SAFETY: needs a human review before it ships
store-plugins-update-to = Cập nhật lên { $version }

# Heading of the card that says where plugins come from.
store-plugins-where = Nguồn plugin

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = Đã cài, nhưng phần chạy nền của nó không hoạt động: { $why }

# Red words under a plugin that could not be removed; the reason follows.
store-plugins-not-removed = Không thể gỡ bỏ: { $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = Tiện ích thêm tùy chọn

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = Kết nối trợ lý

# The line under the assistant connection's name.
store-extras-mcp-about = Cho phép một trợ lý AI trên máy tính xem cách máy được thiết lập, và thay đổi khi được cho phép.

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = Cài { $name }

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = Gỡ cài đặt { $name }
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = Không tìm thấy plugin
