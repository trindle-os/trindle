store-driver-head = { $name }-এ একটি ড্রাইভার বা ব্যাকগ্রাউন্ড সেবা আছে, তাই এটি স্যান্ডবক্সে চলতে পারে না।
store-driver-install = ইনস্টল করুন
store-driver-ask = পুরো কম্পিউটারের জন্য { $name } ইনস্টল করবেন?
store-driver-warning-driver = এতে একটি ড্রাইভার আছে, তাই এটি স্যান্ডবক্সে চলতে পারে না। এটি সিস্টেমের অংশ হয়ে যায় এবং এই কম্পিউটারের সবকিছু পড়তে, বদলাতে ও মুছতে পারে। ত্রুটিপূর্ণ ড্রাইভার কম্পিউটার চালু হওয়া আটকে দিতে পারে।
store-driver-warning-service = এতে একটি ব্যাকগ্রাউন্ড সেবা আছে, তাই এটি স্যান্ডবক্সে চলতে পারে না। এটি সিস্টেমের অংশ হয়ে যায় এবং এই কম্পিউটারের সবকিছু পড়তে, বদলাতে ও মুছতে পারে।
store-driver-warning-both = এতে একটি ড্রাইভার ও একটি ব্যাকগ্রাউন্ড সেবা আছে, তাই এটি স্যান্ডবক্সে চলতে পারে না। এটি সিস্টেমের অংশ হয়ে যায় এবং এই কম্পিউটারের সবকিছু পড়তে, বদলাতে ও মুছতে পারে। ত্রুটিপূর্ণ ড্রাইভার কম্পিউটার চালু হওয়া আটকে দিতে পারে।
store-driver-row-file = ফাইল
store-driver-row-holds = যা আছে
store-driver-row-also = আরও ইনস্টল করে
store-driver-row-removes = সরিয়ে দেয়
store-driver-row-snapshot = স্ন্যাপশট
store-driver-row-updates = আপডেট
store-driver-updates-none = নেই
store-driver-updates-source = এর নিজস্ব উৎস থেকে
store-driver-also =
    { $count ->
        [0] কিছু না
        [one] Debian থেকে { $count }টি প্যাকেজ
       *[other] Debian থেকে { $count }টি প্যাকেজ
    }
store-driver-nothing = কিছু না
store-driver-snapshot-made = আগে নেওয়া হবে
store-driver-snapshot-none = পাওয়া যাচ্ছে না
store-driver-holds-driver = ড্রাইভার
store-driver-holds-service = ব্যাকগ্রাউন্ড সেবা
store-driver-holds-startup = চালুর সময়ের স্ক্রিপ্ট
store-driver-holds-kernel = কার্নেলের অংশ
store-driver-holds-source = সফটওয়্যার উৎস
store-driver-holds-key = স্বাক্ষর কী
store-driver-holds-setuid = অ্যাডমিন প্রোগ্রাম: { $file }
store-driver-holds-sudo = Sudo নিয়ম: { $file }
store-driver-holds-polkit = অনুমতির নিয়ম: { $file }
store-driver-holds-cron = নির্ধারিত কাজ: { $file }
store-driver-holds-more = আরও { $count }টি
store-driver-cancel = বাতিল করুন
store-driver-go = ইনস্টল করুন
store-driver-reading = প্যাকেজ পড়া হচ্ছে…
store-driver-installing = ইনস্টল হচ্ছে
store-driver-installed = পুরো কম্পিউটারের জন্য { $name } ইনস্টল হয়েছে।
store-driver-restart = শেষ করতে রিস্টার্ট করুন।
store-driver-secure-key = Secure Boot চালু থাকায়, এই কম্পিউটারের ড্রাইভার কী অনুমোদন না হওয়া পর্যন্ত এই ড্রাইভার চালু হবে না।
store-driver-secure-module = Secure Boot চালু থাকায়, এই ড্রাইভার হয়তো চালু হবে না।
store-driver-no-snapshot = স্ন্যাপশট নেওয়া যায়নি। স্ন্যাপশট ছাড়াই ইনস্টল করবেন?
store-driver-changed = যা ইনস্টল হবে তা বদলে গেছে। আবার দেখে নিন।
store-driver-row-driver = ড্রাইভার, পুরো কম্পিউটারের জন্য
store-driver-row-service = সেবা, পুরো কম্পিউটারের জন্য
store-driver-row-both = ড্রাইভার ও সেবা, পুরো কম্পিউটারের জন্য
store-driver-row-half = শেষ হয়নি
store-driver-uninstall = আনইনস্টল করুন
store-driver-stays = থেকে যাবে: { $what }
store-driver-stays-headers = Linux হেডার
store-driver-removed = সরানো হয়েছে: { $what }
store-driver-un-ask = { $name } আনইনস্টল করবেন?
store-driver-un-driver =
    { $count ->
        [0] ড্রাইভারটি সরানো হবে। এরপর কম্পিউটার রিস্টার্ট করতে হবে।
        [one] ড্রাইভারটি এবং এর সাথে ইনস্টল হওয়া { $count }টি প্যাকেজ সরানো হবে। এরপর কম্পিউটার রিস্টার্ট করতে হবে।
       *[other] ড্রাইভারটি এবং এর সাথে ইনস্টল হওয়া { $count }টি প্যাকেজ সরানো হবে। এরপর কম্পিউটার রিস্টার্ট করতে হবে।
    }
store-driver-un-both =
    { $count ->
        [0] ড্রাইভারটি এবং এর ব্যাকগ্রাউন্ড সেবা সরানো হবে। এরপর কম্পিউটার রিস্টার্ট করতে হবে।
        [one] ড্রাইভারটি, এর ব্যাকগ্রাউন্ড সেবা এবং এর সাথে ইনস্টল হওয়া { $count }টি প্যাকেজ সরানো হবে। এরপর কম্পিউটার রিস্টার্ট করতে হবে।
       *[other] ড্রাইভারটি, এর ব্যাকগ্রাউন্ড সেবা এবং এর সাথে ইনস্টল হওয়া { $count }টি প্যাকেজ সরানো হবে। এরপর কম্পিউটার রিস্টার্ট করতে হবে।
    }
store-driver-un-service =
    { $count ->
        [0] ব্যাকগ্রাউন্ড সেবাটি সরানো হবে।
        [one] ব্যাকগ্রাউন্ড সেবাটি এবং এর সাথে ইনস্টল হওয়া { $count }টি প্যাকেজ সরানো হবে।
       *[other] ব্যাকগ্রাউন্ড সেবাটি এবং এর সাথে ইনস্টল হওয়া { $count }টি প্যাকেজ সরানো হবে।
    }
store-driver-not-offered = ফাইলটিতে কোনো ড্রাইভার বা ব্যাকগ্রাউন্ড সেবা নেই।
store-driver-unreadable = প্যাকেজটি পড়া যায়নি।
store-driver-bad-path = প্যাকেজে এমন একটি ফাইলের পথ আছে যা এর জায়গার বাইরে যায়।
store-driver-arch = প্যাকেজটি { $arch } কম্পিউটারের জন্য।
store-driver-trindle = প্যাকেজটি Trindle-এর অংশ।
store-driver-essential = প্যাকেজটি নিজেকে অপরিহার্য বলে জানায়।
store-driver-debian-name = Debian-এ { $name } নামে একটি প্যাকেজ আছে।
store-driver-no-lists = Debian-এর প্যাকেজের তালিকা নেই। আগে আপডেট খুঁজুন।
store-driver-removes-needed = এটি { $name } সরিয়ে দেবে, যা কম্পিউটারের দরকার।
store-driver-changes-needed = এর আরও নতুন { $name } দরকার। আগে কম্পিউটার আপডেট করুন।
store-driver-replaces = এটি { $name }-এর জায়গা নেয়।
store-driver-downgrade = এটি প্যাকেজের পুরনো সংস্করণ ইনস্টল করবে।
store-driver-elsewhere = এর { $name } দরকার, যা Debian থেকে নয়।
store-driver-overwrites = এটি { $file } মুছে তার ওপর লিখবে।
store-driver-diverts = এটি অন্য প্যাকেজের ফাইল সরিয়ে রাখে।
store-driver-apt = ইনস্টল করা যাবে না: { $why }
store-driver-not-regular = ফাইলটি হস্তান্তর করা যায়নি।
store-driver-too-big = প্যাকেজটি খুব বড়।
store-driver-not-same = ফাইলটি দেখানো ফাইলটি নয়।
store-driver-snapshot-failed = স্ন্যাপশট নেওয়া যায়নি।
store-driver-failed = { $name } ইনস্টল হয়নি, এবং আবার সরিয়ে ফেলা হয়েছে।
store-driver-build = এই কম্পিউটারের জন্য ড্রাইভারটি তৈরি করা যায়নি, তাই আবার সরিয়ে ফেলা হয়েছে।
store-driver-stuck = { $name } আংশিকভাবে ইনস্টল হয়েছে। ইনস্টল করা থেকে এটি আনইনস্টল করুন।
store-driver-diverted = { $name } সিস্টেমের ফাইল সরিয়ে রেখেছিল, তাই আবার সরিয়ে ফেলা হয়েছে।
store-driver-not-listed = এটি কোনো ফাইল থেকে ইনস্টল করা হয়নি।
store-driver-other-version = ইনস্টল করা সংস্করণ বদলে গেছে, তাই সরানো হয়নি।
store-driver-takes-more = এটি সরালে { $name }-ও সরে যাবে।
store-driver-left = এর নিজস্ব সরানোর ধাপগুলো ব্যর্থ হয়েছে এবং বাদ দেওয়া হয়েছে। কিছু ফাইল থেকে যেতে পারে।
polkit-step-driver-take = একটি ড্রাইভার প্যাকেজ পড়া
polkit-step-driver-install = { $file } থেকে পুরো কম্পিউটারের জন্য { $name } ইনস্টল করুন ({ $code })
polkit-step-driver-remove = পুরো কম্পিউটার থেকে { $name } আনইনস্টল করুন
store-driver-snapshot-name = { $name } ইনস্টলের আগে
