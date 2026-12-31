# machine translated (Simplified Chinese), not yet reviewed by a person.

# Name of the Settings page about the wallpaper, in the list and as its heading.
settings-wallpaper-title = 壁纸

# Words a person might type into the Settings search to find the wallpaper page; separate them with spaces.
settings-wallpaper-keywords = 背景 图片 幻灯片 照片

# Choice in the list of how long each picture stays.
settings-wallpaper-every-10s = 10 秒

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30s = 30 秒

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1m = 1 分钟

# Choice in the list of how long each picture stays.
settings-wallpaper-every-5m = 5 分钟

# Choice in the list of how long each picture stays.
settings-wallpaper-every-15m = 15 分钟

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30m = 30 分钟

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1h = 1 小时

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1d = 1 天

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fill = 填满屏幕

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fit = 适应，显示完整图片

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-center = 居中，实际大小

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-stretch = 拉伸

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-tile = 平铺

# Choice in the list of the order pictures change in: at random.
settings-wallpaper-order-shuffle = 随机

# Choice in the list of the order pictures change in: by file name.
settings-wallpaper-order-name = 按文件名

# Red words when the program that draws the wallpaper would not start.
settings-wallpaper-no-changer = Trindle 无法启动更换壁纸的程序。

# Under the large picture, when counting; { $used } of { $all } pictures are used.
settings-wallpaper-count =
    { $all ->
       *[other] 共 { $all } 张图片，使用 { $used } 张
    }

# Under the large picture; { $folder } is a folder with no pictures in it.
settings-wallpaper-empty-folder = { $folder } 中没有图片

# Under the large picture, for the pictures that come with Trindle; { $used } of { $all } are used.
settings-wallpaper-count-own =
    { $all ->
       *[other] Trindle 自带 { $all } 张图片，使用 { $used } 张
    }

# Under the large picture, for a folder; { $used } of { $all } pictures are used and { $folder } is the folder.
settings-wallpaper-count-folder =
    { $all ->
       *[other] { $folder } 中共 { $all } 张图片，使用 { $used } 张
    }

# Under the large picture, for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own = { $name }，Trindle 自带的图片之一

# Under the large picture when there is only a colour.
settings-wallpaper-plain-below = 纯色，在下方设置。

# Under the large picture when the picture or folder has gone.
settings-wallpaper-gone-below = 图片或文件夹已找不到。请另选一个。

# Sentence about the wallpaper when it is a plain colour.
settings-wallpaper-plain = 纯色
# Sentence about the wallpaper when pictures change; { $place } is own (Trindle's pictures) or folder, { $every } is how often, { $used } of { $all } pictures are used, { $folder } is the folder's name. { $tail } says which added sentences follow: none, more, left or both; { $more } and { $left } are those sentences.
settings-wallpaper-changing =
    { $place ->
        [own]
            { $all ->
               *[other] 每 { $every } 换一张图片，从 Trindle 自带的 { $all } 张图片中选用 { $used } 张。
            }
       *[folder]
            { $all ->
               *[other] 每 { $every } 换一张图片，从 { $folder } 中的 { $all } 张图片中选用 { $used } 张。
            }
    }{ $tail ->
        [more] { "" }{ $more }
        [left] { "" }{ $left }
        [both] { "" }{ $more }{ $left }
       *[none] { "" }
    }

# Sentence about the wallpaper when its folder has no pictures; { $folder } is the folder.
settings-wallpaper-empty-folder-choose = 文件夹 { $folder } 中没有图片。请另选一个。

# Added to the sentence about the wallpaper when a folder holds more than Trindle looks through.
settings-wallpaper-more-than-looked-at = 该文件夹里的图片超出 Trindle 能检查的数量，部分图片可能没有被列出。

# Sentence about the wallpaper for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own-said = { $name }，Trindle 自带的图片之一。

# Sentence about the wallpaper for one chosen picture; { $name } is its name.
settings-wallpaper-file-one = 始终显示 { $name }。

# Sentence about the wallpaper when the chosen picture cannot be used; { $why } is the reason.
settings-wallpaper-file-refused = Trindle 不会使用该图片。{ $why } 现在显示的是 Trindle 自带的图片。

# Sentence about the wallpaper when the picture has gone.
settings-wallpaper-file-gone = 已找不到该图片。请选择一张图片或一个文件夹。

# Small word drawn in the corner of a moving picture's tile.
settings-wallpaper-animated = 动画

# Title of the window for choosing a picture.
settings-wallpaper-chooser-title = 选择图片

# Name of the filter in that window that shows only pictures.
settings-wallpaper-chooser-filter = 图片

# Title of the window for choosing a folder of pictures.
settings-wallpaper-chooser-folder = 选择图片文件夹

# Spoken description of the large picture when the wallpaper is a plain colour.
settings-wallpaper-plain-name = 纯色

# Name of the large picture of what is on the screen.
settings-wallpaper-on-screen = 屏幕上

# Title of the Wallpaper card.
settings-wallpaper-card-title = 壁纸

# Heading of the wallpaper line, and name of its switch.
settings-wallpaper-wallpaper = 壁纸

# Heading of the line for choosing where the picture comes from.
settings-wallpaper-picture = 图片

# Name of the round button that chooses one picture.
settings-wallpaper-choose-picture-button = 选择图片

# Name of the round button that chooses a folder of pictures.
settings-wallpaper-choose-folder = 选择文件夹

# Name of the round button that chooses Trindle's own pictures.
settings-wallpaper-own-pictures = Trindle 自带的图片

# Heading of the fit line.
settings-wallpaper-fit = 适应方式

# Name of the list of how the picture fits the screen.
settings-wallpaper-fit-name = 适应方式

# Heading of the colour line.
settings-wallpaper-colour = 颜色

# Small words under the colour line when a picture covers it.
settings-wallpaper-colour-hidden = 被图片盖住了。

# Placeholder and name of the box for typing the colour as a hex code; the example is a code.
settings-wallpaper-colour-hex = 十六进制颜色代码，例如 #09090b

# Small words on the cards that are greyed while the wallpaper is off.
settings-wallpaper-waits = 打开壁纸后才能使用。

# Heading of the line, and name of its switch, for changing the picture now and then.
settings-wallpaper-rotate = 更换图片

# Heading of the line, and name of its list, for how long each picture stays.
settings-wallpaper-every = 更换间隔

# Heading of the line, and name of its list, for the order pictures change in.
settings-wallpaper-order = 顺序

# Heading of the line, and name of its button, for moving to the next picture.
settings-wallpaper-next = 下一张图片

# Title of the Changing pictures card.
settings-wallpaper-changing-title = 更换图片

# Title of the Pictures card.
settings-wallpaper-pictures-title = 图片

# Spoken description of the empty frame shown when there are no pictures.
settings-wallpaper-no-pictures-name = 没有图片

# Heading of the line shown when there are no pictures to choose from.
settings-wallpaper-no-pictures = 没有可选的图片
