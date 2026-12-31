
# machine translated (Vietnamese), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = Cài đặt { $name }

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = Chào mừng

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = Ổ đĩa

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = Riêng tư

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = Mật khẩu

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = Tài khoản

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = Sẵn sàng

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = Đang cài đặt

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = Xong

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = Đang chuẩn bị

# Red line at the foot when the installer's helper could not be started.
installer-no-start = Không khởi động được trình cài đặt: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = Không đọc được kế hoạch.

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = Không đọc được kế hoạch: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = Quá trình cài đặt đã dừng. Chưa có thêm gì được ghi.

# Name of the round button at the foot that goes back a page.
installer-back = Quay lại

# Name of the main button at the foot that goes to the next page.
installer-next = Tiếp theo

# Name of the main button at the foot of the Ready page that starts the install.
installer-install = Cài đặt

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = Khởi động lại ngay

# Beside the keyboard test box on the first page.
installer-try-keyboard = Thử bàn phím

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = Gõ để thử bàn phím

# Note beside Install after one press, when the second press writes beside another system.
installer-arm = Bấm lần nữa để cài đặt

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = Bấm lần nữa để xóa sạch và cài đặt

# Note beside Next on the first page while no language is chosen.
installer-missing-language = Chọn ngôn ngữ
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Hãy chọn ngôn ngữ của Trindle

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = Hãy chọn bàn phím

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = Chọn múi giờ

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = Chọn ổ đĩa

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = Đang đọc lại các ổ đĩa

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = Gõ cùng một mật khẩu ổ đĩa hai lần

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = Hãy nhập tên đăng nhập

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = Nhập tên máy tính

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = Gõ mật khẩu hai lần

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = Chọn vòng tròn hoặc thanh

installer-flatpak-no-browser = Sẽ không có trình duyệt web nào được cài đặt

# Title of the first page.
installer-welcome-title = Chào mừng bạn đến với { $name }

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = Ngôn ngữ
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Ngôn ngữ của Trindle

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = Bàn phím

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = Múi giờ

# Under a card's head while nothing has been chosen in its list.
installer-select = Chọn

# Title of the disk page.
installer-disks-title = Ổ đĩa cho { $name }

# Sentence under the title of the disk page.
installer-disks-help = Thay thế mọi thứ trên ổ đĩa đã chọn, trừ khi chọn cài bên cạnh những gì đang có.

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle không tìm thấy ổ đĩa nào đủ lớn. Cần 20 GB.

# Name and words of the choice to erase a whole disk.
installer-disks-whole = Xóa toàn bộ ổ đĩa

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = Dùng chung ổ đĩa với { $what }

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } dành cho dữ liệu hiện có, { $mine } dành cho Trindle

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = Vùng trống

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } và { $last }

# Under a disk's name: what is on it.
installer-disk-has = Có { $list } trên đó

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = Có { $list } trên đó, đã mã hóa

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = Có một hệ thống đã mã hóa trên đó

# Under a disk's name: there is nothing on it.
installer-disk-empty = Trống

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = Có tệp trên đó, nhưng không có hệ thống nào Trindle nhận ra

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = Tệp hoán đổi, { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = Tạo tệp hoán đổi

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Cài đặt Flatpak

# The two answers to that card's question.
installer-flatpak-yes = Có
installer-flatpak-no = Không

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Secure Boot đang bật nên không thể ngủ đông, nhưng tệp hoán đổi vẫn giúp ích khi bộ nhớ sắp hết. Tệp chỉ được tạo nếu ổ đĩa còn nhiều chỗ trống.

# Title of the page about encrypting the disk.
installer-privacy-title = Mã hóa ổ đĩa

# Head of the card with the three choices.
installer-privacy-locked = Khóa ổ đĩa

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = Không mã hóa

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = Mã hóa, hỏi mật khẩu khi khởi động

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = Mã hóa, mở khóa bằng chip TPM

# Head of the card about the TPM chip.
installer-privacy-about = Chip TPM

# In the card about the chip, on a computer that has one.
installer-privacy-chip = Máy tính có chip TPM. Lần khởi động đầu tiên sau khi cài sẽ hỏi mật khẩu một lần trong khi thiết lập chip. Sau đó chip tự mở khóa ổ đĩa. Giữ lại mật khẩu. Mật khẩu sẽ cần đến nếu thay chip hoặc chuyển ổ đĩa sang máy tính khác.

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = Máy tính không có chip TPM mà Trindle dùng được, nên mật khẩu được hỏi mỗi lần khởi động.

# Title of the disk password page.
installer-disk-title = Mật khẩu ổ đĩa

# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = Mật khẩu ổ đĩa

# Name of the round button that makes up a passphrase.
installer-disk-suggest = Gợi ý cụm mật khẩu

# Label and name of the second box of a password, where it is typed again.
installer-same-again = Nhập lại mật khẩu

# Red line under the password boxes when the two do not match.
installer-mismatch = Hai mật khẩu không khớp nhau.

# Head of the card that tells the person to write the password down.
installer-disk-write-down = Bản ghi trên giấy

# Words in that card.
installer-disk-write-down-text = Ghi mật khẩu ra giấy và cất ở nơi an toàn, xa máy tính. Không có mật khẩu, sẽ không ai mở được ổ đĩa. Không có cách nào vào lại. Cụm mật khẩu gồm bốn từ thông thường thì dễ gõ mà khó đoán.

# Title of the account page.
installer-you-title = Tài khoản người dùng

# Head of the card with the name boxes.
installer-account = Tên

# Label and name of the box for the person's name.
installer-your-name = Họ và tên

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = Nguyễn Văn An
installer-user-name-example = an
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = Tên đăng nhập

# Label and name of the box for the computer's name.
installer-host-name = Tên máy tính

# Head of the card with the password boxes.
installer-your-password = Mật khẩu

# Label and name of the first password box.
installer-password = Mật khẩu

# Label of the strength meter and the name a screen reader gives it.
installer-strength = Độ mạnh mật khẩu

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = Hãy nhập tên đăng nhập.

# Red line under the account boxes: a name is too long.
installer-name-too-long = Tên này quá dài.

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = Bắt đầu bằng chữ cái a-z.

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = Chỉ dùng a-z, 0-9, - và _.

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = Tên này đã được hệ thống sử dụng.

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = Đặt tên cho máy tính.

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = Chỉ dùng chữ cái, chữ số và -.

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = Đoán ra ngay lập tức.

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
       *[other] Đoán ra trong khoảng { $n } phút.
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
       *[other] Đoán ra trong khoảng { $n } giờ.
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
       *[other] Đoán ra trong khoảng { $n } ngày.
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
       *[other] Cần khoảng { $n } năm để đoán ra.
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = Cần lâu hơn cả lịch sử loài người được ghi chép để đoán ra.

# Title of the Ready page.
installer-ready-title = Sẵn sàng cài đặt

# Head of the card about security updates.
installer-ready-security = Cập nhật bảo mật

# In the card about security updates.
installer-ready-security-text = { $name } cài các bản vá bảo mật của Debian mỗi ngày. Tắt trong Cài đặt, mục Về máy tính.
installer-ready-notice = Phần mềm nguồn mở miễn phí theo GNU GPL phiên bản 3, không có bảo hành.

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = Mọi thứ trên { $disk } sẽ bị thay thế.

# Sentence under the title when the install goes beside what is there.
installer-ready-kept = Mọi thứ trên { $part } được giữ nguyên, nhưng hãy sao lưu trước. Nếu mất điện khi đang thu nhỏ phân vùng, bạn có thể mất tệp.

# Sentence under the title when no disk has been chosen.
installer-ready-none = Chưa chọn ổ đĩa

# Name of a row in the list: the whole disk will be used.
installer-ready-whole = Toàn bộ { $disk }

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = Mọi thứ trên đó sẽ bị { $name } thay thế.

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = Bên cạnh { $part }

# Words of that row.
installer-ready-beside-text = { $part } được thu nhỏ còn { $size }, và { $name } được cài vào vùng trống giải phóng ra.

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = Không có ổ đĩa

# Words of that row.
installer-ready-no-disk-text = Hãy chọn một ổ đĩa.

# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = Không mã hóa

# Words of that row.
installer-ready-plain-text = Ai tháo ổ đĩa ra cũng đọc được.

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = Đã mã hóa

# Words of that row when a password is typed at each start.
installer-ready-locked-password = Mật khẩu được gõ mỗi lần khởi động.

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = Mật khẩu được gõ một lần, sau đó chip TPM mở khóa ổ đĩa.

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = Cộng thêm một tệp hoán đổi { $gb } GB.

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Cần có chip TPM mà Trindle dùng được.

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = Máy tính có chip TPM, có thể mở khóa ổ đĩa đã mã hóa.

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = Máy tính không có chip TPM mà Trindle dùng được.

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle bằng { $trindle }, bàn phím { $keyboard }, giờ { $zone }.

# Title of the page shown while the install runs.
installer-installing-title = Đang cài đặt { $name }

# Head of the card that holds the short tour.
installer-tour = Giới thiệu nhanh

# Title of the last page.
installer-done-title = Đã cài đặt { $name }

# Head of the card that repeats the warning about the disk password.
installer-done-keep = Mật khẩu ổ đĩa

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = Ổ đĩa đã được mã hóa. Lần khởi động đầu tiên sẽ hỏi mật khẩu ổ đĩa một lần trong khi thiết lập chip, sau đó ổ đĩa tự mở. Ghi mật khẩu ra giấy và cất ở nơi an toàn, xa máy tính. Không có mật khẩu, sẽ không ai mở được ổ đĩa.

# In that card when the password is typed at each start.
installer-keep-password = Ổ đĩa đã được mã hóa. Nếu chưa làm, ghi mật khẩu ổ đĩa ra giấy và cất ở nơi an toàn, xa máy tính. Không có mật khẩu, sẽ không ai mở được ổ đĩa.

# Title of the first slide.
installer-slide-ring = Mọi thứ trong một vòng tròn
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = Mọi thứ trong một menu

# Words of the first slide.
installer-slide-ring-text = Di con trỏ đến mép màn hình rồi nhấp để mở vòng tròn. Các chương trình ở vòng ngoài, còn giờ và các nút bật tắt ở giữa.
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = Nhấn nút ở đầu bên trái của thanh, hoặc phím Super, để mở menu. Các chương trình nằm trong menu, cùng các thanh trượt âm thanh và độ sáng và các nút bật tắt bên cạnh.

# Title of the second slide.
installer-slide-snapshots = Hoàn tác bản cập nhật lỗi

# Words of the second slide.
installer-slide-snapshots-text = Trindle tạo bản chụp hệ thống trước và sau mỗi thay đổi phần mềm. Đưa hệ thống về bất kỳ bản chụp nào trong Cài đặt, hoặc từ menu khởi động nếu máy không khởi động được.

# Title of the third slide.
installer-slide-apps = Ứng dụng không làm phiền bạn

# Words of the third slide.
installer-slide-apps-text = Ứng dụng Flathub, ứng dụng của chính Debian, AppImage và nguồn phần mềm đều ở cùng một nơi, kèm bản sao lưu có thể mang sang máy tính khác.

# Title of the fourth slide.
installer-slide-yours = Tùy chỉnh theo ý thích

# Words of the fourth slide.
installer-slide-yours-text = Chọn sáng hoặc tối, chọn âm thanh, và dùng bảng nhớ tạm ghi nhớ những gì đã sao chép.

# Title of the fifth slide.
installer-slide-small = Nhỏ gọn và êm

# Words of the fifth slide.
installer-slide-small-text = Màn hình nền dùng ít bộ nhớ và khởi động trong vài giây, nên máy tính xách tay cũ như mới trở lại.

# Title of the tour slide about the ring.
installer-tour-ring = Vòng tròn là cả màn hình nền

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = Nhấp vào mép màn hình để mở vòng tròn

# Note on the ring picture, at the time.
installer-tour-ring-time = Giờ và ngày nằm ở giữa

# Note on the ring picture, at the programs.
installer-tour-ring-programs = Các chương trình nằm ở vòng ngoài

# Note on the ring picture, at the switches.
installer-tour-ring-switches = Các nút bật tắt cho âm thanh, màn hình, tất cả ứng dụng, giữ máy thức và tắt máy

# Title of the tour slide about Settings.
installer-tour-settings = Cài đặt, bằng lời dễ hiểu

# Note on the Settings picture, at Network.
installer-tour-settings-network = Kết nối mạng Wi-Fi trong mục Mạng

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = Sáng hoặc tối, bất cứ lúc nào

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = Hai mươi màu, hoặc nhập màu khác

# Title of the tour slide about Apps.
installer-tour-apps = Ứng dụng, cho mọi nhu cầu khác

# Note on the Apps picture, at the list.
installer-tour-apps-many = Hàng nghìn chương trình miễn phí, từ Flathub và Debian

# Note on the Apps picture, at updates.
installer-tour-apps-updates = Cập nhật cho mọi thứ, kể cả chính Trindle

# Title of the tour slide about voice control.
installer-tour-voice = Nói chuyện với máy tính

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = Điều khiển bằng giọng nói nằm trong Cài đặt, rồi Vòng tròn
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = Điều khiển bằng giọng nói nằm trong Cài đặt, rồi Thanh

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = Bấm Thêm điều khiển bằng giọng nói một lần. Bản tải về khoảng 150 MB và mất vài phút

# Note on the voice picture, about what to say.
installer-tour-voice-say = Sau đó chạm vào giữa vòng tròn và nói tên một ứng dụng, “to hơn”, hoặc “cài đặt Wi-Fi”
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = Sau đó nhấn giữ nút menu và nói tên một ứng dụng, “to hơn”, hoặc “cài đặt Wi-Fi”

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = Lời nói được hiểu ngay trên máy tính và không bao giờ gửi đi nơi khác

# Title of the tour slide about snapshots.
installer-tour-snapshots = Quay lại trước khi có thay đổi

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle tạo một bản chụp trước mỗi lần cập nhật

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = Nếu có gì hỏng, quay lại từ menu khởi động

# Name of the picture of the ring, and the head of its card.
installer-live-caption = Vòng tròn, có mọi thứ trong đó
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = Thanh, cùng menu của nó

# Head of the card with the three first things to do.
installer-live-begin = Bắt đầu

# Name of the first thing to do.
installer-live-open = Mở vòng tròn
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = Mở menu

# Name of the second thing to do.
installer-live-speak = Dùng điều khiển bằng giọng nói

# Name of the third thing to do.
installer-live-tab = Tất cả trong vòng tròn
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = Tất cả trong menu

# The choice of the dark look.
installer-live-dark = Tối

# The choice of the light look.
installer-live-light = Sáng

# Name the screen reader gives to the choice between dark and light.
installer-live-look = Sáng hoặc tối

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = Xem qua trước

# Name of the main button that opens the installer.
installer-live-install = Cài đặt { $name }

# Foot of the install page while room is made on the disk.
installer-step-room = Đang phân vùng đĩa

# Foot of the install page while the disk is prepared.
installer-step-prepare = Đang chuẩn bị ổ đĩa

# Foot of the install page while a place is made beside another system.
installer-step-place = Đang tạo phân vùng cho Trindle

# Foot of the install page while the disk is looked at.
installer-step-check = Đang kiểm tra những gì có sẵn trên ổ đĩa

# Foot of the install page while another system is made smaller.
installer-step-smaller = Đang thu nhỏ hệ thống kia

# Foot of the install page while the disk is encrypted.
installer-step-lock = Đang mã hóa ổ đĩa

# Foot of the install page while the TPM chip is set up.
installer-step-chip = Đang thiết lập chip TPM

# Foot of the install page while the system is copied.
installer-step-copy = Đang chép Trindle vào ổ đĩa

# Foot of the install page while settings are written.
installer-step-settings = Đang ghi các cài đặt

# Foot of the install page while the person's account is made.
installer-step-account = Đang tạo tài khoản

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = Đang gỡ các tệp chỉ cần cho USB

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Đang thêm Flatpak

# Foot of the install page while the start-up files are made.
installer-step-startup = Đang tạo các tệp khởi động

# Foot of the install page while the boot menu is set up.
installer-step-boot = Đang thiết lập menu khởi động

# Foot of the install page while snapshots are set up.
installer-step-snapshots = Đang thiết lập các bản chụp hệ thống

# Foot of the install page at the very end.
installer-step-finishing = Đang hoàn tất

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = Không thể khởi động { $program }: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } chưa hoàn thành. { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = Không ghi được { $path }: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } không phải là ổ đĩa.

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } không phải là ổ đĩa.

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = Chưa chọn ổ đĩa nào.

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindle không dùng được tên đăng nhập đó.

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = Trindle không dùng được tên máy tính đó.

# Red line at the foot: the language cannot be used.
installer-bad-language = Trindle không dùng được ngôn ngữ đó.

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = Trindle không dùng được bàn phím đó.

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = Trindle không dùng được múi giờ đó.

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = Tên đó có ký tự mà Trindle không dùng được.

# Red line at the foot: a password has a line break in it.
installer-bad-password = Mật khẩu không được có dấu xuống dòng.

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = Phần thứ hai của trình cài đặt cần chạy với quyền root.

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = Ổ đĩa không có phân vùng khởi động để dùng chung, nên không thể cài Trindle bên cạnh những gì đang có.

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle không tìm thấy phân vùng mới.

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = Không đọc được kích thước của { $part }.

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle không thể thu nhỏ các phân vùng { $fs }.

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle không thể thu nhỏ một phân vùng không rõ loại.

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = Cần mật khẩu để mã hóa ổ đĩa.
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = Mật khẩu chỉ gồm 4 đến 12 chữ số sẽ bị đọc là PIN.

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = Không chép được hệ thống: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = Không chép được hệ thống. { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = Không đủ chỗ cho tệp hoán đổi.

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = Chỗ trống quá nhỏ cho tệp hoán đổi.

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle không đọc được vị trí của tệp hoán đổi trên ổ đĩa.

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle không nhận diện được các phân vùng mới.

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = Không đặt được múi giờ: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle không cài được menu khởi động.

# Name of that button after one press, when a second press goes ahead.
installer-sure = Xác nhận cài đặt

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = Xem những gì đang mở, dùng bảng nhớ tạm, và hiện màn hình nền bằng một nút

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } là thanh USB mà Trindle đang chạy từ đó.

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } đang được dùng. Hãy đóng thứ đang dùng nó, rồi chọn lại ổ đĩa này.

# Said beside how far the install has got, once it has started.
installer-started = Đang cài đặt

# The button that ends an install under way.
installer-halt = Dừng

# Beside Stop after its first press.
installer-halt-sure = Dừng cài đặt? Nội dung cũ của ổ đĩa đã mất rồi.

# While an install is being stopped.
installer-halting = Đang dừng

# When Stop could not let go of the disk.
installer-halt-stuck = Trindle không nhả được ổ đĩa. Hãy khởi động lại máy tính để thử lại.

# The copy is done and the person is still answering.
installer-step-waiting = Đã sao chép xong. Đang chờ câu trả lời.

installer-already-running = Một trình cài đặt khác đang chạy.

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle cần ít nhất 1 GB bộ nhớ, và máy tính có ít hơn.

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = Mã hóa ổ đĩa cần khởi động bằng UEFI, nhưng máy tính không dùng UEFI.

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = Windows trên { $part } đã được ngủ đông hoặc tắt với chế độ khởi động nhanh. Thu nhỏ phân vùng lúc này có thể làm mất tệp của nó. Hãy khởi động Windows, chọn Khởi động lại, rồi thử lại.

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle đã được cài đặt, nhưng không thiết lập được các bản chụp hệ thống: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle đã được cài đặt, nhưng không thêm được các bản chụp hệ thống vào menu khởi động: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = Chưa thiết lập xong mọi thứ

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle không tạo được cụm mật khẩu. Tự gõ một cụm.

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } không phải ổ đĩa đã hiện ra. Hãy chọn lại ổ đĩa.

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = Firmware là 32 bit, nên Trindle cần toàn bộ ổ đĩa.

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } không dùng bảng phân vùng GPT, nên Trindle không thể cài bên cạnh những gì đang có trên đó.

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = Phân vùng khởi động trên ổ đĩa quá nhỏ để dùng chung, nên không thể cài Trindle bên cạnh những gì đang có.

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle đã được cài, nhưng không tạo được tệp hoán đổi: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = Trindle không nhận dạng được { $dev } sau khi thiết lập nó.

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = Mọi thứ trên { $disk } sẽ bị thay thế ({ $holds }).

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } đã dừng trước khi xong: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = Không thể thiết lập chip TPM, nên ổ đĩa hỏi mật khẩu mỗi lần máy tính khởi động.

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle đã được cài, nhưng màn hình nhập mật khẩu ổ đĩa có thể dùng bàn phím kiểu Mỹ.

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle đã được cài, nhưng không bật được màn hình đăng nhập: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle đã được cài đặt, nhưng không thể thêm Flatpak: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak đã được thêm, nhưng các thành phần của nó sẽ còn lại khi tắt Flatpak: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle đã được cài, nhưng chưa nhận được bản cập nhật của chính nó: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle đã được cài, nhưng ảnh chụp hằng ngày của thư mục nhà đang tắt. Bật trong Cài đặt, Ảnh chụp hệ thống.

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle đã được cài, nhưng không tự thêm được vào danh sách khởi động của máy tính: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = Không xóa được tài khoản { $user } của USB khỏi hệ thống mới.

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = Nhỏ hơn bộ nhớ của máy tính, nên máy không thể ngủ đông.

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, đủ để ngủ đông

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = Kích thước tệp hoán đổi

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle đang được cài đặt

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle không tìm thấy ổ đĩa nào dùng được. Cần 20 GB. Một số máy tính xách tay ẩn ổ đĩa: hãy đặt chế độ lưu trữ trong BIOS thành AHCI. Nếu Windows đang ở trên đó, hãy thiết lập Windows cho AHCI trước, nếu không nó sẽ không khởi động được.

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = không đọc được các gói Flatpak trên USB

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle đã được cài đặt, nhưng bản sao Flatpak từ USB vẫn còn trên đĩa: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = Mã hóa, mở khóa bằng chip TPM và PIN

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = Máy tính có chip TPM. Lần khởi động đầu tiên sau khi cài sẽ hỏi mật khẩu một lần trong khi thiết lập chip. Sau đó chip mở khóa ổ đĩa khi nhập PIN, và tự khóa lại sau vài lần nhập PIN không đúng. Giữ lại mật khẩu. Mật khẩu sẽ cần đến nếu quên PIN, thay chip hoặc chuyển ổ đĩa sang máy tính khác.

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = Nhập lại PIN

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PIN phải gồm 6 đến 12 chữ số.

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = Hai PIN không khớp nhau.

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = Hãy nhập cùng một PIN hai lần

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = Chip cần một PIN gồm 6 đến 12 chữ số.

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = Mật khẩu được gõ một lần, sau đó chip TPM mở khóa ổ đĩa bằng PIN.

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = Ổ đĩa đã được mã hóa. Lần khởi động đầu tiên sẽ hỏi mật khẩu ổ đĩa một lần trong khi thiết lập chip, sau đó chip mở khóa ổ đĩa bằng PIN. Ghi mật khẩu ra giấy và cất ở nơi an toàn, xa máy tính. Không có mật khẩu, sẽ không ai mở được ổ đĩa.

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Có Flatpak.

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Không có Flatpak.

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle beta
# Line under the beta heading.
installer-beta-line = Rất mong nhận được phản hồi của bạn.
# Button in the beta note that opens the report window.
installer-beta-send = Báo cáo sự cố hoặc gửi phản hồi
installer-privacy-chip-bios = Cần khởi động UEFI.
installer-privacy-chip-32 = Cần khởi động UEFI 64 bit.
installer-chip-needs-64 = Chip TPM cần khởi động UEFI 64 bit, mà máy tính không có.
