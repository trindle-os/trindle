# machine translated (Hindi), not yet reviewed by a person.

# Said beside a line once its change is saved.
settings-common-saved = सहेजा गया

# Said beside a button that worked, when nothing more is known.
settings-common-done = हो गया

# Words that only say "that worked", in lower case and separated by bars. A line saying one of them under a control that has already moved is left out, as the glow says it. Translate each word, and keep the bars.
settings-common-quiet-words = सहेजा गया|हो गया|अब उपयोग में|बदला गया|सेट|लिया गया|जोड़ा गया|खाली किया गया|हटाया गया|रखा गया|इंस्टॉल हुआ|अपडेट हुआ|जुड़ गया|कॉपी हुआ|अब डिफ़ॉल्ट|चलाया गया|भेजा गया|जुड़ा हुआ|जुड़ रहा है|चालू|बंद|80% पर रुकता है|पूरा चार्ज होता है|लॉगिन पर शुरू होता है|रखा है, पर शुरू नहीं होता|अप टू डेट

# Said beside a button that failed, when nothing more is known.
settings-common-not-done = नहीं हुआ

# Tip of the information button at the top of every Settings page.
settings-common-about-page = पेज के बारे में

# Tip of the information button on a card: { $name } is the card's heading as it is written.
settings-common-about-card = { $name } के बारे में

# Heading of the question when a name is already taken: { $name } is the name.
settings-common-already-there = { $name } पहले से मौजूद है

# Under the question when more of the same kind wait: how many more.
settings-common-same-for-rest-more =
    { $n ->
        [one] बाकी सब पर लागू करें ({ $n } और)
       *[other] बाकी सब पर लागू करें ({ $n } और)
    }

# Label of the switch that answers the same way for all that wait.
settings-common-same-for-rest = बाकी सब पर लागू करें

# Tip of the button that keeps the one already there.
settings-common-skip = मौजूदा रखें

# Button that replaces the one already there.
# SAFETY: needs a human review before it ships
settings-common-replace = बदलें

# Spoken name of the Replace button.
# SAFETY: needs a human review before it ships
settings-common-replace-spoken = मौजूदा वाले की जगह नया रखें

# Heading of the line that shows the new one, in the question about a name already taken.
settings-common-being-brought = नया वाला

# Heading of the line that shows the one already there.
settings-common-already-line = जो पहले से है

# Heading of the line with the Skip and Replace buttons.
settings-common-replace-question = जो पहले से है उसे बदलें?

# At the foot of the window while a change is on trial: how many seconds are left.
settings-common-goes-back =
    { $left ->
        [one] { $left } सेकंड में बदलाव वापस होगा।
       *[other] { $left } सेकंड में बदलाव वापस होगा।
    }

# At the foot of the window while a change is on trial: the seconds left, then { $more } such as what Escape does.
settings-common-goes-back-more =
    { $left ->
        [one] { $left } सेकंड में बदलाव वापस होगा। { $more }
       *[other] { $left } सेकंड में बदलाव वापस होगा। { $more }
    }

# Button at the foot of the window that undoes the change on trial.
settings-common-go-back-now = अभी पहले जैसा करें

# Button at the foot of the window that keeps the change on trial.
settings-common-keep = रखें

# Heading of the line shown when a page needs a program that is not installed: { $what } is its name.
settings-common-not-available = { $what } उपलब्ध नहीं है

# Under that heading: { $package } is the name of the package to install.
settings-common-install-with = इसे इंस्टॉल करने के लिए यह चलाएँ: sudo apt install { $package }

# Red words when a web page could not be opened.
settings-common-no-browser = Trindle वेब पेज नहीं खोल सका, क्योंकि वह कोई वेब ब्राउज़र शुरू नहीं कर सका।

# Red words when one of Trindle's programs could not be opened: { $name } is its name.
settings-common-could-not-open = { $name } खोला नहीं जा सका।

# Red words when a change could not be kept and nothing more is known.
settings-common-not-saved = इसे सहेजा नहीं जा सका।

# Red words when an action needs the system's message bus and there is none.
settings-common-no-system-bus = Trindle यह नहीं कर सका, क्योंकि सिस्टम का एक हिस्सा जवाब नहीं दे रहा। कंप्यूटर फिर से चालू करें, और दोबारा कोशिश करें।

# Red words when an action needs this login's message bus and there is none.
settings-common-no-session-bus = यह नहीं हो सका, क्योंकि लॉगिन का एक हिस्सा जवाब नहीं दे रहा। लॉग आउट करके फिर लॉग इन करें, फिर दोबारा कोशिश करें।

# Red words when the window for choosing a file or folder could not be opened.
settings-common-no-chooser = Trindle फ़ाइल या फ़ोल्डर चुनने वाली विंडो नहीं खोल सका। लॉग आउट करके फिर लॉग इन करें, और दोबारा कोशिश करें।

# Cause given in red words after an action failed: the disk is full.
settings-common-why-full = डिस्क भरी हुई है।

# Cause given in red words after an action failed: the disk is read only.
settings-common-why-read-only = Trindle अभी डिस्क पर नहीं लिख सकता।

# Cause given in red words after an action failed: the part of the system that does it is not running.
settings-common-why-not-running = इसके पीछे की सेवा चल नहीं रही।

# Cause given in red words after an action failed: no answer in time.
settings-common-why-slow = जवाब देने में बहुत देर लगी। फिर कोशिश करें।

# Cause given in red words after an action failed: the password was not given.
settings-common-why-password = पासवर्ड नहीं दिया गया।

# Cause given in red words after an action failed: the account is not allowed.
settings-common-why-not-allowed = खाते से यह नहीं हो सकता।

# Cause given in red words after an action failed: something needed is missing.
settings-common-why-missing = कंप्यूटर में ज़रूरी कुछ मौजूद नहीं है।

# Red words after an action failed: { $could_not } is what could not be done and { $cause } why.
settings-common-why-then = { $could_not } { $cause }

# A list of names ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-and = { $rest } और { $last }

# Word drawn in the middle of that picture.
settings-common-ring-name = रिंग
# Word drawn in the middle of that picture.
# Shown instead of settings-common-ring-name when the desktop has the bar.
settings-common-ring-name-bar = बार

# Red words under the charge limit switch when the laptop's firmware door could not be opened; { $error } is the system's reason.
charge-no-firmware-door = Trindle लैपटॉप के चार्जिंग कंट्रोल तक नहीं पहुँच सका: { $error }

# Red words under the charge limit switch when the laptop's firmware refused the limit.
charge-firmware-refused = लैपटॉप ने चार्ज की सीमा नहीं मानी।

# Red words under the charge limit switch on a computer that cannot stop charging early.
charge-not-allowed = कंप्यूटर चार्जिंग को जल्दी रोकने नहीं देता।

# Red words under the charge limit switch when a battery setting file could not be written; { $path } is the file and { $error } the system's reason.
charge-could-not-set = { $path } सेट नहीं किया जा सका: { $error }

# Heading of the note, shown by the welcome window and the ring, to someone trying Trindle in a virtual machine.
graphics-vm-title = वर्चुअल मशीन

# Note to someone in a virtual machine that has 3D graphics; { $machine } is the machine's name.
graphics-vm-body-fast = Trindle { $machine } में चल रहा है। वहाँ यह अच्छे से काम करता है, पर वर्चुअल मशीन असली कंप्यूटर जितनी तेज़ या सहज कभी नहीं होती, इसलिए इसकी गति असली हार्डवेयर पर परखें।

# Note to someone in a virtual machine without 3D graphics; { $machine } is the machine's name.
graphics-vm-body-slow = Trindle { $machine } में 3D ग्राफ़िक्स के बिना चल रहा है। जो कुछ आम तौर पर ग्राफ़िक्स चिप बनाती है, वह सब प्रोसेसर बनाता है, इसलिए विंडो, वीडियो और वेब पेज असली कंप्यूटर से धीमे लगते हैं, और Trindle अपने एनिमेशन छोड़ देता है। अगर होस्ट कंप्यूटर कर सके, तो वर्चुअल मशीन की डिस्प्ले सेटिंग्स में 3D एक्सेलरेशन चालू करें। इससे बहुत फ़र्क पड़ता है। असली कंप्यूटर पर इसका कोई असर नहीं होता।
# Short note for the notification card, which cuts long words; { $machine } is the machine's name.
graphics-vm-notice-fast = { $machine } में चल रहा है। वर्चुअल मशीन असली कंप्यूटर से धीमी होती है, इसलिए गति असली हार्डवेयर पर परखें।
graphics-vm-notice-slow = { $machine } में 3D ग्राफ़िक्स के बिना चल रहा है, इसलिए धीमा है। वर्चुअल मशीन की डिस्प्ले सेटिंग्स में 3D एक्सेलरेशन चालू करें।

# A list of choices ends with this: { $rest } is the names before the last, { $last } the last.
settings-common-or = { $rest } या { $last }
settings-common-desktop-only = बदलने के लिए डेस्कटॉप से खोलें
