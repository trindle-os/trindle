
# machine translated (Bengali), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = { $app }-এর অনুমতি

# Under the list of switches in the permission window when all start off.
store-ask-above-off = এখনও কিছুই অনুমোদিত নয়

# Tip of the button that turns every switch on.
# SAFETY: needs a human review before it ships
store-ask-allow-all = সব অনুমতি দিন

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = পছন্দ রাখুন
store-first-title = { $app } যা যা করতে পারে
store-first-asks = আগে জিজ্ঞেস করে
store-first-may-record = ব্যবহার হতে পারে
store-first-next = পরের বার খোলা থেকে
store-first-close = বন্ধ করুন
store-mic-asks = { $app } কে মাইক্রোফোন ব্যবহারের অনুমতি দেওয়া হবে?
store-mic-late = { $app } আর অপেক্ষা করছে না। অনুমতি দেওয়ার পর { $app } এ আবার চেষ্টা করতে হবে।
store-mic-never = কখনও অনুমতি নয়
store-mic-allow = অনুমতি দিন
store-mic-always = সবসময় অনুমতি দিন
store-sandbox-did-not-open = { $app } নিজের স্যান্ডবক্সে খোলেনি
store-sandbox-off-can = স্যান্ডবক্স বন্ধ থাকলে, { $app } এই অ্যাকাউন্টের সবকিছু পড়তে, বদলাতে ও মুছতে পারে, আর অন্য অ্যাপগুলো কী করার অনুমতি পাবে তাও বদলাতে পারে।
store-sandbox-on-may-not = এটি চালু থাকলে { $app } হয়তো খুলবে না।
store-sandbox-turn-off = স্যান্ডবক্স বন্ধ করবেন?
store-sandbox-flathub-can = Flatpak যা যা অনুমতি দিতে পারে তার সবকিছু পেলে, { $app } এই অ্যাকাউন্টের সবকিছু পড়তে, বদলাতে ও মুছতে পারে, আর অন্য অ্যাপগুলো কী করার অনুমতি পাবে তাও বদলাতে পারে। এটি স্যান্ডবক্স না থাকার সমান নয়, আর যথেষ্ট নাও হতে পারে।
store-sandbox-flathub-may-not = এটি ছাড়া { $app } হয়তো খুলবে না।
store-sandbox-flathub-allow = Flatpak যা যা পারে তার সবকিছুর অনুমতি দেবেন?
store-sandbox-from-flathub = { $app }, Flathub থেকে
store-sandbox-no = না
store-sandbox-yes = হ্যাঁ
store-sandbox-not-saved = সংরক্ষিত হয়নি
store-sandbox-from-debian = { $package } { $version }, Debian থেকে
store-sandbox-from-github = { $package } { $version }, github.com/{ $repo } থেকে
store-sandbox-from-file = { $package } { $version }, একটি ফাইল থেকে
store-sandbox-from-image = { $file }, একটি ফাইল থেকে
store-sandbox-where = সেটিংস, অনুমতি থেকে এর স্যান্ডবক্স বন্ধ করা যায়।
store-sandbox-flathub-where = সেটিংস, অনুমতি থেকে আরও অনুমতি দেওয়া যায়।
store-boxed-not-there = { $app } এই কম্পিউটারে নেই
store-boxed-not-there-package = এটি আনইনস্টল করা হয়েছিল, কিন্তু এর লঞ্চার রয়ে গেছে।
store-boxed-not-there-file = এর ফাইলটি আর নেই: { $file }
store-boxed-did-not-open = { $app } খোলেনি
store-boxed-part-missing = এর প্রয়োজনীয় কিছু অনুপস্থিত।
store-boxed-older-off = { $app }-এর হয়তো পুরনো ধরনের উইন্ডো দরকার
store-boxed-older-off-where = সেটিংস, অনুমতিতে এর জন্য সেগুলো বন্ধ আছে।
store-boxed-files-refused = { $n ->
        [one] { $app }-কে { $n }টি ফাইল দেওয়া হয়নি
       *[other] { $app }-কে { $n }টি ফাইল দেওয়া হয়নি
    }
store-boxed-files-refused-why = লিংক ও সিস্টেম ফাইল কখনও একে দেওয়া হয় না।
store-boxed-no-bus = { $app } কিছু অংশ ছাড়াই খুলেছে
store-boxed-no-bus-why = এর ফাইল বাছাইয়ের জানালা, ট্রে আইকন ও বিজ্ঞপ্তি কাজ করবে না।
store-boxed-launchers-left = অ্যাপে যোগ করা হয়নি, কারণ অন্য কোনো প্রোগ্রামের একই নাম আছে অথবা এটি বাক্সে চলতে পারে না: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } একটি লিঙ্ক খুলতে পারেনি
store-link-no-browser = কোনো ব্রাউজার বাছাই করা নেই। সেটিংস, ডিফল্ট অ্যাপ থেকে বাছাই করা যায়।
store-link-no-mail = কোনো মেইল অ্যাপ বাছাই করা নেই। সেটিংস, ডিফল্ট অ্যাপ থেকে বাছাই করা যায়।
store-link-no-app = কোনো অ্যাপ { $kind } লিঙ্ক খোলে না।
store-link-not-started = { $opener } চালু হয়নি।
store-link-kind = ওই ধরনের লিঙ্ক স্যান্ডবক্স থেকে খোলে না।
store-link-many = একসঙ্গে অনেক বেশি লিঙ্ক।
store-link-asks = { $app } { $opener } খুলতে চায়
store-link-open = খুলুন
