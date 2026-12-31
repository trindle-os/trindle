# machine translated (Hindi), not yet reviewed by a person.

# Name of the About page in the Settings side bar and its title.
settings-about-title = कंप्यूटर के बारे में

# Words the Settings search matches the About page by, in lower case.
settings-about-keywords = होस्टनाम कंप्यूटर का नाम नेटवर्क नाम जानकारी सिस्टम संस्करण मेमोरी प्रोसेसर डिस्क ग्राफ़िक्स स्क्रीन मॉडल कर्नेल गतिविधि चल रहे प्रोग्राम टास्क मैनेजर ड्राइव यूएसबी जगह hostname computer name network name about system version debian trindle memory ram processor cpu disk graphics screen model kernel rolling release activity running programs busy task manager system monitor disks drives usb space

# What is shown when a fact about the computer cannot be found.
settings-about-unknown = अज्ञात

# The processor line; model is its name and cores how many threads it runs at once.
settings-about-processor =
    { $cores ->
        [one] { $model }, { $cores } थ्रेड
       *[other] { $model }, { $cores } थ्रेड
    }

# The graphics line for an Intel graphics chip.
settings-about-gpu-intel = Intel ग्राफ़िक्स

# The graphics line for an AMD graphics chip.
settings-about-gpu-amd = AMD ग्राफ़िक्स

# The graphics line for an NVIDIA graphics chip.
settings-about-gpu-nvidia = NVIDIA ग्राफ़िक्स

# The graphics line inside a virtual machine.
settings-about-gpu-virtual = वर्चुअल मशीन ग्राफ़िक्स

# The graphics line for a graphics chip of a kind Trindle does not name.
settings-about-gpu-other = अन्य ग्राफ़िक्स

# One screen in use: its size in pixels and how many times a second it redraws.
settings-about-screen = { $width } × { $height }, { $hz } Hz पर

# Figure on the memory tile: how much memory is in use now; amount is like 5.0 GB.
settings-about-in-use = { $amount } इस्तेमाल में

# Figure on the disk tile: how much disk is free; amount is like 290 GB.
settings-about-free = { $amount } खाली

# Words under the figure on the memory and disk tiles: the whole size; amount is like 16 GB.
settings-about-of = कुल { $amount } में से

# The sentence at the top of About; version is Trindle's version and on is how long the computer has been on, like "3 hours".
settings-about-said = Trindle { $version }। { $on } से चालू है।

# The same sentence at the top of About when the disk is nearly full.
settings-about-said-full = Trindle { $version }। { $on } से चालू है। डिस्क लगभग भर चुकी है।

# How long a start took, under a minute, in the list of starts; n is like 9.8.
settings-about-boot-seconds = { $n } सेकंड

# How long a start took, a minute or more, in the list of starts; n is like 1:05.2.
settings-about-boot-minutes = { $n } मिनट

# How long the computer has been switched on, under an hour.
settings-about-up-minutes =
    { $n ->
        [one] { $n } मिनट
       *[other] { $n } मिनट
    }

# How long the computer has been switched on, under two days.
settings-about-up-hours =
    { $n ->
        [one] { $n } घंटा
       *[other] { $n } घंटे
    }

# How long the computer has been switched on, two days or more.
settings-about-up-days =
    { $n ->
        [one] { $n } दिन
       *[other] { $n } दिन
    }

# Red words under the computer name box when the name is not allowed.
settings-about-name-bad = केवल अक्षर, अंक और हाइफ़न इस्तेमाल करें। नाम हाइफ़न से शुरू या खत्म न करें।

# Words under the computer name box while the password window is open.
settings-about-name-waiting = पासवर्ड का इंतज़ार है…

# Red words under the computer name box when renaming failed.
settings-about-name-failed = कंप्यूटर का नाम बदला नहीं जा सका।

# Words under the computer name box after renaming worked.
settings-about-name-done = खुले प्रोग्राम अगले लॉग इन के बाद नया नाम इस्तेमाल करते हैं।

# Placeholder and spoken name of the typing box for the computer's name.
settings-about-name-entry = कंप्यूटर का नाम

# Tip of the save button beside the computer name box.
settings-about-rename = कंप्यूटर का नाम बदलें

# Bold line of the computer name setting.
settings-about-name = कंप्यूटर का नाम

# Heading of the card with the computer's name.
settings-about-name-group = नाम

# Heading of the card about the computer's hardware.
settings-about-hardware = कंप्यूटर

# Heading of the card about the software.
settings-about-software = सॉफ़्टवेयर

# Bold line naming Trindle's compositor.
settings-about-sw-compositor = Trindle का अपना कंपोज़िटर

# Bold line saying how many apps are installed; n is the count.
settings-about-sw-apps =
    { $n ->
        [one] { $n } ऐप
       *[other] { $n } ऐप्स
    }

# Heading of the card with the ways to Activity and Drives.
settings-about-more = और ब्योरा

# Bold line of the setting that opens Activity.
settings-about-activity = चल रहे प्रोग्राम

# Tip of the arrow that opens the Activity program.
settings-about-activity-name = गतिविधि

# Bold line of the setting that opens Drives.
settings-about-drives = ड्राइव और जगह

# Tip of the arrow that opens the Drives program.
settings-about-drives-name = ड्राइव

# Red words under the start-up times line when the file could not be saved.
settings-about-times-failed = Trindle चालू होने का समय Downloads में सहेज नहीं सका।

# First line of the saved start-up times file: the two columns, separated by a comma.
settings-about-times-heading = तारीख और समय,सेकंड

# File name of the saved start-up times, in Downloads.
settings-about-times-file = Trindle शुरू होने के समय.csv

# Words under the start-up times line after the file was saved; file is the file's name.
settings-about-times-saved = Downloads में, { $file } के नाम से

# Label of the word button that saves every start-up time.
settings-about-times-save = सहेजें

# Spoken name of the Save button for the start-up times.
settings-about-times-save-spoken = चालू होने का हर समय Downloads में सहेजें

# Bold line of the setting that saves the start-up times.
settings-about-times-keep = हर बार चालू होने का समय सहेजें

# Heading of the card with the last ten start-up times.
settings-about-times = पिछले दस बार चालू होना

# Heading of the memory tile.
settings-about-memory = मेमोरी

# Heading of the disk tile.
settings-about-disk = डिस्क

# Heading of the card on About that holds the switch and the optional names for problem reports.
settings-about-reports = समस्या की रिपोर्ट

# Switch: whether Trindle asks about problems and about sharing reports. Name of the switch for the screen reader too.
settings-about-reports-offer = रिपोर्ट भेजने की पेशकश

# Box for the optional Buildmorphic username, also its name for the screen reader. Buildmorphic is a name.
settings-about-reports-name = Buildmorphic यूज़रनेम

# Box for the optional GitHub name, also its name for the screen reader. GitHub is a name.
settings-about-reports-github = GitHub नाम

# Name of the round button that opens the Buildmorphic community website, and of its line.
settings-about-reports-community = समुदाय

# Said under the switch when it is turned off and reports that were waiting to be sent were deleted; n is how many.
settings-about-reports-deleted =
    { $n ->
        [one] बंद। { $n } इंतज़ार करती रिपोर्ट मिटाई गई।
       *[other] बंद। { $n } इंतज़ार करती रिपोर्ट मिटाई गईं।
    }

# Said in red under the switch when it is turned off but some waiting reports could not be deleted; n is how many.
settings-about-reports-kept =
    { $n ->
        [one] बंद, पर { $n } इंतज़ार करती रिपोर्ट मिटाई नहीं जा सकी।
       *[other] बंद, पर { $n } इंतज़ार करती रिपोर्ट मिटाई नहीं जा सकीं।
    }

# Heading of the card with the switch for looking for updates.
settings-about-updates = अपडेट

# Bold line of the switch for looking for updates by itself; also the switch's name for a screen reader.
settings-about-updates-by-itself = अपडेट जाँचें

# Words under the Check for updates switch while the password window is open.
settings-about-updates-waiting = पासवर्ड का इंतज़ार है…

# Bold line of the switch for Debian's security fixes; also the switch's name for a screen reader.
settings-about-security = सुरक्षा अपडेट

# Warning line under the Security updates switch when it is off.
settings-about-security-off = सुरक्षा सुधार अब अपने आप नहीं लगते।

# Said in red under the switch when it is turned off but the Reporting add-on could not delete the reports it keeps; the reason follows.
settings-about-reports-addon-kept = बंद, पर Reporting ऐड-ऑन की इंतज़ार करती रिपोर्ट मिटाई नहीं गईं।
