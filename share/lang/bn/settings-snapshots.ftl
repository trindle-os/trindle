
# machine translated (Bengali), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = স্ন্যাপশট

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = স্ন্যাপশট ফিরিয়ে আনা পুনরুদ্ধার ব্যাকআপ আপডেট আগের সংস্করণ মুছে যাওয়া ফাইল snapshots snapshot restore undo rollback roll back backup update broke btrfs snapper boot menu grub earlier versions older version previous deleted file put back recover home copies হোম ফোল্ডার দৈনিক লুকানো ডট

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = ডিস্ক প্রায় ভরা বলে Trindle স্ন্যাপশট নেয়নি।

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = আজ { $time }-এ

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = গতকাল { $time }-এ

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = { $date }-এ

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = কম্পিউটারটি পুনরায় চালু করা যায়নি। বদলে রিং থেকে পুনরায় চালু করুন।
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = কম্পিউটারটি পুনরায় চালু করা যায়নি। বদলে বার থেকে পুনরায় চালু করুন।

# Said beside the Take a snapshot line while it works.
settings-snap-taking = স্ন্যাপশট নেওয়া হচ্ছে

# Said beside the set aside line while the space is freed.
settings-snap-freeing = খালি করা হচ্ছে…

# Said beside the set aside line once the space is freed.
settings-snap-freed = খালি হয়েছে

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = ফিরিয়ে আনা হচ্ছে

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = পরের বার পুনরায় চালু করলে সিস্টেম স্ন্যাপশট { $n }-এ ফিরে যায়। তারপরের বদলগুলো আলাদা করে রাখা হয়, হারায় না।

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = মুছে ফেলা হচ্ছে

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = মুছে ফেলা হয়েছে

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = পাসওয়ার্ডের অপেক্ষায়…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = প্রতিদিন একটি স্ন্যাপশট নেওয়া হয়

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = আর কোনো স্ন্যাপশট নয়

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = রাখা হবে

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = মুছে ফেলা হচ্ছে

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = মুছে ফেলা হয়েছে

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] এখনও কোনো স্ন্যাপশট নেই
        [one] একটি স্ন্যাপশট
       *[other] { $n }টি স্ন্যাপশট
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = প্রথমটি একদিনের মধ্যে নেওয়া হবে।

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = এগুলো { $size } জায়গা নেয়, মাপা হয়েছে { $when }।

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = সব মুছুন

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = হোম ফোল্ডারের স্ন্যাপশট

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = এই কম্পিউটারের প্রত্যেকের পুরো হোম ফোল্ডারের প্রতিদিন একটি স্ন্যাপশট নেয়, .config-এর মতো লুকানো ফোল্ডারও থাকে। প্রতিটি স্ন্যাপশট বেছে নেওয়া দিন পর্যন্ত রাখা হয়, তারপর সরানো হয়। Folders যেকোনো ফাইলের পুরোনো সংস্করণ, বা ভুল করে মুছে ফেলা ফাইল ফিরিয়ে আনতে পারে: ফাইলটিতে ডান-ক্লিক করে আগের সংস্করণ বেছে নিন। প্রত্যেকে শুধু সেটুকুই দেখে যা সে সেদিন দেখতে পেত, তাই ব্যক্তিগত হোম ফোল্ডার ব্যক্তিগতই থাকে। অন্যরা যে ফাইল খুলতে পারত, স্ন্যাপশটটি সরানো না পর্যন্ত তা সেখানে তাদের জন্য খোলা থাকে। আলাদা নিজস্ব ডিস্কে থাকা হোম ফোল্ডার ধরা হয় না। এই স্ন্যাপশটগুলো সিস্টেমের স্ন্যাপশট থেকে আলাদা। এগুলো ডিস্কের জায়গা নেয়: মুছে ফেলা বা বদলানো ফাইল, তা ধরে রাখা শেষ স্ন্যাপশটটি সরানো না পর্যন্ত জায়গা নেয়। এগুলো মুছে ফেললে সবার জন্য জায়গা সঙ্গে সঙ্গে খালি হয়, আর তা ফেরানো যায় না। ডিস্ক প্রায় ভরা থাকলে কোনো স্ন্যাপশট নেওয়া হয় না। এখানে কিছু বদলাতে প্রশাসকের পাসওয়ার্ড লাগে।

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = হোম ফোল্ডারের দৈনিক স্ন্যাপশট

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = প্রতিটি হোম ফোল্ডার পুরোটা, লুকানো ফোল্ডারও, দিনে একবার। { $time } রাখা হয়।

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = স্ন্যাপশট যতদিন রাখা হবে

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = রাখার সময়

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = স্ন্যাপশট দেখা হচ্ছে…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = স্ন্যাপশট পড়া যায়নি।

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = স্ন্যাপশট { $n } থেকে চালু হয়েছে, তাই এখন করা কিছুই রাখা হয় না।

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n }টি স্ন্যাপশট, { $when } তৈরি।
       *[other] { $n }টি স্ন্যাপশট। সবচেয়ে নতুনটি { $when } তৈরি।
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = এখনও কোনো স্ন্যাপশট নেই। প্রতিটি সফটওয়্যার বদলের আগে একটি নেওয়া হয়।

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, মুছে না ফেলা পর্যন্ত রাখা হবে

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = স্ন্যাপশট ফিরিয়ে আনুন

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = স্ন্যাপশট মুছুন

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = এখনই পুনরায় চালু করুন

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = এগুলো এখনও সাজানো হয়নি।

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = স্ন্যাপশট সাজানো নেই। trindle প্যাকেজটি আবার ইনস্টল করলে তা সাজানো হয়: sudo apt install --reinstall trindle।

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = অন্য এক ধরন

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = স্ন্যাপশটের জন্য Btrfs লাগে। সিস্টেম { $fs } ব্যবহার করে।

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = স্ন্যাপশটের জন্য Btrfs লাগে। সিস্টেম { $fs } ব্যবহার করে। Debian ইনস্টল করার সময় সিস্টেমের জন্য Btrfs বেছে নিন।

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = কোনো স্ন্যাপশট নেই

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = কোনো স্ন্যাপশট নেই

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = কোনো স্ন্যাপশট নেই

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = লোড হচ্ছে…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = স্ন্যাপশট পড়া যায়নি

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = এখনও নেই

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = এখনই স্ন্যাপশট নিন

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = আগে স্বাভাবিকভাবে পুনরায় চালু করুন।

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] পুনরুদ্ধারের পর একটি পুরোনো সিস্টেম আলাদা রাখা আছে
       *[other] পুনরুদ্ধারের পর { $n }টি পুরোনো সিস্টেম আলাদা রাখা আছে
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = মুছুন

# Heading of the card for taking a snapshot.
settings-snap-take-one = নতুন স্ন্যাপশট

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = স্ন্যাপশট { $n } থেকে চালু হয়েছে

# Under the Started from snapshot heading.
settings-snap-nothing-kept = পরিবর্তন রাখা হবে না।

# Heading of a line on the Before restoring card.
settings-snap-files-too = স্ন্যাপশটে ব্যক্তিগত ফাইল

# Heading of the card about what to know before restoring.
settings-snap-before = ফিরিয়ে আনার আগে

# Help text of the Before restoring card (the information button).
settings-snap-before-about = স্ন্যাপশট থেকে চালু হয়েছে, তাই এখন করা কিছুই রাখা হয় না। সিস্টেম এমনই রাখতে তালিকায় সেটির পাশে স্ন্যাপশট ফিরিয়ে আনুন-এ ক্লিক করুন, তারপর পুনরায় চালু করুন। হোম ফোল্ডার সিস্টেমের অংশ হতে পারে। তাহলে ফিরিয়ে আনলে ব্যক্তিগত ফাইলও আগের অবস্থায় ফিরে যায়, তাই নতুন কিছু আগে নিরাপদ কোথাও কপি করে রাখুন।
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = সিস্টেম ফাইল তালাবন্ধ

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = তালাবন্ধ

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = খোলা
