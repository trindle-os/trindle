# SAFETY: needs a human review before it ships
# machine translated (Hindi), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = एडमिनिस्ट्रेटर का पासवर्ड

# SAFETY: needs a human review before it ships
# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = { $user } का पासवर्ड

# SAFETY: needs a human review before it ships
# Button that lets the step go ahead once the password is typed.
polkit-allow = अनुमति दें

# SAFETY: needs a human review before it ships
# Button that stops the step and closes the question.
polkit-cancel = रद्द करें

# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = पासवर्ड गलत है। फिर से कोशिश करें।

# Name a screen reader speaks for the password question window.
polkit-spoken = पासवर्ड

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] एक और अनुरोध इंतज़ार में है।
       *[other] { $n } और अनुरोध इंतज़ार में हैं।
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = जगह बनाने से पहले स्नैपशॉट लेने के लिए ड्राइव को एडमिनिस्ट्रेटर का पासवर्ड चाहिए।

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = जगह बनाते समय स्वैप फ़ाइल बंद करने के लिए ड्राइव को एडमिनिस्ट्रेटर का पासवर्ड चाहिए।

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = स्वैप फ़ाइल को फिर से चालू करने के लिए ड्राइव को एडमिनिस्ट्रेटर का पासवर्ड चाहिए।

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = स्वचालित अपडेट चालू करें

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = स्वचालित अपडेट बंद करें

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = व्यक्ति { $name } जोड़ें

polkit-step-password = { $name } का पासवर्ड बदलें

polkit-step-admin-on = { $name } को एडमिनिस्ट्रेटर बनाएँ

polkit-step-admin-off = { $name } का एडमिनिस्ट्रेटर होना बंद करें

polkit-step-delete = व्यक्ति { $name } और उनकी फ़ाइलें मिटाएँ

polkit-step-face = { $name } की तस्वीर बदलें

polkit-step-face-remove = { $name } की तस्वीर हटाएँ
polkit-step-hands-clicker = लॉगिन पर क्लिक सहायता चालू रखें
polkit-step-hands-plugin = { $name } के लिए माउस और कीबोर्ड का चुनाव रखें

polkit-step-chip-reseal = चिप से डिस्क अनलॉक नया करें

polkit-step-locale = भाषा { $name } जोड़ें

polkit-step-locale-remove = भाषा { $name } हटाएँ

polkit-step-hostname = कंप्यूटर का नाम बदलकर { $name } करें

polkit-step-apt-refresh = Debian अपडेट जाँचें

polkit-step-apt-upgrade = Debian पैकेज और Trindle अपडेट करें

polkit-step-apt-upgrade-named =
    { $count ->
        [one] Debian पैकेज { $names } और Trindle अपडेट करें
       *[other] { $count } Debian पैकेज और Trindle अपडेट करें: { $names }
    }

polkit-step-apt-upgrade-debian = Debian पैकेज अपडेट करें

polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Debian पैकेज { $names } अपडेट करें
       *[other] { $count } Debian पैकेज अपडेट करें: { $names }
    }

polkit-step-apt-upgrade-trindle = Trindle अपडेट करें

polkit-step-source-add = { $name } इंस्टॉल करें

polkit-step-source-custom = सॉफ़्टवेयर स्रोत { $name } जोड़ें

polkit-step-source-remove = { $name } हटाएँ

polkit-step-charge-limit-on = चार्जिंग 80% तक सीमित करें

polkit-step-charge-limit-off = चार्जिंग 100% तक होने दें

polkit-step-boot-menu-shown = बूट मेनू दिखाएँ

polkit-step-boot-menu-hidden = बूट मेनू छिपाएँ

polkit-step-update-checks-on = अपडेट जाँच चालू करें

polkit-step-update-checks-off = अपडेट जाँच बंद करें

polkit-step-security-updates-on = स्वचालित सुरक्षा अपडेट चालू करें

polkit-step-security-updates-off = स्वचालित सुरक्षा अपडेट बंद करें

polkit-step-radio-wifi = Wi-Fi चालू करें

polkit-step-radio-bluetooth = Bluetooth चालू करें
polkit-step-bluetooth-off = Bluetooth बंद करें
polkit-step-bluetooth-hide = कंप्यूटर को दूसरे डिवाइसों से छिपाएँ

polkit-step-firewall-sharing-on = दूसरे कंप्यूटरों को साझा फ़ोल्डर तक पहुँचने दें

polkit-step-firewall-sharing-off = दूसरे कंप्यूटरों को साझा फ़ोल्डर तक पहुँचने से रोकें

polkit-step-firewall-on = फ़ायरवॉल चालू करें

polkit-step-firewall-off = फ़ायरवॉल बंद करें

polkit-step-firewall-plugin = प्लगइन { $name } के लिए फ़ायरवॉल पोर्ट खोलें

polkit-step-firewall-plugin-close = प्लगइन { $name } के फ़ायरवॉल पोर्ट बंद करें

polkit-step-firewall-port-open = फ़ायरवॉल पोर्ट { $name } खोलें

polkit-step-firewall-port-close = फ़ायरवॉल पोर्ट { $name } बंद करें

polkit-step-firmware-update = फ़र्मवेयर अपडेट करें

polkit-step-firmware-update-named = { $names } का फ़र्मवेयर अपडेट करें

polkit-step-tailscale-on = Tailscale चालू करें

polkit-step-tailscale-off = Tailscale बंद करें

polkit-step-remove = { $name } हटाएँ

polkit-step-install = { $name } इंस्टॉल करें

polkit-step-flatpak-on = Flatpak इंस्टॉल करें

polkit-step-flatpak-off = Flatpak और उसके ऐप हटाएँ

polkit-step-wifi-driver-install = Wi-Fi ड्राइवर इंस्टॉल करें


polkit-step-dns-on = निजी DNS चालू करें

polkit-step-dns-off = निजी DNS बंद करें

polkit-step-dns-allow = { $name } को कभी ब्लॉक न करें

polkit-step-dns-block = { $name } को फिर ब्लॉक करें

polkit-step-dns-provider = निजी DNS के लिए { $name } इस्तेमाल करें

polkit-step-plugin-catalogue-restart = प्लगइन सूची फिर शुरू करें

polkit-step-snapshot-create = स्नैपशॉट लें

polkit-step-snapshot-delete = स्नैपशॉट { $name } मिटाएँ

polkit-step-snapshot-restore = स्नैपशॉट { $name } बहाल करें

polkit-step-snapshot-forget = बहाली के बाद रखा गया सिस्टम मिटाएँ

polkit-step-zram-on = संकुचित मेमोरी चालू करें

polkit-step-zram-off = संकुचित मेमोरी बंद करें

polkit-step-home-snapshots-on = होम फ़ोल्डर के स्नैपशॉट चालू करें

polkit-step-home-snapshots-off = होम फ़ोल्डर के स्नैपशॉट बंद करें

polkit-step-home-snapshots-keep = होम फ़ोल्डर के स्नैपशॉट रखने की अवधि बदलें

polkit-step-home-snapshots-clear = होम फ़ोल्डर के सभी स्नैपशॉट मिटाएँ

polkit-step-split-lock-on = स्प्लिट लॉक धीमा करना चालू करें

polkit-step-split-lock-off = स्प्लिट लॉक धीमा करना बंद करें

polkit-step-games-drive = गेम के लिए ड्राइव इस्तेमाल करें

polkit-step-games-drive-forget = गेम के लिए ड्राइव इस्तेमाल करना बंद करें

polkit-step-voice-install = Voice इंस्टॉल करें

polkit-step-voice-remove = Voice हटाएँ

polkit-step-voice-tools-remove = Voice के टूल हटाएँ

polkit-step-mount = शेयर { $name } माउंट करें

polkit-step-unmount = शेयर { $name } अनमाउंट करें

polkit-step-unmount-all = सभी शेयर अनमाउंट करें

polkit-step-sharing-setup = फ़ोल्डर साझा करना सेट करें

polkit-step-sharing-password = साझा करने का पासवर्ड बदलें

polkit-step-read-only-on = सिस्टम सुरक्षा चालू करें

polkit-step-read-only-off = सिस्टम सुरक्षा बंद करें

# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = सिस्टम सेटिंग बदलें

# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } और { $n } अन्य

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = { $name } को एडमिनिस्ट्रेटर के रूप में चलाएँ

# The live system's installer asking for the password.
polkit-run-installer = Trindle इंस्टॉल करें

# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = प्लगइन { $name } को एडमिनिस्ट्रेटर के रूप में चलाएँ

# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } ({ $asker } द्वारा माँगा गया)

# When only the program that asked is known.
polkit-asked-only-by = { $asker } के लिए एडमिनिस्ट्रेटर पहुँच

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = { $name } को स्वचालित रूप से लॉग इन करें

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = { $name } को स्वचालित रूप से लॉग इन करना बंद करें

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = डिस्क अनलॉक को चिप पर ले जाएँ

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = डिस्क पासवर्ड सेट करें

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = फ़ोन कोड दिखाएँ
polkit-step-chip-repair = स्टार्ट-अप फ़ाइलें ठीक करें
polkit-step-smb-new = पहले इस्तेमाल न किए गए कंप्यूटर पर साझा फ़ोल्डर खोलें
polkit-step-smb-outside = स्थानीय नेटवर्क से बाहर का साझा फ़ोल्डर खोलें
polkit-step-hands-clicker-off = क्लिक सहायता बंद करें
polkit-step-hands-plugin-drop = { $name } के लिए माउस और कीबोर्ड का चुनाव हटाएँ

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = ज़ोर से पढ़ना चालू करें
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = ऑन-स्क्रीन कीबोर्ड चालू करें
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = { $name } को असली कीबोर्ड या माउस मानें
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = { $name } को पेयर करें
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = कीबोर्ड { $name } को पेयर करें
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = माउस { $name } को पेयर करें
polkit-ask-forget = { $name } हटाएँ
polkit-pair-code = कीबोर्ड पर टाइप करें, फिर Enter दबाएँ
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = कंप्यूटर को दूसरे डिवाइसों के लिए दिखने योग्य बनाएँ
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = { $name } को कीबोर्ड, माउस और क्लिपबोर्ड नियंत्रित करने दें
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = { $name } को दूसरे कंप्यूटर के साथ माउस और कीबोर्ड साझा करने दें
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = { $name } को AI प्रोग्रामों के साथ साझा करें
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = पासवर्ड
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = पासवर्ड नहीं दिया गया
