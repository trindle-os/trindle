
# machine translated (Bengali), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = প্রশাসকের পাসওয়ার্ড

# Under the heading: whose password the box is for; the person's name comes in.
# SAFETY: needs a human review before it ships
polkit-password-for = { $user }-এর পাসওয়ার্ড

# Button that lets the step go ahead once the password is typed.
# SAFETY: needs a human review before it ships
polkit-allow = অনুমতি দিন

# Button that stops the step and closes the question.
# SAFETY: needs a human review before it ships
polkit-cancel = বাতিল করুন

# Said when the password typed is not accepted, and the question is asked again.
# SAFETY: needs a human review before it ships
polkit-not-accepted = পাসওয়ার্ড ভুল। আবার চেষ্টা করুন।

# Name a screen reader speaks for the password question window.
polkit-spoken = পাসওয়ার্ড

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] আরেকটি অনুরোধ অপেক্ষায় আছে।
       *[other] আরও { $n }টি অনুরোধ অপেক্ষায় আছে।
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = জায়গা করার আগে স্ন্যাপশট নিতে ড্রাইভের জন্য অ্যাডমিনিস্ট্রেটরের পাসওয়ার্ড লাগে।

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = জায়গা করার সময় সোয়াপ ফাইল বন্ধ করতে ড্রাইভের জন্য অ্যাডমিনিস্ট্রেটরের পাসওয়ার্ড লাগে।

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = সোয়াপ ফাইল আবার চালু করতে ড্রাইভের জন্য অ্যাডমিনিস্ট্রেটরের পাসওয়ার্ড লাগে।

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = স্বয়ংক্রিয় আপডেট চালু করুন

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = স্বয়ংক্রিয় আপডেট বন্ধ করুন

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = ব্যক্তি { $name } যোগ করুন
polkit-step-password = { $name }-এর পাসওয়ার্ড বদলান
polkit-step-admin-on = { $name }-কে অ্যাডমিনিস্ট্রেটর করুন
polkit-step-admin-off = { $name }-কে অ্যাডমিনিস্ট্রেটর থেকে সরান
polkit-step-delete = ব্যক্তি { $name } ও তাঁর ফাইল মুছুন
polkit-step-face = { $name }-এর ছবি বদলান
polkit-step-face-remove = { $name }-এর ছবি সরান
polkit-step-hands-clicker = লগইনের সময় ক্লিক সহায়ক চালু রাখুন
polkit-step-hands-plugin = { $name }-এর জন্য মাউস ও কিবোর্ডের পছন্দ রাখুন
polkit-step-chip-reseal = চিপ দিয়ে ডিস্ক আনলক নবায়ন করুন
polkit-step-locale = ভাষা { $name } যোগ করুন
polkit-step-locale-remove = ভাষা { $name } সরান
polkit-step-hostname = কম্পিউটারের নাম বদলে { $name } করুন
polkit-step-apt-refresh = Debian আপডেট খুঁজুন
polkit-step-apt-upgrade = Debian প্যাকেজ ও Trindle আপডেট করুন
polkit-step-apt-upgrade-named =
    { $count ->
        [one] Debian প্যাকেজ { $names } ও Trindle আপডেট করুন
       *[other] { $count }টি Debian প্যাকেজ ও Trindle আপডেট করুন: { $names }
    }
polkit-step-apt-upgrade-debian = Debian প্যাকেজ আপডেট করুন
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Debian প্যাকেজ { $names } আপডেট করুন
       *[other] { $count }টি Debian প্যাকেজ আপডেট করুন: { $names }
    }
polkit-step-apt-upgrade-trindle = Trindle আপডেট করুন
polkit-step-source-add = { $name } ইনস্টল করুন
polkit-step-source-custom = সফটওয়্যার উৎস { $name } যোগ করুন
polkit-step-source-remove = { $name } সরান
polkit-step-charge-limit-on = চার্জ ৮০%-এ সীমিত করুন
polkit-step-charge-limit-off = ১০০% পর্যন্ত চার্জ করতে দিন
polkit-step-boot-menu-shown = বুট মেনু দেখান
polkit-step-boot-menu-hidden = বুট মেনু লুকান
polkit-step-update-checks-on = আপডেট খোঁজা চালু করুন
polkit-step-update-checks-off = আপডেট খোঁজা বন্ধ করুন
polkit-step-security-updates-on = স্বয়ংক্রিয় নিরাপত্তা আপডেট চালু করুন
polkit-step-security-updates-off = স্বয়ংক্রিয় নিরাপত্তা আপডেট বন্ধ করুন
polkit-step-radio-wifi = Wi-Fi চালু করুন
polkit-step-radio-bluetooth = Bluetooth চালু করুন
polkit-step-bluetooth-off = Bluetooth বন্ধ করুন
polkit-step-bluetooth-hide = কম্পিউটারটি অন্য ডিভাইস থেকে লুকান
polkit-step-firewall-sharing-on = অন্য কম্পিউটারকে ভাগ করা ফোল্ডারে ঢুকতে দিন
polkit-step-firewall-sharing-off = অন্য কম্পিউটারকে ভাগ করা ফোল্ডারে ঢোকা বন্ধ করুন
polkit-step-firewall-on = ফায়ারওয়াল চালু করুন
polkit-step-firewall-off = ফায়ারওয়াল বন্ধ করুন
polkit-step-firewall-plugin = প্লাগইন { $name }-এর জন্য ফায়ারওয়াল পোর্ট খুলুন
polkit-step-firewall-plugin-close = প্লাগইন { $name }-এর ফায়ারওয়াল পোর্ট বন্ধ করুন
polkit-step-firewall-port-open = ফায়ারওয়াল পোর্ট { $name } খুলুন
polkit-step-firewall-port-close = ফায়ারওয়াল পোর্ট { $name } বন্ধ করুন
polkit-step-firmware-update = ফার্মওয়্যার আপডেট করুন
polkit-step-firmware-update-named = { $names }-এর ফার্মওয়্যার আপডেট করুন
polkit-step-tailscale-on = Tailscale চালু করুন
polkit-step-tailscale-off = Tailscale বন্ধ করুন
polkit-step-remove = { $name } সরান
polkit-step-install = { $name } ইনস্টল করুন
polkit-step-flatpak-on = Flatpak ইনস্টল করুন
polkit-step-flatpak-off = Flatpak ও তার অ্যাপ সরান
polkit-step-wifi-driver-install = Wi-Fi ড্রাইভার ইনস্টল করুন
polkit-step-dns-on = ব্যক্তিগত DNS চালু করুন
polkit-step-dns-off = ব্যক্তিগত DNS বন্ধ করুন
polkit-step-dns-allow = { $name } কখনও আটকাবেন না
polkit-step-dns-block = { $name } আবার আটকান
polkit-step-dns-provider = ব্যক্তিগত DNS-এর জন্য { $name } ব্যবহার করুন
polkit-step-plugin-catalogue-restart = প্লাগইন তালিকা আবার চালু করুন
polkit-step-snapshot-create = স্ন্যাপশট নিন
polkit-step-snapshot-delete = স্ন্যাপশট { $name } মুছুন
polkit-step-snapshot-restore = স্ন্যাপশট { $name } ফিরিয়ে আনুন
polkit-step-snapshot-forget = ফিরিয়ে আনার পর রাখা সিস্টেম মুছুন
polkit-step-zram-on = সংকুচিত মেমরি চালু করুন
polkit-step-zram-off = সংকুচিত মেমরি বন্ধ করুন
polkit-step-home-snapshots-on = হোম ফোল্ডারের স্ন্যাপশট চালু করুন
polkit-step-home-snapshots-off = হোম ফোল্ডারের স্ন্যাপশট বন্ধ করুন
polkit-step-home-snapshots-keep = হোম ফোল্ডারের স্ন্যাপশট কতদিন থাকবে তা বদলান
polkit-step-home-snapshots-clear = হোম ফোল্ডারের সব স্ন্যাপশট মুছুন
polkit-step-split-lock-on = স্প্লিট লক ধীর করা চালু করুন
polkit-step-split-lock-off = স্প্লিট লক ধীর করা বন্ধ করুন
polkit-step-games-drive = গেমের জন্য ড্রাইভ ব্যবহার করুন
polkit-step-games-drive-forget = গেমের জন্য ড্রাইভ ব্যবহার বন্ধ করুন
polkit-step-voice-install = Voice ইনস্টল করুন
polkit-step-voice-remove = Voice সরান
polkit-step-voice-tools-remove = Voice-এর টুল সরান
polkit-step-mount = শেয়ার { $name } মাউন্ট করুন
polkit-step-unmount = শেয়ার { $name } আনমাউন্ট করুন
polkit-step-unmount-all = সব শেয়ার আনমাউন্ট করুন
polkit-step-sharing-setup = ফোল্ডার ভাগ করা সেট করুন
polkit-step-sharing-password = ভাগ করার পাসওয়ার্ড বদলান
polkit-step-read-only-on = সিস্টেম সুরক্ষা চালু করুন
polkit-step-read-only-off = সিস্টেম সুরক্ষা বন্ধ করুন
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = সিস্টেম সেটিং বদলান
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } ও আরও { $n }টি
## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = { $name } অ্যাডমিনিস্ট্রেটর হিসেবে চালান
# The live system's installer asking for the password.
polkit-run-installer = Trindle ইনস্টল করুন
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = প্লাগইন { $name } অ্যাডমিনিস্ট্রেটর হিসেবে চালান
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } ({ $asker } চেয়েছে)
# When only the program that asked is known.
polkit-asked-only-by = { $asker }-এর জন্য অ্যাডমিনিস্ট্রেটর অ্যাক্সেস

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = { $name }-কে স্বয়ংক্রিয়ভাবে লগ ইন করান

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = { $name }-কে স্বয়ংক্রিয়ভাবে লগ ইন করানো বন্ধ করুন

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = ডিস্ক আনলক চিপে সরান

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = ডিস্কের পাসওয়ার্ড সেট করুন

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = ফোন কোড দেখান
polkit-step-chip-repair = চালু হওয়ার ফাইল মেরামত করুন
polkit-step-smb-new = আগে ব্যবহার করা হয়নি এমন কম্পিউটারের শেয়ার করা ফোল্ডার খুলুন
polkit-step-smb-outside = স্থানীয় নেটওয়ার্কের বাইরের শেয়ার করা ফোল্ডার খুলুন
polkit-step-hands-clicker-off = ক্লিক সহায়ক বন্ধ করুন
polkit-step-hands-plugin-drop = { $name }-এর জন্য মাউস ও কিবোর্ডের পছন্দ সরান

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = জোরে পড়া চালু করুন
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = অন-স্ক্রিন কিবোর্ড চালু করুন
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = { $name }-কে আসল কিবোর্ড বা মাউস হিসেবে ধরুন
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = { $name } পেয়ার করুন
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = কীবোর্ড { $name } পেয়ার করুন
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = মাউস { $name } পেয়ার করুন
polkit-ask-forget = { $name } সরান
polkit-pair-code = কিবোর্ডে টাইপ করুন, তারপর Enter চাপুন
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = কম্পিউটারটি অন্য ডিভাইসের কাছে দৃশ্যমান করুন
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = { $name }-কে কিবোর্ড, মাউস ও ক্লিপবোর্ড নিয়ন্ত্রণ করতে দিন
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = { $name }-কে অন্য কম্পিউটারের সাথে মাউস ও কিবোর্ড শেয়ার করতে দিন
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = { $name } AI প্রোগ্রামের সাথে শেয়ার করুন
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = পাসওয়ার্ড
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = পাসওয়ার্ড দেওয়া হয়নি
