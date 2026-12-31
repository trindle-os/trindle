# machine translated (Bengali), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = এই প্রজেক্টগুলো কেউ পর্যালোচনা করে না। প্রতিটি ডাউনলোড GitHub-এর চেকসামের সাথে মেলানো হয়, যদি থাকে; স্বাক্ষর যাচাই করা হয় না।

# What a project with nothing to install here is told as.
store-gh-no-files = প্রজেক্টের রিলিজে কম্পিউটারের জন্য কোনো AppImage, Flatpak বা .deb ফাইল নেই।

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub-এ প্রজেক্টের কোনো রিলিজ নেই।

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = কীরিংয়ে কী খোঁজা হচ্ছে

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = একটি কী রাখা আছে

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = কোনো কী রাখা নেই

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = কোনো কীরিং নেই, তাই কী রাখা যায় না

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = GitHub কী এখনও একটি পুরোনো সাধারণ ফাইলে আছে, যা Trindle আর পড়ে না। { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } তাই কী রাখা থাকলেও Trindle কী ছাড়াই GitHub ব্যবহার করছে।

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = রাখা GitHub কী Trindle পাঠাতে পারছে না, কারণ এতে স্পেস বা লাইন ভাঙা আছে, তাই কী ছাড়াই GitHub ব্যবহার হচ্ছে। কীটি সরিয়ে আবার পেস্ট করুন।

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = ফাইলটি সরানো যায়নি।

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = কীরিং এটি সংরক্ষণ করেনি, তাই Trindle কী ছাড়াই GitHub ব্যবহার করে।

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = কী হলো স্পেস ছাড়া এক লাইন। পেস্ট করা কীতে লাইন ভাঙা বা স্পেস আছে। শুধু কীটি পেস্ট করুন।

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub আপাতত সাড়া দেওয়া বন্ধ করেছে, কারণ { $which }। { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub আপাতত সাড়া দেওয়া বন্ধ করেছে, কারণ { $which }। { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = পরে আবার চেষ্টা করুন।

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] প্রায় এক মিনিট পরে আবার সাড়া দেওয়ার কথা।
       *[other] প্রায় { $n } মিনিট পরে আবার সাড়া দেওয়ার কথা।
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = এটি প্রতি মিনিটে ৩০টি খোঁজ করতে দেয়

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = এটি প্রতি মিনিটে ১০টি খোঁজ করতে দেয়

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = কী প্রতি ঘণ্টায় যে ৫,০০০টি অনুরোধ করতে দেয় তা শেষ হয়ে গেছে

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = কী ছাড়া একটি ঠিকানা থেকে এটি প্রতি ঘণ্টায় ৬০টি অনুরোধ করতে দেয়

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = GitHub কী থাকলে সীমা 5,000 হয়। GitHub-এ খুঁজুন-এর ওপরের ডান দিকের কী বোতাম চাপুন।

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub কী-টি গ্রহণ করেনি। GitHub-এ খুঁজুন-এর ওপরের ডান দিকের কী বোতাম দিয়ে নতুন একটি বানান, বা পুরোনোটি সরান।

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub { $code } ফেরত দিয়েছে।

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = সীমায় পৌঁছানো হয়নি, তবুও GitHub অনুরোধটি আটকে দিয়েছে।

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub অনুরোধটি আটকে দিয়েছে: { $why }।

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] Trindle পাওয়া ১টি প্রজেক্ট দেখতে পারেনি, তাই সেটি তালিকায় নেই
       *[other] Trindle পাওয়া { $n }টি প্রজেক্ট দেখতে পারেনি, তাই সেগুলো তালিকায় নেই
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }।

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }।

# Red words when GitHub could not be reached.
store-gh-unreached = GitHub-এ পৌঁছানো যায়নি।

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = AppImage উল্লেখ করা প্রজেক্টগুলো খোঁজা হয়নি, কারণ GitHub উত্তর দেয়নি। { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = ডাউনলোড হচ্ছে

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = ইনস্টল হচ্ছে

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = ডাউনলোড শেষ হয়নি। { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = ডাউনলোডটি GitHub-এর চেকসামের সাথে মেলে না, তাই এটি ইনস্টল করা হয়নি।
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = ঠিকানাটি https দিয়ে শুরু হয় না।

# The size of a download that is under a megabyte.
store-size-under = 1 MB-এর কম
