# machine translated (Swahili), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = Nenosiri la msimamizi

# Under the heading: whose password the box is for; the person's name comes in.
# SAFETY: needs a human review before it ships
polkit-password-for = Nenosiri la { $user }

# Button that lets the step go ahead once the password is typed.
# SAFETY: needs a human review before it ships
polkit-allow = Ruhusu

# Button that stops the step and closes the question.
# SAFETY: needs a human review before it ships
polkit-cancel = Ghairi

# Said when the password typed is not accepted, and the question is asked again.
# SAFETY: needs a human review before it ships
polkit-not-accepted = Nenosiri si sahihi. Jaribu tena.

# Name a screen reader speaks for the password question window.
polkit-spoken = Nenosiri

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] Ombi lingine linasubiri.
       *[other] Maombi mengine { $n } yanasubiri.
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = Diski inahitaji nenosiri la msimamizi ili kuchukua picha ya hali kabla ya kutengeneza nafasi.

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = Diski inahitaji nenosiri la msimamizi ili kuzima faili ya swap wakati inatengeneza nafasi.

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = Diski inahitaji nenosiri la msimamizi ili kuwasha tena faili ya swap.

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = Washa usasishaji otomatiki

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = Zima usasishaji otomatiki

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = Ongeza mtu { $name }
polkit-step-password = Badilisha nenosiri la { $name }
polkit-step-admin-on = Mfanye { $name } msimamizi
polkit-step-admin-off = Mwondoe { $name } kuwa msimamizi
polkit-step-delete = Futa mtu { $name } na faili zake
polkit-step-face = Badilisha picha ya { $name }
polkit-step-face-remove = Ondoa picha ya { $name }
polkit-step-hands-clicker = Acha msaidizi wa kubofya ukiwa umewashwa wakati wa kuingia
polkit-step-hands-plugin = Hifadhi chaguo la kipanya na kibodi kwa { $name }
polkit-step-chip-reseal = Fanya upya ufunguaji wa diski kwa chipu
polkit-step-locale = Ongeza lugha { $name }
polkit-step-locale-remove = Ondoa lugha { $name }
polkit-step-hostname = Badilisha jina la kompyuta kuwa { $name }
polkit-step-apt-refresh = Angalia masasisho ya Debian
polkit-step-apt-upgrade = Sasisha vifurushi vya Debian na Trindle
polkit-step-apt-upgrade-named =
    { $count ->
        [one] Sasisha kifurushi cha Debian { $names } na Trindle
       *[other] Sasisha vifurushi { $count } vya Debian na Trindle: { $names }
    }
polkit-step-apt-upgrade-debian = Sasisha vifurushi vya Debian
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Sasisha kifurushi cha Debian { $names }
       *[other] Sasisha vifurushi { $count } vya Debian: { $names }
    }
polkit-step-apt-upgrade-trindle = Sasisha Trindle
polkit-step-source-add = Sakinisha { $name }
polkit-step-source-custom = Ongeza chanzo cha programu { $name }
polkit-step-source-remove = Ondoa { $name }
polkit-step-charge-limit-on = Weka kikomo cha kuchaji hadi 80%
polkit-step-charge-limit-off = Ruhusu kuchaji hadi 100%
polkit-step-boot-menu-shown = Onyesha menyu ya kuwasha
polkit-step-boot-menu-hidden = Ficha menyu ya kuwasha
polkit-step-update-checks-on = Washa ukaguzi wa masasisho
polkit-step-update-checks-off = Zima ukaguzi wa masasisho
polkit-step-security-updates-on = Washa masasisho otomatiki ya usalama
polkit-step-security-updates-off = Zima masasisho otomatiki ya usalama
polkit-step-radio-wifi = Washa Wi-Fi
polkit-step-radio-bluetooth = Washa Bluetooth
polkit-step-bluetooth-off = Zima Bluetooth
polkit-step-bluetooth-hide = Ficha kompyuta kwa vifaa vingine
polkit-step-firewall-sharing-on = Ruhusu kompyuta nyingine kufikia folda zilizoshirikiwa
polkit-step-firewall-sharing-off = Zuia kompyuta nyingine kufikia folda zilizoshirikiwa
polkit-step-firewall-on = Washa firewall
polkit-step-firewall-off = Zima firewall
polkit-step-firewall-plugin = Fungua milango ya firewall kwa programu jalizi { $name }
polkit-step-firewall-plugin-close = Funga milango ya firewall ya programu jalizi { $name }
polkit-step-firewall-port-open = Fungua mlango wa firewall { $name }
polkit-step-firewall-port-close = Funga mlango wa firewall { $name }
polkit-step-firmware-update = Sasisha firmware
polkit-step-firmware-update-named = Sasisha firmware ya { $names }
polkit-step-tailscale-on = Washa Tailscale
polkit-step-tailscale-off = Zima Tailscale
polkit-step-remove = Ondoa { $name }
polkit-step-install = Sakinisha { $name }
polkit-step-flatpak-on = Sakinisha Flatpak
polkit-step-flatpak-off = Ondoa Flatpak na programu zake
polkit-step-wifi-driver-install = Sakinisha kiendeshi cha Wi-Fi
polkit-step-dns-on = Washa DNS ya faragha
polkit-step-dns-off = Zima DNS ya faragha
polkit-step-dns-allow = Usizuie { $name } kamwe
polkit-step-dns-block = Zuia { $name } tena
polkit-step-dns-provider = Tumia { $name } kwa DNS ya faragha
polkit-step-plugin-catalogue-restart = Anzisha upya katalogi ya programu jalizi
polkit-step-snapshot-create = Chukua picha ya hali
polkit-step-snapshot-delete = Futa picha ya hali { $name }
polkit-step-snapshot-restore = Rejesha picha ya hali { $name }
polkit-step-snapshot-forget = Futa mfumo uliohifadhiwa baada ya kurejesha
polkit-step-zram-on = Washa kumbukumbu iliyobanwa
polkit-step-zram-off = Zima kumbukumbu iliyobanwa
polkit-step-home-snapshots-on = Washa picha za hali za folda ya nyumbani
polkit-step-home-snapshots-off = Zima picha za hali za folda ya nyumbani
polkit-step-home-snapshots-keep = Badilisha muda wa kuhifadhi picha za hali za folda ya nyumbani
polkit-step-home-snapshots-clear = Futa picha zote za hali za folda ya nyumbani
polkit-step-split-lock-on = Washa kupunguza kasi kwa split lock
polkit-step-split-lock-off = Zima kupunguza kasi kwa split lock
polkit-step-games-drive = Tumia diski kwa michezo
polkit-step-games-drive-forget = Acha kutumia diski kwa michezo
polkit-step-voice-install = Sakinisha Voice
polkit-step-voice-remove = Ondoa Voice
polkit-step-voice-tools-remove = Ondoa zana za Voice
polkit-step-mount = Unganisha folda iliyoshirikiwa { $name }
polkit-step-unmount = Tenganisha folda iliyoshirikiwa { $name }
polkit-step-unmount-all = Tenganisha folda zote zilizoshirikiwa
polkit-step-sharing-setup = Weka mipangilio ya kushiriki folda
polkit-step-sharing-password = Badilisha nenosiri la kushiriki
polkit-step-read-only-on = Washa ulinzi wa mfumo
polkit-step-read-only-off = Zima ulinzi wa mfumo
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = Badilisha mipangilio ya mfumo
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } na { $n } zaidi

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = Endesha { $name } kama msimamizi
# The live system's installer asking for the password.
polkit-run-installer = Sakinisha Trindle
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = Endesha programu jalizi { $name } kama msimamizi
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } (imeombwa na { $asker })
# When only the program that asked is known.
polkit-asked-only-by = Ufikiaji wa msimamizi kwa { $asker }

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = Ingiza { $name } kiotomatiki

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = Acha kuingiza { $name } kiotomatiki

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = Hamisha ufunguaji wa diski kwenye chipu

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = Weka nenosiri la diski

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = Onyesha msimbo wa simu
polkit-step-chip-repair = Rekebisha faili za kuwasha
polkit-step-smb-new = Fungua folda inayoshirikiwa kwenye kompyuta ambayo haijawahi kutumika
polkit-step-smb-outside = Fungua folda inayoshirikiwa iliyo nje ya mtandao wa ndani
polkit-step-hands-clicker-off = Zima msaidizi wa kubofya
polkit-step-hands-plugin-drop = Ondoa chaguo la kipanya na kibodi kwa { $name }

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = Washa kusoma kwa sauti
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = Washa kibodi ya skrini
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = Chukulia { $name } kama kibodi au kipanya halisi
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = Oanisha { $name }
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = Oanisha kibodi { $name }
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = Oanisha kipanya { $name }
polkit-ask-forget = Ondoa { $name }
polkit-pair-code = Andika kwenye kibodi, kisha bonyeza Enter
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = Fanya kompyuta ionekane kwa vifaa vingine
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = Ruhusu { $name } kudhibiti kibodi, kipanya na ubao wa kunakili
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = Ruhusu { $name } kushiriki kipanya na kibodi na kompyuta nyingine
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = Shiriki { $name } na programu za AI
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = Nenosiri
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = Nenosiri halikuwekwa
