
# machine translated (Vietnamese), not yet reviewed by a person.

# Title of the Help topic about approving a driver's key.
key-enrol-title = Phê duyệt khóa trình điều khiển

# Words people might search for that topic by, in lower case, separated by spaces.
key-enrol-keywords = secure boot key mok enroll enrol blue screen password driver nvidia virtualbox camera dkms mokutil black screen khởi động an toàn khóa màn hình xanh mật khẩu trình điều khiển camera màn hình đen

# First paragraph before the steps when the driver is NVIDIA's own.
key-enrol-why-nvidia = Trình điều khiển riêng của NVIDIA được tạo ngay trên máy tính, nên Secure Boot sẽ không tải nó cho đến khi khóa của nó được phê duyệt. Làm việc đó trước khi khởi động lại, nếu không màn hình có thể vẫn đen.

# First paragraph before the steps when the driver is an add-on driver from the Apps page or the Terminal.
key-enrol-why-addon = Trình điều khiển bổ sung được tạo ngay trên máy tính, nên Secure Boot sẽ không tải nó cho đến khi khóa của nó được phê duyệt. Làm việc đó trước khi khởi động lại.

# Step 1: the password, made before the restart.
key-enrol-step1 = Tự đặt một mật khẩu chỉ gồm chữ cái và chữ số. Màn hình xanh dùng bố cục bàn phím kiểu Mỹ, nên các ký hiệu có thể nằm ở phím khác. Ghi mật khẩu ra giấy.

# Step 2: the restart and how long the blue screen waits.
key-enrol-step2 = Khởi động lại. Một màn hình xanh có tên Enroll MOK hiện ra trước khi Trindle khởi động. Nhấn một phím trong khoảng 10 giây.

# Step 3: the first two screens.
key-enrol-step3 = Chọn Enroll MOK, rồi Continue.

# Step 4: the third screen and the password.
key-enrol-step4 = Chọn Yes, rồi gõ mật khẩu.

# Step 5: the last screen.
key-enrol-step5 = Chọn Reboot. Trình điều khiển được tải khi máy tính khởi động lại.

# Tip after the steps: what happens when the blue screen is missed and how to be asked again.
key-enrol-missed = Nếu lỡ màn hình xanh, máy tính khởi động mà không có trình điều khiển, như trước. Để được hỏi lại, chạy sudo mokutil --import /var/lib/dkms/mok.pub rồi khởi động lại.
