# machine translated (Vietnamese), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = Không ai xem xét các dự án này. Mỗi tệp tải về được so với mã kiểm tra của GitHub nếu có; chữ ký không được kiểm tra.

# What a project with nothing to install here is told as.
store-gh-no-files = Các bản phát hành của dự án không có tệp AppImage, Flatpak hay .deb cho máy tính.

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub không có bản phát hành nào cho dự án.

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = Đang tìm khóa trong chùm khóa

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = Đã lưu một khóa

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = Chưa lưu khóa nào

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = Không có chùm khóa, nên không thể lưu khóa

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = Khóa GitHub vẫn nằm trong một tệp thường cũ, mà Trindle không còn đọc nữa. { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } Vì vậy Trindle dùng GitHub mà không có khóa, dù đã lưu khóa.

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle không gửi được khóa GitHub đã lưu vì bên trong có dấu cách hoặc ngắt dòng, nên GitHub được dùng mà không có khóa. Xóa khóa rồi dán lại.

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = Không xóa được tệp đó.

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = Chùm khóa không lưu khóa, nên Trindle dùng GitHub mà không có khóa.

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = Khóa chỉ gồm một dòng, không có dấu cách. Khóa đã dán có ngắt dòng hoặc dấu cách. Chỉ dán riêng khóa.

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub tạm ngừng trả lời, vì { $which }. { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub tạm ngừng trả lời, vì { $which }. { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = Hãy thử lại sau.

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
       *[other] GitHub sẽ trả lời lại sau khoảng { $n } phút.
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = nó chỉ cho phép 30 lượt tìm mỗi phút

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = nó chỉ cho phép 10 lượt tìm mỗi phút

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = đã dùng hết 5.000 yêu cầu mỗi giờ mà khóa cho phép

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = nó chỉ cho phép 60 yêu cầu mỗi giờ từ một địa chỉ khi không có khóa

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = Khoá GitHub nâng mức đó lên 5.000. Bấm nút chìa khoá ở góc trên bên phải của Tìm trên GitHub.

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub không nhận khoá. Tạo khoá mới, hoặc gỡ khoá cũ, bằng nút chìa khoá ở góc trên bên phải của Tìm trên GitHub.

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub trả về { $code }.

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub đã chặn yêu cầu, dù chưa chạm giới hạn.

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub đã chặn yêu cầu: { $why }.

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [1] Trindle không xem được 1 dự án mà nó tìm thấy, nên dự án đó không được liệt kê
       *[other] Trindle không xem được { $n } dự án mà nó tìm thấy, nên các dự án đó không được liệt kê
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }.

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }.

# Red words when GitHub could not be reached.
store-gh-unreached = Không kết nối được với GitHub.

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = Các dự án nhắc đến AppImage chưa được tìm, vì GitHub không trả lời. { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = Đang tải

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = Đang cài

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = Việc tải chưa hoàn tất. { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = Tệp tải về không khớp với mã kiểm tra của GitHub, nên không được cài.
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = Địa chỉ không bắt đầu bằng https.

# The size of a download that is under a megabyte.
store-size-under = dưới 1 MB
