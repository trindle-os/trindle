
# machine translated (Vietnamese), not yet reviewed by a person.

# Name of the Settings page about apps that start at login, in the list and as its heading.
settings-startup-title = Khởi động cùng đăng nhập

# Words a person might type into the Settings search to find the start at login page; separate them with spaces.
settings-startup-keywords = autostart startup start login boot automatically launch delay tự khởi động khởi động đăng nhập tự động chạy chờ
# Sentences at the top of the page; { $on } is none, one or many apps starting at login, { $name } is the one app, { $count } is how many start and { $off } is how many are kept in the list but switched off.
settings-startup-top =
    { $on ->
        [none] Không có ứng dụng nào khởi động khi đăng nhập.
        [one] { $name } khởi động khi đăng nhập.
       *[many]
            { $count ->
               *[other] { $count } ứng dụng khởi động khi đăng nhập.
            }
    }{ $off ->
        [0] { "" }
       *[other] { " " }{ $off } ứng dụng khác đang tắt.
    }

# Choice in the delay list: the app starts as soon as someone logs in.
settings-startup-delay-0 = Ngay lập tức

# Choice in the delay list: the app starts a minute after login.
settings-startup-delay-60 = Sau 1 phút

# Choice in the delay list: the app starts two minutes after login.
settings-startup-delay-120 = Sau 2 phút

# Choice in the delay list; { $n } is the number of seconds to wait after login.
settings-startup-delay-seconds =
    { $n ->
       *[other] Sau { $n } giây
    }

# Name of the delay list on an app's line; { $name } is the app.
settings-startup-delay-for = Độ trễ cho { $name }

# Name of the switch on an app's line that keeps it from starting at login without removing it.
settings-startup-switch = Khởi động khi đăng nhập

# Name of the bin button on an app's line that stops it starting at login.
settings-startup-stop = Gỡ bỏ

# Red words under an app's line when it could not be taken off the list.
settings-startup-not-removed = Trindle không gỡ được, nên nó vẫn khởi động khi đăng nhập.

# Under the name of a launcher that comes with the system, which can only be switched on or off; { $command } is what it runs, cut short.
settings-startup-system = Đi kèm hệ thống: { $command }

# Red words under an app's line when it ended at once with an error at the last login; { $code } is its exit number.
settings-startup-failed-exit = Không khởi động được ở lần đăng nhập trước: đã thoát ngay với lỗi { $code }.

# Red words under an app's line when it was stopped at once at the last login.
settings-startup-failed-signal = Không khởi động được ở lần đăng nhập trước: đã bị dừng ngay.

# Red words under an app's line when its program could not be found or run at the last login.
settings-startup-failed-missing = Không khởi động được ở lần đăng nhập trước: không tìm thấy chương trình.

# Red words under the add card when something could not be added.
settings-startup-not-added = Không thêm được.

# Placeholder of the search box above the list of installed apps.
settings-startup-find = Tìm ứng dụng

# Name of the plus button that adds an app or a command to what starts at login.
settings-startup-add-this = Thêm vào khởi động

# Red words under an app in the add list when it was removed from the computer meanwhile.
settings-startup-gone = Trindle không thêm được, vì ứng dụng không còn được cài.

# Placeholder of the box for typing a command; the example is a command, not translated words.
settings-startup-command-example = syncthing --no-browser

# Name of the button that opens a window to choose a program on the disk.
settings-startup-browse = Chọn một chương trình

# Heading of the line for adding a command.
settings-startup-command = Lệnh

# Red words under the command line when nothing was typed.
settings-startup-command-empty = Hãy gõ một lệnh, hoặc chọn một chương trình.

# Title of the window for choosing a program to start at login.
settings-startup-chooser-title = Chọn chương trình

# Heading of the line shown in the list when nothing starts at login.
settings-startup-none-title = Không có gì khởi động

# Title of the card listing what starts at login.
settings-startup-list-title = Khởi động khi đăng nhập

# Added to the words behind the i, after a space, for an app whose command is too long for its line; { $name } is the app and { $command } its command.
settings-startup-runs = { $name } chạy: { $command }

# Name of the button that opens the list of installed apps.
settings-startup-open-apps = Chọn ứng dụng đã cài

# Name of the button that opens the box for typing a command.
settings-startup-open-command = Gõ một lệnh, hoặc chọn một chương trình

# Heading of the line for adding an installed app.
settings-startup-app-heading = Một ứng dụng đã cài

# Heading of the line for adding a command or a program.
settings-startup-cmd-heading = Lệnh hoặc chương trình

# Title of the card for adding an app.
settings-startup-add-title = Thêm một ứng dụng
