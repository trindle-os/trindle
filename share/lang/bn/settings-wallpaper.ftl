# machine translated (Bengali), not yet reviewed by a person.

# Name of the Settings page about the wallpaper, in the list and as its heading.
settings-wallpaper-title = ওয়ালপেপার

# Words a person might type into the Settings search to find the wallpaper page; separate them with spaces.
settings-wallpaper-keywords = পটভূমি ছবি স্লাইডশো ফটো background picture slideshow photo

# Choice in the list of how long each picture stays.
settings-wallpaper-every-10s = ১০ সেকেন্ড

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30s = ৩০ সেকেন্ড

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1m = ১ মিনিট

# Choice in the list of how long each picture stays.
settings-wallpaper-every-5m = ৫ মিনিট

# Choice in the list of how long each picture stays.
settings-wallpaper-every-15m = ১৫ মিনিট

# Choice in the list of how long each picture stays.
settings-wallpaper-every-30m = ৩০ মিনিট

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1h = ১ ঘণ্টা

# Choice in the list of how long each picture stays.
settings-wallpaper-every-1d = ১ দিন

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fill = পর্দা ভরে

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-fit = পুরো ছবি খাপ খাইয়ে দেখান

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-center = মাঝখানে, আসল আকারে

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-stretch = টেনে বড় করে

# Choice in the list of how the picture fits the screen.
settings-wallpaper-fit-tile = পাশাপাশি সাজিয়ে

# Choice in the list of the order pictures change in: at random.
settings-wallpaper-order-shuffle = এলোমেলো

# Choice in the list of the order pictures change in: by file name.
settings-wallpaper-order-name = ফাইলের নাম অনুযায়ী

# Red words when the program that draws the wallpaper would not start.
settings-wallpaper-no-changer = ওয়ালপেপার বদলানোর প্রোগ্রামটি Trindle চালু করতে পারেনি।

# Under the large picture, when counting; { $used } of { $all } pictures are used.
settings-wallpaper-count =
    { $all ->
        [one] { $all }টি ছবির মধ্যে { $used }টি ব্যবহৃত
       *[other] { $all }টি ছবির মধ্যে { $used }টি ব্যবহৃত
    }

# Under the large picture; { $folder } is a folder with no pictures in it.
settings-wallpaper-empty-folder = { $folder } এ কোনো ছবি নেই

# Under the large picture, for the pictures that come with Trindle; { $used } of { $all } are used.
settings-wallpaper-count-own =
    { $all ->
        [one] Trindle-এর সঙ্গে আসা { $all }টি ছবির মধ্যে { $used }টি ব্যবহৃত
       *[other] Trindle-এর সঙ্গে আসা { $all }টি ছবির মধ্যে { $used }টি ব্যবহৃত
    }

# Under the large picture, for a folder; { $used } of { $all } pictures are used and { $folder } is the folder.
settings-wallpaper-count-folder =
    { $all ->
        [one] { $folder } এর { $all }টি ছবির মধ্যে { $used }টি ব্যবহৃত
       *[other] { $folder } এর { $all }টি ছবির মধ্যে { $used }টি ব্যবহৃত
    }

# Under the large picture, for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own = { $name }, Trindle-এর সঙ্গে আসা ছবিগুলোর একটি

# Under the large picture when there is only a colour.
settings-wallpaper-plain-below = একটি সাধারণ রং, নিচে ঠিক করা।

# Under the large picture when the picture or folder has gone.
settings-wallpaper-gone-below = ছবি বা ফোল্ডারটি আর নেই। অন্যটি বেছে নিন।

# Sentence about the wallpaper when it is a plain colour.
settings-wallpaper-plain = সাধারণ রং
# Sentence about the wallpaper when pictures change; { $place } is own (Trindle's pictures) or folder, { $every } is how often, { $used } of { $all } pictures are used, { $folder } is the folder's name. { $tail } says which added sentences follow: none, more, left or both; { $more } and { $left } are those sentences.
settings-wallpaper-changing =
    { $place ->
        [own]
            { $all ->
                [one] প্রতি { $every } পরপর নতুন ছবি, Trindle-এর সাথে আসা { $all }টি ছবির { $used }টি থেকে।
               *[other] প্রতি { $every } পরপর নতুন ছবি, Trindle-এর সাথে আসা { $all }টি ছবির { $used }টি থেকে।
            }
       *[folder]
            { $all ->
                [one] প্রতি { $every } পরপর নতুন ছবি, { $folder }-এর { $all }টি ছবির { $used }টি থেকে।
               *[other] প্রতি { $every } পরপর নতুন ছবি, { $folder }-এর { $all }টি ছবির { $used }টি থেকে।
            }
    }{ $tail ->
        [more] { " " }{ $more }
        [left] { " " }{ $left }
        [both] { " " }{ $more } { $left }
       *[none] { "" }
    }

# Sentence about the wallpaper when its folder has no pictures; { $folder } is the folder.
settings-wallpaper-empty-folder-choose = { $folder } ফোল্ডারে কোনো ছবি নেই। অন্য একটি বেছে নিন।

# Added to the sentence about the wallpaper when a folder holds more than Trindle looks through.
settings-wallpaper-more-than-looked-at = ফোল্ডারে Trindle যতটা দেখতে পারে তার চেয়ে বেশি ছবি আছে, তাই কিছু বাদ পড়তে পারে।

# Sentence about the wallpaper for one of Trindle's own pictures; { $name } is its name.
settings-wallpaper-file-own-said = { $name }, Trindle-এর সঙ্গে আসা ছবিগুলোর একটি।

# Sentence about the wallpaper for one chosen picture; { $name } is its name.
settings-wallpaper-file-one = { $name } সবসময় দেখানো হয়।

# Sentence about the wallpaper when the chosen picture cannot be used; { $why } is the reason.
settings-wallpaper-file-refused = Trindle ওই ছবিটি ব্যবহার করছে না। { $why } তার বদলে Trindle-এর নিজস্ব ছবি দেখানো হচ্ছে।

# Sentence about the wallpaper when the picture has gone.
settings-wallpaper-file-gone = ছবিটি আর নেই। একটি ছবি বা ফোল্ডার বেছে নিন।

# Small word drawn in the corner of a moving picture's tile.
settings-wallpaper-animated = সচল

# Title of the window for choosing a picture.
settings-wallpaper-chooser-title = ছবি বেছে নিন

# Name of the filter in that window that shows only pictures.
settings-wallpaper-chooser-filter = ছবি

# Title of the window for choosing a folder of pictures.
settings-wallpaper-chooser-folder = ছবির ফোল্ডার বেছে নিন

# Spoken description of the large picture when the wallpaper is a plain colour.
settings-wallpaper-plain-name = একটি সাধারণ রং

# Name of the large picture of what is on the screen.
settings-wallpaper-on-screen = পর্দায়

# Title of the Wallpaper card.
settings-wallpaper-card-title = ওয়ালপেপার

# Heading of the wallpaper line, and name of its switch.
settings-wallpaper-wallpaper = ওয়ালপেপার

# Heading of the line for choosing where the picture comes from.
settings-wallpaper-picture = ছবি

# Name of the round button that chooses one picture.
settings-wallpaper-choose-picture-button = ছবি বেছে নিন

# Name of the round button that chooses a folder of pictures.
settings-wallpaper-choose-folder = ফোল্ডার বেছে নিন

# Name of the round button that chooses Trindle's own pictures.
settings-wallpaper-own-pictures = Trindle-এর নিজস্ব ছবি

# Heading of the fit line.
settings-wallpaper-fit = খাপ

# Name of the list of how the picture fits the screen.
settings-wallpaper-fit-name = মাপ

# Heading of the colour line.
settings-wallpaper-colour = রং

# Small words under the colour line when a picture covers it.
settings-wallpaper-colour-hidden = ছবি দিয়ে ঢাকা।

# Placeholder and name of the box for typing the colour as a hex code; the example is a code.
settings-wallpaper-colour-hex = একটি হেক্স কোড, যেমন #09090b

# Small words on the cards that are greyed while the wallpaper is off.
settings-wallpaper-waits = এগুলো ব্যবহার করতে ওয়ালপেপার চালু করুন।

# Heading of the line, and name of its switch, for changing the picture now and then.
settings-wallpaper-rotate = ছবি বদলানো

# Heading of the line, and name of its list, for how long each picture stays.
settings-wallpaper-every = এত অন্তর বদলান

# Heading of the line, and name of its list, for the order pictures change in.
settings-wallpaper-order = ক্রম

# Heading of the line, and name of its button, for moving to the next picture.
settings-wallpaper-next = পরের ছবি

# Title of the Changing pictures card.
settings-wallpaper-changing-title = বদলানো ছবি

# Title of the Pictures card.
settings-wallpaper-pictures-title = ছবি

# Spoken description of the empty frame shown when there are no pictures.
settings-wallpaper-no-pictures-name = কোনো ছবি নেই

# Heading of the line shown when there are no pictures to choose from.
settings-wallpaper-no-pictures = বেছে নেওয়ার মতো কোনো ছবি নেই
