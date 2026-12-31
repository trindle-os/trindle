
# machine translated (Bengali), not yet reviewed by a person.

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = কিবোর্ড ও মাউস

# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = বিন্যাস ভাষা টাইপ ক্যাপস-লক স্ক্রিন-কিবোর্ড বোতাম রিং মাউস টাচপ্যাড পয়েন্টার গতি ট্যাপ ক্লিক স্ক্রল চাকা ধীর দ্রুত বাঁহাতি শর্টকাট কী বদল layout language typing caps lock on-screen keyboard button ring mouse touchpad trackpad pointer speed tap click scroll wheel slower faster natural left handed plugin shortcut keys remap change swap ctrl escape super alt mac side buttons tapped held made by programs keyd

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = { $layout } বিন্যাসে টাইপ হচ্ছে।

# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt ও Shift চাপলে { $layout } হবে।

# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Caps Lock কিছুই করে না।

# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Caps Lock এখন { $key }।

# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = আরেকটি Ctrl

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace

# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = কিবোর্ড বিন্যাসের তালিকা নেই।

# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = কিবোর্ড

# Heading of the line in that card.
settings-keyboard-no-list-heading = কিবোর্ড বিন্যাসের তালিকা পাওয়া যাচ্ছে না

# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = ইনস্টল করতে এটি চালান: sudo apt install xkb-data

# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
        [one] একটি কী বা বোতাম বদলানো হয়েছে।
       *[other] { $n }টি কী ও বোতাম বদলানো হয়েছে।
    }

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = বিন্যাস

# Heading of the layout line, and the name of its list.
settings-keyboard-layout = বিন্যাস

# Heading of the variant line, and the name of its list.
settings-keyboard-variant = ধরন

# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = সাধারণ

# First choice in the list of second layouts: no second layout.
settings-keyboard-none = কিছু নয়

# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = বদলে যান

# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = এখন ব্যবহার হচ্ছে

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Caps Lock

# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = আরেকটি Ctrl

# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape

# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace

# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = কিছুই না

# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Caps Lock কী

# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = রিংয়ের কিবোর্ড বোতাম
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = বারের কিবোর্ড বোতাম

# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = অন্যান্য কী

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = কোনো প্রোগ্রাম এটি বদলাতে পারে না।

# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = বদলাতে কী বা মাউসের বোতামটি চাপুন।

# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = কোনো কী চাপা হয়নি, তাই কিছু যোগ হয়নি।

# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = বদলে যে কী ব্যবহার করবেন তা লিখুন, যেমন Escape বা Ctrl+C, অথবা Nothing লিখুন।

# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle বুঝতে পারেনি সেটি কোন কী। বদলে তালিকা থেকে কীটি বেছে নিন।

# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = সব কিবোর্ড ও মাউস

# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = নিচের একটি বদল এটিকে ছাপিয়ে যায়

# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = এই ডিভাইসে { $key } বদলান

# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = { $key } বদলে হবে

# Name of the bin button that takes a change away.
settings-keyboard-take-away = বদল সরান

# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = { $n } নম্বর লাইন উপেক্ষা করা হয়েছে: { $why }

# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = বদলানো কী পড়া যায়নি

# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = Trindle বদলগুলো পড়তে না পারা পর্যন্ত কী স্বাভাবিকভাবে কাজ করে। { $why }

# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = কী বা বোতাম

# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = একটি কী বা বোতাম চাপুন

# Heading of the line for changing a key or button.
settings-keyboard-keys-add = একটি কী বদলান

# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = { $key } আগেই বদলানো হয়েছে।

# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = কী ও বোতাম

# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = যেকোনো কী বা মাউসের বোতাম অন্য কিছু করতে পারে। সেটি অন্য একটি কী বা বোতাম হতে পারে, বা একসঙ্গে চাপা কী যেমন Ctrl+C, বা পরপর চাপা কয়েকটি কী যেমন H, I। এটি কিছুই না করতে পারে, অথবা ছুঁলে এক কাজ আর চেপে ধরলে আরেক কাজ করতে পারে, যেমন ছুঁলে Escape, চেপে ধরলে Ctrl। এটি লগইন পর্দা থেকে শুরু করে সর্বত্র কাজ করে। Ctrl, Alt ও একটি F কী সবসময় টেক্সট কনসোল খোলে, আর সেখানে trindle-settings --keys default লিখলে প্রতিটি কী আগের মতো হয়ে যায়।

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = Ctrl ও Caps Lock অদলবদল করুন

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Caps Lock: ছুঁলে Escape, চেপে ধরলে Ctrl

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = Escape ও Caps Lock অদলবদল করুন

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = Alt ও Super অদলবদল করুন, যেমন Mac কিবোর্ডে

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = মাউসের পাশের বোতাম কপি ও পেস্ট করে

# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
# SAFETY: needs a human review before it ships
settings-keyboard-made-switch = { $name }-কে বিশ্বাস করুন

# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = এখনও কিছু নেই

# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = প্রোগ্রামের বানানো ডিভাইস

# Words behind the i of that card.
settings-keyboard-made-about = কী বদলানোর টুল ও গেম লঞ্চার নিজেদের কিবোর্ড বা মাউস বানাতে পারে। এদের কী ও ক্লিক টাইপ করতে ও খেলতে পারে, কিন্তু বন্ধ করা বা অনুমতি দেওয়ার মতো সুরক্ষিত বোতাম চাপতে পারে না, বা কম্পিউটারের সামনের মানুষের জন্য রাখা প্রশ্নের উত্তর দিতে পারে না। কোনোটিকে সুরক্ষিত বোতামও চাপতে দিতে সেটি চালু করুন। যে প্রশ্নে পাসওয়ার্ড বা ফোনের সম্মতি চাওয়া হয়, তা এখনও শুধু কম্পিউটারের নিজের কিবোর্ড, মাউস বা টাচপ্যাড থেকেই নেয়, তারযুক্ত বা Bluetooth।

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = কন্ট্রোলার { $vendor }:{ $product }

# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $title }-এ { $name }

# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = { $title }-এর কাজ

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = A ও B অদলবদল করুন

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = X ও Y অদলবদল করুন

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = ডান স্টিক উল্টে দিন

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = প্লাগইনের শর্টকাট

# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } ব্যবহার হয় না: { $why }

# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = { $label }-এর কী

# Title of the mouse card.
settings-keyboard-mouse-title = মাউস

# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = পয়েন্টারের গতি

# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = স্ক্রলের গতি

# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = স্বাভাবিক স্ক্রল

# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = বাঁহাতি

# Heading and switch name for the clicking helper.
settings-keyboard-clicker = ক্লিক সহায়ক

# Title of the touchpad card.
settings-keyboard-touchpad-title = টাচপ্যাড

# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = ট্যাপ করে ক্লিক
settings-keyboard-tap-drag = ট্যাপের পরে টেনে আনা

# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = টাইপের সময় বন্ধ

# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = ধীর

# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = সাধারণ

# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = দ্রুত

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = USB পোর্ট

# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle বদলটি ফিরিয়ে নিতেও পারেনি: { $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = বিয়োগ চিহ্ন
settings-keyboard-key-equals = সমান চিহ্ন
settings-keyboard-key-backspace = Backspace
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = বাম বন্ধনী
settings-keyboard-key-right-bracket = ডান বন্ধনী
settings-keyboard-key-enter = Enter
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = সেমিকোলন
settings-keyboard-key-apostrophe = ঊর্ধ্বকমা
settings-keyboard-key-grave = গ্রেভ
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = ব্যাকস্ল্যাশ
settings-keyboard-key-comma = কমা
settings-keyboard-key-full-stop = দাঁড়ি
settings-keyboard-key-slash = স্ল্যাশ
settings-keyboard-key-right-shift = ডান Shift
settings-keyboard-key-keypad-star = কিপ্যাড তারা
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = স্পেস
settings-keyboard-key-caps-lock = Caps Lock
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Scroll Lock
settings-keyboard-key-keypad-minus = কিপ্যাড বিয়োগ
settings-keyboard-key-keypad-plus = কিপ্যাড যোগ
settings-keyboard-key-keypad-full-stop = কিপ্যাড দাঁড়ি
settings-keyboard-key-extra-backslash = অতিরিক্ত ব্যাকস্ল্যাশ
settings-keyboard-key-keypad-enter = কিপ্যাড Enter
settings-keyboard-key-right-ctrl = ডান Ctrl
settings-keyboard-key-keypad-slash = কিপ্যাড স্ল্যাশ
settings-keyboard-key-print-screen = Print Screen
settings-keyboard-key-right-alt = ডান Alt
settings-keyboard-key-home = Home
settings-keyboard-key-up = ওপরের তীর
settings-keyboard-key-page-up = Page Up
settings-keyboard-key-left = বাম তীর
settings-keyboard-key-right = ডান তীর
settings-keyboard-key-end = End
settings-keyboard-key-down = নিচের তীর
settings-keyboard-key-page-down = Page Down
settings-keyboard-key-insert = Insert
settings-keyboard-key-delete = Delete
settings-keyboard-key-mute = নিঃশব্দ
settings-keyboard-key-volume-down = ভলিউম কমান
settings-keyboard-key-volume-up = ভলিউম বাড়ান
settings-keyboard-key-power = পাওয়ার
settings-keyboard-key-keypad-equals = কিপ্যাড সমান
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = ডান Super
settings-keyboard-key-menu = মেনু
settings-keyboard-key-stop = থামান
settings-keyboard-key-undo = আগের অবস্থায় ফেরান
settings-keyboard-key-copy = কপি
settings-keyboard-key-paste = পেস্ট
settings-keyboard-key-find = খুঁজুন
settings-keyboard-key-cut = কাট
settings-keyboard-key-help = সাহায্য
settings-keyboard-key-calculator = ক্যালকুলেটর
settings-keyboard-key-sleep = ঘুম
settings-keyboard-key-mail = মেইল
settings-keyboard-key-back = পেছনে
settings-keyboard-key-forward = সামনে
settings-keyboard-key-next-track = পরের ট্র্যাক
settings-keyboard-key-play-pause = চালান বা থামান
settings-keyboard-key-previous-track = আগের ট্র্যাক
settings-keyboard-key-stop-playing = বাজানো বন্ধ
settings-keyboard-key-home-page = হোম পেজ
settings-keyboard-key-brightness-down = উজ্জ্বলতা কমান
settings-keyboard-key-brightness-up = উজ্জ্বলতা বাড়ান
settings-keyboard-key-left-click = বাম ক্লিক
settings-keyboard-key-right-click = ডান ক্লিক
settings-keyboard-key-middle-click = মাঝের ক্লিক
settings-keyboard-key-back-button = পেছনের বোতাম
settings-keyboard-key-forward-button = সামনের বোতাম
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = কিপ্যাড { $digit }
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = বোতাম { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = কী { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = ছুঁলে { $tap }, চেপে ধরলে { $hold }
# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = স্ক্রিনশট, রিপোর্ট ও শর্টকাট

# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = স্ক্রিনশট নিন

# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = শর্টকাট দেখান

# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = এখনই স্ক্রিনশট নিন

# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = এখনই তালিকা দেখান

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = ডেস্কটপ আবার চালু করুন

# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = রিং ও সহায়ক অংশ আবার চালু করুন
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = বার ও সহায়ক অংশ আবার চালু করুন

# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = সবকিছু আবার চালু করুন

# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = { $label }-এর কী

# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = খোলা উইন্ডো রেখে এখনই আবার চালু করুন

# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = আগে জিজ্ঞেস করে, তারপর সবকিছু আবার চালু করুন

# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = আবার চালু হয়েছে

# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = { $keys } অন্য একটি শর্টকাট আগেই ব্যবহার করছে।

# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = সংরক্ষণ করা যায়নি। { $why }

# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = সমস্যা জানান বা মতামত দিন

# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = এখনই সমস্যা জানান বা মতামত দিন

# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = বদলানো কী পড়া যায়নি, তাই বদলটি সংরক্ষণ করা যায়নি। কিছুই বদলায়নি।
