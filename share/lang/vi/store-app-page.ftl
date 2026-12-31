
# machine translated (Vietnamese), not yet reviewed by a person.

# Under the app's name: its one line, with the maker left out because the app has none to show.
store-app-line-said = { $said }

# Under the app's name when only the maker is known.
store-app-line-by = Của { $by }

# Under the app's name: its one line, then who made it.
store-app-line-both = { $said }, của { $by }

# The state beside the dot while the app is being taken off.
# SAFETY: needs a human review before it ships
store-app-state-removing = Đang gỡ

# The state beside the dot while the app is being fetched.
store-app-state-downloading = Đang tải xuống

# The state beside the dot while Flatpak is putting the fetched app in.
store-app-state-putting-in = Đang cài

# The state beside the dot while the app's own update goes in.
store-app-state-updating = Đang cập nhật

# The state beside the dot for an installed app whose updates are held back and whose version is not known.
store-app-state-held = Đã cài, giữ lại không cập nhật

# The state beside the dot for an installed app whose updates are held back.
store-app-state-held-version = Đã cài, các bản cập nhật bị giữ lại ở phiên bản { $version }

# The state beside the dot for an installed app with an update waiting; the end says what waits.
store-app-state-waiting = Đã cài, { $waits }

# The same, with the installed version.
store-app-state-waiting-version = Đã cài, phiên bản { $version }, { $waits }

# The state beside the dot for an installed app that is up to date.
store-app-state-current = Đã cài, mới nhất

# The same, with the installed version.
store-app-state-current-version = Đã cài, phiên bản { $version }, mới nhất

# The state beside the dot for an app that is not installed and whose size is not known.
store-app-state-absent = Chưa cài

# The same, with the size of the download.
store-app-state-absent-size = Chưa cài, cần tải { $size }

# Word beside the spinner while the app is being taken off.
# SAFETY: needs a human review before it ships
store-app-busy-removing = Đang gỡ

# Word beside the spinner while the app is being put in.
store-app-busy-installing = Đang cài

# Tip and spoken name of the round button that gives up a download.
# SAFETY: needs a human review before it ships
store-app-stop = Dừng

# Tip and spoken name of the round button that takes the app off.
# SAFETY: needs a human review before it ships
store-app-remove = Gỡ cài đặt

# Round button beside Update or Release that opens the app.
store-app-open-round = Mở

# Main button that releases an app whose updates are held back.
store-app-release = Cho phép cập nhật

# Main button that updates the app.
store-app-update = Cập nhật

# Main button that opens the app.
store-app-open = Mở

# Main button that installs the app.
store-app-install = Cài đặt

# Button that opens the app's website.
store-app-website = Trang web

# In the picture frame when the app has no pictures.
store-app-no-pictures = Không có ảnh

# In the picture frame when the picture could not be fetched.
store-app-picture-missed = Trindle không tải được ảnh.

# In the picture frame while the picture is being fetched.
store-app-picture-fetching = Đang tải ảnh…

# In the picture frame when the computer has no internet.
store-app-picture-offline = Hãy kết nối internet để xem ảnh.

# Between the picture buttons: which picture, when it has no caption.
store-app-picture-of = Ảnh { $at } trên { $n }

# Between the picture buttons: which picture, then its caption.
store-app-picture-of-caption = Ảnh { $at } trên { $n }: { $caption }

# Tip of the round button that shows the picture before.
store-app-picture-earlier = Ảnh trước

# Tip of the round button that shows the picture after.
store-app-picture-later = Ảnh tiếp theo

# Licence shown in Facts for an app that is not open source.
store-app-proprietary = Độc quyền

# Name of the Facts card.
store-app-facts = Thông tin

# Facts line: the size of the download.
store-app-fact-download = Dung lượng tải

# Facts line: where the app comes from.
store-app-fact-source = Nguồn

# Facts line: the version.
store-app-fact-version = Phiên bản

# Facts line: the licence of an open source app.
store-app-fact-licence = Giấy phép

# Facts line: the licence of an app that is not open source.
store-app-fact-licence-closed = Giấy phép, không mã nguồn mở

# Facts line: who made the app.
store-app-fact-made-by = Do ai làm

# Under the stars: how many people rated the app.
store-app-rating-from = { $stars }  từ { $n ->
       *[other] { $count } đánh giá
    }

# Under the stars when nobody has rated the app.
store-app-rating-none = Chưa có đánh giá

# Under the stars when ratings cannot be fetched.
store-app-rating-none-offline = Không có đánh giá để hiển thị

# Under the stars while the ratings are being fetched.
store-app-rating-looking = Đang tìm đánh giá…

# Last line of the Rating card: where the ratings come from.
store-app-rating-source = Từ dịch vụ đánh giá mở của GNOME

# Last line of the Rating card when there is no internet.
store-app-rating-offline = Máy tính chưa kết nối internet

# Name of the Rating card.
store-app-rating = Đánh giá

# Text of the About card when the app says nothing of itself.
store-app-no-description = Không có mô tả

# Name of the About card.
store-app-about = Giới thiệu

# Heading of a review that has no title.
store-app-review-no-title = Không có tiêu đề

# Under What people say when nobody has written.
store-app-people-none = Chưa có nhận xét

# Under What people say when there is no internet.
store-app-people-offline = Hãy kết nối internet để đọc đánh giá.

# Under What people say while reviews are being fetched.
store-app-people-looking = Đang tải đánh giá…

# Name of the card of reviews.
store-app-people = Đánh giá
# Name of a star row in the ratings bars, such as 5 ★. { $n } is the number of stars.
store-app-stars = { $n } ★
# Under a review: who wrote it and when. { $who } is the name, { $when } the date.
store-review-by-when = { $who }, { $when }

# Facts line: when the app's project was made.
store-app-fact-created = Đã tạo

