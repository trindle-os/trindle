
# machine translated (Vietnamese), not yet reviewed by a person.

# How many apps there are, as part of a line under a page title.
store-grid-apps-count =
    { $n ->
       *[other] { $count } ứng dụng
    }

# How many updates wait, as part of the line under the front page's title.
store-grid-updates-waiting =
    { $n ->
       *[other] { $count } bản cập nhật đang chờ
    }

# Line under the title of the front page; says how many apps there are and what waits.
store-grid-home-line = { $apps } để chọn trên Flathub; { $more }.

# Part of the front page's line when nothing waits to be updated.
store-grid-home-uptodate = mọi thứ đều đã mới nhất


# Line under the title of a search that found nothing.
store-grid-none-found = Không có ứng dụng nào khớp “{ $text }”

# Line under the title of an empty page of apps.
store-grid-none-here = Chưa có ứng dụng nào trong danh sách

# Under a page of apps: how many are shown of how many there are.
store-grid-showing = Đang hiện { $shown } trên { $apps }

# Link under a page of apps that shows more of them.
store-grid-show-more = Hiện thêm { $next }

# Under the title of the page that waits for Flathub's list of apps.
store-wait-fetching = Đang tải danh sách ứng dụng từ Flathub. Lần đầu mất khoảng một phút.

# Under the title of the waiting page when Flathub could not be reached though the computer is online.
store-wait-no-reach = Ứng dụng không kết nối được với Flathub.

# Under the title of the waiting page when the computer is not connected.
store-wait-offline = Chưa kết nối internet. Danh sách sẽ được tải lại khi có kết nối.

# Main button of the waiting page that tries again to fetch Flathub's list.
store-wait-try-again = Thử lại

# Name of the way back from an app's page that was opened from the results of a search.
store-back-results = Kết quả

# Red words under the search box when no web browser opens a link.
store-no-browser = Không có trình duyệt web nào để mở { $url }. Hãy cài một trình duyệt từ Ứng dụng trước.

# Said in the card or under the title while the lists are being read.
store-looking = Đang tìm…

# Said under an app's row when it was taken off, and the word on its dial.
store-done-removed = Đã gỡ

# The word on an app's dial when installing or removing did not work.
store-done-not = Thất bại

# The word on an app's dial when it was installed.
store-done-installed = Đã cài

# Red words under an app when Flatpak gave no reason it would not work.
store-flatpak-refused = Flatpak thất bại.

# Tab of the Installed page that shows everything.
store-tab-all = Tất cả

# Tab of the Installed page that shows apps from Flatpak files.
store-tab-flatpak-files = Tệp Flatpak

# Tab of the Installed page that shows AppImages.
store-tab-appimages = AppImage

# Tab of the Installed page that shows programs from .deb files.
store-tab-deb-files = Tệp deb

# Tab of the Installed page that shows plugins.
store-tab-plugins = Plugin

# Line under the title of the Installed page when nothing is installed.
store-installed-nothing = Chưa cài gì. Tìm ứng dụng trong Khám phá.

# Line under the title of the Installed page when only plugins are installed.
store-installed-only-plugins =
    { $n ->
        [1] Đã cài 1 plugin
       *[other] Đã cài { $n } plugin
    }

# Start of the Installed page's line when programs are installed.
store-installed-programs =
    { $n ->
        [1] Đã cài 1 chương trình
       *[other] Đã cài { $n } chương trình
    }

# Start of the Installed page's line when plugins are installed with other things.
store-installed-things = Đã cài { $n } mục

# Installed line when every program is from Flathub.
store-installed-all-flathub =
    { $n ->
        [1] { $start }, từ Flathub
       *[other] { $start }, tất cả từ Flathub
    }

# Installed line when every program is from a Flatpak file.
store-installed-all-files =
    { $n ->
        [1] { $start }, từ một tệp Flatpak
       *[other] { $start }, tất cả từ các tệp Flatpak
    }

# Installed line when every program is an AppImage.
store-installed-all-appimages =
    { $n ->
        [1] { $start }, là một AppImage
       *[other] { $start }, tất cả là AppImage
    }

# Installed line when every program is from a .deb file.
store-installed-all-debs =
    { $n ->
        [1] { $start }, từ một tệp .deb
       *[other] { $start }, tất cả từ các tệp .deb
    }

# Installed line when programs come from several places; the places are listed after the comma.
store-installed-mixed-list = { $start }, { $parts }

# Installed line when plugins or .deb programs are among the apps; the kinds are listed after the colon.
store-installed-mixed-kinds = { $start }: { $parts }

# Part of the Installed line: how many apps are from Flathub.
store-installed-part-flathub = { $n } từ Flathub

# Part of the Installed line: how many apps are from Flatpak files.
store-installed-part-files =
    { $n ->
        [1] 1 từ một tệp Flatpak
       *[other] { $n } từ các tệp Flatpak
    }

# Part of the Installed line: how many AppImages there are.
store-installed-part-appimages =
    { $n ->
        [1] 1 AppImage
       *[other] { $n } AppImage
    }

# Part of the Installed line: how many apps there are.
store-installed-part-apps =
    { $n ->
        [1] 1 ứng dụng
       *[other] { $n } ứng dụng
    }

# Part of the Installed line: how many programs are from .deb files.
store-installed-part-debs =
    { $n ->
        [1] 1 từ một tệp .deb
       *[other] { $n } từ các tệp .deb
    }

# Part of the Installed line: how many plugins there are.
store-installed-part-plugins =
    { $n ->
        [1] 1 plugin
       *[other] { $n } plugin
    }

# The whole Installed line: what is installed, then how up to date it is.
store-installed-line = { $said }. { $state }

# End of the Installed line when the one thing installed is up to date.
store-installed-state-one = Nó đã mới nhất.

# End of the Installed line when everything is up to date.
store-installed-state-all = Tất cả đều đã mới nhất.

# End of the Installed line when some have updates waiting.
store-installed-state-waiting =
    { $n ->
        [1] 1 mục có bản cập nhật đang chờ.
       *[other] { $n } mục có bản cập nhật đang chờ.
    }

# Line under the Installed title when the list is narrowed by a search, for programs.
store-installed-match-programs = { $shown } trên { $total } chương trình khớp “{ $find }”.

# The same when plugins are among the things.
store-installed-match-things = { $shown } trên { $total } mục khớp “{ $find }”.

# Line under the Installed title while updates go in elsewhere: who is updating, then when the buttons come back.
store-installed-other-busy = { $who } { $back }

# Button at the top of the Installed page that adds an AppImage.
store-installed-add-appimage = Thêm AppImage

# Placeholder of the typing box on the Installed page.
store-installed-search = Tìm trong mục đã cài

# Line under the Installed title when an AppImage could not be added.
store-installed-appimage-failed = Không thể thêm AppImage.

# In the card of the Installed page when the search matches nothing.
store-installed-no-match = Không có mục nào đã cài khớp “{ $find }”.

# On an installed thing's line: its version.
store-installed-version = phiên bản { $version }

# On an installed thing's line: its updates are held back.
store-installed-held = đang giữ lại

# On an installed thing's line: its updates are held back and a newer one waits.
store-installed-held-waits = đang giữ lại; { $waits }

# Tip and spoken name of the button while an app is updating.
store-installed-updating = Đang cập nhật { $name }

# Tip and spoken name of the button that updates an app or plugin.
store-installed-update = Cập nhật { $name }

# Tip of the round button that shows an installed app's page.
store-installed-about = Giới thiệu

# Under an installed thing's row while it is being taken off.
# SAFETY: needs a human review before it ships
store-installed-removing = Đang gỡ…

# Red words in the Installed card when the session bus cannot be asked for a file.
store-add-no-bus = Trindle không mở được trình chọn tệp lúc này.

# Title of the window that asks which AppImage to add.
store-add-choose-title = Chọn AppImage

# Name of the filter in the window that asks which AppImage to add.
store-add-filter = AppImage

# Red words in the Installed card when the file chooser could not be asked.
store-add-no-chooser = Trindle không mở được trình chọn tệp.

# Words in the Installed card while an AppImage is being added.
store-add-adding = Đang thêm…

# Words under the search box when an AppImage let go on the window is already there.
store-add-already = { $name } đã được cài. Xem trong mục Đã cài.

# Words once an AppImage is in the ring.
store-add-in-ring = Đã thêm vào danh sách.

# Red words under the search box when a dropped file is not a Flatpak reference this computer can use.
store-add-bad-ref = Đó không phải tham chiếu Flatpak mà máy tính dùng được.

# Words under the search box once a Flatpak reference is installed.
store-add-installed-ref = Đã cài { $name }

# Red words when Flatpak gave no reason it would not install a reference.
store-add-ref-refused = Flatpak không cài được.

# Red words under the search box when a Flatpak reference could not be installed; the reason follows.
store-add-ref-failed = Trindle không cài được { $name }. { $why }

# Words in the Installed card while an AppImage replaces another.
# SAFETY: needs a human review before it ships
store-add-replacing = Đang thay thế…
# Red words under the search box when an AppImage is built for Intel or AMD and this computer is not.
store-add-intel = Được tạo cho máy Intel hoặc AMD, không phải máy này.
# Red words under the search box when an AppImage is built for ARM and this computer is not.
store-add-arm = Được tạo cho máy ARM, không phải máy này.
# Red words under the search box when an AppImage is built for 32-bit computers.
store-add-32bit = Được tạo cho máy 32 bit, không phải máy này.
# Red words under the search box when an AppImage is built for some other kind of computer.
store-add-other-machine = Được tạo cho loại máy khác.
# Red words under the search box when a file is no AppImage program.
store-add-not-appimage = Không phải AppImage.
store-add-link = Liên kết không được mở. Chọn chính tệp AppImage.
store-add-unreadable = Không đọc được tệp.

# Heading of the question when an AppImage has the name of one already there.
# SAFETY: needs a human review before it ships
store-replace-head = { $name } đã có sẵn

# Small heading over the AppImage being brought.
store-replace-new = Bản mới

# Small heading over the AppImage already there.
store-replace-old = Bản hiện có

# Tip of the round button that keeps the AppImage already there.
store-replace-skip = Giữ bản cũ

# Button that replaces the AppImage already there with the new one.
# SAFETY: needs a human review before it ships
store-replace-do = Thay thế

# Heading of the card that asks what to do with a Flatpak being removed.
# SAFETY: needs a human review before it ships
store-flatpak-ask-head = Gỡ cài đặt { $name }?

# Under that heading: how much saved data the app has.
# SAFETY: needs a human review before it ships
store-flatpak-ask-size = Dữ liệu đã lưu của nó chiếm { $size }.

# Under that heading when the app has saved no data.
store-flatpak-ask-none = Nó không có dữ liệu đã lưu.

# Under that heading while the size of the saved data is being counted.
store-flatpak-ask-measuring = Đang đo dữ liệu đã lưu của nó…

# Under the choices: the two that delete data cannot be undone.
# SAFETY: needs a human review before it ships
store-flatpak-ask-undone = Dữ liệu đã xóa không thể khôi phục.

# Button: remove the app and leave the data it saved.
# SAFETY: needs a human review before it ships
store-flatpak-keep = Gỡ cài đặt nhưng giữ dữ liệu

# Button (red): remove the app and delete its saved data.
store-flatpak-wipe = Gỡ cài đặt cùng dữ liệu

# Button (red): delete only the saved data and keep the app.
store-flatpak-data-only = Chỉ xóa dữ liệu

# Why Delete its data only is greyed.
store-flatpak-data-only-none = Nó không có dữ liệu đã lưu để xóa.

# Tip of the round button that shuts the card with nothing done.
# SAFETY: needs a human review before it ships
store-flatpak-cancel = Hủy

# Said under the card or the row once only the data has been deleted.
store-flatpak-data-gone = Đã xóa dữ liệu đã lưu

# Words while only the data is being deleted.
# SAFETY: needs a human review before it ships
store-flatpak-data-going = Đang xóa dữ liệu đã lưu của nó…

# Red words under a button when a job ended and gave no reason.
store-job-no-reason = Việc này chưa hoàn tất. Không có lý do nào được nêu.

# Tip of the round i button beside a refusal that shows what is behind it.
store-show-behind = Xem vấn đề

# Note in the Search GitHub card when the computer has no internet.
store-gh-offline-note = Trindle không tìm được trên GitHub khi chưa kết nối internet.

# Note in the Search GitHub card while GitHub is being asked.
store-gh-asking = Đang kiểm tra GitHub…

# Note in the Search GitHub card when GitHub knows nothing more.
store-gh-nothing-more = GitHub không còn gì thêm.

# Note in the Search GitHub card while the projects found are looked through.
store-gh-looking =
    { $n ->
        [1] Đang tìm tệp AppImage và Flatpak trong 1 dự án…
       *[other] Đang tìm tệp AppImage và Flatpak trong { $n } dự án…
    }

# Note in the Search GitHub card when no match has a file for this computer.
store-gh-none-fit = Không kết quả nào trên GitHub có tệp AppImage hoặc Flatpak cho máy tính.

# Heading of the card of matches from GitHub.
store-gh-on = Trên GitHub

# Heading of the card that holds the search box.
store-gh-search-card = Tìm trên GitHub


# Line under the title of GitHub's results when the computer has no internet.
store-gh-offline = Không thể tìm trên GitHub khi chưa kết nối internet.

# On a GitHub project's line: it has a Flatpak file and an AppImage.
store-gh-both-kinds = Flatpak và AppImage

# Tip of the round button that shows or hides a project's files.
store-gh-see-files = Xem tệp

# Button that installs a GitHub project or file.
# SAFETY: needs a human review before it ships
store-gh-install = Cài đặt

# Link to a project's page on GitHub.
store-gh-open = Mở trên GitHub

# Under a file of a GitHub project: its kind, its size and its release.
store-gh-file-line = { $kind }, { $size }, bản phát hành { $tag }

# Name of the GitHub key's button and of its box.
# SAFETY: needs a human review before it ships
store-gh-key = Khóa GitHub

# Name of the GitHub key's button when a key is stored.
# SAFETY: needs a human review before it ships
store-gh-key-stored = Đã lưu một khóa GitHub

# In the GitHub key's box: what the key is for.
store-gh-key-words = Gần như chắc chắn không cần khóa. Khi không có khóa, GitHub cho phép 60 yêu cầu mỗi giờ từ máy tính. Khi có khóa, là 5.000. Khóa chỉ dùng để xem các tệp công khai, không làm gì khác, và không cho Trindle đường vào tài khoản GitHub. Khóa được lưu trong chùm khóa và chỉ gửi cho GitHub.

# Red words under the GitHub key's box when the key could not be removed.
# SAFETY: needs a human review before it ships
store-gh-key-not-removed = Khóa chưa được xóa: { $why }

# Red words under the GitHub key's box when the key could not be kept.
# SAFETY: needs a human review before it ships
store-gh-key-not-kept = Khóa chưa được lưu: { $why }

# Placeholder of the GitHub key's box when a key is stored already.
# SAFETY: needs a human review before it ships
store-gh-key-keep-empty = Để trống để giữ khóa hiện có

# Placeholder of the GitHub key's box.
store-gh-key-paste = Dán khóa

# Tip of the round button that removes the stored GitHub key.
store-gh-key-remove = Xóa khóa

# Link in the GitHub key's box to the page where a key is made.
store-gh-key-make = Tạo khóa trên GitHub

# Tip of the round button that keeps the GitHub key typed.
store-gh-key-keep = Lưu khóa

# Red words when a project's newest release has nothing for this computer.
store-gh-nothing-installs = Không có gì trong bản phát hành mới nhất cài được trên máy tính.

# Word on the file's dial and under a GitHub file when it was added.
store-added = Đã thêm

# Heading of the card that makes a backup.
store-bk-card = Sao lưu

# Tip of the round button while the backup is being made.
store-bk-making-tip = Đang tạo bản sao lưu

# Main button that makes the backup.
store-bk-make = Tạo bản sao lưu

# Tip of the round button that shows the backup in Folders.
store-bk-show = Mở thư mục

# Name of the switch for the list of apps in a backup.
store-bk-apps = Ứng dụng

# Under the Apps switch: how many Flatpak apps are listed.
store-bk-apps-list =
    { $n ->
       *[other] Danh sách { $n } ứng dụng Flatpak.
    }

# Under the Apps switch: the list, then why the file stays small.
store-bk-apps-sub = { $list }

# Name of the switch for the apps' own data in a backup.
store-bk-data = Dữ liệu riêng của ứng dụng

# Name of the switch for AppImages in a backup.
store-bk-appimages = AppImage

# Name of the switch for Trindle's settings in a backup.
store-bk-settings = Cài đặt Trindle

# Under a switch: what it holds, then how big it is now.
store-bk-now = { $sub } Hiện là { $size }.

# Name of the row that says where the backup goes.
store-bk-where = Nơi lưu bản sao lưu

# Under that row: the folder and the file's name.
store-bk-where-sub = Thư mục chính, với tên { $name }

# Heading of the card that puts a backup back.
store-bk-back-card = Khôi phục bản sao lưu

# Tip of the round button, and name of the row, that choose a backup file.
store-bk-choose = Chọn tệp sao lưu

# Note in the card that puts a backup back.
store-bk-back-note = Khôi phục sẽ cài các ứng dụng và đặt lại dữ liệu và cài đặt của chúng. Tài liệu và ảnh không có trong bản sao lưu, nên cần sao chép riêng.

# Said while a backup is being made.
store-bk-making = Đang sao lưu. Có thể mất vài phút.

# Said when a backup is made: the file and its size.
store-bk-made = Bản sao lưu là { $path } ({ $size }). Sao chép vào USB hoặc kho lưu trữ đám mây để mang sang nơi khác.

# Red words when no connection to the file chooser exists.
store-bk-no-bus = Chưa chọn bản sao lưu nào, vì Trindle không kết nối được với trình chọn tệp.

# Title of the window that asks which backup to use.
store-bk-choose-title = Chọn bản sao lưu

# Name of the filter in the window that asks which backup to use.
store-bk-filter = Bản sao lưu của Trindle và Flat

# Red words when the file chooser gave no answer.
store-bk-no-answer = Chưa chọn bản sao lưu nào, vì trình chọn tệp không phản hồi.

# Said while a backup file is read.
store-bk-reading = Đang đọc bản sao lưu…

# Said when a backup was put back, after what was done; the first part is given.
store-bk-logout-after = { $last } Hãy đăng xuất rồi đăng nhập lại để thấy mọi cài đặt.

# Said once a Flat backup is read: how many apps and how many have settings.
store-bk-found =
    { $apps ->
        [1] Tìm thấy 1 ứng dụng, { $with } có cài đặt. Đang bắt đầu…
       *[other] Tìm thấy { $apps } ứng dụng, { $with } có cài đặt. Đang bắt đầu…
    }

# Line under the title of the Software sources page: how many makers' sources are added.
store-src-line =
    { $n ->
        [0] Chưa thêm nguồn phần mềm nào.
        [1] Đã thêm 1 nguồn phần mềm, được cập nhật cùng các bản cập nhật của Debian.
       *[other] Đã thêm { $n } nguồn phần mềm, được cập nhật cùng các bản cập nhật của Debian.
    }

# Under a maker's source that is added and installed.
store-src-added = { $what } đã được thêm và luôn được cập nhật.

# Under a maker's source that is added but whose program is not installed.
store-src-no-program = { $what }. Nguồn đã được thêm, nhưng chương trình chưa được cài.

# Under a maker's source whose program is installed another way.
store-src-other-way = { $what }. Cài bằng cách khác.

# Tip of the round button that removes a maker's source and its program.
store-src-remove-both = Gỡ cùng nguồn

# Link to a maker's page, naming the program.
store-src-open = Mở { $name }

# Tip of the round button that signs in to Tailscale.
store-src-tailscale-sign-in = Đăng nhập Tailscale

# Tip of the round button that adds a maker's source, naming the program.
# SAFETY: needs a human review before it ships
store-src-add = Thêm { $name }

# Heading of the card of makers' sources that can be added.
store-src-ready = Sẵn sàng để thêm

# Name of the field for the address of a source.
store-src-address = Địa chỉ

# Name of the field for the suite of a source.
store-src-suite = Suite

# Name of the field for the components of a source.
store-src-components = Thành phần

# Name of the field for a source's signing key.
# SAFETY: needs a human review before it ships
store-src-key = Khóa ký

# Name of the field for the program to install from a source.
store-src-program = Chương trình cần cài

# Placeholder of the program field.
store-src-program-hint = Không bắt buộc

# Tip of the round button that adds the source typed.
store-src-add-this = Thêm nguồn

# Heading of the card that adds another source.
store-src-another = Thêm một nguồn khác

# Note in that card.
store-src-another-note = Một nguồn có thể cài bản cập nhật cho cả máy tính, nên chỉ thêm nhà sản xuất đáng tin cậy. Mỗi nguồn đều yêu cầu mật khẩu quản trị viên.

# Tip of the round button that removes a source that is already on the computer.
store-src-remove-this = Gỡ nguồn

# Heading of the card of sources already on the computer.
store-src-already = Đã có trên máy tính

# Red words when the addresses of a new source are not secure.
store-src-bad-address = Cả hai địa chỉ phải bắt đầu bằng https://

# Red words when the suite or components are not plain words.
store-src-bad-words = Suite và thành phần phải là các từ thuần túy.

# Red words when the program is not a package name.
store-src-bad-package = Đây không phải tên gói.

# Word on a source's dial while its job starts.
store-src-starting = Đang bắt đầu

# Said under Tailscale's row while its sign-in page is opened.
store-src-opening = Đang mở trang đăng nhập của Tailscale…

# Said under Tailscale's row when it is connected.
store-src-connected = Đã kết nối

# Said under the backup row when its apps come from an http address on the local network: the link is not encrypted, and the restore goes on.
# SAFETY: needs a human review before it ships
store-bk-http-line = Liên kết tới các ứng dụng không được mã hóa.

# Title of the card shown before a restore from an http address over the internet.
# SAFETY: needs a human review before it ships
store-bk-http-title = Không được mã hóa

# Words of that card.
store-bk-http-card = Kết nối không được mã hóa. Người khác có thể thấy những gì được gửi trên đường truyền, hoặc đánh tráo bản sao lưu bằng một bản khác.

# Label of the tick box on that card; the restore button works only once it is on.
store-bk-http-tick = Chấp nhận rủi ro

# Button on that card that restores the backup.
# SAFETY: needs a human review before it ships
store-bk-http-go = Khôi phục

# Button on that card that gives the restore up.
# SAFETY: needs a human review before it ships
store-bk-http-cancel = Hủy

# Under that heading when the folder of the saved data cannot be read, so its size is not known.
# SAFETY: needs a human review before it ships
store-flatpak-ask-uncounted = Không thể đo được dữ liệu đã lưu của ứng dụng.

# Said before every Add of an AppImage from AppImageHub, in plain ink: what is and is not checked, and how Trindle boxes it.
store-hub-warning = AppImageHub chỉ liệt kê các dự án. Không ai xem xét hay quét chúng, và chúng không bắt buộc phải được ký. Trindle chạy mỗi AppImage trong một hộp có thư mục chính riêng. Lúc đầu nó có thể dùng internet, âm thanh và các thư mục Tài liệu, Tải xuống, Ảnh, Nhạc, Video và Màn hình nền. Có thể tắt từng mục trong Quyền.

# Said once where AppImages are listed: the line saying where each comes from is not checked.
store-from-hint = Nguồn gốc mà một AppImage tự nhận chỉ là gợi ý. Trindle không kiểm tra điều đó.

# Where an AppImage comes from: a project on GitHub, by its owner and name.
store-from-github = Trên GitHub: { $repo }

# The same, with how many stars the project has.
store-from-github-stars =
    { $n ->
       *[other] Trên GitHub: { $repo }, { $stars } sao
    }

# Where an AppImage comes from: a website, by its name.
store-from-site = Không ở GitHub. Nó đến từ { $site }

# Where an AppImage comes from, for one added by hand.
store-from-unknown = Không rõ nguồn

# Round button that opens the website an AppImage is fetched from.
store-from-site-open = Mở trang web

# When an app was last updated.
store-age-updated = Cập nhật lần cuối: { $date }

# The same, said in red, when that is more than six months ago.
store-age-updated-old = Cập nhật lần cuối: { $date }. Đã hơn sáu tháng chưa được cập nhật, nên có thể còn lỗi bảo mật chưa được sửa.

# When the source does not say when an app was last updated.
store-age-updated-unknown = Cập nhật lần cuối: không rõ

# When an app's project was made.
store-age-created = Tạo ngày { $date }

# When the source does not say when an app's project was made.
store-age-created-unknown = Ngày tạo: không rõ

# A date the source does not give, on a line of Facts.
store-age-not-known = Không rõ

# Title of the Browse AppImages page's first card, with the plain warning.
store-browse-about = Trước khi thêm

# Title of the card that lists the AppImages.
store-browse-list = AppImage

# The same while AppImageHub's list is being fetched.
store-browse-fetching = Đang lấy danh sách của AppImageHub…

# The same when the list could not be fetched.
store-browse-failed = Trindle không lấy được danh sách của AppImageHub.

# The same with no internet and no copy kept.
store-browse-offline = Không thể lấy danh sách của AppImageHub khi chưa kết nối internet.

# In the list when the kind chosen has none.
store-browse-none = Không có AppImage nào trong danh sách

# Under the rows: how many are shown of how many.
store-browse-showing = Đang hiện { $shown } trên { $n }

# Round button that fetches an AppImage and adds it to Trindle's apps.
store-browse-add = Thêm vào ứng dụng

# Round button that asks GitHub for a project's dates, stars and files.
store-browse-details = Chi tiết và tệp

# Part of the front page's line when nothing is known to wait and looking for updates by itself is switched off in Settings.
store-grid-home-unchecked = việc kiểm tra cập nhật đang tắt

# One line at the foot of Apps' results when the search asks for ChatGPT, OpenAI or Codex.
store-chatgpt-returns = ChatGPT sẽ trở lại khi OpenAI ký bản tải về.

# Line under the front page's title when it lists Flathub's apps and AppImageHub's; says how many there are and what waits.
store-grid-home-both = Có { $apps } để chọn trên Flathub và AppImageHub; { $more }.

# Line under the front page's title when it lists only AppImageHub's apps.
store-grid-home-images = Có { $apps } để chọn trên AppImageHub.

# The same: only Flatpaks.
store-show-flatpaks = Flatpak

# The same: only AppImages.
store-show-appimages = AppImage

# Line under the name of an AppImage on a tile, with what it does.
store-appimage-line = AppImage: { $summary }

# The same when the list says nothing of what it does.
store-appimage-line-bare = AppImage

# Head of the card shown before any AppImage is installed.
store-appimage-warn-head = AppImage không được kiểm tra. Không ai xem xét hay quét chúng.

# Under it: how Trindle boxes an AppImage.
store-appimage-warn-box = Trindle chạy mỗi AppImage trong một hộp có thư mục chính riêng. Lúc đầu nó có thể dùng internet, âm thanh và các thư mục Tài liệu, Tải xuống, Ảnh, Nhạc, Video và Màn hình nền. Có thể tắt từng mục trong Quyền.

# Label of the small tick in that card's corner; once it is set the card never comes again.
store-appimage-warn-hide = Không hiện lại

# Button on that card that goes on with the install.
store-appimage-warn-ok = Tiếp tục

# Button on that card that gives the install up.
store-appimage-warn-cancel = Hủy

# Printed by the command line after a backup. { $size } is how big the file is.
store-cli-backed-up = đã sao lưu ({ $size })

# Printed by the command line after Trindle's own settings were put back.
store-cli-settings-back = Đã khôi phục cài đặt của Trindle

# The row's name, its switch's name, and the ring's tooltip while it works.
store-flatpak-name = Flatpak

# Tooltip of the button, pressed twice, that removes Flatpak completely.
# SAFETY: needs a human review before it ships
store-flatpak-remove = Gỡ cài đặt Flatpak

# Red words under the row after the switch is pressed while Flatpak is on: what removing it deletes.
# SAFETY: needs a human review before it ships
store-flatpak-warning = Xóa Flatpak, mọi ứng dụng cài bằng nó và dữ liệu của các ứng dụng đó, cho mọi tài khoản. Không thể khôi phục.

# Red words under the row when the switch is pressed to turn Flatpak on with no internet connection.
store-flatpak-offline = Không có kết nối internet. Flatpak được cài từ internet.

# Red words under the Flatpak row when the switch is pressed to turn it off while a Flatpak app is open.
store-flatpak-apps-open = Các ứng dụng Flatpak đang mở. Hãy đóng chúng trước.

# Line under the front page's title when it lists Flathub's apps and Debian's own; says how many there are and what waits.
store-grid-home-flathub-debian = Có { $apps } để chọn trên Flathub và trong Debian; { $more }.

# Line under the front page's title when it lists AppImageHub's apps and Debian's own; says how many there are and what waits.
store-grid-home-images-debian = Có { $apps } để chọn trên AppImageHub và trong Debian; { $more }.

# Line under the front page's title when it lists Flathub's, AppImageHub's and Debian's apps; says how many there are and what waits.
store-grid-home-all = Có { $apps } để chọn trên Flathub, AppImageHub và trong Debian; { $more }.

# Line under the front page's title when it lists only Debian's own apps.
store-grid-home-debian = Có { $apps } để chọn trong Debian.

# Line under the title when only Debian's apps are chosen and its list of them is not on this computer.
store-debian-no-list = Danh sách ứng dụng của Debian chưa có trên máy tính. Danh sách sẽ đến cùng lần kiểm tra cập nhật tới.

# Selector by the title of Discover, a kind and results: every kind of app together.
store-show-all = Tất cả

# The same: only Debian's own apps.
store-show-debian = Debian

# Line under the name of one of Debian's own apps on a tile, with what it does.
store-debian-line = Debian: { $summary }

# Line under the name of a Flatpak on a tile of results, with what it does.
store-flatpak-line = Flatpak: { $summary }

# Said under results when one place searched did not answer, so the others' results still show.
store-source-failed = { $source } không phản hồi
store-source-fetching = Đang lấy kết quả

# Tip of the round button that installs one of Debian's apps in a box of its own, with no password.
store-debian-install = Cài { $name }

# Tip of the round button that takes one of Debian's apps out of its box, with everything it saved.
# SAFETY: needs a human review before it ships
store-debian-remove = Gỡ cài đặt { $name }

# Tip of the round button that takes off the computer one of Debian's apps that an older Trindle installed for everyone, after the administrator's password.
# SAFETY: needs a human review before it ships
store-debian-remove-all = Gỡ cài đặt { $name } cho mọi người

# Red words under the search box when the app asked for is not in Debian's list of apps on this computer.
store-debian-not-listed = Ứng dụng đó không có trong danh sách ứng dụng của Debian.

# Red words when Debian's lists have not been fetched to this computer, so no app can be installed from them.
store-debian-no-lists = Máy tính này chưa có danh sách ứng dụng của Debian. Hãy kiểm tra bản cập nhật rồi thử lại.

# Red words when the computer could not reach Debian's servers to download an app.
store-debian-offline = Không kết nối được với máy chủ của Debian. Hãy kiểm tra kết nối internet rồi thử lại.

# Red words when apt's download of an app did not give a file. { $name } is the app's name.
store-debian-not-fetched = Không tải được { $name } từ Debian. Hãy thử lại sau vài phút.
store-debian-large = { $name } là bản tải lớn: { $size }. Cài đặt lần nữa để tải về.


# Red words when the file that came for an app was not the size Debian's lists give. { $name } is the app's name.
store-debian-cut-short = Việc tải { $name } bị dừng giữa chừng. Hãy thử lại.

# Red words when the file that came for an app was not that app's package. { $name } is the app's name.
store-debian-wrong-file = Tệp nhận được cho { $name } không đúng nên chưa có gì được cài.

# Red words when the disk has no room for an app and what it needs. { $name } is the app's name.
store-debian-disk-full = Ổ đĩa không đủ chỗ cho { $name }. Hãy giải phóng bớt dung lượng rồi thử lại.
store-too-many-installs = Mỗi lúc chỉ có { $most } tệp được chờ cài đặt.
