
# machine translated (Urdu), not yet reviewed by a person.

# Heading of the card asking for the administrator's password.
polkit-title = منتظم کا پاس ورڈ

# SAFETY: needs a human review before it ships
# Under the heading: whose password the box is for; the person's name comes in.
polkit-password-for = { $user } کا پاس ورڈ

# SAFETY: needs a human review before it ships
# Button that lets the step go ahead once the password is typed.
polkit-allow = اجازت دیں

# SAFETY: needs a human review before it ships
# Button that stops the step and closes the question.
polkit-cancel = منسوخ کریں

# SAFETY: needs a human review before it ships
# Said when the password typed is not accepted, and the question is asked again.
polkit-not-accepted = پاس ورڈ غلط ہے۔ دوبارہ کوشش کریں۔

# Name a screen reader speaks for the password question window.
polkit-spoken = پاس ورڈ

# Under the password box, when other requests for a password are waiting for
# this one to end. { $n } is how many.
polkit-waiting-behind =
    { $n ->
        [one] ایک اور درخواست انتظار میں ہے۔
       *[other] { $n } اور درخواستیں انتظار میں ہیں۔
    }

# Under the heading, when Drives asks for the password to take the snapshot before making room.
polkit-reason-drives-snapshot = جگہ بنانے سے پہلے اسنیپ شاٹ لینے کے لیے ڈرائیوز کو ایڈمنسٹریٹر کا پاس ورڈ چاہیے۔

# Under the heading, when Drives asks for the password to switch a swap file off before making room.
polkit-reason-drives-swap-off = جگہ بناتے وقت سواپ فائل بند کرنے کے لیے ڈرائیوز کو ایڈمنسٹریٹر کا پاس ورڈ چاہیے۔

# Under the heading, when Drives asks for the password to switch a swap file back on.
polkit-reason-drives-swap-on = سواپ فائل دوبارہ چالو کرنے کے لیے ڈرائیوز کو ایڈمنسٹریٹر کا پاس ورڈ چاہیے۔

# Heading of the password box for switching auto update on.
polkit-step-auto-update-on = خودکار اپ ڈیٹ آن کریں

# Heading of the password box for switching auto update off.
polkit-step-auto-update-off = خودکار اپ ڈیٹ بند کریں

## What the password is for (src/common/admin_words.rs)

# Heading line of the password box for a step of the computer's own helper: the action, then the thing it is done to. { $name } is a person, program, plugin or share.
polkit-step-add = صارف { $name } شامل کریں
polkit-step-password = { $name } کا پاس ورڈ تبدیل کریں
polkit-step-admin-on = { $name } کو ایڈمنسٹریٹر بنائیں
polkit-step-admin-off = { $name } کی ایڈمنسٹریٹر حیثیت ختم کریں
polkit-step-delete = صارف { $name } اور اس کی فائلیں حذف کریں
polkit-step-face = { $name } کی تصویر تبدیل کریں
polkit-step-face-remove = { $name } کی تصویر ہٹائیں
polkit-step-hands-clicker = لاگ اِن پر کلک کی مدد چالو رکھیں
polkit-step-hands-plugin = { $name } کے لیے ماؤس اور کی بورڈ کا انتخاب محفوظ کریں
polkit-step-chip-reseal = چپ سے ڈسک ان لاک کی تجدید کریں
polkit-step-locale = زبان { $name } شامل کریں
polkit-step-locale-remove = زبان { $name } ہٹائیں
polkit-step-hostname = کمپیوٹر کا نام تبدیل کر کے { $name } رکھیں
polkit-step-apt-refresh = Debian اپ ڈیٹس چیک کریں
polkit-step-apt-upgrade = Debian پیکجز اور Trindle اپ ڈیٹ کریں
polkit-step-apt-upgrade-named =
    { $count ->
        [one] Debian پیکج { $names } اور Trindle اپ ڈیٹ کریں
       *[other] { $count } Debian پیکجز اور Trindle اپ ڈیٹ کریں: { $names }
    }
polkit-step-apt-upgrade-debian = Debian پیکجز اپ ڈیٹ کریں
polkit-step-apt-upgrade-debian-named =
    { $count ->
        [one] Debian پیکج { $names } اپ ڈیٹ کریں
       *[other] { $count } Debian پیکجز اپ ڈیٹ کریں: { $names }
    }
polkit-step-apt-upgrade-trindle = Trindle اپ ڈیٹ کریں
polkit-step-source-add = { $name } انسٹال کریں
polkit-step-source-custom = سافٹ ویئر ماخذ { $name } شامل کریں
polkit-step-source-remove = { $name } ہٹائیں
polkit-step-charge-limit-on = چارجنگ 80% تک محدود کریں
polkit-step-charge-limit-off = 100% تک چارجنگ کی اجازت دیں
polkit-step-boot-menu-shown = بوٹ مینو دکھائیں
polkit-step-boot-menu-hidden = بوٹ مینو چھپائیں
polkit-step-update-checks-on = اپ ڈیٹ کی جانچ آن کریں
polkit-step-update-checks-off = اپ ڈیٹ کی جانچ بند کریں
polkit-step-security-updates-on = خودکار سیکیورٹی اپ ڈیٹس آن کریں
polkit-step-security-updates-off = خودکار سیکیورٹی اپ ڈیٹس بند کریں
polkit-step-radio-wifi = Wi-Fi آن کریں
polkit-step-radio-bluetooth = Bluetooth آن کریں
polkit-step-bluetooth-off = Bluetooth بند کریں
polkit-step-bluetooth-hide = کمپیوٹر کو دوسرے آلات سے چھپائیں
polkit-step-firewall-sharing-on = دوسرے کمپیوٹروں کو مشترکہ فولڈرز تک رسائی دیں
polkit-step-firewall-sharing-off = دوسرے کمپیوٹروں کو مشترکہ فولڈرز تک رسائی سے روکیں
polkit-step-firewall-on = فائر وال آن کریں
polkit-step-firewall-off = فائر وال بند کریں
polkit-step-firewall-plugin = پلگ اِن { $name } کے لیے فائر وال پورٹس کھولیں
polkit-step-firewall-plugin-close = پلگ اِن { $name } کے فائر وال پورٹس بند کریں
polkit-step-firewall-port-open = فائر وال پورٹ { $name } کھولیں
polkit-step-firewall-port-close = فائر وال پورٹ { $name } بند کریں
polkit-step-firmware-update = فرم ویئر اپ ڈیٹ کریں
polkit-step-firmware-update-named = { $names } کا فرم ویئر اپ ڈیٹ کریں
polkit-step-tailscale-on = Tailscale آن کریں
polkit-step-tailscale-off = Tailscale بند کریں
polkit-step-remove = { $name } ہٹائیں
polkit-step-install = { $name } انسٹال کریں
polkit-step-flatpak-on = Flatpak انسٹال کریں
polkit-step-flatpak-off = Flatpak اور اس کی ایپس ہٹائیں
polkit-step-wifi-driver-install = Wi-Fi ڈرائیور انسٹال کریں
polkit-step-dns-on = نجی DNS آن کریں
polkit-step-dns-off = نجی DNS بند کریں
polkit-step-dns-allow = { $name } کو کبھی بلاک نہ کریں
polkit-step-dns-block = { $name } کو دوبارہ بلاک کریں
polkit-step-dns-provider = نجی DNS کے لیے { $name } استعمال کریں
polkit-step-plugin-catalogue-restart = پلگ اِن کیٹلاگ دوبارہ شروع کریں
polkit-step-snapshot-create = اسنیپ شاٹ بنائیں
polkit-step-snapshot-delete = اسنیپ شاٹ { $name } حذف کریں
polkit-step-snapshot-restore = اسنیپ شاٹ { $name } بحال کریں
polkit-step-snapshot-forget = بحالی کے بعد رکھا گیا سسٹم حذف کریں
polkit-step-zram-on = کمپریسڈ میموری آن کریں
polkit-step-zram-off = کمپریسڈ میموری بند کریں
polkit-step-home-snapshots-on = ہوم فولڈر اسنیپ شاٹس آن کریں
polkit-step-home-snapshots-off = ہوم فولڈر اسنیپ شاٹس بند کریں
polkit-step-home-snapshots-keep = ہوم فولڈر اسنیپ شاٹس رکھنے کی مدت تبدیل کریں
polkit-step-home-snapshots-clear = ہوم فولڈر کے تمام اسنیپ شاٹس حذف کریں
polkit-step-split-lock-on = اسپلٹ لاک سست کرنا آن کریں
polkit-step-split-lock-off = اسپلٹ لاک سست کرنا بند کریں
polkit-step-games-drive = ڈرائیو کو گیمز کے لیے استعمال کریں
polkit-step-games-drive-forget = ڈرائیو کو گیمز کے لیے استعمال کرنا بند کریں
polkit-step-voice-install = Voice انسٹال کریں
polkit-step-voice-remove = Voice ہٹائیں
polkit-step-voice-tools-remove = Voice ٹولز ہٹائیں
polkit-step-mount = شیئر { $name } ماؤنٹ کریں
polkit-step-unmount = شیئر { $name } ان ماؤنٹ کریں
polkit-step-unmount-all = تمام شیئرز ان ماؤنٹ کریں
polkit-step-sharing-setup = فولڈر شیئرنگ ترتیب دیں
polkit-step-sharing-password = شیئرنگ کا پاس ورڈ تبدیل کریں
polkit-step-read-only-on = سسٹم تحفظ آن کریں
polkit-step-read-only-off = سسٹم تحفظ بند کریں
# A step only the computer's own services start, asked for by hand: it says only that it changes the system.
polkit-step-internal = سسٹم کی ترتیبات تبدیل کریں
# Names of programs in a row, then how many more there are: { $names } is the first few, { $n } the rest.
polkit-names-more = { $names } اور { $n } مزید

## A program that asks for the password itself (src/common/admin_words.rs)

# A program run as administrator through pkexec: { $name } is its name, never its path.
polkit-run-program = { $name } کو ایڈمنسٹریٹر کے طور پر چلائیں
# The live system's installer asking for the password.
polkit-run-installer = Trindle انسٹال کریں
# The same for a program inside a plugin's own folder; { $name } is the plugin.
polkit-run-plugin = پلگ اِن { $name } کو ایڈمنسٹریٹر کے طور پر چلائیں
# What an action is, in the words of its own policy, and the program that asked.
polkit-asked-by = { $what } ({ $asker } نے مانگا)
# When only the program that asked is known.
polkit-asked-only-by = { $asker } کے لیے ایڈمنسٹریٹر رسائی

# Words in the administrator's password box when someone is set to log in automatically. { $name } is the login name.
polkit-step-auto-login-on = { $name } کو خودکار طور پر لاگ ان کریں

# Words in the administrator's password box when someone stops logging in automatically. { $name } is the login name.
polkit-step-auto-login-off = { $name } کو خودکار طور پر لاگ ان کرنا بند کریں

# Box asking for the administrator's password: the step that moves the disk's chip unlock to the new way (Settings, Hardware, Security chip, Move).
polkit-step-chip-move = ڈسک ان لاک کو چپ پر منتقل کریں

# Box asking for the administrator's password: the step that sets a new disk password when the old one is forgotten (Settings, Hardware, Security chip, Forgotten password).
polkit-step-chip-new-password = ڈسک کا پاس ورڈ مقرر کریں

# Box asking for the administrator's password: the step that makes a new phone code for the start screen and shows it (Settings, Hardware, Security chip, Show code).
polkit-step-chip-code = فون کوڈ دکھائیں
polkit-step-chip-repair = اسٹارٹ اپ فائلیں ٹھیک کریں
polkit-step-smb-new = پہلے استعمال نہ کیے گئے کمپیوٹر پر مشترکہ فولڈر کھولیں
polkit-step-smb-outside = مقامی نیٹ ورک سے باہر کا مشترکہ فولڈر کھولیں
polkit-step-hands-clicker-off = کلک کی مدد بند کریں
polkit-step-hands-plugin-drop = { $name } کے لیے ماؤس اور کی بورڈ کا انتخاب ہٹائیں

# Title of the password box before read aloud (the screen reader) is switched on (Settings, Appearance).
# SAFETY: needs a human review before it ships
polkit-ask-screen-reader = بلند آواز سے پڑھنا آن کریں
# Title of the password box before the on-screen keyboard's button is switched on (Settings, Keyboard).
# SAFETY: needs a human review before it ships
polkit-ask-keyboard = آن اسکرین کی بورڈ آن کریں
# Title of the password box before a keyboard or mouse a program made counts as a real one. $name is the device's name.
# SAFETY: needs a human review before it ships
polkit-ask-made-input = { $name } کو اصلی کی بورڈ یا ماؤس مانیں
# Title of the password box before a Bluetooth device is paired. $name is the device's name and address.
# SAFETY: needs a human review before it ships
polkit-ask-pair = { $name } کو جوڑیں
# Title of the password box for pairing a Bluetooth keyboard; $name is its address and own name.
polkit-ask-pair-keyboard = کی بورڈ { $name } کو جوڑیں
# Title of the password box for pairing a Bluetooth mouse; $name is its address and own name.
polkit-ask-pair-mouse = ماؤس { $name } کو جوڑیں
polkit-ask-forget = { $name } ہٹائیں
polkit-pair-code = کی بورڈ پر ٹائپ کریں، پھر Enter دبائیں
# Title of the password box before the computer is made visible to Bluetooth devices nearby.
# SAFETY: needs a human review before it ships
polkit-ask-visible = کمپیوٹر کو دوسرے آلات کے لیے نظر آنے والا بنائیں
# Title of the password box before a plugin may control the keyboard, mouse and clipboard. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-control = { $name } کو کی بورڈ، ماؤس اور کلپ بورڈ کنٹرول کرنے دیں
# Title of the password box before a plugin may share the mouse and keyboard with another computer. $name is the plugin's name.
# SAFETY: needs a human review before it ships
polkit-ask-capture = { $name } کو دوسرے کمپیوٹر کے ساتھ ماؤس اور کی بورڈ شیئر کرنے دیں
# Title of the password box before a folder is shared with AI programs. $name is the folder.
# SAFETY: needs a human review before it ships
polkit-ask-ai-share = { $name } کو AI پروگراموں کے ساتھ شیئر کریں
# Over the password field of that box, when it is the person's own password.
# SAFETY: needs a human review before it ships
polkit-ask-password = پاس ورڈ
# In red under the control when the password box was closed: the act was not done.
# SAFETY: needs a human review before it ships
polkit-ask-not-given = پاس ورڈ نہیں دیا گیا
