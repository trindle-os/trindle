# machine translated (Bengali), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = { $name } ইনস্টল করুন

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = স্বাগতম

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = ডিস্ক

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = গোপনীয়তা

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = পাসওয়ার্ড

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = অ্যাকাউন্ট

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = প্রস্তুত

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = ইনস্টল হচ্ছে

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = সম্পন্ন

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = প্রস্তুতি চলছে

# Red line at the foot when the installer's helper could not be started.
installer-no-start = ইনস্টলার চালু করা যায়নি: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = পরিকল্পনাটি পড়া যায়নি।

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = পরিকল্পনাটি পড়া যায়নি: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = ইনস্টল থেমে গেছে। আর কিছু লেখা হয়নি।

# Name of the round button at the foot that goes back a page.
installer-back = পেছনে

# Name of the main button at the foot that goes to the next page.
installer-next = পরেরটি

# Name of the main button at the foot of the Ready page that starts the install.
# SAFETY: needs a human review before it ships
installer-install = ইনস্টল করুন

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = এখনই পুনরায় চালু করুন

# Beside the keyboard test box on the first page.
installer-try-keyboard = কিবোর্ড পরীক্ষা করুন

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = কিবোর্ড পরীক্ষা করতে লিখুন

# Note beside Install after one press, when the second press writes beside another system.
# SAFETY: needs a human review before it ships
installer-arm = ইনস্টল করতে আবার ক্লিক করুন

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = মুছে ইনস্টল করতে আবার ক্লিক করুন

# Note beside Next on the first page while no language is chosen.
installer-missing-language = ভাষা বেছে নিন
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Trindle-এর ভাষা বেছে নিন

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = একটি কিবোর্ড বেছে নিন

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = সময় অঞ্চল ঠিক করুন

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = একটি ডিস্ক বাছুন

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = ড্রাইভগুলো আবার পড়া হচ্ছে

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = একই ডিস্ক পাসওয়ার্ড দুইবার লিখুন

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = একটি লগইন নাম লিখুন

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = কম্পিউটারের একটি নাম লিখুন

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = পাসওয়ার্ড দুইবার লিখুন

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = রিং বা বার বাছুন

installer-flatpak-no-browser = কোনো ওয়েব ব্রাউজার ইনস্টল হবে না

# Title of the first page.
installer-welcome-title = { $name }-এ স্বাগতম

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = ভাষা
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Trindle-এর ভাষা

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = কিবোর্ড

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = সময়

# Under a card's head while nothing has been chosen in its list.
installer-select = বেছে নিন

# Title of the disk page.
installer-disks-title = { $name }-এর জন্য ডিস্ক

# Sentence under the title of the disk page.
installer-disks-help = বাছাই করা ডিস্কের সবকিছু বদলে যায়, যদি না যা আছে তার পাশে ইনস্টল করা বাছা হয়।

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle যথেষ্ট বড় কোনো ডিস্ক পায়নি। এর ২০ GB দরকার।

# Name and words of the choice to erase a whole disk.
installer-disks-whole = পুরো ডিস্ক মুছে ফেলুন

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = { $what }-এর সঙ্গে ডিস্ক ভাগ করুন

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = এখন যা আছে তার জন্য { $kept } থাকছে, Trindle-এর জন্য { $mine }

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = ফাঁকা জায়গা

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } এবং { $last }

# Under a disk's name: what is on it.
installer-disk-has = এতে { $list } আছে

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = এতে { $list } আছে, এনক্রিপ্ট করা

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = এতে একটি এনক্রিপ্ট করা সিস্টেম আছে

# Under a disk's name: there is nothing on it.
installer-disk-empty = ফাঁকা

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = এতে ফাইল আছে, কিন্তু Trindle চেনে এমন কোনো সিস্টেম নেই

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = সোয়াপ ফাইল, { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = সোয়াপ ফাইল বানান

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Flatpak ইনস্টল করুন

# The two answers to that card's question.
installer-flatpak-yes = হ্যাঁ
installer-flatpak-no = না

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Secure Boot চালু আছে, তাই হাইবারনেট করা যায় না, কিন্তু মেমরি কমে গেলে সোয়াপ ফাইল তবুও কাজে লাগে। ডিস্কে প্রচুর জায়গা থাকলেই এটি বানানো হয়।

# Title of the page about encrypting the disk.
installer-privacy-title = ডিস্ক এনক্রিপশন

# Head of the card with the three choices.
installer-privacy-locked = ডিস্কের তালা

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = এনক্রিপ্ট করবেন না

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = এনক্রিপ্ট করুন, চালুর সময় পাসওয়ার্ড চান

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = এনক্রিপ্ট করুন, TPM চিপ দিয়ে খুলুন

# Head of the card about the TPM chip.
installer-privacy-about = TPM চিপ

# In the card about the chip, on a computer that has one.
installer-privacy-chip = কম্পিউটারে একটি TPM চিপ আছে। ইনস্টলের পরে প্রথমবার চালু হলে চিপ সাজানোর সময় একবার পাসওয়ার্ড চাওয়া হয়। এরপর চিপই ডিস্ক খোলে। পাসওয়ার্ড রেখে দিন। চিপ বদলালে বা ডিস্ক অন্য কম্পিউটারে নিলে এটি লাগবে।

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = কম্পিউটারে Trindle ব্যবহার করতে পারে এমন কোনো TPM চিপ নেই, তাই প্রতিবার চালুর সময় পাসওয়ার্ড চাওয়া হয়।

# Title of the disk password page.
installer-disk-title = ডিস্কের পাসওয়ার্ড

# Head of the card with the disk password boxes, and the name of the first box.
# SAFETY: needs a human review before it ships
installer-disk-password = ডিস্কের পাসওয়ার্ড

# Name of the round button that makes up a passphrase.
installer-disk-suggest = পাসফ্রেজ প্রস্তাব করুন

# Label and name of the second box of a password, where it is typed again.
installer-same-again = পাসওয়ার্ড আবার লিখুন

# Red line under the password boxes when the two do not match.
# SAFETY: needs a human review before it ships
installer-mismatch = দুটি পাসওয়ার্ড মেলেনি।

# Head of the card that tells the person to write the password down.
installer-disk-write-down = কাগজে লেখা কপি

# Words in that card.
installer-disk-write-down-text = পাসওয়ার্ডটি কাগজে লিখে কম্পিউটার থেকে দূরে কোনো নিরাপদ জায়গায় রাখুন। এটি ছাড়া কেউ কখনও ডিস্ক খুলতে পারবে না। ফেরার কোনো পথ নেই। চারটি সাধারণ শব্দের পাসফ্রেজ লেখা সহজ ও আন্দাজ করা কঠিন।

# Title of the account page.
installer-you-title = ব্যবহারকারীর অ্যাকাউন্ট

# Head of the card with the name boxes.
installer-account = নাম

# Label and name of the box for the person's name.
installer-your-name = পুরো নাম

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = রহিম উদ্দিন
installer-user-name-example = rahim
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = লগইন নাম

# Label and name of the box for the computer's name.
installer-host-name = কম্পিউটারের নাম

# Head of the card with the password boxes.
installer-your-password = পাসওয়ার্ড

# Label and name of the first password box.
# SAFETY: needs a human review before it ships
installer-password = পাসওয়ার্ড

# Label of the strength meter and the name a screen reader gives it.
installer-strength = পাসওয়ার্ডের শক্তি

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = একটি লগইন নাম লিখুন।

# Red line under the account boxes: a name is too long.
installer-name-too-long = নামটি খুব লম্বা।

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = a-z অক্ষর দিয়ে শুরু করুন।

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = শুধু a-z, 0-9, - ও _ ব্যবহার করুন।

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = এই নামটি সিস্টেম আগেই ব্যবহার করছে।

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = কম্পিউটারের একটি নাম দিন।

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = শুধু অক্ষর, অঙ্ক ও - ব্যবহার করুন।

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = সঙ্গে সঙ্গে আন্দাজ হয়ে যায়।

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] প্রায় { $n } মিনিটে আন্দাজ হয়ে যায়।
       *[other] প্রায় { $n } মিনিটে আন্দাজ হয়ে যায়।
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] প্রায় { $n } ঘণ্টায় আন্দাজ হয়ে যায়।
       *[other] প্রায় { $n } ঘণ্টায় আন্দাজ হয়ে যায়।
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] প্রায় { $n } দিনে আন্দাজ হয়ে যায়।
       *[other] প্রায় { $n } দিনে আন্দাজ হয়ে যায়।
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] আন্দাজ করতে প্রায় { $n } বছর লাগবে।
       *[other] আন্দাজ করতে প্রায় { $n } বছর লাগবে।
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = আন্দাজ করতে গোটা লিখিত ইতিহাসের চেয়েও বেশি সময় লাগবে।

# Title of the Ready page.
installer-ready-title = ইনস্টলের জন্য প্রস্তুত

# Head of the card about security updates.
installer-ready-security = নিরাপত্তা আপডেট

# In the card about security updates.
installer-ready-security-text = { $name } প্রতিদিন Debian-এর নিরাপত্তা সংশোধন ইনস্টল করে। সেটিংসে "কম্পিউটার সম্পর্কে" অংশে বন্ধ করুন।
installer-ready-notice = GNU GPL সংস্করণ ৩-এর অধীনে বিনামূল্যের ওপেন সোর্স সফটওয়্যার, কোনো ওয়ারেন্টি ছাড়া।

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = { $disk }-এর সবকিছু বদলে যাবে।

# Sentence under the title when the install goes beside what is there.
# SAFETY: needs a human review before it ships
installer-ready-kept = { $part }-এর সবকিছু থাকবে, তবে আগে ব্যাকআপ নিন। ছোট করার সময় বিদ্যুৎ চলে গেলে ফাইল হারিয়ে যেতে পারে।

# Sentence under the title when no disk has been chosen.
installer-ready-none = কোনো ডিস্ক বাছা হয়নি

# Name of a row in the list: the whole disk will be used.
# SAFETY: needs a human review before it ships
installer-ready-whole = { $disk }-এর পুরোটা

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = এর সবকিছু { $name } দিয়ে বদলে যাবে।

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = { $part }-এর পাশে

# Words of that row.
installer-ready-beside-text = { $part } ছোট হয়ে { $size } হয়, এবং খালি হওয়া জায়গায় { $name } ইনস্টল হয়।

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = কোনো ডিস্ক নেই

# Words of that row.
installer-ready-no-disk-text = একটি ডিস্ক বেছে নিন।

# Name of a row in the list: the disk will not be encrypted.
# SAFETY: needs a human review before it ships
installer-ready-plain = এনক্রিপ্ট করা নয়

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-plain-text = যে কেউ ডিস্ক খুলে নিলে তা পড়তে পারবে।

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = এনক্রিপ্ট করা

# Words of that row when a password is typed at each start.
installer-ready-locked-password = প্রতিবার চালুর সময় পাসওয়ার্ড লিখতে হয়।

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = পাসওয়ার্ড একবার লিখতে হয়, তারপর TPM চিপ ডিস্ক খোলে।

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = সাথে { $gb } GB-এর একটি সোয়াপ ফাইল।

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = Trindle ব্যবহার করতে পারে এমন TPM চিপ লাগবে।

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = কম্পিউটারে TPM চিপ আছে, যা এনক্রিপ্ট করা ডিস্ক খুলতে পারে।

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = কম্পিউটারে Trindle ব্যবহার করতে পারে এমন TPM চিপ নেই।

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle { $trindle } ভাষায়, { $keyboard } কিবোর্ড, { $zone } সময়।

# Title of the page shown while the install runs.
installer-installing-title = { $name } ইনস্টল হচ্ছে

# Head of the card that holds the short tour.
installer-tour = একটি ছোট ভ্রমণ

# Title of the last page.
installer-done-title = { $name } ইনস্টল হয়েছে

# Head of the card that repeats the warning about the disk password.
installer-done-keep = ডিস্কের পাসওয়ার্ড

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = ডিস্ক এনক্রিপ্ট করা। প্রথমবার চালু হলে চিপ সাজানোর সময় একবার ডিস্কের পাসওয়ার্ড চাওয়া হয়, তারপর ডিস্ক নিজেই খোলে। পাসওয়ার্ডটি কাগজে লিখে কম্পিউটার থেকে দূরে কোনো নিরাপদ জায়গায় রাখুন। এটি ছাড়া কেউ কখনও ডিস্ক খুলতে পারবে না।

# In that card when the password is typed at each start.
installer-keep-password = ডিস্ক এনক্রিপ্ট করা। এখনও না করা হলে ডিস্কের পাসওয়ার্ড কাগজে লিখে কম্পিউটার থেকে দূরে কোনো নিরাপদ জায়গায় রাখুন। এটি ছাড়া কেউ কখনও ডিস্ক খুলতে পারবে না।

# Title of the first slide.
installer-slide-ring = সবকিছু একটি বৃত্তে
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = সবকিছু একটি মেনুতে

# Words of the first slide.
installer-slide-ring-text = রিং খুলতে পয়েন্টার পর্দার কিনারায় নিয়ে ক্লিক করুন। বাইরের দিকে প্রোগ্রাম, আর মাঝখানে সময় ও সুইচ থাকে।
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = মেনু খুলতে বারের বাঁ প্রান্তের বোতাম চাপুন, অথবা Super কী চাপুন। প্রোগ্রাম থাকে মেনুতে, সঙ্গে শব্দ ও উজ্জ্বলতার স্লাইডার এবং পাশের সুইচ।

# Title of the second slide.
installer-slide-snapshots = খারাপ আপডেট ফিরিয়ে নিন

# Words of the second slide.
installer-slide-snapshots-text = প্রতিটি সফটওয়্যার বদলের আগে ও পরে Trindle সিস্টেমের একটি স্ন্যাপশট নেয়। সেটিংস থেকে সিস্টেমকে যেকোনো একটিতে ফিরিয়ে দিন, বা কম্পিউটার চালু না হলে বুট মেনু থেকে।

# Title of the third slide.
installer-slide-apps = পথ থেকে সরে থাকা অ্যাপ

# Words of the third slide.
installer-slide-apps-text = Flathub-এর অ্যাপ, Debian-এর নিজস্ব অ্যাপ, AppImage ও সফটওয়্যারের উৎস সব এক জায়গায়, সঙ্গে ব্যাকআপ, যা অন্য কম্পিউটারে নিয়ে যাওয়া যায়।

# Title of the fourth slide.
installer-slide-yours = নিজের মতো করে নিন

# Words of the fourth slide.
installer-slide-yours-text = হালকা বা গাঢ় বেছে নিন, শব্দ বাছুন, আর কপি করা জিনিস মনে রাখে এমন ক্লিপবোর্ড ব্যবহার করুন।

# Title of the fifth slide.
installer-slide-small = ছোট ও শান্ত

# Words of the fifth slide.
installer-slide-small-text = ডেস্কটপ কম মেমরি নেয় এবং কয়েক সেকেন্ডে চালু হয়, তাই পুরনো ল্যাপটপ আবার নতুনের মতো লাগে।

# Title of the tour slide about the ring.
installer-tour-ring = রিংই পুরো ডেস্কটপ

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = পর্দার কিনারায় ক্লিক করলে রিং খোলে

# Note on the ring picture, at the time.
installer-tour-ring-time = সময় ও তারিখ মাঝখানে থাকে

# Note on the ring picture, at the programs.
installer-tour-ring-programs = প্রোগ্রাম বাইরের দিকে থাকে

# Note on the ring picture, at the switches.
installer-tour-ring-switches = শব্দ, পর্দা, সব অ্যাপ, জাগিয়ে রাখা ও বন্ধ করার সুইচ

# Title of the tour slide about Settings.
installer-tour-settings = সেটিংস, সহজ কথায়

# Note on the Settings picture, at Network.
installer-tour-settings-network = নেটওয়ার্কে গিয়ে Wi-Fi-তে যুক্ত হন

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = হালকা বা গাঢ়, যখন খুশি

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = কুড়িটি রং, অথবা অন্য একটি লিখুন

# Title of the tour slide about Apps.
installer-tour-apps = অ্যাপ, বাকি সবকিছুর জন্য

# Note on the Apps picture, at the list.
installer-tour-apps-many = Flathub ও Debian থেকে হাজার হাজার বিনামূল্যের প্রোগ্রাম

# Note on the Apps picture, at updates.
installer-tour-apps-updates = সবকিছুর আপডেট, Trindle নিজেও

# Title of the tour slide about voice control.
installer-tour-voice = কম্পিউটারের সঙ্গে কথা বলুন

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = ভয়েস নিয়ন্ত্রণ আছে সেটিংসে, তারপর রিংয়ে
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = ভয়েস নিয়ন্ত্রণ আছে সেটিংসে, তারপর বারে

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = একবার “ভয়েস নিয়ন্ত্রণ যোগ করুন” চাপুন। ডাউনলোড প্রায় ১৫০ MB এবং কয়েক মিনিট লাগে

# Note on the voice picture, about what to say.
installer-tour-voice-say = তারপর রিংয়ের মাঝখানে চাপ দিয়ে কোনো অ্যাপের নাম, “জোরে”, বা “Wi-Fi সেটিংস” বলুন
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = তারপর মেনু বোতাম চেপে ধরে কোনো অ্যাপের নাম, “জোরে”, বা “Wi-Fi সেটিংস” বলুন

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = কথা কম্পিউটারেই বোঝা হয়, আর কখনও অন্য কোথাও পাঠানো হয় না

# Title of the tour slide about snapshots.
installer-tour-snapshots = পরিবর্তনের আগের অবস্থায় ফিরে যান

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = প্রতিটি আপডেটের আগে Trindle একটি স্ন্যাপশট নেয়

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = কিছু ভেঙে গেলে বুট মেনু থেকে আগের অবস্থায় ফিরুন

# Name of the picture of the ring, and the head of its card.
installer-live-caption = রিং, যার মধ্যে সবকিছু আছে
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = বার, তার মেনুসহ

# Head of the card with the three first things to do.
installer-live-begin = শুরু করা

# Name of the first thing to do.
installer-live-open = রিং খুলুন
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = মেনু খুলুন

# Name of the second thing to do.
installer-live-speak = কণ্ঠ দিয়ে নিয়ন্ত্রণ করুন

# Name of the third thing to do.
installer-live-tab = সব রিংয়ের মধ্যে
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = সব মেনুতে

# The choice of the dark look.
installer-live-dark = গাঢ়

# The choice of the light look.
installer-live-light = হালকা

# Name the screen reader gives to the choice between dark and light.
installer-live-look = হালকা বা গাঢ়

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = আগে একটু ঘুরে দেখুন

# Name of the main button that opens the installer.
installer-live-install = { $name } ইনস্টল করুন

# Foot of the install page while room is made on the disk.
installer-step-room = ডিস্ক পার্টিশন করা হচ্ছে

# Foot of the install page while the disk is prepared.
installer-step-prepare = ডিস্ক তৈরি করা হচ্ছে

# Foot of the install page while a place is made beside another system.
installer-step-place = Trindle-এর জন্য পার্টিশন তৈরি হচ্ছে

# Foot of the install page while the disk is looked at.
installer-step-check = ডিস্কে আগে থেকে কী আছে দেখা হচ্ছে

# Foot of the install page while another system is made smaller.
installer-step-smaller = অন্য সিস্টেম ছোট করা হচ্ছে

# Foot of the install page while the disk is encrypted.
installer-step-lock = ডিস্ক এনক্রিপ্ট হচ্ছে

# Foot of the install page while the TPM chip is set up.
installer-step-chip = TPM চিপ সাজানো হচ্ছে

# Foot of the install page while the system is copied.
installer-step-copy = Trindle ডিস্কে কপি করা হচ্ছে

# Foot of the install page while settings are written.
installer-step-settings = সেটিংস লেখা হচ্ছে

# Foot of the install page while the person's account is made.
installer-step-account = অ্যাকাউন্ট বানানো হচ্ছে

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = শুধু USB স্টিকে দরকারি ফাইল সরানো হচ্ছে

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Flatpak যোগ হচ্ছে

# Foot of the install page while the start-up files are made.
installer-step-startup = চালু হওয়ার ফাইল বানানো হচ্ছে

# Foot of the install page while the boot menu is set up.
installer-step-boot = বুট মেনু সাজানো হচ্ছে

# Foot of the install page while snapshots are set up.
installer-step-snapshots = স্ন্যাপশট সাজানো হচ্ছে

# Foot of the install page at the very end.
installer-step-finishing = শেষ করা হচ্ছে

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } চালু হয়নি: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } শেষ হয়নি। { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = { $path } লেখা যায়নি: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } একটি ডিস্ক নয়।

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } কোনো ডিস্ক নয়।

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = কোনো ডিস্ক বাছা হয়নি।

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = এই লগইন নাম Trindle ব্যবহার করতে পারে না।

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = এই কম্পিউটারের নাম Trindle ব্যবহার করতে পারে না।

# Red line at the foot: the language cannot be used.
installer-bad-language = এই ভাষা Trindle ব্যবহার করতে পারে না।

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = এই কিবোর্ড Trindle ব্যবহার করতে পারে না।

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = এই সময় অঞ্চল Trindle ব্যবহার করতে পারে না।

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = এই নামে এমন একটি অক্ষর আছে যা Trindle ব্যবহার করতে পারে না।

# Red line at the foot: a password has a line break in it.
# SAFETY: needs a human review before it ships
installer-bad-password = পাসওয়ার্ডে লাইন বিরতি থাকতে পারে না।

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = ইনস্টলারের দ্বিতীয় অংশ অবশ্যই root হিসেবে চলতে হবে।

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = ডিস্কে ভাগ করার মতো কোনো বুট পার্টিশন নেই, তাই এতে যা আছে তার পাশাপাশি Trindle ইনস্টল করা যায় না।

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle নতুন পার্টিশনটি খুঁজে পায়নি।

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = { $part }-এর আকার পড়া যায়নি।

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle { $fs } পার্টিশন ছোট করতে পারে না।

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle অজানা ধরনের একটি পার্টিশন ছোট করতে পারে না।

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = ডিস্ক এনক্রিপ্ট করতে একটি পাসওয়ার্ড লাগবে।
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = শুধু 4 থেকে 12 অঙ্কের পাসওয়ার্ড PIN হিসেবে পড়া হবে।

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = সিস্টেম কপি করা যায়নি: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = সিস্টেম কপি করা যায়নি। { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = সোয়াপ ফাইলের জন্য যথেষ্ট জায়গা নেই।

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = জায়গাটি সোয়াপ ফাইলের জন্য খুব ছোট।

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle ডিস্কে সোয়াপ ফাইল কোথায় আছে তা পড়তে পারেনি।

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle নতুন পার্টিশনগুলো শনাক্ত করতে পারেনি।

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = সময় অঞ্চল ঠিক করা যায়নি: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle বুট মেনু ইনস্টল করতে পারেনি।

# Name of that button after one press, when a second press goes ahead.
installer-sure = ইনস্টল নিশ্চিত করুন

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = কী খোলা আছে দেখুন, ক্লিপবোর্ড ব্যবহার করুন, আর একটি বোতামে ডেস্কটপ দেখুন

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } হলো সেই স্টিক যা থেকে Trindle চলছে।

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } ব্যবহার হচ্ছে। যা ব্যবহার করছে তা বন্ধ করুন, তারপর আবার বেছে নিন।

# Said beside how far the install has got, once it has started.
installer-started = ইনস্টল হচ্ছে

# The button that ends an install under way.
installer-halt = থামান

# Beside Stop after its first press.
installer-halt-sure = ইনস্টল থামাবেন? ডিস্কের পুরোনো সব কিছু ইতিমধ্যে চলে গেছে।

# While an install is being stopped.
installer-halting = থামানো হচ্ছে

# When Stop could not let go of the disk.
installer-halt-stuck = Trindle ডিস্কটি ছাড়তে পারেনি। আবার চেষ্টা করতে কম্পিউটার রিস্টার্ট করুন।

# The copy is done and the person is still answering.
installer-step-waiting = কপি হয়েছে। উত্তরের অপেক্ষায়।

installer-already-running = আরেকটি ইনস্টলার আগে থেকেই চলছে।

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle-এর কমপক্ষে ১ GB মেমরি লাগে, আর কম্পিউটারে তার চেয়ে কম আছে।

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = ডিস্ক এনক্রিপশনের জন্য UEFI দিয়ে চালু হওয়া দরকার, যা কম্পিউটারটি ব্যবহার করে না।

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = { $part }-এর Windows হাইবারনেট করা ছিল বা ফাস্ট স্টার্ট-আপ দিয়ে বন্ধ করা ছিল। এখন এটি ছোট করলে এর ফাইল হারিয়ে যেতে পারে। Windows চালু করে পুনরায় চালু করা বেছে নিন, তারপর আবার চেষ্টা করুন।

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle ইনস্টল হয়েছে, কিন্তু স্ন্যাপশট সেট আপ করতে পারেনি: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle ইনস্টল হয়েছে, কিন্তু বুট মেনুতে স্ন্যাপশট যোগ করতে পারেনি: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = সবকিছু সেট আপ হয়নি

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle পাসফ্রেজ বানাতে পারেনি। বদলে নিজে একটি লিখুন।

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } দেখানো ডিস্কটি নয়। আবার ডিস্ক বেছে নিন।

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = ফার্মওয়্যারটি ৩২-বিট, তাই Trindle-এর পুরো ডিস্কটি দরকার।

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } GPT পার্টিশন টেবিল ব্যবহার করে না, তাই এতে যা আছে তার পাশাপাশি Trindle ইনস্টল করা যায় না।

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = ডিস্কের বুট পার্টিশন ভাগ করার জন্য খুব ছোট, তাই এতে যা আছে তার পাশাপাশি Trindle ইনস্টল করা যায় না।

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle ইনস্টল হয়েছে, কিন্তু সোয়াপ ফাইল বানাতে পারেনি: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = সেট আপ করার পর Trindle { $dev } শনাক্ত করতে পারেনি।

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = { $disk }-এর সবকিছু বদলে যাবে ({ $holds })।

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } শেষ হওয়ার আগেই থেমে গেছে: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = TPM চিপ সাজানো যায়নি, তাই কম্পিউটার চালু হলে প্রতিবার ডিস্ক পাসওয়ার্ড চায়।

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle ইনস্টল হয়েছে, কিন্তু ডিস্ক পাসওয়ার্ডের পর্দায় আমেরিকান কিবোর্ড থাকতে পারে।

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle ইনস্টল হয়েছে, কিন্তু লগইন পর্দা চালু করা যায়নি: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle ইনস্টল হয়েছে, কিন্তু Flatpak যোগ করা যায়নি: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak যোগ হয়েছে, কিন্তু বন্ধ করলে এর অংশগুলো থেকে যাবে: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle ইনস্টল হয়েছে, কিন্তু এটি এখনো নিজের আপডেট নেবে না: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle ইনস্টল হয়েছে, কিন্তু হোম ফোল্ডারের দৈনিক স্ন্যাপশট বন্ধ। সেটিংস, স্ন্যাপশট-এ গিয়ে চালু করুন।

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle ইনস্টল হয়েছে, কিন্তু কম্পিউটারের চালু হওয়ার তালিকায় নিজেকে যোগ করতে পারেনি: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = নতুন সিস্টেম থেকে স্টিকের অ্যাকাউন্ট { $user } সরানো যায়নি।

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = কম্পিউটারের মেমরির চেয়ে ছোট, তাই হাইবারনেট করা যাবে না।

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, হাইবারনেটের জন্য যথেষ্ট

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = সোয়াপ ফাইলের আকার

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle ইনস্টল হচ্ছে

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle ব্যবহার করার মতো কোনো ডিস্ক পায়নি। এর জন্য 20 GB লাগে। কিছু ল্যাপটপে ডিস্ক লুকানো থাকে: BIOS-এর স্টোরেজ মোড AHCI করুন। এতে Windows থাকলে আগে Windows-কে AHCI-র জন্য তৈরি করুন, নাহলে তা চালু হবে না।

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = স্টিকের Flatpak প্যাকেজগুলো পড়া যাচ্ছে না

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle ইনস্টল হয়েছে, কিন্তু স্টিকের Flatpak কপি এখনও ডিস্কে আছে: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = এনক্রিপ্ট করুন, TPM চিপ ও PIN দিয়ে খুলুন

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = কম্পিউটারে একটি TPM চিপ আছে। ইনস্টলের পরে প্রথমবার চালু হলে চিপ সাজানোর সময় একবার পাসওয়ার্ড চাওয়া হয়। এরপর PIN লিখলে চিপ ডিস্ক খোলে, আর কয়েকবার ভুল PIN দিলে নিজেই তালা বন্ধ হয়ে যায়। পাসওয়ার্ড রেখে দিন। PIN ভুলে গেলে, চিপ বদলালে বা ডিস্ক অন্য কম্পিউটারে নিলে এটি লাগবে।

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = PIN আবার লিখুন

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PIN 6 থেকে 12 অঙ্কের হতে হবে।

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = দুটি PIN মিলছে না।

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = একই PIN দুবার লিখুন

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = চিপের জন্য 6 থেকে 12 অঙ্কের একটি PIN লাগবে।

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = পাসওয়ার্ড একবার লিখতে হয়, তারপর TPM চিপ PIN দিয়ে ডিস্ক খোলে।

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = ডিস্ক এনক্রিপ্ট করা। প্রথমবার চালু হলে চিপ সাজানোর সময় একবার ডিস্কের পাসওয়ার্ড চাওয়া হয়, তারপর চিপ PIN দিয়ে ডিস্ক খোলে। পাসওয়ার্ডটি কাগজে লিখে কম্পিউটার থেকে দূরে কোনো নিরাপদ জায়গায় রাখুন। এটি ছাড়া কেউ কখনও ডিস্ক খুলতে পারবে না।

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Flatpak সহ।

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Flatpak ছাড়া।

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle বিটা
# Line under the beta heading.
installer-beta-line = আপনার মতামত আমাদের কাছে খুবই গুরুত্বপূর্ণ।
# Button in the beta note that opens the report window.
installer-beta-send = সমস্যা জানান বা মতামত দিন
installer-privacy-chip-bios = UEFI দিয়ে চালু হওয়া দরকার।
installer-privacy-chip-32 = 64-বিট UEFI দিয়ে চালু হওয়া দরকার।
installer-chip-needs-64 = TPM চিপের জন্য 64-বিট UEFI দিয়ে চালু হওয়া দরকার, যা এই কম্পিউটারে নেই।
