
# machine translated (Vietnamese), not yet reviewed by a person.

# Sentence at the top of the page when there are no printers.
settings-printers-sum-none = Chưa có máy in nào. Các máy in tìm thấy trên mạng được liệt kê bên dưới.

# Sentence at the top of the page when the printer used first is paused.
settings-printers-sum-paused = { $name } đang tạm dừng, nên tạm thời không in gì trên đó.

# Sentence at the top of the page when the printer used first is printing.
settings-printers-sum-printing = { $name } đang in.

# Sentence at the top of the page when the printer used first is ready.
settings-printers-sum-ready = Sẵn sàng in trên { $name }.

# Sentence at the top of the page for any other state of the printer used first; the state is a word CUPS gives.
settings-printers-sum-state = { $name } đang ở trạng thái { $state }.

# Sentence at the top of the page when one printer is set up and none is chosen to print on first.
settings-printers-sum-one-unchosen = { $name } đã được thiết lập, nhưng chưa chọn máy in mặc định.

# Sentence at the top of the page when several printers are set up and none is chosen to print on first.
settings-printers-sum-many-unchosen = Đã thiết lập { $n } máy in, nhưng chưa chọn máy in mặc định.

# Red words under the Print jobs line when a job number is not one CUPS knows.
settings-printers-bad-job = Lệnh in đó không còn nữa.

# Shown beside a print job after it was cancelled.
# SAFETY: needs a human review before it ships
settings-printers-cancelled = Đã huỷ

# Red words when CUPS fails and says nothing more.
settings-printers-lpstat-failed = Không kiểm tra được các máy in. Hãy thử lại.

# Red words when Trindle cannot reach CUPS at all, after trying twice.
printers-unreachable = Dịch vụ in không chạy hoặc không kết nối được.

# Words in the ring while the network is searched for printers.
settings-printers-searching = Đang tìm

# Words in the ring when the search is finished.
settings-printers-search-done = Xong

# Shown beside a printer after it was made the one used first.
settings-printers-default-now = Giờ là mặc định

# Shown beside a printer after a test page was sent.
settings-printers-sent = Đã gửi

# Shown beside a printer after it was removed.
# SAFETY: needs a human review before it ships
settings-printers-removed = Đã gỡ

# Red words under the By its address line when nothing was typed.
settings-printers-type-address = Hãy nhập địa chỉ của máy in trước.

# Shown under the By its address line while the printer is added.
settings-printers-adding = Đang thêm…

# Shown beside a printer or the address line after it was added.
settings-printers-added = Đã thêm

# Shown beside a found printer while a driver is looked for.
settings-printers-finding-driver = Đang tìm trình điều khiển của nó…

# Heading of a print job in the queue: its number and the printer.
settings-printers-job = Lệnh in { $number } trên { $printer }

# Small line under a print job: who sent it, how big it is and when.
settings-printers-job-sub = { $user }, { $size }, { $when }

# Tip of the cross button that cancels a print job.
settings-printers-cancel-job = Dừng in

# Heading of the card that lists waiting print jobs.
settings-printers-jobs = Lệnh in

# Line in the Print jobs card when CUPS does not answer.
settings-printers-cups-silent = CUPS không phản hồi

# Small line under "CUPS is not answering" in the Print jobs card.
settings-printers-queue-unreadable = Không đọc được hàng đợi.

# Line in the Print jobs card while the queue is first read, and on the page while it is read.
settings-printers-looking = Đang xem…

# Line in the Print jobs card when no job is waiting.
settings-printers-nothing-waiting = Không có gì đang chờ

# State of a printer shown in its small line when it is paused.
settings-printers-state-paused = Tạm dừng

# State of a printer shown in its small line when it is idle.
settings-printers-state-idle = Rảnh

# State of a printer shown in its small line when it is printing.
settings-printers-state-printing = Đang in

# Small line under a printer that is the one used first: "Default" and its state.
settings-printers-default-state = Mặc định, { $state }

# Tip of the star button that makes a printer the one used first.
settings-printers-make-default = Đặt làm mặc định

# Tip of the button that prints a test page.
settings-printers-test-page = Trang thử

# Tip of the bin button that removes a printer.
settings-printers-remove = Gỡ máy in

# Line in the Add a printer card when the search needs a program that is missing.
settings-printers-needs-filters = Việc tìm kiếm cần cups-filters

# Small line under it; the command is to be typed as it is.
settings-printers-install-filters = Để cài, hãy chạy lệnh: sudo apt install cups-filters

# Tip of the plus button that adds a printer that was found.
settings-printers-add-found = Thêm máy in

# Line in the Add a printer card when the search found nothing new.
settings-printers-nothing-new = Không tìm thấy gì mới

# Placeholder of the box where a printer's address is typed.
settings-printers-address-placeholder = 192.168.1.50

# Tip of the button that adds the printer whose address was typed.
settings-printers-add-it = Thêm máy in

# Heading of the line where a printer's address is typed.
settings-printers-by-address = Thêm theo địa chỉ

# Heading of the card for adding printers.
settings-printers-add-card = Thêm máy in

# Name of the page in the list of settings pages.
settings-printers-title = Máy in

# Words the settings search looks for on this page (not shown).
settings-printers-keywords = máy in in máy quét printer print scanner

# Headline of the page when printing is not installed.
settings-printers-top-not-installed = Chưa cài tính năng in.

# Headline of the page when printing has not answered yet.
settings-printers-top-looking = Đang xem…

# Headline of the page when the printing service does not answer.
settings-printers-top-silent = Trindle không kết nối được với dịch vụ in, nên lúc này chưa in được gì.

# Heading of the card shown when printing is not installed.
settings-printers-printing = In ấn

# Help text (i button) of that card.
settings-printers-printing-about = In ấn cần CUPS, mà CUPS chưa được cài. Khi đã cài, Trindle tự tìm máy in trên mạng.

# Line in that card.
settings-printers-unavailable = Chưa dùng được tính năng in

# Small line under it; the command is to be typed as it is.
settings-printers-install-cups = Hãy cài bằng lệnh: sudo apt install cups

# Line in that card.
settings-printers-then-found = Tìm máy in

# Small line under "CUPS is not answering" in the Printers card.
settings-printers-service = Dịch vụ in

# Line in the Printers card when there are none.
settings-printers-none = Chưa có máy in nào

# Heading of the card that lists the printers.
settings-printers-card = Máy in

# Red words under a page range box that cannot be used.
printers-bad-range = Dùng số trang, ví dụ 1-3, 5

# Red words under a copies box that cannot be used.
printers-bad-copies = Dùng từ 1 đến 99 bản

# Name of the choice to print on one side of the paper.
printers-sides-one = Một mặt

# Name of the choice to print on both sides, turning the page on its long edge.
printers-sides-long = Hai mặt, lật cạnh dài

# Name of the choice to print on both sides, turning the page on its short edge.
printers-sides-short = Hai mặt, lật cạnh ngắn

# Name of the A4 paper size.
printers-paper-a4 = A4

# Name of the A3 paper size.
printers-paper-a3 = A3

# Name of the A5 paper size.
printers-paper-a5 = A5

# Name of the US Letter paper size.
printers-paper-letter = Letter

# Name of the US Legal paper size.
printers-paper-legal = Legal

# Name of the choice to print the page upright (portrait).
printers-orientation-portrait = Dọc

# Name of the choice to print the page sideways (landscape).
printers-orientation-landscape = Ngang

# Red words when a printing error is a refusal because the account is not in the lpadmin group.
printers-not-allowed = Không được phép. Tài khoản cần thuộc nhóm lpadmin. Thêm vào nhóm, rồi đăng xuất và đăng nhập lại.

# Red words when CUPS refuses and gives no reason.
printers-refused = CUPS không chấp nhận yêu cầu.

# Red words when the printer name chosen is not one CUPS accepts.
printers-bad-name = Tên máy in đó không được phép. Hãy chọn tên khác.

# Red words when printing is not installed on the computer.
printers-not-installed = Chưa cài tính năng in.

# Red words when the printer chosen has been removed since.
printers-gone = { $name } không còn được thiết lập.

# Red words when the printer chosen is paused.
printers-paused = { $name } đang tạm dừng.

# Red words when sending the document to CUPS took too long.
printers-too-slow = Gửi tài liệu mất quá nhiều thời gian. Hãy thử lại.

# Red words when a print job could not be cancelled.
settings-printers-not-cancelled = Không hủy được lệnh in. Hãy thử lại.

# Red words when a printer could not be made the default.
settings-printers-not-default = Không đặt được làm máy in mặc định. Hãy thử lại.

# Red words when the test page could not be sent.
settings-printers-not-sent = Không gửi được trang in thử. Hãy kiểm tra máy in đã bật, rồi thử lại.

# Red words when a printer could not be removed.
settings-printers-not-removed = Không gỡ được máy in. Hãy thử lại.

# Red words when a printer could not be added.
settings-printers-not-added = Không thêm được máy in. Hãy kiểm tra máy in đã bật, rồi thử lại.

# Red words when the list of printers could not be read.
settings-printers-not-read = Không đọc được danh sách máy in. Hãy thử lại.
# Name of a print job with no title, listed on the Printers page.
printers-job-untitled = Tài liệu không tên
# Name given to a print queue when none can be made from the printer's address. Plain letters and digits only.
printers-queue-unnamed = MayIn
# Red words when a document could not be printed. { $why } is what CUPS said.
printers-failed-with-reason = Không in được. { $why }
