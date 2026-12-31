# machine translated (Hindi), not yet reviewed by a person.

# How many apps there are, as part of a line under a page title.
store-grid-apps-count =
    { $n ->
        [one] { $count } ऐप
       *[other] { $count } ऐप्स
    }

# How many updates wait, as part of the line under the front page's title.
store-grid-updates-waiting =
    { $n ->
        [one] { $count } अपडेट प्रतीक्षा में है
       *[other] { $count } अपडेट प्रतीक्षा में हैं
    }

# Line under the title of the front page; says how many apps there are and what waits.
store-grid-home-line = Flathub पर चुनने के लिए { $apps }; { $more }।

# Part of the front page's line when nothing waits to be updated.
store-grid-home-uptodate = सब कुछ अद्यतन है


# Line under the title of a search that found nothing.
store-grid-none-found = “{ $text }” से कोई ऐप मेल नहीं खाता

# Line under the title of an empty page of apps.
store-grid-none-here = सूची में अभी कोई ऐप नहीं

# Under a page of apps: how many are shown of how many there are.
store-grid-showing = { $apps } में से { $shown } दिखाए जा रहे हैं

# Link under a page of apps that shows more of them.
store-grid-show-more = { $next } और दिखाएँ

# Under the title of the page that waits for Flathub's list of apps.
store-wait-fetching = Flathub से ऐप्स की सूची लाई जा रही है। पहली बार में एक मिनट लगता है।

# Under the title of the waiting page when Flathub could not be reached though the computer is online.
store-wait-no-reach = ऐप्स Flathub तक पहुँच नहीं सका।

# Under the title of the waiting page when the computer is not connected.
store-wait-offline = इंटरनेट से जुड़ा नहीं है। जुड़ते ही सूची फिर से लाई जाती है।

# Main button of the waiting page that tries again to fetch Flathub's list.
store-wait-try-again = फिर कोशिश करें

# Name of the way back from an app's page that was opened from the results of a search.
store-back-results = नतीजे

# Red words under the search box when no web browser opens a link.
store-no-browser = { $url } खोलने के लिए कोई वेब ब्राउज़र नहीं है। पहले ऐप्स से एक इंस्टॉल करें।

# Said in the card or under the title while the lists are being read.
store-looking = खोज रहा है…

# Said under an app's row when it was taken off, and the word on its dial.
store-done-removed = हटा दिया गया

# The word on an app's dial when installing or removing did not work.
store-done-not = विफल

# The word on an app's dial when it was installed.
store-done-installed = इंस्टॉल हो गया

# Red words under an app when Flatpak gave no reason it would not work.
store-flatpak-refused = Flatpak विफल रहा।

# Tab of the Installed page that shows everything.
store-tab-all = सभी

# Tab of the Installed page that shows apps from Flatpak files.
store-tab-flatpak-files = Flatpak फ़ाइलें

# Tab of the Installed page that shows AppImages.
store-tab-appimages = AppImage

# Tab of the Installed page that shows programs from .deb files.
store-tab-deb-files = Deb फ़ाइलें

# Tab of the Installed page that shows plugins.
store-tab-plugins = प्लगइन

# Line under the title of the Installed page when nothing is installed.
store-installed-nothing = अभी कुछ भी इंस्टॉल नहीं है। खोजें में ऐप्स ढूँढें।

# Line under the title of the Installed page when only plugins are installed.
store-installed-only-plugins =
    { $n ->
        [one] 1 प्लगइन इंस्टॉल है
       *[other] { $n } प्लगइन इंस्टॉल हैं
    }

# Start of the Installed page's line when programs are installed.
store-installed-programs =
    { $n ->
        [one] 1 प्रोग्राम इंस्टॉल है
       *[other] { $n } प्रोग्राम इंस्टॉल हैं
    }

# Start of the Installed page's line when plugins are installed with other things.
store-installed-things = { $n } चीज़ें इंस्टॉल हैं

# Installed line when every program is from Flathub.
store-installed-all-flathub =
    { $n ->
        [one] { $start }, Flathub से
       *[other] { $start }, सब Flathub से
    }

# Installed line when every program is from a Flatpak file.
store-installed-all-files =
    { $n ->
        [one] { $start }, एक Flatpak फ़ाइल से
       *[other] { $start }, सब Flatpak फ़ाइलों से
    }

# Installed line when every program is an AppImage.
store-installed-all-appimages =
    { $n ->
        [one] { $start }, एक AppImage
       *[other] { $start }, सब AppImage
    }

# Installed line when every program is from a .deb file.
store-installed-all-debs =
    { $n ->
        [one] { $start }, एक .deb फ़ाइल से
       *[other] { $start }, सब .deb फ़ाइलों से
    }

# Installed line when programs come from several places; the places are listed after the comma.
store-installed-mixed-list = { $start }, { $parts }

# Installed line when plugins or .deb programs are among the apps; the kinds are listed after the colon.
store-installed-mixed-kinds = { $start }: { $parts }

# Part of the Installed line: how many apps are from Flathub.
store-installed-part-flathub = { $n } Flathub से

# Part of the Installed line: how many apps are from Flatpak files.
store-installed-part-files =
    { $n ->
        [one] 1 Flatpak फ़ाइल से
       *[other] { $n } Flatpak फ़ाइलों से
    }

# Part of the Installed line: how many AppImages there are.
store-installed-part-appimages =
    { $n ->
        [one] 1 AppImage
       *[other] { $n } AppImage
    }

# Part of the Installed line: how many apps there are.
store-installed-part-apps =
    { $n ->
        [one] 1 ऐप
       *[other] { $n } ऐप्स
    }

# Part of the Installed line: how many programs are from .deb files.
store-installed-part-debs =
    { $n ->
        [one] 1 .deb फ़ाइल से
       *[other] { $n } .deb फ़ाइलों से
    }

# Part of the Installed line: how many plugins there are.
store-installed-part-plugins =
    { $n ->
        [one] 1 प्लगइन
       *[other] { $n } प्लगइन
    }

# The whole Installed line: what is installed, then how up to date it is.
store-installed-line = { $said }। { $state }

# End of the Installed line when the one thing installed is up to date.
store-installed-state-one = यह अद्यतन है।

# End of the Installed line when everything is up to date.
store-installed-state-all = सब अद्यतन हैं।

# End of the Installed line when some have updates waiting.
store-installed-state-waiting =
    { $n ->
        [one] 1 का अपडेट प्रतीक्षा में है।
       *[other] { $n } के अपडेट प्रतीक्षा में हैं।
    }

# Line under the Installed title when the list is narrowed by a search, for programs.
store-installed-match-programs = { $total } प्रोग्रामों में से { $shown } “{ $find }” से मेल खाते हैं।

# The same when plugins are among the things.
store-installed-match-things = { $total } चीज़ों में से { $shown } “{ $find }” से मेल खाती हैं।

# Line under the Installed title while updates go in elsewhere: who is updating, then when the buttons come back.
store-installed-other-busy = { $who } { $back }

# Button at the top of the Installed page that adds an AppImage.
store-installed-add-appimage = AppImage जोड़ें

# Placeholder of the typing box on the Installed page.
store-installed-search = इंस्टॉल किए हुए खोजें

# Line under the Installed title when an AppImage could not be added.
store-installed-appimage-failed = AppImage जोड़ा नहीं जा सका।

# In the card of the Installed page when the search matches nothing.
store-installed-no-match = इंस्टॉल की हुई कोई चीज़ “{ $find }” से मेल नहीं खाती।

# On an installed thing's line: its version.
store-installed-version = संस्करण { $version }

# On an installed thing's line: its updates are held back.
store-installed-held = रोका गया

# On an installed thing's line: its updates are held back and a newer one waits.
store-installed-held-waits = रोका गया; { $waits }

# Tip and spoken name of the button while an app is updating.
store-installed-updating = { $name } अपडेट हो रहा है

# Tip and spoken name of the button that updates an app or plugin.
store-installed-update = { $name } अपडेट करें

# Tip of the round button that shows an installed app's page.
store-installed-about = जानकारी

# Under an installed thing's row while it is being taken off.
store-installed-removing = हटाया जा रहा है…

# Red words in the Installed card when the session bus cannot be asked for a file.
store-add-no-bus = Trindle अभी फ़ाइल चुनने वाला नहीं खोल सकता।

# Title of the window that asks which AppImage to add.
store-add-choose-title = AppImage चुनें

# Name of the filter in the window that asks which AppImage to add.
store-add-filter = AppImage

# Red words in the Installed card when the file chooser could not be asked.
store-add-no-chooser = Trindle फ़ाइल चुनने वाला नहीं खोल सकता।

# Words in the Installed card while an AppImage is being added.
store-add-adding = जोड़ा जा रहा है…

# Words under the search box when an AppImage let go on the window is already there.
store-add-already = { $name } पहले से इंस्टॉल है। उसे इंस्टॉल किए हुए में ढूँढें।

# Words once an AppImage is in the ring.
store-add-in-ring = सूची में जोड़ दिया गया।

# Red words under the search box when a dropped file is not a Flatpak reference this computer can use.
store-add-bad-ref = वह ऐसा Flatpak संदर्भ नहीं है जिसे कंप्यूटर इस्तेमाल कर सके।

# Words under the search box once a Flatpak reference is installed.
store-add-installed-ref = { $name } इंस्टॉल किया गया

# Red words when Flatpak gave no reason it would not install a reference.
store-add-ref-refused = Flatpak इसे इंस्टॉल नहीं कर सका।

# Red words under the search box when a Flatpak reference could not be installed; the reason follows.
store-add-ref-failed = Trindle { $name } इंस्टॉल नहीं कर सका। { $why }

# Words in the Installed card while an AppImage replaces another.
store-add-replacing = बदला जा रहा है…
# Red words under the search box when an AppImage is built for Intel or AMD and this computer is not.
store-add-intel = Intel या AMD कंप्यूटर के लिए बनी है, इस कंप्यूटर के लिए नहीं।
# Red words under the search box when an AppImage is built for ARM and this computer is not.
store-add-arm = ARM कंप्यूटर के लिए बनी है, इस कंप्यूटर के लिए नहीं।
# Red words under the search box when an AppImage is built for 32-bit computers.
store-add-32bit = 32-बिट कंप्यूटर के लिए बनी है, इस कंप्यूटर के लिए नहीं।
# Red words under the search box when an AppImage is built for some other kind of computer.
store-add-other-machine = किसी और तरह के कंप्यूटर के लिए बनी है।
# Red words under the search box when a file is no AppImage program.
store-add-not-appimage = यह AppImage नहीं है।
store-add-link = लिंक नहीं खोले जाते। AppImage फ़ाइल को ही चुनें।
store-add-unreadable = फ़ाइल पढ़ी नहीं जा सकी।

# SAFETY: needs a human review before it ships
# Heading of the question when an AppImage has the name of one already there.
store-replace-head = { $name } पहले से है

# Small heading over the AppImage being brought.
store-replace-new = नया वाला

# Small heading over the AppImage already there.
store-replace-old = मौजूदा वाला

# Tip of the round button that keeps the AppImage already there.
store-replace-skip = पुराना रखें

# SAFETY: needs a human review before it ships
# Button that replaces the AppImage already there with the new one.
store-replace-do = बदलें

# Red words under a button when a job ended and gave no reason.
store-job-no-reason = यह पूरा नहीं हुआ। कोई कारण नहीं बताया गया।

# Tip of the round i button beside a refusal that shows what is behind it.
store-show-behind = समस्या दिखाएँ

# Note in the Search GitHub card when the computer has no internet.
store-gh-offline-note = Trindle इंटरनेट कनेक्शन के बिना GitHub पर खोज नहीं कर सका।

# Note in the Search GitHub card while GitHub is being asked.
store-gh-asking = GitHub देखा जा रहा है…

# Note in the Search GitHub card when GitHub knows nothing more.
store-gh-nothing-more = GitHub पर और कुछ नहीं।

# Note in the Search GitHub card while the projects found are looked through.
store-gh-looking =
    { $n ->
        [one] { $n } प्रोजेक्ट में AppImage और Flatpak फ़ाइलें खोजी जा रही हैं…
       *[other] { $n } प्रोजेक्टों में AppImage और Flatpak फ़ाइलें खोजी जा रही हैं…
    }

# Note in the Search GitHub card when no match has a file for this computer.
store-gh-none-fit = GitHub पर मिले किसी भी नतीजे में कंप्यूटर के लिए AppImage या Flatpak फ़ाइल नहीं है।

# Heading of the card of matches from GitHub.
store-gh-on = GitHub पर

# Heading of the card that holds the search box.
store-gh-search-card = GitHub खोजें


# Line under the title of GitHub's results when the computer has no internet.
store-gh-offline = इंटरनेट कनेक्शन के बिना GitHub में खोजा नहीं जा सकता।

# On a GitHub project's line: it has a Flatpak file and an AppImage.
store-gh-both-kinds = Flatpak और AppImage

# Tip of the round button that shows or hides a project's files.
store-gh-see-files = फ़ाइलें देखें

# Button that installs a GitHub project or file.
store-gh-install = इंस्टॉल करें

# Link to a project's page on GitHub.
store-gh-open = GitHub पर खोलें

# Under a file of a GitHub project: its kind, its size and its release.
store-gh-file-line = { $kind }, { $size }, रिलीज़ { $tag }

# Name of the GitHub key's button and of its box.
store-gh-key = GitHub की

# Name of the GitHub key's button when a key is stored.
store-gh-key-stored = एक GitHub की सहेजी गई है

# In the GitHub key's box: what the key is for.
store-gh-key-words = की लगभग निश्चित रूप से ज़रूरी नहीं है। बिना की के GitHub कंप्यूटर से एक घंटे में 60 अनुरोधों की अनुमति देता है। की के साथ वह 5,000 की अनुमति देता है। की केवल सार्वजनिक फ़ाइलें देखने के लिए इस्तेमाल होती है, और कुछ नहीं, और Trindle को GitHub खाते में जाने का कोई रास्ता नहीं देती। वह कीरिंग में रखी जाती है और केवल GitHub को भेजी जाती है।

# Red words under the GitHub key's box when the key could not be removed.
store-gh-key-not-removed = इसे हटाया नहीं गया: { $why }

# Red words under the GitHub key's box when the key could not be kept.
store-gh-key-not-kept = इसे सहेजा नहीं गया: { $why }

# Placeholder of the GitHub key's box when a key is stored already.
store-gh-key-keep-empty = इसे रखने के लिए खाली छोड़ें

# Placeholder of the GitHub key's box.
store-gh-key-paste = की चिपकाएँ

# Tip of the round button that removes the stored GitHub key.
store-gh-key-remove = की हटाएँ

# Link in the GitHub key's box to the page where a key is made.
store-gh-key-make = GitHub पर की बनाएँ

# Tip of the round button that keeps the GitHub key typed.
store-gh-key-keep = की सहेजें

# Red words when a project's newest release has nothing for this computer.
store-gh-nothing-installs = उसकी सबसे नई रिलीज़ में ऐसा कुछ नहीं है जो कंप्यूटर पर इंस्टॉल हो सके।

# Word on the file's dial and under a GitHub file when it was added.
store-added = जोड़ा गया

# Heading of the card that makes a backup.
store-bk-card = बैकअप लें

# Tip of the round button while the backup is being made.
store-bk-making-tip = बैकअप बन रहा है

# Main button that makes the backup.
store-bk-make = बैकअप बनाएँ

# Tip of the round button that shows the backup in Folders.
store-bk-show = फ़ोल्डर खोलें

# Name of the switch for the list of apps in a backup.
store-bk-apps = ऐप्स

# Under the Apps switch: how many Flatpak apps are listed.
store-bk-apps-list =
    { $n ->
        [one] 1 Flatpak ऐप की सूची।
       *[other] { $n } Flatpak ऐप्स की सूची।
    }

# Under the Apps switch: the list, then why the file stays small.
store-bk-apps-sub = { $list }

# Name of the switch for the apps' own data in a backup.
store-bk-data = ऐप्स का अपना डेटा

# Name of the switch for AppImages in a backup.
store-bk-appimages = AppImage

# Name of the switch for Trindle's settings in a backup.
store-bk-settings = Trindle की सेटिंग

# Under a switch: what it holds, then how big it is now.
store-bk-now = { $sub } अभी { $size }।

# Name of the row that says where the backup goes.
store-bk-where = बैकअप का स्थान

# Under that row: the folder and the file's name.
store-bk-where-sub = होम फ़ोल्डर, { $name } के रूप में

# Heading of the card that puts a backup back.
store-bk-back-card = बैकअप पुनर्स्थापित करें

# Tip of the round button, and name of the row, that choose a backup file.
store-bk-choose = बैकअप फ़ाइल चुनें

# Note in the card that puts a backup back.
store-bk-back-note = पुनर्स्थापित करने पर ऐप्स इंस्टॉल होते हैं और उनका डेटा और सेटिंग्स वापस रख दी जाती हैं। दस्तावेज़ और तस्वीरें बैकअप में नहीं हैं, इसलिए उन्हें अलग से कॉपी करें।

# Said while a backup is being made.
store-bk-making = बैकअप बन रहा है। इसमें कुछ मिनट लग सकते हैं।

# Said when a backup is made: the file and its size.
store-bk-made = बैकअप { $path } है ({ $size })। उसे कहीं और ले जाने के लिए USB स्टिक या क्लाउड स्टोरेज में कॉपी करें।

# Red words when no connection to the file chooser exists.
store-bk-no-bus = कोई बैकअप नहीं चुना गया, क्योंकि Trindle फ़ाइल चुनने वाले से जुड़ नहीं सकता।

# Title of the window that asks which backup to use.
store-bk-choose-title = बैकअप चुनें

# Name of the filter in the window that asks which backup to use.
store-bk-filter = Trindle और Flat बैकअप

# Red words when the file chooser gave no answer.
store-bk-no-answer = कोई बैकअप नहीं चुना गया, क्योंकि फ़ाइल चुनने वाले ने जवाब नहीं दिया।

# Said while a backup file is read.
store-bk-reading = बैकअप पढ़ा जा रहा है…

# Said when a backup was put back, after what was done; the first part is given.
store-bk-logout-after = { $last } हर सेटिंग देखने के लिए लॉग आउट करके फिर लॉग इन करें।

# Said once a Flat backup is read: how many apps and how many have settings.
store-bk-found =
    { $apps ->
        [one] 1 ऐप मिला, सेटिंग्स वाले: { $with }। शुरू हो रहा है…
       *[other] { $apps } ऐप्स मिले, सेटिंग्स वाले: { $with }। शुरू हो रहा है…
    }

# Line under the title of the Software sources page: how many makers' sources are added.
store-src-line =
    { $n ->
        [0] अभी कोई सॉफ़्टवेयर स्रोत नहीं जोड़ा गया है।
        [one] 1 सॉफ़्टवेयर स्रोत जोड़ा गया है, जो Debian के अपडेट के साथ अद्यतन रखा जाता है।
       *[other] { $n } सॉफ़्टवेयर स्रोत जोड़े गए हैं, जो Debian के अपडेट के साथ अद्यतन रखे जाते हैं।
    }

# Under a maker's source that is added and installed.
store-src-added = { $what } जोड़ा गया है और अद्यतन रखा जाता है।

# Under a maker's source that is added but whose program is not installed.
store-src-no-program = { $what }। स्रोत जोड़ा गया है, पर प्रोग्राम इंस्टॉल नहीं है।

# Under a maker's source whose program is installed another way.
store-src-other-way = { $what }। दूसरे तरीके से इंस्टॉल।

# Tip of the round button that removes a maker's source and its program.
store-src-remove-both = स्रोत सहित हटाएँ

# Link to a maker's page, naming the program.
store-src-open = { $name } खोलें

# Tip of the round button that signs in to Tailscale.
store-src-tailscale-sign-in = Tailscale में लॉग इन करें

# SAFETY: needs a human review before it ships
# Tip of the round button that adds a maker's source, naming the program.
store-src-add = { $name } जोड़ें

# Heading of the card of makers' sources that can be added.
store-src-ready = जोड़ने के लिए तैयार

# Name of the field for the address of a source.
store-src-address = पता

# Name of the field for the suite of a source.
store-src-suite = सुइट

# Name of the field for the components of a source.
store-src-components = घटक

# Name of the field for a source's signing key.
store-src-key = हस्ताक्षर की

# Name of the field for the program to install from a source.
store-src-program = इंस्टॉल करने का प्रोग्राम

# Placeholder of the program field.
store-src-program-hint = वैकल्पिक

# Tip of the round button that adds the source typed.
store-src-add-this = स्रोत जोड़ें

# SAFETY: needs a human review before it ships
# Heading of the card that adds another source.
store-src-another = एक और स्रोत जोड़ें

# Note in that card.
store-src-another-note = कोई स्रोत पूरे कंप्यूटर के लिए अपडेट इंस्टॉल कर सकता है, इसलिए केवल भरोसेमंद निर्माताओं को जोड़ें। हर एक के लिए एडमिनिस्ट्रेटर का पासवर्ड माँगा जाता है।

# Tip of the round button that removes a source that is already on the computer.
store-src-remove-this = स्रोत हटाएँ

# Heading of the card of sources already on the computer.
store-src-already = कंप्यूटर पर पहले से

# Red words when the addresses of a new source are not secure.
store-src-bad-address = दोनों पते https:// से शुरू होने चाहिए

# Red words when the suite or components are not plain words.
store-src-bad-words = सुइट और घटक सादे शब्द होने चाहिए।

# Red words when the program is not a package name.
store-src-bad-package = यह पैकेज का नाम नहीं है।

# Word on a source's dial while its job starts.
store-src-starting = शुरू हो रहा है

# Said under Tailscale's row while its sign-in page is opened.
store-src-opening = Tailscale का लॉगिन पेज खुल रहा है…

# Said under Tailscale's row when it is connected.
store-src-connected = जुड़ गया

# Said under the backup row when its apps come from an http address on the local network: the link is not encrypted, and the restore goes on.
store-bk-http-line = ऐप्स का लिंक एन्क्रिप्टेड नहीं है।

# Title of the card shown before a restore from an http address over the internet.
store-bk-http-title = एन्क्रिप्टेड नहीं

# Words of that card.
store-bk-http-card = कनेक्शन एन्क्रिप्टेड नहीं है। रास्ते में कोई भेजी जा रही चीज़ें देख सकता है, या बैकअप को किसी दूसरे से बदल सकता है।

# Label of the tick box on that card; the restore button works only once it is on.
store-bk-http-tick = जोखिम स्वीकार करें

# SAFETY: needs a human review before it ships
# Button on that card that restores the backup.
store-bk-http-go = बहाल करें

# SAFETY: needs a human review before it ships
# Button on that card that gives the restore up.
store-bk-http-cancel = रद्द करें

# Heading of the card that asks what to do with a Flatpak being removed.
# SAFETY: needs a human review before it ships
store-flatpak-ask-head = { $name } अनइंस्टॉल करें?

# Under that heading: how much saved data the app has.
store-flatpak-ask-size = इसका सहेजा हुआ डेटा { $size } जगह लेता है।

# Under that heading when the app has saved no data.
store-flatpak-ask-none = इसमें कोई सहेजा हुआ डेटा नहीं है।

# Under that heading while the size of the saved data is being counted.
store-flatpak-ask-measuring = इसका सहेजा हुआ डेटा नापा जा रहा है…

# Under the choices: the two that delete data cannot be undone.
# SAFETY: needs a human review before it ships
store-flatpak-ask-undone = मिटाया हुआ डेटा वापस नहीं मिल सकता।

# Button: remove the app and leave the data it saved.
# SAFETY: needs a human review before it ships
store-flatpak-keep = अनइंस्टॉल करें पर डेटा रखें

# Button (red): remove the app and delete its saved data.
store-flatpak-wipe = डेटा सहित अनइंस्टॉल करें

# Button (red): delete only the saved data and keep the app.
store-flatpak-data-only = केवल डेटा मिटाएँ

# Why Delete its data only is greyed.
store-flatpak-data-only-none = मिटाने के लिए इसमें कोई सहेजा हुआ डेटा नहीं है।

# Tip of the round button that shuts the card with nothing done.
# SAFETY: needs a human review before it ships
store-flatpak-cancel = रद्द करें

# Said under the card or the row once only the data has been deleted.
store-flatpak-data-gone = सहेजा हुआ डेटा मिटाया गया

# Words while only the data is being deleted.
store-flatpak-data-going = इसका सहेजा हुआ डेटा मिटाया जा रहा है…

# Under that heading when the folder of the saved data cannot be read, so its size is not known.
# SAFETY: needs a human review before it ships
store-flatpak-ask-uncounted = इसका सहेजा हुआ डेटा नापा नहीं जा सका।

# Said before every Add of an AppImage from AppImageHub, in plain ink: what is and is not checked, and how Trindle boxes it.
store-hub-warning = AppImageHub केवल प्रोजेक्ट सूचीबद्ध करता है। कोई उन्हें जाँचता या स्कैन नहीं करता, और उनका हस्ताक्षरित होना ज़रूरी नहीं। Trindle हर AppImage को अपने निजी होम फ़ोल्डर वाले डिब्बे में चलाता है। शुरू में वह इंटरनेट, आवाज़ और दस्तावेज़, डाउनलोड, चित्र, संगीत, वीडियो और डेस्कटॉप फ़ोल्डर इस्तेमाल कर सकता है। इनमें से हर एक को अनुमतियाँ में बंद किया जा सकता है।

# Said once where AppImages are listed: the line saying where each comes from is not checked.
store-from-hint = AppImage अपने बारे में जो बताता है कि वह कहाँ से आया है, वह सिर्फ़ एक संकेत है। Trindle उसे जाँचता नहीं।

# Where an AppImage comes from: a project on GitHub, by its owner and name.
store-from-github = GitHub पर: { $repo }

# The same, with how many stars the project has.
store-from-github-stars =
    { $n ->
        [one] GitHub पर: { $repo }, { $stars } स्टार
       *[other] GitHub पर: { $repo }, { $stars } स्टार
    }

# Where an AppImage comes from: a website, by its name.
store-from-site = GitHub पर नहीं। यह { $site } से आता है

# Where an AppImage comes from, for one added by hand.
store-from-unknown = स्रोत अज्ञात

# Round button that opens the website an AppImage is fetched from.
store-from-site-open = वेबसाइट खोलें

# When an app was last updated.
store-age-updated = आख़िरी अपडेट: { $date }

# The same, said in red, when that is more than six months ago.
store-age-updated-old = आख़िरी अपडेट: { $date }। इसे छह महीने से ज़्यादा से अपडेट नहीं किया गया, इसलिए इसमें ऐसी सुरक्षा समस्याएँ हो सकती हैं जो ठीक नहीं हुईं।

# When the source does not say when an app was last updated.
store-age-updated-unknown = आख़िरी अपडेट: पता नहीं

# When an app's project was made.
store-age-created = बनाया गया: { $date }

# When the source does not say when an app's project was made.
store-age-created-unknown = बनाया गया: पता नहीं

# A date the source does not give, on a line of Facts.
store-age-not-known = पता नहीं

# Title of the Browse AppImages page's first card, with the plain warning.
store-browse-about = जोड़ने से पहले

# Title of the card that lists the AppImages.
store-browse-list = AppImage

# The same while AppImageHub's list is being fetched.
store-browse-fetching = AppImageHub की सूची लाई जा रही है…

# The same when the list could not be fetched.
store-browse-failed = Trindle AppImageHub की सूची नहीं ला सका।

# The same with no internet and no copy kept.
store-browse-offline = इंटरनेट कनेक्शन के बिना AppImageHub की सूची नहीं लाई जा सकती।

# In the list when the kind chosen has none.
store-browse-none = कोई AppImage सूची में नहीं

# Under the rows: how many are shown of how many.
store-browse-showing = { $n } में से { $shown } दिखाए जा रहे हैं

# Round button that fetches an AppImage and adds it to Trindle's apps.
store-browse-add = ऐप्स में जोड़ें

# Round button that asks GitHub for a project's dates, stars and files.
store-browse-details = विवरण और फ़ाइलें

# Part of the front page's line when nothing is known to wait and looking for updates by itself is switched off in Settings.
store-grid-home-unchecked = अपडेट की जाँच बंद है

# One line at the foot of Apps' results when the search asks for ChatGPT, OpenAI or Codex.
store-chatgpt-returns = OpenAI के अपने डाउनलोड पर हस्ताक्षर करते ही ChatGPT लौट आएगा।

# Line under the front page's title when it lists Flathub's apps and AppImageHub's; says how many there are and what waits.
store-grid-home-both = Flathub और AppImageHub पर चुनने के लिए { $apps }; { $more }।

# Line under the front page's title when it lists only AppImageHub's apps.
store-grid-home-images = AppImageHub पर चुनने के लिए { $apps }।

# The same: only Flatpaks.
store-show-flatpaks = Flatpak

# The same: only AppImages.
store-show-appimages = AppImage

# Line under the name of an AppImage on a tile, with what it does.
store-appimage-line = AppImage: { $summary }

# The same when the list says nothing of what it does.
store-appimage-line-bare = AppImage

# Head of the card shown before any AppImage is installed.
store-appimage-warn-head = AppImage की जाँच नहीं होती। कोई उन्हें न तो देखता है और न स्कैन करता है।

# Under it: how Trindle boxes an AppImage.
store-appimage-warn-box = Trindle हर AppImage को अपने निजी होम फ़ोल्डर वाले डिब्बे में चलाता है। शुरू में वह इंटरनेट, आवाज़ और दस्तावेज़, डाउनलोड, चित्र, संगीत, वीडियो और डेस्कटॉप फ़ोल्डर इस्तेमाल कर सकता है। इनमें से हर एक को अनुमतियाँ में बंद किया जा सकता है।

# Label of the small tick in that card's corner; once it is set the card never comes again.
store-appimage-warn-hide = दोबारा न दिखाएँ

# Button on that card that goes on with the install.
store-appimage-warn-ok = जारी रखें

# Button on that card that gives the install up.
store-appimage-warn-cancel = रद्द करें

# Printed by the command line after a backup. { $size } is how big the file is.
store-cli-backed-up = बैकअप हो गया ({ $size })

# Printed by the command line after Trindle's own settings were put back.
store-cli-settings-back = Trindle की सेटिंग्स वापस रख दी गईं

# The row's name, its switch's name, and the ring's tooltip while it works.
store-flatpak-name = Flatpak

# Tooltip of the button, pressed twice, that removes Flatpak completely.
# SAFETY: needs a human review before it ships
store-flatpak-remove = Flatpak अनइंस्टॉल करें

# Red words under the row after the switch is pressed while Flatpak is on: what removing it deletes.
# SAFETY: needs a human review before it ships
store-flatpak-warning = Flatpak, उससे इंस्टॉल किए गए सभी ऐप्स और उन ऐप्स का डेटा सभी खातों के लिए मिट जाएगा। इसे वापस नहीं लाया जा सकता।

# Red words under the row when the switch is pressed to turn Flatpak on with no internet connection.
store-flatpak-offline = इंटरनेट कनेक्शन नहीं है। Flatpak इंटरनेट से इंस्टॉल होता है।

# Red words under the Flatpak row when the switch is pressed to turn it off while a Flatpak app is open.
store-flatpak-apps-open = Flatpak ऐप्स खुले हैं। पहले उन्हें बंद करें।

# Line under the front page's title when it lists Flathub's apps and Debian's own; says how many there are and what waits.
store-grid-home-flathub-debian = Flathub और Debian में चुनने के लिए { $apps }; { $more }।

# Line under the front page's title when it lists AppImageHub's apps and Debian's own; says how many there are and what waits.
store-grid-home-images-debian = AppImageHub और Debian में चुनने के लिए { $apps }; { $more }।

# Line under the front page's title when it lists Flathub's, AppImageHub's and Debian's apps; says how many there are and what waits.
store-grid-home-all = Flathub, AppImageHub और Debian में चुनने के लिए { $apps }; { $more }।

# Line under the front page's title when it lists only Debian's own apps.
store-grid-home-debian = Debian में चुनने के लिए { $apps }।

# Line under the title when only Debian's apps are chosen and its list of them is not on this computer.
store-debian-no-list = Debian के ऐप्स की सूची अभी कंप्यूटर पर नहीं है। वह अपडेट की अगली जाँच के साथ आती है।

# Selector by the title of Discover, a kind and results: every kind of app together.
store-show-all = सभी

# The same: only Debian's own apps.
store-show-debian = Debian

# Line under the name of one of Debian's own apps on a tile, with what it does.
store-debian-line = Debian: { $summary }

# Line under the name of a Flatpak on a tile of results, with what it does.
store-flatpak-line = Flatpak: { $summary }

# Said under results when one place searched did not answer, so the others' results still show.
store-source-failed = { $source } ने जवाब नहीं दिया
store-source-fetching = नतीजे लाए जा रहे हैं

# Tip of the round button that installs one of Debian's apps in a box of its own, with no password.
store-debian-install = { $name } इंस्टॉल करें

# Tip of the round button that takes one of Debian's apps out of its box, with everything it saved.
# SAFETY: needs a human review before it ships
store-debian-remove = { $name } अनइंस्टॉल करें

# Tip of the round button that takes off the computer one of Debian's apps that an older Trindle installed for everyone, after the administrator's password.
# SAFETY: needs a human review before it ships
store-debian-remove-all = { $name } सभी के लिए अनइंस्टॉल करें

# Red words under the search box when the app asked for is not in Debian's list of apps on this computer.
store-debian-not-listed = वह ऐप Debian की ऐप्स सूची में नहीं है।

# Red words when Debian's lists have not been fetched to this computer, so no app can be installed from them.
store-debian-no-lists = Debian की ऐप्स सूची अभी इस कंप्यूटर पर नहीं है। अपडेट जाँचें, फिर दोबारा कोशिश करें।

# Red words when the computer could not reach Debian's servers to download an app.
store-debian-offline = Debian के सर्वर तक नहीं पहुँचा जा सका। इंटरनेट कनेक्शन जाँचें, फिर दोबारा कोशिश करें।

# Red words when apt's download of an app did not give a file. { $name } is the app's name.
store-debian-not-fetched = Debian से { $name } डाउनलोड नहीं हो सका। कुछ मिनट बाद दोबारा कोशिश करें।
store-debian-large = { $name } बड़ा डाउनलोड है: { $size }। डाउनलोड करने के लिए फिर से इंस्टॉल करें।


# Red words when the file that came for an app was not the size Debian's lists give. { $name } is the app's name.
store-debian-cut-short = { $name } का डाउनलोड बीच में रुक गया। दोबारा कोशिश करें।

# Red words when the file that came for an app was not that app's package. { $name } is the app's name.
store-debian-wrong-file = { $name } के लिए आई फ़ाइल सही नहीं थी, इसलिए कुछ भी इंस्टॉल नहीं किया गया।

# Red words when the disk has no room for an app and what it needs. { $name } is the app's name.
store-debian-disk-full = डिस्क पर { $name } के लिए पर्याप्त जगह नहीं है। कुछ जगह खाली करें, फिर दोबारा कोशिश करें।
store-too-many-installs = एक बार में केवल { $most } फ़ाइलें इंस्टॉल होने की प्रतीक्षा कर सकती हैं।
