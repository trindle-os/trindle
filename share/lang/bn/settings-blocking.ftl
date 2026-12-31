# machine translated (Bengali), not yet reviewed by a person.

# Time since the lists were fetched, when it was under a minute ago.
settings-blocking-ago-now = এইমাত্র

# Time since the lists were fetched, in minutes.
settings-blocking-ago-minutes =
    { $n ->
        [one] { $n } মিনিট আগে
       *[other] { $n } মিনিট আগে
    }

# Time since the lists were fetched, in hours.
settings-blocking-ago-hours =
    { $n ->
        [one] { $n } ঘণ্টা আগে
       *[other] { $n } ঘণ্টা আগে
    }

# Time since the lists were fetched, in days.
settings-blocking-ago-days =
    { $n ->
        [one] { $n } দিন আগে
       *[other] { $n } দিন আগে
    }

# Shown beside the Block adverts and bad sites switch while the person is asked for the password.
settings-blocking-waiting = পাসওয়ার্ডের অপেক্ষায়…

# Shown beside the switch after blocking is turned on.
settings-blocking-done-on = ব্লক করা চালু

# Shown beside the switch after blocking is turned off.
settings-blocking-done-off = ব্লক করা বন্ধ

# Shown beside a control after a change to blocking was saved.
settings-blocking-saved = সংরক্ষিত

# Red words under the Add a site box when what was typed is not a site name.
settings-blocking-bad-site = একটি সাইটের নাম লিখুন, যেমন example.com।

# Headline of the page when blocking is off.
settings-blocking-top-off = ব্লক করা বন্ধ আছে। ওয়েবসাইট নেটওয়ার্কের নিজস্ব সার্ভার ব্যবহার করে।

# Headline of the page while blocking is starting.
settings-blocking-top-starting = ব্লক করা চালু হচ্ছে।

# Headline of the page when blocking works and lookups go privately to the chosen server.
settings-blocking-top-private = বিজ্ঞাপন ও খারাপ সাইট ব্লক করা হচ্ছে, এবং ওয়েবসাইট গোপনে { $provider }-এর মাধ্যমে খোঁজা হচ্ছে।

# Headline of the page when the private server cannot be reached on this network.
settings-blocking-top-fallback = নেটওয়ার্কে গোপন সার্ভারে পৌঁছানো যাচ্ছে না, তাই আপাতত নেটওয়ার্কের নিজস্ব সার্ভার ব্যবহার হচ্ছে। ব্লক করা এখনও কাজ করছে।

# Headline of the page when lookups go to the network's own servers.
settings-blocking-top-network = বিজ্ঞাপন ও খারাপ সাইট ব্লক করা হচ্ছে। ওয়েবসাইট নেটওয়ার্কের নিজস্ব সার্ভারের মাধ্যমে খোঁজা হয়, যারা দেখা প্রতিটি সাইট দেখতে পায়।

# Headline of the page when lookups go through the VPN.
settings-blocking-top-vpn = বিজ্ঞাপন ও খারাপ সাইট ব্লক করা হচ্ছে। ওয়েবসাইট ভিপিএনের নিজস্ব সার্ভারের মাধ্যমে খোঁজা হয়।

# Headline of the page when blocking is on and the lookups are still being set up.
settings-blocking-top-on = বিজ্ঞাপন ও খারাপ সাইট ব্লক করা হচ্ছে।

# Small word in the two tiles while blocking is starting.
settings-blocking-tile-starting = চালু হচ্ছে

# Small word in the two tiles while blocking is off.
settings-blocking-tile-off = বন্ধ

# Line under the two tiles while blocking is starting.
settings-blocking-tile-starting-note = ব্লক করা চালু হচ্ছে

# Line under the two tiles while blocking is off.
settings-blocking-tile-off-note = ব্লক করা বন্ধ

# Name of the tile that counts the lookups blocked today.
settings-blocking-tile-today = আজ ব্লক হয়েছে

# Line under the count of lookups blocked today.
settings-blocking-tile-today-note = আজ ব্লক হওয়া খোঁজ

# Name of the tile about the lists of sites.
settings-blocking-tile-lists = তালিকা

# Number of the lists tile while the lists are being fetched.
settings-blocking-tile-fetching = আপডেট হচ্ছে

# Number of the lists tile when no list has been fetched yet.
settings-blocking-tile-none = নেই

# Line under the lists tile when no list has been fetched yet.
settings-blocking-tile-lists-note = সাইটের তালিকা

# Line under the lists tile: how many sites are listed and how long ago they were fetched.
settings-blocking-tile-listed-note = সাইট তালিকাভুক্ত, আপডেট হয়েছে { $ago }

# Line in the Recently blocked card when nothing has been blocked.
settings-blocking-nothing = কিছু ব্লক হয়নি

# Tip of the plus button on a blocked site, and beside the Add a site box: lets the site through.
settings-blocking-let-through = সাইটকে সবসময় ঢুকতে দিন

# Heading of the card that lists recently blocked sites.
settings-blocking-recent = সম্প্রতি ব্লক হয়েছে

# Shown on the Recently blocked card while blocking is off.
settings-blocking-recent-waits = কী ব্লক হচ্ছে দেখতে ব্লক করা চালু করুন।

# Placeholder of the box where a site name is typed.
settings-blocking-site-placeholder = example.com

# Heading of the line with the box for adding a site.
settings-blocking-add = একটি সাইট যোগ করুন

# Tip of the minus button on a site that is let through: blocks it again.
settings-blocking-block-again = সাইট সরান

# Heading of the card that lists the sites that are let through.
# SAFETY: needs a human review before it ships
settings-blocking-allowed = সবসময় ঢুকতে দেওয়া হয়

# Name of the page in the list of settings pages and its heading.
settings-blocking-title = ব্লক করা

# Words the settings search looks for on this page (not shown).
settings-blocking-keywords = ব্লক বিজ্ঞাপন ট্র্যাকার ম্যালওয়্যার প্রতারণা গোপন খোঁজ অনুমতি block adverts ads trackers malware scams dns private lookups quad9 mullvad cloudflare allow

# Text of the switch that turns blocking on or off.
settings-blocking-switch = বিজ্ঞাপন ও খারাপ সাইট ব্লক করুন

# Tip of the dropdown that picks where lookups go.
settings-blocking-where = খোঁজার সার্ভার

# Heading of the line with the private server dropdown.
settings-blocking-private = গোপন সার্ভার

# Name of the choice in Private server that uses the network's own servers.
settings-blocking-provider-network = নেটওয়ার্ক

# Heading of the Firewall card, first on the Firewall and blocking page.
settings-firewall = ফায়ারওয়াল

# Name of the firewall's on and off switch.
settings-firewall-switch = ফায়ারওয়াল

# Small line under the switch while the firewall is off.
settings-firewall-off-sub = অপেক্ষায় থাকা প্রোগ্রামে অন্য কম্পিউটার পৌঁছাতে পারে।

# Said beside the switch once the firewall is on.
settings-firewall-done-on = ফায়ারওয়াল চালু

# Said beside the switch once the firewall is off.
settings-firewall-done-off = ফায়ারওয়াল বন্ধ

# Heading of the card that blocks adverts and bad sites, on the Firewall and blocking page.
settings-blocking-card = ব্লক করা

# Small line under the firewall switch when it is on but its rules are not loaded.
settings-firewall-not-in-force = ফায়ারওয়াল চালু আছে, কিন্তু কাজ করছে না, কারণ কম্পিউটার চালু হওয়ার সময় এর নিয়ম লোড হয়নি। এটি বন্ধ করে আবার চালু করুন।
