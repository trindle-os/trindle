
# machine translated (Hindi), not yet reviewed by a person.

# Name of the installer's window (what the window list and a screen reader call it).
installer-window-title = { $name } इंस्टॉल करें

# Name of the first stop on the line the mark rolls along, the welcome page.
installer-stop-welcome = स्वागत

# Name of the second stop on that line, the page where the disk is chosen.
installer-stop-disk = डिस्क

# Name of the third stop on that line, the page about encrypting the disk.
installer-stop-privacy = गोपनीयता

# Name of the fourth stop on that line, the page for the disk password.
installer-stop-password = पासवर्ड

# Name of the fifth stop on that line, the page about the person.
installer-stop-you = खाता

# Name of the sixth stop on that line, the page that says what is about to happen.
installer-stop-ready = तैयार

# Name of the seventh stop on that line, shown while the install runs.
installer-stop-installing = इंस्टॉल हो रहा है

# Name of the last stop on that line, shown when the install is done.
installer-stop-done = पूरा

# Foot of the install page, before the helper has said what it is doing.
installer-getting-ready = तैयारी हो रही है

# Red line at the foot when the installer's helper could not be started.
installer-no-start = इंस्टॉलर शुरू नहीं हो सका: { $why }

# Written to the error output when the plan sent to the helper could not be read.
installer-plan-unreadable = योजना पढ़ी नहीं जा सकी।

# Written to the error output when the plan sent to the helper could not be read, with the reason.
installer-plan-unreadable-why = योजना पढ़ी नहीं जा सकी: { $why }

# Red line at the foot when the helper stopped without saying why.
installer-stopped = इंस्टॉलेशन रुक गया। इसके बाद कुछ और नहीं लिखा गया है।

# Name of the round button at the foot that goes back a page.
installer-back = पीछे

# Name of the main button at the foot that goes to the next page.
installer-next = आगे

# Name of the main button at the foot of the Ready page that starts the install.
# SAFETY: needs a human review before it ships
installer-install = इंस्टॉल करें

# Name of the main button at the foot of the last page that restarts the computer.
installer-restart = अभी रीस्टार्ट करें

# Beside the keyboard test box on the first page.
installer-try-keyboard = कीबोर्ड आज़माएँ

# Name of the box on the first page where the person types to try the keyboard.
installer-try-keyboard-box = कीबोर्ड आज़माने के लिए लिखें

# Note beside Install after one press, when the second press writes beside another system.
# SAFETY: needs a human review before it ships
installer-arm = इंस्टॉल करने के लिए फिर क्लिक करें

# Note beside Install after one press, when the second press erases a whole disk.
# SAFETY: needs a human review before it ships
installer-arm-erase = मिटाकर इंस्टॉल करने के लिए फिर क्लिक करें

# Note beside Next on the first page while no language is chosen.
installer-missing-language = भाषा चुनें
# Note beside Next on the first page while Trindle's language is not chosen.
installer-missing-trindle-language = Trindle की भाषा चुनें

# Note beside Next on the first page while no keyboard is chosen.
installer-missing-keyboard = कीबोर्ड चुनें

# Note beside Next on the first page while no time zone is chosen.
installer-missing-time = समय क्षेत्र चुनें

# Note beside Next on the disk page while no disk is chosen.
installer-missing-disk = डिस्क चुनें

# Note beside Next on the disk page while the disks are read again, after one turned out not to be the disk shown.
installer-disks-rereading = ड्राइव दोबारा पढ़ी जा रही हैं

# Note beside Next on the disk password page while no password has been typed twice.
installer-missing-disk-password = डिस्क का एक ही पासवर्ड दो बार लिखें

# Note beside Next on the account page while the sign-in name is not good.
installer-missing-username = लॉगिन नाम लिखें

# Note beside Next on the account page while the computer's name is not good.
installer-missing-hostname = कंप्यूटर का नाम लिखें

# Note beside Next on the account page while no password has been typed twice.
installer-missing-password = पासवर्ड दो बार लिखें

# Note beside Next on the account page while neither Ring nor Bar is chosen.
installer-missing-ring-or-bar = रिंग या बार चुनें

installer-flatpak-no-browser = कोई वेब ब्राउज़र इंस्टॉल नहीं होगा

# Title of the first page.
installer-welcome-title = { $name } में आपका स्वागत है

# Head of the card for choosing the computer's language (dates, spelling, other programs), and the name of its search box.
installer-language = भाषा
# Head of the card for choosing the language of Trindle's own words (only those Trindle has), and the name of its search box.
installer-trindle-language = Trindle की भाषा

# Head of the card for choosing the keyboard, and the name of its search box.
installer-keyboard = कीबोर्ड

# Head of the card for choosing the time zone, and the name of its search box.
installer-time = समय

# Under a card's head while nothing has been chosen in its list.
installer-select = चुनें

# Title of the disk page.
installer-disks-title = { $name } के लिए डिस्क

# Sentence under the title of the disk page.
installer-disks-help = चुनी गई डिस्क पर सब कुछ बदल दिया जाता है, जब तक पहले से मौजूद चीज़ों के साथ इंस्टॉल करना न चुना जाए।

# Shown when the chosen disk is too small for the install.
installer-disks-none = Trindle को इतनी बड़ी डिस्क नहीं मिली। उसे 20 GB चाहिए।

# Name and words of the choice to erase a whole disk.
installer-disks-whole = पूरी डिस्क मिटाएँ

# Name and words of the choice to keep a partition and share the disk; it says which one.
installer-disks-share = { $what } के साथ डिस्क साझा करें

# Under the slider that decides how much of a shared partition is kept: the size each side gets.
installer-disks-split = { $kept } अभी जो है उसके लिए छोड़ा गया है, और { $mine } Trindle के लिए है

# A partition or disk with its size, such as the name of a disk and how big it is.
installer-named-size = { $name }, { $size }

# Name of a partition with nothing on it.
installer-empty-space = खाली जगह

# Names run together in a list, the last one after the word and.
installer-list-and = { $rest } और { $last }

# Under a disk's name: what is on it.
installer-disk-has = इस पर { $list } है

# Under a disk's name: what is on it, when it is encrypted.
installer-disk-has-encrypted = इस पर { $list } है, एन्क्रिप्टेड

# Under a disk's name: it holds an encrypted system Trindle cannot read.
installer-disk-has-encrypted-system = इस पर एक एन्क्रिप्टेड सिस्टम है

# Under a disk's name: there is nothing on it.
installer-disk-empty = खाली

# Under a disk's name: it holds files but no system Trindle knows.
installer-disk-has-files = इस पर फ़ाइलें हैं, पर कोई ऐसा सिस्टम नहीं जिसे Trindle पहचानता हो

# Head of the card with the choice about a swap file, with the size of this computer's memory.
installer-swap-title = स्वैप फ़ाइल, { $gb } GB

# Name of the switch that makes a swap file.
installer-swap-switch = स्वैप फ़ाइल बनाएँ

# Name of the card on the account page that asks whether to put Flatpak on; Yes and No follow it. Nothing is chosen at first.
installer-flatpak = Flatpak इंस्टॉल करें

# The two answers to that card's question.
installer-flatpak-yes = हाँ
installer-flatpak-no = नहीं

# An answer's whole name for a screen reader, for either question on the account page: { $question } is the card's name, { $answer } is Yes or No.
installer-answer-said = { $question }: { $answer }

# Under the swap file's head when Secure Boot is on.
installer-swap-secure-boot = Secure Boot चालू है, इसलिए हाइबरनेट नहीं हो सकता, पर मेमोरी कम पड़ने पर स्वैप फ़ाइल फिर भी काम आती है। यह तभी बनती है जब डिस्क पर बहुत जगह हो।

# Title of the page about encrypting the disk.
installer-privacy-title = डिस्क एन्क्रिप्शन

# Head of the card with the three choices.
installer-privacy-locked = डिस्क लॉक

# Name and words of the choice not to encrypt the disk.
installer-privacy-none = एन्क्रिप्ट न करें

# Name and words of the choice to encrypt the disk with a password typed at start-up.
installer-privacy-password = एन्क्रिप्ट करें, चालू होने पर पासवर्ड माँगें

# Name and words of the choice to encrypt the disk and let the computer's TPM chip unlock it.
installer-privacy-chip-choice = एन्क्रिप्ट करें, TPM चिप से खोलें

# Head of the card about the TPM chip.
installer-privacy-about = TPM चिप

# In the card about the chip, on a computer that has one.
installer-privacy-chip = कंप्यूटर में TPM चिप है। इंस्टॉल के बाद पहली बार चालू होने पर, चिप सेट अप होते समय, एक बार पासवर्ड माँगा जाता है। उसके बाद चिप डिस्क खोल देती है। पासवर्ड संभालकर रखें। चिप बदलने या डिस्क दूसरे कंप्यूटर में ले जाने पर उसकी ज़रूरत होगी।

# In the card about the chip, on a computer that has none Trindle can use.
installer-privacy-no-chip = कंप्यूटर में Trindle के इस्तेमाल लायक कोई TPM चिप नहीं है, इसलिए हर बार चालू होने पर पासवर्ड माँगा जाता है।

# Title of the disk password page.
installer-disk-title = डिस्क का पासवर्ड

# Head of the card with the disk password boxes, and the name of the first box.
installer-disk-password = डिस्क का पासवर्ड

# Name of the round button that makes up a passphrase.
installer-disk-suggest = पासफ़्रेज़ सुझाएँ

# Label and name of the second box of a password, where it is typed again.
installer-same-again = पासवर्ड दोबारा लिखें

# Red line under the password boxes when the two do not match.
installer-mismatch = दोनों पासवर्ड मेल नहीं खाते।

# Head of the card that tells the person to write the password down.
installer-disk-write-down = कागज़ पर प्रति

# Words in that card.
installer-disk-write-down-text = पासवर्ड को कागज़ पर लिखकर कंप्यूटर से दूर किसी सुरक्षित जगह रखें। इसके बिना डिस्क कभी कोई नहीं खोल सकता। वापस अंदर आने का कोई रास्ता नहीं है। चार आम शब्दों का पासफ़्रेज़ लिखना आसान और अंदाज़ा लगाना मुश्किल होता है।

# Title of the account page.
installer-you-title = उपयोगकर्ता खाता

# Head of the card with the name boxes.
installer-account = नाम

# Label and name of the box for the person's name.
installer-your-name = पूरा नाम

# Grey example words in the empty Full name, Login name and Computer name boxes: a made-up person's name, then a login name in a-z.
installer-your-name-example = राम कुमार
installer-user-name-example = ram
installer-host-name-example = laptop

# Label and name of the box for the sign-in name.
installer-user-name = लॉगिन नाम

# Label and name of the box for the computer's name.
installer-host-name = कंप्यूटर का नाम

# Head of the card with the password boxes.
installer-your-password = पासवर्ड

# Label and name of the first password box.
installer-password = पासवर्ड

# Label of the strength meter and the name a screen reader gives it.
installer-strength = पासवर्ड की मज़बूती

# Red line under the account boxes: the sign-in name is empty.
installer-user-needed = लॉगिन नाम लिखें।

# Red line under the account boxes: a name is too long.
installer-name-too-long = वह नाम बहुत लंबा है।

# Red line under the account boxes: the sign-in name does not start with a small letter.
installer-user-start = a-z के अक्षर से शुरू करें।

# Red line under the account boxes: the sign-in name uses letters it may not.
installer-user-letters = केवल a-z, 0-9, - और _ इस्तेमाल करें।

# Red line under the account boxes: the sign-in name belongs to the system.
installer-user-taken = वह नाम सिस्टम पहले से इस्तेमाल करता है।

# Red line under the account boxes: the computer's name is empty.
installer-host-needed = कंप्यूटर को नाम दें।

# Red line under the account boxes: the computer's name uses letters it may not.
installer-host-letters = केवल अक्षर, अंक और - इस्तेमाल करें।

# Under the strength meter: how long a computer would take to guess the password, when it is at once.
installer-guess-now = तुरंत अंदाज़ा लग जाता है।

# Under the strength meter: how long a computer would take to guess the password, in minutes.
installer-guess-minutes =
    { $n ->
        [one] लगभग { $n } मिनट में अंदाज़ा लग जाता है।
       *[other] लगभग { $n } मिनट में अंदाज़ा लग जाता है।
    }

# Under the strength meter: how long a computer would take to guess the password, in hours.
installer-guess-hours =
    { $n ->
        [one] लगभग { $n } घंटे में अंदाज़ा लग जाता है।
       *[other] लगभग { $n } घंटे में अंदाज़ा लग जाता है।
    }

# Under the strength meter: how long a computer would take to guess the password, in days.
installer-guess-days =
    { $n ->
        [one] लगभग { $n } दिन में अंदाज़ा लग जाता है।
       *[other] लगभग { $n } दिन में अंदाज़ा लग जाता है।
    }

# Under the strength meter: how long a computer would take to guess the password, in years.
installer-guess-years =
    { $n ->
        [one] अंदाज़ा लगाने में लगभग { $n } साल लगेगा।
       *[other] अंदाज़ा लगाने में लगभग { $n } साल लगेंगे।
    }

# Under the strength meter: the password is too strong to guess in any time worth saying.
installer-guess-never = अंदाज़ा लगाने में पूरे दर्ज इतिहास से भी ज़्यादा समय लगेगा।

# Title of the Ready page.
installer-ready-title = इंस्टॉल के लिए तैयार

# Head of the card about security updates.
installer-ready-security = सुरक्षा अपडेट

# In the card about security updates.
installer-ready-security-text = { $name } हर दिन Debian के सुरक्षा सुधार इंस्टॉल करता है। सेटिंग्स, कंप्यूटर के बारे में बंद करें।
installer-ready-notice = GNU GPL संस्करण 3 के अंतर्गत मुफ़्त ओपन सोर्स सॉफ़्टवेयर, बिना किसी वारंटी के।

# Sentence under the title when a whole disk will be replaced.
# SAFETY: needs a human review before it ships
installer-ready-replaced = { $disk } पर सब कुछ बदल दिया जाएगा।

# Sentence under the title when the install goes beside what is there.
installer-ready-kept = { $part } पर सब कुछ रखा जाएगा, पर पहले उसका बैकअप ले लें। उसे छोटा करते समय बिजली जाने पर फ़ाइलें खो सकती हैं।

# Sentence under the title when no disk has been chosen.
installer-ready-none = कोई डिस्क नहीं चुनी गई

# Name of a row in the list: the whole disk will be used.
installer-ready-whole = पूरी { $disk }

# Words of that row.
# SAFETY: needs a human review before it ships
installer-ready-whole-text = उस पर सब कुछ { $name } से बदल दिया जाता है।

# Name of a row in the list: the install goes beside a partition.
installer-ready-beside = { $part } के बगल में

# Words of that row.
installer-ready-beside-text = { $part } घटकर { $size } रह जाता है, और खाली हुई जगह में { $name } इंस्टॉल होता है।

# Name of a row in the list when no disk is chosen.
installer-ready-no-disk = कोई डिस्क नहीं

# Words of that row.
installer-ready-no-disk-text = एक डिस्क चुनें।

# Name of a row in the list: the disk will not be encrypted.
installer-ready-plain = एन्क्रिप्टेड नहीं

# Words of that row.
installer-ready-plain-text = जो भी डिस्क निकाल ले, वह उसे पढ़ सकता है।

# Name of a row in the list: the disk will be encrypted.
installer-ready-locked = एन्क्रिप्टेड

# Words of that row when a password is typed at each start.
installer-ready-locked-password = हर बार चालू होने पर पासवर्ड लिखा जाता है।

# Words of that row when the TPM chip unlocks the disk.
installer-ready-locked-chip = पासवर्ड एक बार लिखा जाता है, फिर TPM चिप डिस्क खोल देती है।

# Added to the end of the disk's row on the last page when a swap file is to be made, with its size in GB.
installer-ready-swap = साथ में { $gb } GB की स्वैप फ़ाइल।

# Under the choice to let the TPM chip unlock the disk, on a computer with no usable chip.
installer-privacy-chip-off = ऐसी TPM चिप चाहिए जिसे Trindle इस्तेमाल कर सके।

# In the card about the chip when the disk is not being encrypted, on a computer that has a chip.
installer-privacy-chip-none = कंप्यूटर में TPM चिप है, जो एन्क्रिप्ट की गई डिस्क खोल सकती है।

# In the card about the chip when the disk is not being encrypted, on a computer with no chip Trindle can use.
installer-privacy-no-chip-none = कंप्यूटर में Trindle के इस्तेमाल लायक कोई TPM चिप नहीं है।

# Words of the language row: Trindle's language (its own name), the keyboard and the time zone chosen.
installer-ready-language = Trindle { $trindle } में, { $keyboard } कीबोर्ड, { $zone } समय।

# Title of the page shown while the install runs.
installer-installing-title = { $name } इंस्टॉल हो रहा है

# Head of the card that holds the short tour.
installer-tour = एक छोटा दौरा

# Title of the last page.
installer-done-title = { $name } इंस्टॉल हो गया

# Head of the card that repeats the warning about the disk password.
installer-done-keep = डिस्क का पासवर्ड

# In that card when the TPM chip unlocks the disk.
installer-keep-chip = डिस्क एन्क्रिप्टेड है। पहली बार चालू होने पर, चिप सेट अप होते समय, डिस्क का पासवर्ड एक बार माँगा जाता है, फिर डिस्क अपने-आप खुलती है। पासवर्ड को कागज़ पर लिखकर कंप्यूटर से दूर किसी सुरक्षित जगह रखें। इसके बिना डिस्क कभी कोई नहीं खोल सकता।

# In that card when the password is typed at each start.
installer-keep-password = डिस्क एन्क्रिप्टेड है। अगर अभी तक नहीं लिखा, तो डिस्क का पासवर्ड कागज़ पर लिखकर कंप्यूटर से दूर किसी सुरक्षित जगह रखें। इसके बिना डिस्क कभी कोई नहीं खोल सकता।

# Title of the first slide.
installer-slide-ring = सब कुछ एक घेरे में
# Title of the first slide.
# Shown instead of installer-slide-ring when the desktop has the bar.
installer-slide-ring-bar = सब कुछ एक मेनू में

# Words of the first slide.
installer-slide-ring-text = रिंग खोलने के लिए पॉइंटर को स्क्रीन के किनारे ले जाकर क्लिक करें। प्रोग्राम बाहर की ओर होते हैं, और समय तथा स्विच बीच में।
# Words of the first slide.
# Shown instead of installer-slide-ring-text when the desktop has the bar.
installer-slide-ring-text-bar = मेनू खोलने के लिए बार के बाएँ सिरे का बटन या Super कुंजी दबाएँ। प्रोग्राम मेनू में होते हैं, और उनके पास आवाज़ और चमक के स्लाइडर तथा स्विच।

# Title of the second slide.
installer-slide-snapshots = बिगड़े अपडेट को पलटें

# Words of the second slide.
installer-slide-snapshots-text = Trindle हर सॉफ़्टवेयर बदलाव से पहले और बाद में सिस्टम का स्नैपशॉट लेता है। सेटिंग्स में, या कंप्यूटर शुरू न हो तो बूट मेनू से, सिस्टम को उनमें से किसी पर भी लौटाएँ।

# Title of the third slide.
installer-slide-apps = ऐप्स जो रास्ते में नहीं आते

# Words of the third slide.
installer-slide-apps-text = Flathub के ऐप, Debian के अपने ऐप, AppImage और सॉफ़्टवेयर स्रोत सब एक जगह हैं, ऐसे बैकअप के साथ जिन्हें दूसरे कंप्यूटर पर ले जाया जा सकता है।

# Title of the fourth slide.
installer-slide-yours = अपने हिसाब से बनाएँ

# Words of the fourth slide.
installer-slide-yours-text = हल्का या गहरा चुनें, ध्वनियाँ चुनें, और ऐसा क्लिपबोर्ड इस्तेमाल करें जो कॉपी की गई चीज़ें याद रखता है।

# Title of the fifth slide.
installer-slide-small = छोटा और शांत

# Words of the fifth slide.
installer-slide-small-text = डेस्कटॉप बहुत कम मेमोरी लेता है और कुछ सेकंड में शुरू हो जाता है, इसलिए पुराना लैपटॉप फिर से नया लगता है।

# Title of the tour slide about the ring.
installer-tour-ring = रिंग ही पूरा डेस्कटॉप है

# Note on the ring picture, at the corner of the screen.
installer-tour-ring-corner = स्क्रीन के किनारे पर क्लिक करें और रिंग खुल जाती है

# Note on the ring picture, at the time.
installer-tour-ring-time = बीच में समय और तारीख़ है

# Note on the ring picture, at the programs.
installer-tour-ring-programs = प्रोग्राम बाहर की ओर हैं

# Note on the ring picture, at the switches.
installer-tour-ring-switches = आवाज़, स्क्रीन, सभी ऐप्स, जगाए रखने और बंद करने के स्विच

# Title of the tour slide about Settings.
installer-tour-settings = सेटिंग्स, सीधे शब्दों में

# Note on the Settings picture, at Network.
installer-tour-settings-network = नेटवर्क में वाई-फ़ाई नेटवर्क से जुड़ें

# Note on the Settings picture, at the light or dark choice.
installer-tour-settings-dark = हल्का या गहरा, जब चाहें

# Note on the Settings picture, at the colours.
installer-tour-settings-colours = बीस रंग, या कोई और लिखें

# Title of the tour slide about Apps.
installer-tour-apps = ऐप्स, बाकी सब के लिए

# Note on the Apps picture, at the list.
installer-tour-apps-many = Flathub और Debian से हज़ारों मुफ़्त प्रोग्राम

# Note on the Apps picture, at updates.
installer-tour-apps-updates = सबके अपडेट, Trindle के भी

# Title of the tour slide about voice control.
installer-tour-voice = कंप्यूटर से बात करें

# Note on the voice picture, at where voice control lives.
installer-tour-voice-where = आवाज़ से नियंत्रण सेटिंग्स, फिर रिंग में है
# Note on the voice picture, at where voice control lives.
# Shown instead of installer-tour-voice-where when the desktop has the bar.
installer-tour-voice-where-bar = आवाज़ से नियंत्रण सेटिंग्स, फिर बार में है

# Note on the voice picture, at the button that adds voice.
installer-tour-voice-add = एक बार "आवाज़ से नियंत्रण जोड़ें" दबाएँ। डाउनलोड लगभग 150 MB का है और कुछ मिनट लेता है

# Note on the voice picture, about what to say.
installer-tour-voice-say = फिर रिंग के बीच में टैप करें और किसी ऐप का नाम, “तेज़” या “वाई-फ़ाई सेटिंग्स” बोलें
# Note on the voice picture, about what to say.
# Shown instead of installer-tour-voice-say when the desktop has the bar.
installer-tour-voice-say-bar = फिर मेनू बटन को दबाए रखें और किसी ऐप का नाम, “तेज़” या “वाई-फ़ाई सेटिंग्स” बोलें

# Note on the voice picture, about where speech is understood.
installer-tour-voice-private = बोली कंप्यूटर पर ही समझी जाती है और कभी कहीं और नहीं भेजी जाती

# Title of the tour slide about snapshots.
installer-tour-snapshots = बदलाव से पहले की स्थिति पर लौटें

# Note on the snapshots picture, about when a snapshot is taken.
installer-tour-snapshots-before = Trindle हर अपडेट से पहले स्नैपशॉट लेता है

# Note on the snapshots picture, about going back.
installer-tour-snapshots-back = कुछ बिगड़े, तो बूट मेनू से पहले जैसी स्थिति पर लौटें

# Name of the picture of the ring, and the head of its card.
installer-live-caption = रिंग, जिसमें सब कुछ है
# Name of the picture of the bar with its menu open, and the head of its card, when the bar is chosen.
installer-live-caption-bar = बार, अपने मेनू के साथ

# Head of the card with the three first things to do.
installer-live-begin = शुरुआत

# Name of the first thing to do.
installer-live-open = रिंग खोलें
# Name of the first thing to do when the bar is chosen: its menu.
installer-live-open-bar = मेनू खोलें

# Name of the second thing to do.
installer-live-speak = आवाज़ से नियंत्रण इस्तेमाल करें

# Name of the third thing to do.
installer-live-tab = सब कुछ रिंग में
# Name of the third thing to do when the bar is chosen.
installer-live-tab-bar = सब कुछ मेनू में

# The choice of the dark look.
installer-live-dark = गहरा

# The choice of the light look.
installer-live-light = हल्का

# Name the screen reader gives to the choice between dark and light.
installer-live-look = हल्का या गहरा

# Name of the round button that closes this window and, with the ring, opens it.
installer-live-around = पहले इधर-उधर देखें

# Name of the main button that opens the installer.
installer-live-install = { $name } इंस्टॉल करें

# Foot of the install page while room is made on the disk.
installer-step-room = डिस्क का विभाजन हो रहा है

# Foot of the install page while the disk is prepared.
installer-step-prepare = डिस्क तैयार की जा रही है

# Foot of the install page while a place is made beside another system.
installer-step-place = Trindle के लिए विभाजन बन रहे हैं

# Foot of the install page while the disk is looked at.
installer-step-check = देखा जा रहा है कि डिस्क पर पहले से क्या है

# Foot of the install page while another system is made smaller.
installer-step-smaller = दूसरे सिस्टम को छोटा किया जा रहा है

# Foot of the install page while the disk is encrypted.
installer-step-lock = डिस्क एन्क्रिप्ट हो रही है

# Foot of the install page while the TPM chip is set up.
installer-step-chip = TPM चिप सेट की जा रही है

# Foot of the install page while the system is copied.
installer-step-copy = Trindle को डिस्क पर कॉपी किया जा रहा है

# Foot of the install page while settings are written.
installer-step-settings = सेटिंग्स लिखी जा रही हैं

# Foot of the install page while the person's account is made.
installer-step-account = खाता बनाया जा रहा है

# Foot of the install page while the stick's own parts are taken out.
installer-step-live-parts = सिर्फ़ USB स्टिक के लिए ज़रूरी फ़ाइलें हटाई जा रही हैं

# Foot of the install page while Flatpak is put in from the stick, when it was chosen.
installer-step-flatpak = Flatpak जोड़ा जा रहा है

# Foot of the install page while the start-up files are made.
installer-step-startup = शुरू होने की फ़ाइलें बनाई जा रही हैं

# Foot of the install page while the boot menu is set up.
installer-step-boot = बूट मेनू सेट किया जा रहा है

# Foot of the install page while snapshots are set up.
installer-step-snapshots = स्नैपशॉट सेट किए जा रहे हैं

# Foot of the install page at the very end.
installer-step-finishing = पूरा किया जा रहा है

# Red line at the foot: a program the installer runs could not start.
installer-run-no-start = { $program } शुरू नहीं हो सका: { $why }

# Red line at the foot: a program the installer runs did not finish.
installer-run-failed = { $program } पूरा नहीं हुआ। { $why }

# Red line at the foot: a file could not be written.
installer-write-failed = { $path } लिखी नहीं जा सकी: { $why }

# Red line at the foot: something given as a disk is not one.
installer-not-a-disk = { $dev } डिस्क नहीं है।

# Red line at the foot: something given as a disk is not on this computer.
installer-not-a-disk-here = { $dev } डिस्क नहीं है।

# Red line at the foot: no disk was chosen.
installer-no-disk-chosen = कोई डिस्क नहीं चुनी गई।

# Red line at the foot: the sign-in name cannot be used.
installer-bad-username = Trindle वह लॉगिन नाम इस्तेमाल नहीं कर सकता।

# Red line at the foot: the computer's name cannot be used.
installer-bad-hostname = वह कंप्यूटर का नाम Trindle इस्तेमाल नहीं कर सकता।

# Red line at the foot: the language cannot be used.
installer-bad-language = यह भाषा Trindle इस्तेमाल नहीं कर सकता।

# Red line at the foot: the keyboard cannot be used.
installer-bad-keyboard = यह कीबोर्ड Trindle इस्तेमाल नहीं कर सकता।

# Red line at the foot: the time zone cannot be used.
installer-bad-timezone = यह समय क्षेत्र Trindle इस्तेमाल नहीं कर सकता।

# Red line at the foot: the person's name has something that cannot be written.
installer-bad-fullname = उस नाम में ऐसा अक्षर है जिसे Trindle इस्तेमाल नहीं कर सकता।

# Red line at the foot: a password has a line break in it.
installer-bad-password = पासवर्ड में नई पंक्ति नहीं हो सकती।

# Red line at the foot: the second half of the installer was not started as root.
installer-needs-root = इंस्टॉलर के दूसरे हिस्से को root के रूप में चलना होगा।

# Red line at the foot: there is no boot partition to share.
installer-no-boot-partition = डिस्क में साझा करने के लिए बूट पार्टीशन नहीं है, इसलिए Trindle को पहले से मौजूद चीज़ों के साथ इंस्टॉल नहीं किया जा सकता।

# Red line at the foot: the partition just made cannot be found.
installer-new-part-missing = Trindle को नया पार्टीशन नहीं मिला।

# Red line at the foot: the size of a partition cannot be read.
installer-size-unreadable = { $part } का आकार नहीं पढ़ा जा सका।

# Red line at the foot: a partition of this kind cannot be made smaller.
installer-cannot-shrink = Trindle { $fs } पार्टीशन छोटे नहीं कर सकता।

# Red line at the foot: a partition of a kind that is not known cannot be made smaller.
installer-cannot-shrink-unknown = Trindle अज्ञात प्रकार के पार्टीशन को छोटा नहीं कर सकता।

# Red line at the foot: encrypting needs a password and there is none.
installer-disk-password-needed = डिस्क को एन्क्रिप्ट करने के लिए पासवर्ड चाहिए।
# Red line under the disk password boxes, and at the foot: with the chip and PIN, a password of 4 to 12 digits would be taken for the PIN at start-up.
installer-disk-password-like-pin = केवल 4 से 12 अंकों का पासवर्ड PIN माना जाएगा।

# Red line at the foot: the copy of the system could not start.
installer-copy-no-start = सिस्टम कॉपी नहीं हो सका: { $why }

# Red line at the foot: the copy of the system failed.
installer-copy-failed = सिस्टम कॉपी नहीं हो सका। { $why }

# Red line at the foot: there is not enough room for a swap file.
installer-swap-no-room = स्वैप फ़ाइल के लिए काफ़ी जगह नहीं है।

# Under the swap file switch when the chosen disk or space is too small for one; the switch is then off and cannot be turned on.
installer-swap-too-small = जगह स्वैप फ़ाइल के लिए बहुत छोटी है।

# Red line at the foot: the swap file's place on the disk cannot be read.
installer-swap-unreadable = Trindle यह नहीं पढ़ सका कि स्वैप फ़ाइल डिस्क पर कहाँ है।

# Red line at the foot: the new partitions could not be named in the table of disks.
installer-fstab-unidentified = Trindle नए पार्टीशन पहचान नहीं सका।

# Red line at the foot: the time zone could not be set.
installer-timezone-failed = समय क्षेत्र सेट नहीं हो सका: { $why }

# Red line at the foot: the boot menu could not be installed.
installer-boot-failed = Trindle बूट मेनू इंस्टॉल नहीं कर सका।

# Name of that button after one press, when a second press goes ahead.
installer-sure = इंस्टॉल की पुष्टि करें

# Note on the ring picture, at the tab at the edge.
installer-tour-ring-foot = देखें क्या खुला है, क्लिपबोर्ड इस्तेमाल करें, और एक बटन से डेस्कटॉप दिखाएँ

# Red line at the foot: the chosen disk is the stick Trindle started from.
installer-disk-is-stick = { $dev } वह स्टिक है जिससे Trindle चल रहा है।

# Red words under the disk, back on the disk page: something on the chosen disk is mounted, swapped to or open.
installer-disk-in-use = { $dev } उपयोग में है। जो उसे उपयोग कर रहा है उसे बंद करें, फिर उसे दोबारा चुनें।

# Said beside how far the install has got, once it has started.
installer-started = इंस्टॉल हो रहा है

# The button that ends an install under way.
installer-halt = रोकें

# Beside Stop after its first press.
installer-halt-sure = इंस्टॉल रोकें? डिस्क की पुरानी सामग्री पहले ही जा चुकी है।

# While an install is being stopped.
installer-halting = रोका जा रहा है

# When Stop could not let go of the disk.
installer-halt-stuck = Trindle डिस्क को छोड़ नहीं सका। दोबारा कोशिश करने के लिए कंप्यूटर को रीस्टार्ट करें।

# The copy is done and the person is still answering.
installer-step-waiting = कॉपी हो गया। उत्तरों का इंतज़ार है।

installer-already-running = एक और इंस्टॉलर पहले से चल रहा है।

# Shown beside the disabled Next button on the first page, and as the reason the install will not start, when the computer has under 1 GB of memory.
installer-memory-short = Trindle को कम से कम 1 GB मेमोरी चाहिए, और कंप्यूटर में इससे कम है।

# Shown beside the disabled Next button on the privacy page, and as the reason the install will not start, when the disk is to be encrypted on a computer that did not start by UEFI.
installer-lock-needs-uefi = डिस्क एन्क्रिप्शन के लिए UEFI से शुरू होना ज़रूरी है, जो कंप्यूटर इस्तेमाल नहीं करता।

# Red words when the Windows partition chosen to share the disk was hibernated or left in Windows' fast start-up; { $part } is the partition.
installer-windows-asleep = { $part } पर Windows हाइबरनेट था या फ़ास्ट स्टार्ट-अप के साथ बंद किया गया था। अब उसे छोटा करने पर उसकी फ़ाइलें खो सकती हैं। Windows शुरू करें, रीस्टार्ट चुनें, फिर दोबारा कोशिश करें।

# Red words on the last page when the snapshots could not be set up; { $why } is the reason.
installer-snapshots-failed = Trindle इंस्टॉल हो गया है, लेकिन वह स्नैपशॉट सेट अप नहीं कर सका: { $why }

# Red words on the last page when the boot menu could not be made after setting up snapshots; { $why } is the reason.
installer-snapshots-menu-failed = Trindle इंस्टॉल हो गया है, लेकिन वह स्नैपशॉट को बूट मेनू में नहीं जोड़ सका: { $why }

# Head of the card on the last page that lists what could not be done.
installer-done-problems = सब कुछ सेट अप नहीं हो सका

# Red line under the disk password boxes: the computer gave no random numbers, so no passphrase could be made.
installer-suggest-failed = Trindle पासफ़्रेज़ नहीं बना सका। कोई और लिखें।

# Red words on the disk page: the disk was swapped for another after the list was read.
installer-disk-changed = { $dev } वह डिस्क नहीं है जो दिखाई गई थी। डिस्क फिर से चुनें।

# Note under a disk, and the red line at the foot if it is tried anyway: the computer's firmware is 32-bit, which starts only one system by itself, so Trindle cannot share a disk there.
installer-whole-disk-only = फ़र्मवेयर 32-बिट है, इसलिए Trindle को पूरी डिस्क चाहिए।

# Red line at the foot: a disk with an old-style partition table cannot be shared with.
installer-no-gpt = { $dev } पर GPT पार्टीशन टेबल नहीं है, इसलिए उस पर पहले से मौजूद चीज़ों के साथ Trindle इंस्टॉल नहीं हो सकता।

# Red line at the foot: the boot partition on the disk is too small to share.
installer-boot-partition-small = डिस्क का बूट पार्टीशन साझा करने के लिए बहुत छोटा है, इसलिए Trindle को पहले से मौजूद चीज़ों के साथ इंस्टॉल नहीं किया जा सकता।

# Note on the last page: the swap file was not made, with why.
installer-swap-failed = Trindle इंस्टॉल हो गया है, पर स्वैप फ़ाइल नहीं बना सका: { $why }

# Red line at the foot: a partition's identity could not be read after it was made.
installer-uuid-missing = सेट अप करने के बाद Trindle { $dev } की पहचान नहीं कर सका।

# Words on the last page: the disk that will be replaced, with what it holds.
installer-ready-replaced-known = { $disk } पर सब कुछ बदल दिया जाएगा ({ $holds })।

# A disk named with its model and size, then its place such as /dev/sda.
installer-disk-named = { $what }, { $dev }

# Red line at the foot: a program the installer runs stopped before it had all it was given.
installer-run-stopped = { $program } पूरा होने से पहले रुक गया: { $why }

# Red words on the last page: the TPM chip could not be set up to open the disk, so the disk password is asked for at every start.
installer-chip-not-set-up = TPM चिप सेट अप नहीं हो सकी, इसलिए कंप्यूटर चालू होने पर हर बार डिस्क अपना पासवर्ड माँगती है।

# Red words on the last page: the keyboard for the disk password screen could not be set, so it may be the American one.
installer-start-keyboard-failed = Trindle इंस्टॉल हो गया है, पर डिस्क पासवर्ड स्क्रीन पर अमेरिकी कीबोर्ड हो सकता है।

# Red words on the last page: the login screen could not be switched on; { $why } is the reason.
installer-login-screen-failed = Trindle इंस्टॉल हो गया है, पर लॉगिन स्क्रीन चालू नहीं हो सकी: { $why }

# Red words on the last page: Flatpak was chosen and could not be put in; { $why } is the reason. It can be switched on later in Apps.
installer-flatpak-failed = Trindle इंस्टॉल हो गया, पर Flatpak जोड़ा नहीं जा सका: { $why }

# Red words on the last page: Flatpak is on, but its parts could not be marked to go with it when it is switched off; { $why } is the reason.
installer-flatpak-parts-kept = Flatpak जोड़ा गया, पर बंद करने पर उसके हिस्से रह जाएँगे: { $why }

# Red words on the last page: Trindle could not be set to take its own updates; { $why } is the reason.
installer-updates-held = Trindle इंस्टॉल हो गया है, पर वह अभी अपने अपडेट नहीं लेगा: { $why }

# Red words on the last page: daily snapshots of the home folder could not be switched on.
installer-home-snapshots-failed = Trindle इंस्टॉल हो गया है, पर होम फ़ोल्डर के रोज़ाना स्नैपशॉट बंद हैं। उन्हें सेटिंग्स, स्नैपशॉट में चालू करें।

# Red words on the last page: Trindle could not be added to the computer's own start-up list; { $why } is the reason.
installer-firmware-entry-failed = Trindle इंस्टॉल हो गया है, पर वह कंप्यूटर की स्टार्ट-अप सूची में खुद को नहीं जोड़ सका: { $why }

# Red line: the account the stick ran as could not be removed from the new system, so the install stopped.
installer-live-account-left = स्टिक का खाता { $user } नए सिस्टम से नहीं हटाया जा सका।

# Under the swap file's switch when a size smaller than memory is chosen.
installer-swap-no-hibernate = कंप्यूटर की मेमोरी से छोटी है, इसलिए हाइबरनेट नहीं हो सकेगा।

# In the swap size list: the size of the computer's memory, which hibernating needs.
installer-swap-size-hibernate = { $gb } GB, हाइबरनेट के लिए काफ़ी

# In the swap size list: a smaller size.
installer-swap-size = { $gb } GB

# Tip of the swap size list.
installer-swap-size-tip = स्वैप फ़ाइल का आकार

# Why logind holds off sleep and shutting down while the installer changes the disk (shown by systemd-inhibit --list).
installer-power-held = Trindle इंस्टॉल हो रहा है

# Shown on the disk page when no disk can be used: none was found, or none is big enough.
installer-disks-hidden = Trindle को कोई इस्तेमाल करने लायक डिस्क नहीं मिली। उसे 20 GB चाहिए। कुछ लैपटॉप डिस्क छिपा देते हैं: BIOS में स्टोरेज मोड AHCI करें। अगर उस पर Windows है, तो पहले Windows को AHCI के लिए तैयार करें, वरना वह शुरू नहीं होगा।

# Red words on the last page: Flatpak's packages on the stick could not be read.
installer-flatpak-list-bad = स्टिक पर Flatpak के पैकेज पढ़े नहीं जा सकते

# Red words on the last page: the stick's copy of Flatpak's packages could not be taken off the new system; { $why } is the reason.
installer-flatpak-copy-kept = Trindle इंस्टॉल हो गया, पर स्टिक की Flatpak कॉपी अब भी डिस्क पर है: { $why }


# Name of the choice to encrypt the disk and let the computer's TPM chip unlock it once a PIN is typed at start-up.
installer-privacy-chip-pin-choice = एन्क्रिप्ट करें, TPM चिप और PIN से खोलें

# In the card about the chip, on a computer that has one, when the chip and PIN is chosen.
installer-privacy-chip-pin = कंप्यूटर में TPM चिप है। इंस्टॉल के बाद पहली बार चालू होने पर, चिप सेट अप होते समय, एक बार पासवर्ड माँगा जाता है। उसके बाद PIN लिखने पर चिप डिस्क खोल देती है, और कुछ गलत PIN के बाद खुद को लॉक कर लेती है। पासवर्ड संभालकर रखें। PIN भूलने, चिप बदलने या डिस्क दूसरे कंप्यूटर में ले जाने पर उसकी ज़रूरत होगी।

# Label and name of the box for the PIN the chip asks for at start-up.
installer-pin = PIN

# Label and name of the second box, where the PIN is typed again.
installer-pin-again = PIN फिर लिखें

# Red line under the PIN boxes when the PIN is not 6 to 12 digits.
installer-pin-digits = PIN में 6 से 12 अंक होने चाहिए।

# Red line under the PIN boxes when the two do not match.
installer-pin-mismatch = दोनों PIN मेल नहीं खाते।

# Note beside Next on the disk password page while no PIN has been typed twice.
installer-missing-pin = वही PIN दो बार लिखें

# Red line at the foot: the chip and PIN was chosen and there is no PIN of 6 to 12 digits.
installer-pin-needed = चिप के लिए 6 से 12 अंकों का PIN चाहिए।

# Words of the encryption row on the last page when the TPM chip unlocks the disk once the PIN is typed.
installer-ready-locked-chip-pin = पासवर्ड एक बार लिखा जाता है, फिर TPM चिप PIN से डिस्क खोल देती है।

# In the card on the last page when the TPM chip unlocks the disk with a PIN.
installer-keep-chip-pin = डिस्क एन्क्रिप्टेड है। पहली बार चालू होने पर, चिप सेट अप होते समय, डिस्क का पासवर्ड एक बार माँगा जाता है, फिर चिप PIN से डिस्क खोलती है। पासवर्ड को कागज़ पर लिखकर कंप्यूटर से दूर किसी सुरक्षित जगह रखें। इसके बिना डिस्क कभी कोई नहीं खोल सकता।

# Words of the desktop row on the last page (its name is Ring or Bar) when Flatpak is to be added.
installer-ready-flatpak = Flatpak के साथ।

# Words of the desktop row on the last page when Flatpak is not to be added.
installer-ready-no-flatpak = Flatpak के बिना।

## Beta note on the first page

# Heading of the beta note on the first page, above the line asking for feedback.
installer-beta-title = Trindle बीटा
# Line under the beta heading.
installer-beta-line = आपकी प्रतिक्रिया का बहुत स्वागत है।
# Button in the beta note that opens the report window.
installer-beta-send = समस्या बताएँ या फ़ीडबैक दें
installer-privacy-chip-bios = UEFI स्टार्ट-अप चाहिए।
installer-privacy-chip-32 = 64-बिट UEFI स्टार्ट-अप चाहिए।
installer-chip-needs-64 = TPM चिप को 64-बिट UEFI स्टार्ट-अप चाहिए, जो कंप्यूटर में नहीं है।
