
# machine translated (Vietnamese), not yet reviewed by a person.

# Time since the lists were fetched, when it was under a minute ago.
settings-blocking-ago-now = vừa xong

# Time since the lists were fetched, in minutes.
settings-blocking-ago-minutes =
    { $n ->
       *[other] { $n } phút trước
    }

# Time since the lists were fetched, in hours.
settings-blocking-ago-hours =
    { $n ->
       *[other] { $n } giờ trước
    }

# Time since the lists were fetched, in days.
settings-blocking-ago-days =
    { $n ->
       *[other] { $n } ngày trước
    }

# Shown beside the Block adverts and bad sites switch while the person is asked for the password.
settings-blocking-waiting = Đang chờ mật khẩu…

# Shown beside the switch after blocking is turned on.
settings-blocking-done-on = Đã bật chặn

# Shown beside the switch after blocking is turned off.
settings-blocking-done-off = Đã tắt chặn

# Shown beside a control after a change to blocking was saved.
settings-blocking-saved = Đã lưu

# Red words under the Add a site box when what was typed is not a site name.
settings-blocking-bad-site = Hãy nhập tên một trang web, ví dụ example.com.

# Headline of the page when blocking is off.
settings-blocking-top-off = Tính năng chặn đang tắt. Các trang web dùng máy chủ riêng của mạng.

# Headline of the page while blocking is starting.
settings-blocking-top-starting = Tính năng chặn đang khởi động.

# Headline of the page when blocking works and lookups go privately to the chosen server.
settings-blocking-top-private = Quảng cáo và trang web xấu đã bị chặn, và địa chỉ các trang web được tra cứu riêng tư qua { $provider }.

# Headline of the page when the private server cannot be reached on this network.
settings-blocking-top-fallback = Không kết nối được máy chủ riêng tư trên mạng, nên tạm dùng máy chủ riêng của mạng. Tính năng chặn vẫn hoạt động.

# Headline of the page when lookups go to the network's own servers.
settings-blocking-top-network = Quảng cáo và trang web xấu đã bị chặn. Các trang web được tra cứu qua máy chủ riêng của mạng, nơi có thể thấy từng trang đã truy cập.

# Headline of the page when lookups go through the VPN.
settings-blocking-top-vpn = Quảng cáo và trang web xấu đã bị chặn. Các trang web được tra cứu qua máy chủ riêng của VPN.

# Headline of the page when blocking is on and the lookups are still being set up.
settings-blocking-top-on = Quảng cáo và trang web xấu đã bị chặn.

# Small word in the two tiles while blocking is starting.
settings-blocking-tile-starting = Đang khởi động

# Small word in the two tiles while blocking is off.
settings-blocking-tile-off = Tắt

# Line under the two tiles while blocking is starting.
settings-blocking-tile-starting-note = tính năng chặn đang khởi động

# Line under the two tiles while blocking is off.
settings-blocking-tile-off-note = tính năng chặn đang tắt

# Name of the tile that counts the lookups blocked today.
settings-blocking-tile-today = Đã chặn hôm nay

# Line under the count of lookups blocked today.
settings-blocking-tile-today-note = truy vấn đã bị chặn hôm nay

# Name of the tile about the lists of sites.
settings-blocking-tile-lists = Danh sách

# Number of the lists tile while the lists are being fetched.
settings-blocking-tile-fetching = Đang cập nhật

# Number of the lists tile when no list has been fetched yet.
settings-blocking-tile-none = Chưa có

# Line under the lists tile when no list has been fetched yet.
settings-blocking-tile-lists-note = các danh sách trang web

# Line under the lists tile: how many sites are listed and how long ago they were fetched.
settings-blocking-tile-listed-note = trang web trong danh sách, cập nhật { $ago }

# Line in the Recently blocked card when nothing has been blocked.
settings-blocking-nothing = Chưa chặn gì

# Tip of the plus button on a blocked site, and beside the Add a site box: lets the site through.
settings-blocking-let-through = Luôn cho phép trang web

# Heading of the card that lists recently blocked sites.
settings-blocking-recent = Vừa bị chặn

# Shown on the Recently blocked card while blocking is off.
settings-blocking-recent-waits = Hãy bật tính năng chặn để xem nó chặn những gì.

# Placeholder of the box where a site name is typed.
settings-blocking-site-placeholder = example.com

# Heading of the line with the box for adding a site.
settings-blocking-add = Thêm một trang web

# Tip of the minus button on a site that is let through: blocks it again.
settings-blocking-block-again = Gỡ trang web

# Heading of the card that lists the sites that are let through.
# SAFETY: needs a human review before it ships
settings-blocking-allowed = Luôn cho phép

# Name of the page in the list of settings pages and its heading.
settings-blocking-title = Chặn

# Words the settings search looks for on this page (not shown).
settings-blocking-keywords = chặn quảng cáo theo dõi mã độc lừa đảo dns riêng tư truy vấn quad9 mullvad cloudflare cho phép block adverts ads trackers

# Text of the switch that turns blocking on or off.
settings-blocking-switch = Chặn quảng cáo và trang web xấu

# Tip of the dropdown that picks where lookups go.
settings-blocking-where = Máy chủ tra cứu

# Heading of the line with the private server dropdown.
settings-blocking-private = Máy chủ riêng tư

# Name of the choice in Private server that uses the network's own servers.
settings-blocking-provider-network = Mạng

# Heading of the Firewall card, first on the Firewall and blocking page.
settings-firewall = Tường lửa

# Name of the firewall's on and off switch.
settings-firewall-switch = Tường lửa

# Small line under the switch while the firewall is off.
settings-firewall-off-sub = Máy tính khác có thể truy cập các chương trình đang chờ chúng.

# Said beside the switch once the firewall is on.
settings-firewall-done-on = Tường lửa đã bật

# Said beside the switch once the firewall is off.
settings-firewall-done-off = Tường lửa đã tắt

# Heading of the card that blocks adverts and bad sites, on the Firewall and blocking page.
settings-blocking-card = Chặn

# Small line under the firewall switch when it is on but its rules are not loaded.
settings-firewall-not-in-force = Tường lửa đang bật nhưng chưa hoạt động, vì các quy tắc của nó không được nạp khi máy tính khởi động. Hãy tắt rồi bật lại.
