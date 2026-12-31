
# machine translated (Hindi), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = स्नैपशॉट

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = स्नैपशॉट पुनर्स्थापित पूर्ववत वापस बैकअप अपडेट पुराने संस्करण मिटाई फ़ाइल प्रतियाँ snapshots snapshot restore undo rollback roll back backup update broke btrfs snapper boot menu grub earlier versions older version previous deleted file put back recover home copies होम फ़ोल्डर रोज़ाना छिपी फ़ाइलें डॉट keep folder daily hidden dot files

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = डिस्क लगभग भरी होने के कारण Trindle ने स्नैपशॉट नहीं लिया।

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = आज { $time } बजे

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = कल { $time } बजे

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = { $date } को

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = कंप्यूटर रीस्टार्ट नहीं हो सका। इसके बजाय रिंग से रीस्टार्ट करें।
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = कंप्यूटर रीस्टार्ट नहीं हो सका। इसके बजाय बार से रीस्टार्ट करें।

# Said beside the Take a snapshot line while it works.
settings-snap-taking = स्नैपशॉट लिया जा रहा है

# Said beside the set aside line while the space is freed.
settings-snap-freeing = जगह खाली हो रही है…

# Said beside the set aside line once the space is freed.
settings-snap-freed = खाली हो गई

# Said beside a snapshot while it is restored.
settings-snap-restoring = पुनर्स्थापित हो रहा है

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = अगले रीस्टार्ट के बाद सिस्टम स्नैपशॉट { $n } पर लौट आता है। तब से हुए बदलाव अलग रख दिए जाते हैं, खोते नहीं।

# Said beside a snapshot while it is deleted.
settings-snap-deleting = मिटाया जा रहा है

# Said beside a snapshot once it is deleted.
settings-snap-deleted = मिटा दिया गया

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = पासवर्ड का इंतज़ार है…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = हर दिन एक स्नैपशॉट लिया जाता है

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = अब और स्नैपशॉट नहीं

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = रखी जाती हैं

# Said beside the home folder snapshots while they are cleared.
settings-snap-clearing = मिटाई जा रही हैं

# Said beside the home folder snapshots once they are cleared.
settings-snap-cleared = मिटा दी गईं

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] अभी कोई स्नैपशॉट नहीं
        [one] एक स्नैपशॉट
       *[other] { $n } स्नैपशॉट
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = पहली एक दिन के भीतर ली जाती है।

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = ये { $size } लेती हैं, { $when } नापा गया।

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = सब मिटाएँ

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = होम फ़ोल्डर के स्नैपशॉट

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = इस कंप्यूटर पर हर व्यक्ति के पूरे होम फ़ोल्डर का हर दिन एक स्नैपशॉट लेता है, .config जैसे छिपे फ़ोल्डर भी शामिल हैं। हर स्नैपशॉट चुने गए दिनों तक रखा जाता है, फिर हटा दिया जाता है। Folders किसी भी फ़ाइल का पुराना संस्करण, या गलती से मिटाई गई फ़ाइल वापस ला सकता है: उस पर राइट-क्लिक करें और पुराने संस्करण चुनें। हर व्यक्ति को केवल वही दिखता है जो वह उस दिन देख सकता था, इसलिए निजी होम फ़ोल्डर निजी रहते हैं। जो फ़ाइल दूसरे खोल सकते थे, वह उस स्नैपशॉट में उनके लिए तब तक खुली रहती है जब तक स्नैपशॉट हटाया न जाए। अपनी अलग डिस्क पर रखा होम फ़ोल्डर शामिल नहीं होता। ये स्नैपशॉट सिस्टम के स्नैपशॉट से अलग हैं। ये डिस्क की जगह लेते हैं: मिटाई या बदली गई फ़ाइल तब तक जगह घेरती है जब तक उसे रखने वाला आखिरी स्नैपशॉट हटाया न जाए। इन्हें मिटाने से जगह सबके लिए तुरंत खाली हो जाती है, और इसे पूर्ववत नहीं किया जा सकता। डिस्क लगभग भरी होने पर कोई स्नैपशॉट नहीं लिया जाता। यहाँ कुछ भी बदलने के लिए प्रशासक का पासवर्ड चाहिए।

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = होम फ़ोल्डर का रोज़ाना स्नैपशॉट

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = हर होम फ़ोल्डर पूरा, छिपे फ़ोल्डर भी, दिन में एक बार। { $time } तक रखा जाता है।

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = स्नैपशॉट रखने की अवधि

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = रखने का समय

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = स्नैपशॉट जाँचे जा रहे हैं…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = स्नैपशॉट पढ़े नहीं जा सके।

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = स्नैपशॉट { $n } से शुरू हुआ है, इसलिए अभी किया गया कुछ भी रखा नहीं जाएगा।

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } स्नैपशॉट, { $when } बना।
       *[other] { $n } स्नैपशॉट। सबसे नया { $when } बना।
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = अभी कोई स्नैपशॉट नहीं। हर सॉफ़्टवेयर बदलाव से पहले एक लिया जाता है।

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, मिटाए जाने तक रखा जाता है

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = स्नैपशॉट पुनर्स्थापित करें

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = स्नैपशॉट मिटाएँ

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = अभी रीस्टार्ट करें

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = ये अभी सेट नहीं हैं।

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = स्नैपशॉट सेट नहीं हैं। trindle पैकेज दोबारा इंस्टॉल करने से वे सेट हो जाते हैं: sudo apt install --reinstall trindle।

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = कोई और प्रकार

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = स्नैपशॉट के लिए Btrfs चाहिए। सिस्टम { $fs } इस्तेमाल करता है।

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = स्नैपशॉट के लिए Btrfs चाहिए। सिस्टम { $fs } इस्तेमाल करता है। Debian इंस्टॉल करते समय सिस्टम के लिए Btrfs चुनें।

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = कोई स्नैपशॉट नहीं

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = कोई स्नैपशॉट नहीं

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = कोई स्नैपशॉट नहीं

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = लोड हो रहा है…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = स्नैपशॉट पढ़े नहीं जा सके

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = अभी कोई नहीं

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = अभी स्नैपशॉट लें

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = पहले सामान्य रूप से रीस्टार्ट करें।

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] रिस्टोर के बाद अलग रखा गया एक पुराना सिस्टम
       *[other] रिस्टोर के बाद अलग रखे गए { $n } पुराने सिस्टम
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = मिटाएँ

# Heading of the card for taking a snapshot.
settings-snap-take-one = नया स्नैपशॉट

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = स्नैपशॉट { $n } से शुरू हुआ

# Under the Started from snapshot heading.
settings-snap-nothing-kept = बदलाव रखे नहीं जाएँगे।

# Heading of a line on the Before restoring card.
settings-snap-files-too = स्नैपशॉट में निजी फ़ाइलें

# Heading of the card about what to know before restoring.
settings-snap-before = पुनर्स्थापित करने से पहले

# Help text of the Before restoring card (the information button).
settings-snap-before-about = स्नैपशॉट से शुरू हुआ है, इसलिए अभी किया गया कुछ भी रखा नहीं जाएगा। सिस्टम को ऐसा ही रखने के लिए सूची में उसके पास स्नैपशॉट पुनर्स्थापित करें पर क्लिक करें, फिर रीस्टार्ट करें। होम फ़ोल्डर सिस्टम का हिस्सा हो सकता है। अगर ऐसा है, तो पुनर्स्थापित करने से निजी फ़ाइलें भी पहले जैसी हो जाती हैं, इसलिए पहले कुछ भी नया कहीं सुरक्षित कॉपी कर लें।
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = सिस्टम फ़ाइलें लॉक हैं

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = लॉक है

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = अनलॉक है
