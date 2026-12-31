
# machine translated (Hindi), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = वह लॉगिन नाम इस्तेमाल नहीं किया जा सकता।

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = यह लॉगिन नाम बहुत लंबा है।

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = { $name } नाम का कोई व्यक्ति नहीं है।

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } सिस्टम का खाता है, इसलिए Trindle ने उसमें कोई बदलाव नहीं किया।

# Red words in Settings when no password reached the helper that sets it.
# SAFETY: needs a human review before it ships
admin-password-none = कोई पासवर्ड नहीं दिया गया।

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
# SAFETY: needs a human review before it ships
admin-password-short =
    { $n ->
        [one] पासवर्ड में कम से कम { $n } अक्षर होना चाहिए।
       *[other] पासवर्ड में कम से कम { $n } अक्षर होने चाहिए।
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = पासवर्ड में नई पंक्ति नहीं हो सकती।

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } पहले से मौजूद है।

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-only-admin = { $name } अकेला प्रशासक है, इसलिए उसे प्रशासक ही रहना होगा।

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = लॉग इन किया हुआ खाता हटाया नहीं जा सकता।

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-delete-picture-kept = Trindle ने { $name } का खाता हटा दिया, पर उनकी लॉगिन स्क्रीन की तस्वीर नहीं हटा सका: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = यह तस्वीर बहुत बड़ी है।

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = यह Trindle की बनाई तस्वीर नहीं है।

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle लॉगिन स्क्रीन को तस्वीरों के फ़ोल्डर तक पहुँच नहीं दे सका: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = यह किसी भाषा का नाम नहीं है।

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle Debian की भाषाओं की सूची नहीं पढ़ सका: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian { $code } भाषा को नहीं पहचानता।

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = कंप्यूटर के नाम में केवल अक्षर, अंक और हाइफ़न हो सकते हैं। वह अधिकतम 63 वर्णों का हो सकता है और हाइफ़न से शुरू या खत्म नहीं हो सकता।

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = चार्जिंग सीमा अभी चालू है, पर कंप्यूटर बंद होने पर वह खो जाती है: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = पूरी चार्जिंग अभी चालू है, पर अगली बार कंप्यूटर चालू होने पर सीमा लौट आती है: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-sharing-still-on = दूसरे कंप्यूटर अब भी जुड़ सकते हैं, क्योंकि Trindle साझाकरण बंद नहीं कर सका: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = यह प्लगइन आईडी नहीं है।

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = ऐसा कोई व्यक्ति नहीं है।

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = उस व्यक्ति का कोई फ़ोल्डर नहीं है।

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-plugins-list-not-kept = Trindle अनुमति प्राप्त प्लगइन की सूची सहेज नहीं सका: { $why }।

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = ऐसा कोई प्लगइन नहीं है।

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = कुछ भी अपडेट नहीं हुआ। Trindle यह नहीं पता कर सका कि उसका कौन-सा संस्करण इंस्टॉल है, इसलिए वह अपना अपडेट अलग नहीं रख सका।

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = अपडेट इंस्टॉल हो रहे हैं

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = पिछले अपडेट के कुछ मिनट बाद तक प्रतीक्षा

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = सफ़ाई हो रही है

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Trindle इंस्टॉल हो रहा है

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = यह किसी पैकेज का नाम नहीं है।

# Red words when the package to remove is not installed.
admin-package-not-installed = वह पैकेज इंस्टॉल नहीं है।

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = यह ऐसा उपकरण नहीं है जिसे fwupd जानता हो।

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle नहीं जान सकता कि Tailscale चालू करने को किसने कहा।

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = ब्लॉकिंग समय पर शुरू नहीं हुई।

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
# SAFETY: needs a human review before it ships
admin-blocking-not-off = ब्लॉकिंग पूरी तरह बंद नहीं है: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle { $path } को वापस नहीं रख सका: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = यह किसी साइट का नाम नहीं है।

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = ऐसा कोई सर्वर नहीं है।

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } अपनी ज़रूरत की हर चीज़ मिलने से पहले ही रुक गया, इसलिए काम पूरा नहीं हुआ: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } विफल रहा।

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
admin-file-not-removed = Trindle { $path } हटा नहीं सका: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = कुछ भी नहीं बदला गया, क्योंकि Trindle { $path } को पढ़ नहीं सका: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle चीज़ों को पहले जैसा भी नहीं कर सका: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = वह अवधि विकल्पों में से नहीं है।

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle को होम फ़ोल्डर के स्नैपशॉट नहीं मिल रहे।

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = जहाँ होम फ़ोल्डर के स्नैपशॉट वाला फ़ोल्डर होना चाहिए, वहाँ एक फ़ाइल है।

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle नहीं जान सकता कि किसने कहा।

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = यह केवल pkexec से चलता है।

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = यह किसी कंप्यूटर का नाम नहीं है।

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = यह किसी साझा फ़ोल्डर का नाम नहीं है।

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = यह किसी कंप्यूटर का पता नहीं है।

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = यह किसी साझा फ़ोल्डर का पाथ नहीं है।

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = यहाँ केवल व्यक्ति के अपने साझा फ़ोल्डर बंद किए जा सकते हैं।

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = वहाँ कोई साझा फ़ोल्डर खुला नहीं है।

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Trindle के सेट अप करने के बाद किसी ने { $path } को बदल दिया है, इसलिए वहाँ कुछ भी जुड़ा नहीं है।

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } वैसा नहीं है जैसा Trindle ने छोड़ा था।

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = बहुत ज़्यादा साझा फ़ोल्डर खुले हैं।

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } इंस्टॉल नहीं है। यह Debian के { $package } पैकेज के साथ आता है।

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle लॉगिन की जानकारी पढ़ नहीं सका।

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle नहीं पढ़ सका कि क्या माउंट है: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = कोई प्रोग्राम अब भी फ़ोल्डर में कुछ इस्तेमाल कर रहा है। प्रोग्राम बंद करें, फिर दोबारा कोशिश करें।

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = वह कंप्यूटर जवाब नहीं दे रहा। लॉग आउट पर साझा फ़ोल्डर बंद हो जाता है।

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = स्थानीय नेटवर्क से बाहर के कंप्यूटर के लिए व्यवस्थापक पासवर्ड आवश्यक है।

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = यह उपयोगकर्ता आईडी नहीं है।

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle sambashare समूह बना नहीं सका।

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Samba लाया जा रहा है

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = साझाकरण तैयार किया जा रहा है

# Red words in Settings when a sharing password is set before sharing is set up.
# SAFETY: needs a human review before it ships
admin-sharing-not-set-up = साझाकरण अभी तैयार नहीं है। पहले कोई फ़ोल्डर साझा करें।

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = कंप्यूटर अब भी नेटवर्क पर दिख रहा है: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = यह स्नैपशॉट संख्या नहीं है।

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = सेटिंग्स में लिया गया

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle यह नहीं पता कर सका कि सिस्टम किस डिस्क पर है।

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = सिस्टम अपने अलग Btrfs सबवॉल्यूम में नहीं है, इसलिए Trindle उसे स्नैपशॉट से नहीं बदल सकता।

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle { $url } से हस्ताक्षर कुंजी नहीं ला सका।

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = उस पते ने हस्ताक्षर कुंजी वापस नहीं भेजी।

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = { $url } से मिली हस्ताक्षर कुंजी ज्ञात कुंजी से मेल नहीं खाती। कुछ भी नहीं जोड़ा गया।

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = कुछ भी नहीं बदला गया, क्योंकि Trindle { $path } को पढ़ नहीं सका: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = इसकी हस्ताक्षर कुंजी लाई जा रही है

# Second line of the progress while a source is added.
admin-step-adding-source = इसे जोड़ा जा रहा है और इसकी सूची पढ़ी जा रही है

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle इस स्रोत को इस्तेमाल नहीं कर सका। { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle इस स्रोत का इस्तेमाल नहीं कर सका, इसलिए उसने इसे फिर हटा दिया। { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-tailscale-operator = { $user } अभी इसे चालू या बंद नहीं कर सकता: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle { $user } के लिए इसे शुरू नहीं कर सका: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-claude-kvm = Trindle { $user } को वर्चुअल मशीन इस्तेमाल करने की अनुमति नहीं दे सका, जो Cowork को चाहिए: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-docker = Trindle { $user } को बिना पासवर्ड इसे इस्तेमाल करने की अनुमति नहीं दे सका: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } इंस्टॉल है, पर Trindle उसकी तैयारी पूरी नहीं कर सका: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = इसे इंस्टॉल किया जा रहा है

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = यह तैयार स्रोतों में से कोई नहीं है।

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } उस तरह के कंप्यूटर ({ $arch }) के लिए नहीं बना है।

# Last line of the progress while a program is installed.
admin-step-setting-up = इसे तैयार किया जा रहा है

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = हर पता एक सादा वेब पता होना चाहिए जो https:// से शुरू हो।

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = सूट और कंपोनेंट सादे शब्द होने चाहिए।

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = यह पैकेज का नाम नहीं है।

# First line of the progress while a source and its program are taken away.
admin-step-removing = इसे हटाया जा रहा है

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = सूचियाँ फिर से पढ़ी जा रही हैं

# Red words in Apps when the source to remove was not added by Trindle.
# SAFETY: needs a human review before it ships
admin-source-not-ours = यहाँ केवल वे स्रोत हटाए जा सकते हैं जो Trindle ने जोड़े थे।

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = स्रोत अब भी मौजूद है: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = स्नैपशॉट { $n } डिस्क पर नहीं है।

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-not-ready = कुछ भी नहीं बदला गया, क्योंकि Trindle स्नैपशॉट तैयार नहीं कर सका। { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-aside = Trindle मौजूदा सिस्टम को अलग नहीं रख सका: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-stranded = मौजूदा सिस्टम का नाम अब { $sub } के बजाय { $aside } है, और जब तक उसका नाम फिर { $sub } नहीं होता, कंप्यूटर शुरू नहीं होगा: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-snapshots-across = Trindle स्नैपशॉट दूसरी ओर नहीं ले जा सका: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-in-place = Trindle स्नैपशॉट को उसकी जगह पर नहीं रख सका: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle अलग रखे गए सिस्टमों की सूची अपडेट नहीं कर सका: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
# SAFETY: needs a human review before it ships
admin-restore-not-removed = Trindle { $names } हटा नहीं सका।

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = हटाए गए, अब ज़रूरत नहीं: { $list }।

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = सभी अपडेट इंस्टॉल नहीं हुए। रोके गए: { $list }।

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = { $feature } बंद है, क्योंकि उसका ड्राइवर ({ $driver }, DKMS) अभी नए Linux कर्नेल के लिए नहीं बन पा रहा।

admin-driver-off = ड्राइवर ({ $driver }, DKMS) अभी नए Linux कर्नेल के लिए नहीं बन पा रहा। जिन सुविधाओं को इसकी ज़रूरत है, वे बंद हैं।

# Said once after the drivers that are off.
admin-driver-off-rest = कर्नेल और बाकी अपडेट इंस्टॉल हो गए।

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = वर्चुअल कैमरा

admin-language-in-use = { $code } वह भाषा है जिसमें कंप्यूटर शुरू होता है, इसलिए इसे हटाया नहीं जा सकता।

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = बंद करने के लिए कोई स्प्लिट-लॉक धीमापन नहीं।

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle को वह ड्राइव नहीं मिली, या वह सिस्टम ड्राइव है।

# The drive could not be closed where it was open.
admin-games-drive-busy = ड्राइव उपयोग में है। उस पर खुली फ़ाइलें या प्रोग्राम बंद करें, फिर दोबारा कोशिश करें: { $why }

# Another software change has the read-only system open.
admin-system-busy = सॉफ़्टवेयर में एक और बदलाव चल रहा है। उसके पूरा होने पर दोबारा कोशिश करें।

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = कुछ भी नहीं बदला गया, क्योंकि Trindle सिस्टम को अनलॉक नहीं कर सका: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle सिस्टम को दोबारा लॉक नहीं कर सका। अगली बार चालू होने पर वह लॉक हो जाता है: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle /usr/local को लिखने योग्य नहीं रख सका: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = इसे केवल root चला सकता है, और pkexec के ज़रिए नहीं।

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Btrfs चाहिए।

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = स्नैपशॉट अपनी जगह पर है, और कंप्यूटर उसी से शुरू होता है। Trindle पुराने सिस्टम की सफ़ाई पूरी नहीं कर सका और कंप्यूटर के अगली बार चालू होने पर फिर कोशिश करता है: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = ज़्यादा से ज़्यादा { $most } पोर्ट खुले रह सकते हैं।

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle खुले पोर्ट की सूची सहेज नहीं सका: { $why }।

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = फ़ायरवॉल अब भी चालू है: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = प्लगइन अब अनुमति वाले पोर्ट से अलग नेटवर्क पोर्ट माँग रहा है। उन्हें खोलने के लिए फिर से अनुमति दें।

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = प्रोग्राम केवल उसी व्यक्ति के लिए जोड़ा जा सकता है जो उसे माँगता है।

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = एक और रिस्टोर ने अभी-अभी यही नाम इस्तेमाल किया। कुछ सेकंड रुकें, फिर दोबारा कोशिश करें।

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle { $path } को अलग नहीं कर सका: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [one] 1 साझा फ़ोल्डर ने जवाब नहीं दिया, इसलिए वह अब भी जुड़ा है। कंप्यूटर बंद होने पर वह अलग हो जाता है।
       *[other] { $n } साझा फ़ोल्डरों ने जवाब नहीं दिया, इसलिए वे अब भी जुड़े हैं। कंप्यूटर बंद होने पर वे अलग हो जाते हैं।
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle स्वैप फ़ाइल { $path } बंद नहीं कर सका: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle स्वैप फ़ाइल { $path } दोबारा चालू नहीं कर सका: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } सिस्टम की स्वैप फ़ाइलों में नहीं है।

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle स्वैप फ़ाइल { $path } इस्तेमाल नहीं करेगा, क्योंकि दूसरे लोग { $why } को बदल या पढ़ सकते हैं।

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle को नहीं मिला कि स्वैप फ़ाइल अब कहाँ है। हाइबरनेशन से जागना शायद काम न करे।

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = रीस्टार्ट के बाद हाइबरनेट फिर से काम करता है।

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = चिप पहले से तैयार हो रही है। इसके पूरा होने तक रुकें।

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = डिस्क का पासवर्ड गलत है।

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = बहुत सारे गलत पासवर्ड। एक मिनट रुकें, फिर कोशिश करें।

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = पिछली बार चिप ने डिस्क खोली थी, इसलिए कुछ करना नहीं है।

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = कंप्यूटर शुरू होने के बाद डिस्क बदल गई है। फिर चालू करें, फिर कोशिश करें।

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = सुरक्षा चिप नहीं मिली। उसे BIOS में चालू करें, फिर कोशिश करें।

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = चिप तैयार करने वाला टूल clevis इंस्टॉल नहीं है।

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = डिस्क में एक और कुंजी के लिए जगह नहीं है।

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = चिप तैयार नहीं हो सकी। डिस्क अब भी पासवर्ड से खुलती है।
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = स्टार्ट-अप फ़ाइलें अपडेट के बाहर बदलीं, इसलिए चिप सेट नहीं की गई।
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = इस शुरुआत में मौजूदा स्टार्ट-अप फ़ाइलें इस्तेमाल नहीं हुईं। रीस्टार्ट करें, फिर दोबारा कोशिश करें।
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS, Trindle से पहले किसी डिस्क से ड्राइवर या प्रोग्राम लोड करता है, इसलिए चिप सेट नहीं हुई। BIOS में इसे बंद करें, फिर रीस्टार्ट करें।
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = यह Trindle की सामान्य शुरुआत नहीं है, इसलिए चिप सेट नहीं हुई। डिस्क अब भी अपने पासवर्ड से खुलती है।
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Secure Boot बंद है, इसलिए चिप सेट नहीं हुई। BIOS में इसे चालू करें, फिर रीस्टार्ट करें।
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Secure Boot कुंजियाँ बदल गईं, इसलिए चिप सेट नहीं हुई।
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = चिप अब डिस्क नहीं खोलती, इसलिए भूला हुआ पासवर्ड बदला नहीं जा सकता।


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = कंप्यूटर स्नैपशॉट से चल रहा हो, तो बूट मेनू नहीं बदला जा सकता। पहले उसे सामान्य रूप से रीस्टार्ट करें।

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = ऐसा कोई बूट मेनू नहीं जिसे Trindle बदल सके।

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = बूट मेनू में पहले से बदलाव हो रहा है। थोड़ी देर में फिर कोशिश करें।

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle बूट मेनू की पसंद सहेज नहीं सका: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = बूट मेनू बनाने में बहुत समय लगा, इसलिए उसे जैसा था वैसा ही छोड़ दिया गया।

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle बूट मेनू बना नहीं सका: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = इंस्टॉल नहीं हुआ, क्योंकि इससे { $list } हट जाते।

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = यह एक्स्ट्रा में से कोई नहीं है।

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = हटाया नहीं गया, क्योंकि इससे { $list } भी हट जाते।

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = { $place } हटाया नहीं जा सका: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = { $name } का होम फ़ोल्डर उनका अपना नहीं है, इसलिए उसमें Flatpak का डेटा छोड़ दिया गया।

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = { $name } का होम फ़ोल्डर खोला नहीं जा सका, इसलिए उसमें Flatpak का डेटा छोड़ दिया गया: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = Wi-Fi ड्राइवर की प्रति कंप्यूटर पर नहीं है।

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = इंस्टॉल नहीं हुआ, क्योंकि { $path } बदली जा सकती थी।

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = इंस्टॉल नहीं हुआ, क्योंकि Wi-Fi ड्राइवर की प्रति खराब है।

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = इंस्टॉल नहीं हुआ, क्योंकि इसके लिए इंटरनेट से { $list } भी चाहिए।

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Wi-Fi ड्राइवर की प्रति किसी दूसरे Linux कर्नेल के लिए है। केबल लगाएँ, या फ़ोन को USB से जोड़ें, फिर और खोलें।

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Wi-Fi ड्राइवर मौजूदा कर्नेल के लिए नहीं बन सकता, इसलिए उसे फिर हटा दिया गया।

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = Secure Boot चालू होने पर ड्राइवर तभी काम करता है जब Trindle इंस्टॉल हो। Trindle इंस्टॉल करें, फिर वहाँ ड्राइवर इंस्टॉल करें।

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = केवल अक्षर और अंक इस्तेमाल करें, अधिकतम 64।

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = ड्राइवर की कुंजी कंप्यूटर पर नहीं है। पहले ड्राइवर इंस्टॉल करें।

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = ऐसी कोई कंप्रेस्ड मेमोरी नहीं जिसे Trindle बदल सके।

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = कंप्रेस्ड मेमोरी चालू नहीं की जा सकी: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = कंप्रेस्ड मेमोरी बंद नहीं की जा सकी: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = { $seconds } सेकंड बाद भी एक सुरक्षा अपडेट इंस्टॉल हो रहा था, इसलिए कंप्यूटर और इंतज़ार किए बिना बंद हो गया।

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Flatpak ऐप्स खुले हैं: { $list }। पहले उन्हें बंद करें, फिर Flatpak बंद करें।

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Flatpak चालू करने से पहले ये पैकेज कंप्यूटर पर नहीं थे, और अब भी वहीं हैं: { $list }।

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Flatpak चालू करने से पहले रखी गई पैकेज सूची पढ़ी नहीं जा सकी, इसलिए जाँचा नहीं गया कि क्या बचा है: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = इसके अंदर कोई ड्राइव या साझा फ़ोल्डर माउंट है

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = कुछ भी अपडेट नहीं हुआ। अपडेट के स्रोत पढ़े नहीं जा सके।

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN में 6 से 12 अंक होने चाहिए।

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } लॉग इन नहीं कर सकता, इसलिए Trindle ने कुछ नहीं बदला।

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = स्वचालित लॉग इन सेट नहीं हो सका। लॉग इन स्क्रीन की सेटिंग नहीं मिलीं।

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = स्वचालित लॉग इन पहले से किसी और तरीके से सेट है, इसलिए Trindle ने कुछ नहीं बदला।

admin-cache-changed = { $path } की फ़ाइलें कॉपी होते समय बदल गईं, इसलिए कुछ भी नहीं ले जाया गया।
admin-cache-kept = { $path } रखा गया: इसकी हर चीज़ नए फ़ोल्डर में नहीं है।
admin-cache-refused = { $path } जैसा था वैसा ही छोड़ा गया: यह एक लिंक, माउंट है या उस व्यक्ति का अपना फ़ोल्डर नहीं है।
admin-cache-failed = { $name } का कैश सबवॉल्यूम नहीं बनाया गया: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = पिन गलत है।

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = नया पासवर्ड काम करता है। पुराना हटाया नहीं जा सका।
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = स्टार्ट-अप फ़ाइलें इंस्टॉल किए गए पैकेज से मेल नहीं खातीं, इसलिए कुछ भी ठीक नहीं किया गया।
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = फ़ॉलबैक स्टार्ट-अप फ़ोल्डर में किसी दूसरे सिस्टम का लोडर है, इसलिए कुछ भी ठीक नहीं किया गया।
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS पहले Trindle के बजाय कुछ और शुरू करता है, इसलिए कुछ भी ठीक नहीं किया गया।
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS Trindle से पहले किसी डिस्क से कोई ड्राइवर या प्रोग्राम लोड करता है, इसलिए कुछ भी ठीक नहीं किया गया।
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = स्नैपशॉट से स्टार्ट-अप फ़ाइलें ठीक नहीं की जा सकतीं। पहले सामान्य रूप से रीस्टार्ट करें।
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = पहले इस्तेमाल न किए गए कंप्यूटर के लिए व्यवस्थापक पासवर्ड आवश्यक है।

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = दिखाए जाने के बाद डिवाइस बदल गया। कुछ भी पेयर नहीं हुआ।

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = केवल यही कीबोर्ड जुड़ा है। पहले कोई दूसरा कीबोर्ड जोड़ें।

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = पहले डिवाइस को पेयरिंग मोड में रखें। कुछ भी हटाया नहीं गया।

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = पेयरिंग कोड दिखाने के लिए कोई स्क्रीन नहीं है। कुछ भी हटाया नहीं गया।

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = ब्लूटूथ दूसरे प्रोग्रामों के लिए खुला है। कुछ भी पेयर नहीं किया गया।
