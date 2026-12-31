
# machine translated (Vietnamese), not yet reviewed by a person.

# Name of the Settings page about the wallpaper, in the list and as its heading.
settings-wallpaper-title = Hình nền

# Words a person might type into the Settings search to find the wallpaper page; separate them with spaces.
settings-wallpaper-keywords = nền ảnh trình chiếu hình ảnh wallpaper background slideshow photo

# Choice in the list of how long each picture stays.
settings-wallpaper-every-10s = 10 giây

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30s = 30 giây

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1m = 1 phút

# Choice in the list of how long each picture stays.
settings-wallpaper-every-5m = 5 phút

# Choice in the list of how long each picture stays.
settings-wallpaper-every-15m = 15 phút

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30m = 30 phút

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1h = 1 giờ

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1d = 1 ngày

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fill = Lấp đầy màn hình

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fit = Vừa khung, hiện cả ảnh

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-center = Ở giữa, kích thước thật

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-stretch = Kéo giãn

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-tile = Lát gạch

# Choice in the list of the order pictures change in: at random.
settings-wallpaper-order-shuffle = Ngẫu nhiên

# Choice in the list of the order pictures change in: by file name.
settings-wallpaper-order-name = Theo tên tệp

# Red words when the program that draws the wallpaper would not start.
settings-wallpaper-no-changer = Trindle không thể khởi động chương trình đổi hình nền.

# Under the large picture, when counting; { $used } of { $all } pictures are used.
settings-wallpaper-count =
    { $all ->
       *[other] { $used } trên { $all } ảnh
    }

# Under the large picture; { $folder } is a folder with no pictures in it.
settings-wallpaper-empty-folder = { $folder } không có ảnh nào

# Under the large picture, for the pictures that come with Trindle; { $used } of { $all } are used.
settings-wallpaper-count-own =
    { $all ->
       *[other] { $used } trên { $all } ảnh đi kèm Trindle
    }

# Under the large picture, for a folder; { $used } of { $all } pictures are used and { $folder } is the folder.
settings-wallpaper-count-folder =
    { $all ->
       *[other] { $used } trên { $all } ảnh từ { $folder }
    }

# Under the large picture, for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own = { $name }, một trong các ảnh đi kèm Trindle

# Under the large picture when there is only a colour.
settings-wallpaper-plain-below = Một màu trơn, đặt bên dưới.

# Under the large picture when the picture or folder has gone.
settings-wallpaper-gone-below = Ảnh hoặc thư mục không còn ở đó nữa. Hãy chọn cái khác.

# Sentence about the wallpaper when it is a plain colour.
settings-wallpaper-plain = Màu trơn
# Sentence about the wallpaper when pictures change; { $place } is own (Trindle's pictures) or folder, { $every } is how often, { $used } of { $all } pictures are used, { $folder } is the folder's name. { $tail } says which added sentences follow: none, more, left or both; { $more } and { $left } are those sentences.
settings-wallpaper-changing =
    { $place ->
        [own]
            { $all ->
               *[other] Ảnh mới mỗi { $every }, từ { $used } trong số { $all } ảnh có sẵn trong Trindle.
            }
       *[folder]
            { $all ->
               *[other] Ảnh mới mỗi { $every }, từ { $used } trong số { $all } ảnh trong { $folder }.
            }
    }{ $tail ->
        [more] { " " }{ $more }
        [left] { " " }{ $left }
        [both] { " " }{ $more } { $left }
       *[none] { "" }
    }

# Sentence about the wallpaper when its folder has no pictures; { $folder } is the folder.
settings-wallpaper-empty-folder-choose = Thư mục { $folder } không có ảnh nào. Hãy chọn thư mục khác.

# Added to the sentence about the wallpaper when a folder holds more than Trindle looks through.
settings-wallpaper-more-than-looked-at = Thư mục có nhiều ảnh hơn số Trindle kiểm tra được, nên một số có thể bị bỏ sót.

# Sentence about the wallpaper for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own-said = { $name }, một trong các ảnh đi kèm Trindle.

# Sentence about the wallpaper for one chosen picture; { $name } is its name.
settings-wallpaper-file-one = { $name } luôn được hiển thị.

# Sentence about the wallpaper when the chosen picture cannot be used; { $why } is the reason.
settings-wallpaper-file-refused = Trindle không dùng ảnh đó. { $why } Thay vào đó, ảnh của Trindle được hiện.

# Sentence about the wallpaper when the picture has gone.
settings-wallpaper-file-gone = Ảnh không còn ở đó nữa. Hãy chọn một ảnh hoặc một thư mục.

# Small word drawn in the corner of a moving picture's tile.
settings-wallpaper-animated = Động

# Title of the window for choosing a picture.
settings-wallpaper-chooser-title = Chọn ảnh

# Name of the filter in that window that shows only pictures.
settings-wallpaper-chooser-filter = Ảnh

# Title of the window for choosing a folder of pictures.
settings-wallpaper-chooser-folder = Chọn thư mục ảnh

# Spoken description of the large picture when the wallpaper is a plain colour.
settings-wallpaper-plain-name = Một màu trơn

# Name of the large picture of what is on the screen.
settings-wallpaper-on-screen = Trên màn hình

# Title of the Wallpaper card.
settings-wallpaper-card-title = Hình nền

# Heading of the wallpaper line, and name of its switch.
settings-wallpaper-wallpaper = Hình nền

# Heading of the line for choosing where the picture comes from.
settings-wallpaper-picture = Ảnh

# Name of the round button that chooses one picture.
settings-wallpaper-choose-picture-button = Chọn ảnh

# Name of the round button that chooses a folder of pictures.
settings-wallpaper-choose-folder = Chọn thư mục

# Name of the round button that chooses Trindle's own pictures.
settings-wallpaper-own-pictures = Ảnh của Trindle

# Heading of the fit line.
settings-wallpaper-fit = Vừa khung

# Name of the list of how the picture fits the screen.
settings-wallpaper-fit-name = Cách vừa màn hình

# Heading of the colour line.
settings-wallpaper-colour = Màu

# Small words under the colour line when a picture covers it.
settings-wallpaper-colour-hidden = Bị ảnh che.

# Placeholder and name of the box for typing the colour as a hex code; the example is a code.
settings-wallpaper-colour-hex = Một mã hex, ví dụ #09090b

# Small words on the cards that are greyed while the wallpaper is off.
settings-wallpaper-waits = Bật Hình nền để dùng các mục đó.

# Heading of the line, and name of its switch, for changing the picture now and then.
settings-wallpaper-rotate = Đổi ảnh

# Heading of the line, and name of its list, for how long each picture stays.
settings-wallpaper-every = Đổi sau mỗi

# Heading of the line, and name of its list, for the order pictures change in.
settings-wallpaper-order = Thứ tự

# Heading of the line, and name of its button, for moving to the next picture.
settings-wallpaper-next = Ảnh kế tiếp

# Title of the Changing pictures card.
settings-wallpaper-changing-title = Ảnh thay đổi

# Title of the Pictures card.
settings-wallpaper-pictures-title = Ảnh

# Spoken description of the empty frame shown when there are no pictures.
settings-wallpaper-no-pictures-name = Không có ảnh

# Heading of the line shown when there are no pictures to choose from.
settings-wallpaper-no-pictures = Không có ảnh để chọn
