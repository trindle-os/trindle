# machine translated (Bengali), not yet reviewed by a person.

# Name of the About page in the Settings side bar and its title.
settings-about-title = কম্পিউটার সম্পর্কে

# Words the Settings search matches the About page by, in lower case.
settings-about-keywords = কম্পিউটারের নাম নেটওয়ার্কের নাম পরিচিতি সিস্টেম সংস্করণ মেমরি প্রসেসর ডিস্ক গ্রাফিক্স পর্দা মডেল কার্নেল চলমান প্রোগ্রাম ব্যস্ত টাস্ক ম্যানেজার ড্রাইভ জায়গা hostname computer name network name about system version debian trindle memory ram processor cpu disk graphics screen model kernel rolling release activity running programs busy task manager system monitor disks drives usb space

# What is shown when a fact about the computer cannot be found.
settings-about-unknown = অজানা

# The processor line; model is its name and cores how many threads it runs at once.
settings-about-processor =
    { $cores ->
        [one] { $model }, { $cores }টি থ্রেড
       *[other] { $model }, { $cores }টি থ্রেড
    }

# The graphics line for an Intel graphics chip.
settings-about-gpu-intel = Intel গ্রাফিক্স

# The graphics line for an AMD graphics chip.
settings-about-gpu-amd = AMD গ্রাফিক্স

# The graphics line for an NVIDIA graphics chip.
settings-about-gpu-nvidia = NVIDIA গ্রাফিক্স

# The graphics line inside a virtual machine.
settings-about-gpu-virtual = ভার্চুয়াল মেশিনের গ্রাফিক্স

# The graphics line for a graphics chip of a kind Trindle does not name.
settings-about-gpu-other = অন্যান্য গ্রাফিক্স

# One screen in use: its size in pixels and how many times a second it redraws.
settings-about-screen = { $width } × { $height }, { $hz } Hz

# Figure on the memory tile: how much memory is in use now; amount is like 5.0 GB.
settings-about-in-use = { $amount } ব্যবহৃত

# Figure on the disk tile: how much disk is free; amount is like 290 GB.
settings-about-free = { $amount } ফাঁকা

# Words under the figure on the memory and disk tiles: the whole size; amount is like 16 GB.
settings-about-of = মোট { $amount }

# The sentence at the top of About; version is Trindle's version and on is how long the computer has been on, like "3 hours".
settings-about-said = Trindle { $version }। চালু আছে { $on } ধরে।

# The same sentence at the top of About when the disk is nearly full.
settings-about-said-full = Trindle { $version }। চালু আছে { $on } ধরে। ডিস্ক প্রায় ভরে গেছে।

# How long a start took, under a minute, in the list of starts; n is like 9.8.
settings-about-boot-seconds = { $n } সেকেন্ড

# How long a start took, a minute or more, in the list of starts; n is like 1:05.2.
settings-about-boot-minutes = { $n } মিনিট

# How long the computer has been switched on, under an hour.
settings-about-up-minutes =
    { $n ->
        [one] { $n } মিনিট
       *[other] { $n } মিনিট
    }

# How long the computer has been switched on, under two days.
settings-about-up-hours =
    { $n ->
        [one] { $n } ঘণ্টা
       *[other] { $n } ঘণ্টা
    }

# How long the computer has been switched on, two days or more.
settings-about-up-days =
    { $n ->
        [one] { $n } দিন
       *[other] { $n } দিন
    }

# Red words under the computer name box when the name is not allowed.
settings-about-name-bad = শুধু অক্ষর, সংখ্যা ও হাইফেন ব্যবহার করুন। হাইফেন দিয়ে শুরু বা শেষ করবেন না।

# Words under the computer name box while the password window is open.
settings-about-name-waiting = পাসওয়ার্ডের অপেক্ষায়…

# Red words under the computer name box when renaming failed.
settings-about-name-failed = কম্পিউটারের নাম বদলানো যায়নি।

# Words under the computer name box after renaming worked.
settings-about-name-done = খোলা প্রোগ্রামগুলো পরের লগ ইনের পর নতুন নাম ব্যবহার করে।

# Placeholder and spoken name of the typing box for the computer's name.
settings-about-name-entry = কম্পিউটারের নাম

# Tip of the save button beside the computer name box.
settings-about-rename = কম্পিউটারের নাম বদলান

# Bold line of the computer name setting.
settings-about-name = কম্পিউটারের নাম

# Heading of the card with the computer's name.
settings-about-name-group = নাম

# Heading of the card about the computer's hardware.
settings-about-hardware = কম্পিউটার

# Heading of the card about the software.
settings-about-software = সফটওয়্যার

# Bold line naming Trindle's compositor.
settings-about-sw-compositor = Trindle-এর নিজস্ব কম্পোজিটর

# Bold line saying how many apps are installed; n is the count.
settings-about-sw-apps =
    { $n ->
        [one] { $n }টি অ্যাপ
       *[other] { $n }টি অ্যাপ
    }

# Heading of the card with the ways to Activity and Drives.
settings-about-more = আরও বিস্তারিত

# Bold line of the setting that opens Activity.
settings-about-activity = চলমান প্রোগ্রাম

# Tip of the arrow that opens the Activity program.
settings-about-activity-name = কাজকর্ম

# Bold line of the setting that opens Drives.
settings-about-drives = ড্রাইভ ও জায়গা

# Tip of the arrow that opens the Drives program.
settings-about-drives-name = ড্রাইভ

# Red words under the start-up times line when the file could not be saved.
settings-about-times-failed = Trindle চালু হওয়ার সময়গুলো ডাউনলোডসে সংরক্ষণ করতে পারেনি।

# First line of the saved start-up times file: the two columns, separated by a comma.
settings-about-times-heading = তারিখ ও সময়,সেকেন্ড

# File name of the saved start-up times, in Downloads.
settings-about-times-file = Trindle চালু হওয়ার সময়.csv

# Words under the start-up times line after the file was saved; file is the file's name.
settings-about-times-saved = ডাউনলোডসে, { $file } নামে

# Label of the word button that saves every start-up time.
settings-about-times-save = সংরক্ষণ করুন

# Spoken name of the Save button for the start-up times.
settings-about-times-save-spoken = চালু হওয়ার সব সময় ডাউনলোডসে সংরক্ষণ করুন

# Bold line of the setting that saves the start-up times.
settings-about-times-keep = প্রতিবার চালু হওয়ার সময় সংরক্ষণ করুন

# Heading of the card with the last ten start-up times.
settings-about-times = শেষ দশবার চালু হওয়া

# Heading of the memory tile.
settings-about-memory = মেমরি

# Heading of the disk tile.
settings-about-disk = ডিস্ক

# Heading of the card on About that holds the switch and the optional names for problem reports.
settings-about-reports = সমস্যার রিপোর্ট

# Switch: whether Trindle asks about problems and about sharing reports. Name of the switch for the screen reader too.
settings-about-reports-offer = রিপোর্ট পাঠানোর প্রস্তাব

# Box for the optional Buildmorphic username, also its name for the screen reader. Buildmorphic is a name.
settings-about-reports-name = Buildmorphic ব্যবহারকারীর নাম

# Box for the optional GitHub name, also its name for the screen reader. GitHub is a name.
settings-about-reports-github = GitHub নাম

# Name of the round button that opens the Buildmorphic community website, and of its line.
settings-about-reports-community = কমিউনিটি

# Said under the switch when it is turned off and reports that were waiting to be sent were deleted; n is how many.
settings-about-reports-deleted =
    { $n ->
        [one] বন্ধ। অপেক্ষায় থাকা { $n }টি রিপোর্ট মুছে ফেলা হয়েছে।
       *[other] বন্ধ। অপেক্ষায় থাকা { $n }টি রিপোর্ট মুছে ফেলা হয়েছে।
    }

# Said in red under the switch when it is turned off but some waiting reports could not be deleted; n is how many.
settings-about-reports-kept =
    { $n ->
        [one] বন্ধ, কিন্তু অপেক্ষায় থাকা { $n }টি রিপোর্ট মোছা যায়নি।
       *[other] বন্ধ, কিন্তু অপেক্ষায় থাকা { $n }টি রিপোর্ট মোছা যায়নি।
    }

# Heading of the card with the switch for looking for updates.
settings-about-updates = হালনাগাদ

# Bold line of the switch for looking for updates by itself; also the switch's name for a screen reader.
settings-about-updates-by-itself = হালনাগাদ খুঁজুন

# Words under the Check for updates switch while the password window is open.
settings-about-updates-waiting = পাসওয়ার্ডের অপেক্ষায়…

# Bold line of the switch for Debian's security fixes; also the switch's name for a screen reader.
settings-about-security = নিরাপত্তা হালনাগাদ

# Warning line under the Security updates switch when it is off.
settings-about-security-off = নিরাপত্তা সংশোধন আর নিজে থেকে বসে না।

# Said in red under the switch when it is turned off but the Reporting add-on could not delete the reports it keeps; the reason follows.
settings-about-reports-addon-kept = বন্ধ, কিন্তু Reporting অ্যাড-অনের অপেক্ষায় থাকা রিপোর্ট মোছা হয়নি।
