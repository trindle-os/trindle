
# machine translated (Hindi), not yet reviewed by a person.

# Name of the Settings page about the keyboard and mouse, in the list and as its heading.
settings-keyboard-title = कीबोर्ड और माउस

# Words a person might type into the Settings search to find the keyboard page; separate them with spaces.
settings-keyboard-keywords = layout language typing caps lock on-screen keyboard button ring mouse touchpad trackpad pointer speed tap click scroll wheel slower faster natural left handed plugin shortcut keys remap change swap ctrl escape super alt mac side buttons tapped held made by programs keyd लेआउट भाषा टाइपिंग कीबोर्ड माउस टचपैड पॉइंटर गति टैप क्लिक स्क्रॉल पहिया धीमा तेज़ बाएँ हाथ शॉर्टकट कुंजी बदलें अदला-बदली

# First sentence at the top of the page; { $layout } is the name of the layout in use.
settings-keyboard-top-typing = { $layout } में टाइपिंग।

# Sentence after it when a second layout is set; { $layout } is the second layout.
settings-keyboard-top-second = Alt और Shift से { $layout } पर बदलता है।

# Sentence after it when Caps Lock is set to do nothing.
settings-keyboard-top-caps-nothing = Caps Lock कुछ नहीं करता।

# Sentence after it when Caps Lock is set to act as another key; { $key } is that key, such as Escape.
settings-keyboard-top-caps-acts = Caps Lock { $key } की तरह काम करता है।

# The key Caps Lock acts as, in the middle of a sentence: a second Ctrl key.
settings-keyboard-caps-as-ctrl = दूसरा Ctrl

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-escape = Escape

# The key Caps Lock acts as, in the middle of a sentence.
settings-keyboard-caps-as-backspace = Backspace

# Sentence at the top of the page when the list of keyboard layouts is missing.
settings-keyboard-no-list = कीबोर्ड लेआउट की सूची नहीं मिली।

# Title of the card shown when the list of keyboard layouts is missing.
settings-keyboard-no-list-title = कीबोर्ड

# Heading of the line in that card.
settings-keyboard-no-list-heading = कीबोर्ड लेआउट की सूची उपलब्ध नहीं है

# Small words under that line, telling what to install; the command is typed as it is.
settings-keyboard-no-list-about = इसे इंस्टॉल करने के लिए यह चलाएँ: sudo apt install xkb-data

# Sentence at the end of the top words when keys or buttons have been changed; { $n } is how many.
settings-keyboard-top-changed =
    { $n ->
        [one] एक कुंजी या बटन बदला गया है।
       *[other] { $n } कुंजियाँ और बटन बदले गए हैं।
    }

# Title of the card with the keyboard layout.
settings-keyboard-layout-title = लेआउट

# Heading of the layout line, and the name of its list.
settings-keyboard-layout = लेआउट

# Heading of the variant line, and the name of its list.
settings-keyboard-variant = रूप

# First choice in the list of variants: the layout without a variant.
settings-keyboard-standard = मानक

# First choice in the list of second layouts: no second layout.
settings-keyboard-none = कोई नहीं

# Heading of the line, and the name of its list, for a second layout.
settings-keyboard-switch-to = इस पर बदलें

# Words under a layout line once the new layout is in use.
settings-keyboard-in-use = अभी इस्तेमाल में

# Choice in the Caps Lock list: Caps Lock does its own job.
settings-keyboard-caps-key = Caps Lock

# Choice in the Caps Lock list: it acts as a second Ctrl key.
settings-keyboard-caps-ctrl = दूसरा Ctrl

# Choice in the Caps Lock list: it acts as Escape.
settings-keyboard-caps-escape = Escape

# Choice in the Caps Lock list: it acts as Backspace.
settings-keyboard-caps-backspace = Backspace

# Choice in the Caps Lock list: it does nothing.
settings-keyboard-caps-nothing = कुछ नहीं

# Heading of the line, and the name of its list, for what Caps Lock acts as.
settings-keyboard-caps-acts-as = Caps Lock कुंजी

# Heading of the line, and name of its switch, for the keyboard button in the ring.
settings-keyboard-ring-button = रिंग का कीबोर्ड बटन
# Heading of the line, and name of its switch, for the keyboard button in the ring.
# Shown instead of settings-keyboard-ring-button when the desktop has the bar.
settings-keyboard-ring-button-bar = बार का कीबोर्ड बटन

# Title of the card with Caps Lock and the ring keyboard button.
settings-keyboard-other-title = अन्य कुंजियाँ

# Words under a line when a press that was not the person's own changed nothing.
settings-keyboard-only-yours = कोई प्रोग्राम इसे नहीं बदल सकता।

# Words under the change a key line while it waits for a key or mouse button to be pressed.
settings-keyboard-press-now = बदलने के लिए कुंजी या माउस बटन दबाएँ।

# Words under the change a key line when nothing was pressed in time.
settings-keyboard-nothing-pressed = कोई कुंजी नहीं दबाई गई, इसलिए कुछ नहीं जोड़ा गया।

# Words under a changed key's line asking for what it becomes; the examples are names a person types.
settings-keyboard-type-it = जो कुंजी इसकी जगह चाहिए वह लिखें, जैसे Escape या Ctrl+C, या Nothing लिखें।

# Words under the change a key line when the press could not be told apart from another.
settings-keyboard-not-told = Trindle पहचान नहीं सका कि वह कौन-सी कुंजी थी। इसके बजाय सूची से कुंजी चुनें।

# Choice in the list of keyboards and mice: the change applies on every one.
settings-keyboard-every-device = हर कीबोर्ड और माउस

# Small words under a ready-made swap that the person's own change overrides.
settings-keyboard-swap-over = नीचे के बदलाव से बदला गया

# Name of the list of keyboards for one changed key; { $key } is the key.
settings-keyboard-which-device = { $key } किस पर बदलनी है

# Name of the box for what a changed key becomes; { $key } is the key.
settings-keyboard-becomes = { $key } को यह बनाएँ

# Name of the bin button that takes a change away.
settings-keyboard-take-away = बदलाव हटाएँ

# Small words under a line of a file that was not understood; { $n } is its number and { $why } the reason.
settings-keyboard-line-unused = पंक्ति { $n } को अनदेखा किया गया: { $why }

# Heading of the line shown when the file of changed keys could not be read.
settings-keyboard-keys-unread = बदली गई कुंजियाँ पढ़ी नहीं जा सकीं

# Small words under that line; { $why } is the reason.
settings-keyboard-keys-unread-about = जब तक Trindle बदलाव नहीं पढ़ पाता, कुंजियाँ सामान्य रूप से काम करती हैं। { $why }

# Name of the list from which a key or button to change is chosen.
settings-keyboard-keys-list = कुंजी या बटन

# Name of the button that waits for a key or button to be pressed.
settings-keyboard-keys-press = कुंजी या बटन दबाएँ

# Heading of the line for changing a key or button.
settings-keyboard-keys-add = कुंजी बदलें

# Words under the change a key line when the key chosen is already changed; { $key } is the key.
settings-keyboard-already = { $key } पहले ही बदली जा चुकी है।

# Title of the card with changed keys and buttons.
settings-keyboard-keys-title = कुंजियाँ और बटन

# Words behind the i of the keys and buttons card; the examples are names a person types.
settings-keyboard-keys-about = कोई भी कुंजी या माउस बटन कुछ और कर सकता है। वह दूसरी कुंजी या बटन बन सकता है, या साथ दबाई गई कुंजियाँ जैसे Ctrl+C, या एक के बाद एक दबाई गई कुंजियाँ जैसे H, I। वह कुछ भी न करे, या टैप करने पर एक काम और दबाए रखने पर दूसरा काम करे, यह भी हो सकता है, जैसे टैप करने पर Escape और दबाए रखने पर Ctrl। यह लॉगिन स्क्रीन से ही हर जगह काम करता है। Ctrl, Alt और कोई F कुंजी हमेशा टेक्स्ट कंसोल खोलती हैं, और वहाँ trindle-settings --keys default लिखने से हर कुंजी वापस पहले जैसी हो जाती है।

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-ctrl-caps = Ctrl और Caps Lock की अदला-बदली

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-caps-tap = Caps Lock टैप करने पर Escape, दबाए रखने पर Ctrl

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-esc-caps = Escape और Caps Lock की अदला-बदली

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-alt-super = Alt और Super की अदला-बदली, जैसे Mac कीबोर्ड पर

# Name of a ready-made swap of keys, as the heading and switch name of its line.
settings-keyboard-swap-side-copy = माउस के बगल के बटन कॉपी और पेस्ट करें

# SAFETY: needs a human review before it ships
# Name of the switch that lets a program's keyboard or mouse count as the person; { $name } is its name.
settings-keyboard-made-switch = { $name } पर भरोसा करें

# Heading of the line shown when no program has made a keyboard or mouse.
settings-keyboard-made-none = अब तक कोई नहीं

# Title of the card about keyboards and mice made by programs.
settings-keyboard-made-title = प्रोग्रामों के बनाए डिवाइस

# Words behind the i of that card.
settings-keyboard-made-about = कुंजी बदलने वाले टूल और गेम लॉन्चर अपना कीबोर्ड या माउस बना सकते हैं। उनकी कुंजियाँ और क्लिक टाइप कर सकते हैं और खेल सकते हैं, पर सुरक्षित बटन नहीं दबा सकते, जैसे शट डाउन या अनुमति दें, और न ही कंप्यूटर पर बैठे व्यक्ति के लिए बने सवाल का जवाब दे सकते हैं। किसी को सुरक्षित बटन भी दबाने देने के लिए उसे चालू करें। पासवर्ड या फ़ोन की हामी माँगने वाले सवाल अब भी सिर्फ़ कंप्यूटर के अपने कीबोर्ड, माउस या टचपैड से ही जवाब लेते हैं, चाहे वह तार वाला हो या Bluetooth।

# Name of a game controller that has no name; { $vendor } and { $product } are numbers that identify it.
settings-keyboard-pad-unnamed = कंट्रोलर { $vendor }:{ $product }

# Name of the switch for a controller's swap; { $name } is the swap and { $title } the controller.
settings-keyboard-pad-swap-switch = { $title } पर { $name }

# Name of the box for what a controller's button does; { $title } is the controller.
settings-keyboard-pad-does = { $title } के काम

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-a-b = A और B की अदला-बदली

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-x-y = X और Y की अदला-बदली

# Name of a ready-made swap of a game controller's buttons.
settings-keyboard-pad-swap-stick = दायाँ स्टिक उलटें

# Title of the card with the shortcuts plugins ask for.
settings-keyboard-plugin-title = प्लगइन शॉर्टकट

# Small words under a plugin shortcut that is not in use; { $plugin } is the plugin and { $why } the reason.
settings-keyboard-plugin-refused = { $plugin } इस्तेमाल में नहीं है: { $why }

# Name of the box for a plugin shortcut's keys; { $label } is the shortcut.
settings-keyboard-plugin-keys-name = { $label } के लिए कुंजियाँ

# Title of the mouse card.
settings-keyboard-mouse-title = माउस

# Heading and slider name for the pointer speed.
settings-keyboard-pointer-speed = पॉइंटर की गति

# Heading and slider name for the scroll speed of the wheel or the touchpad.
settings-keyboard-scroll-speed = स्क्रॉल की गति

# Heading of the natural scrolling switch (the page follows the wheel or fingers).
settings-keyboard-natural = प्राकृतिक स्क्रॉल

# Heading of the switch that swaps the left and right mouse buttons.
settings-keyboard-left-handed = बाएँ हाथ वाला

# Heading and switch name for the clicking helper.
settings-keyboard-clicker = क्लिक सहायता

# Title of the touchpad card.
settings-keyboard-touchpad-title = टचपैड

# Heading of the switch that makes a light tap count as a click.
settings-keyboard-tap = टैप से क्लिक
settings-keyboard-tap-drag = टैप के बाद खींचना

# Heading of the switch that stops the touchpad moving the pointer while typing.
settings-keyboard-quiet = टाइप करते समय बंद

# Choice above a scroll speed slider: slower than normal.
settings-keyboard-pace-slower = धीमा

# Choice above a scroll speed slider: the normal speed.
settings-keyboard-pace-normal = सामान्य

# Choice above a scroll speed slider: faster than normal.
settings-keyboard-pace-faster = तेज़

# Title of the card about USB ports that were switched off and on.
settings-keyboard-usb-title = USB पोर्ट

# Red words under the keyboard button switch when it could not be kept and its mark could not be taken away again; { $error } is the first problem and { $undo } the second.
settings-keyboard-button-and-mark = { $error } Trindle बदलाव को वापस भी नहीं कर सका: { $undo }
settings-keyboard-key-escape = Escape
settings-keyboard-key-minus = माइनस
settings-keyboard-key-equals = बराबर
settings-keyboard-key-backspace = Backspace
settings-keyboard-key-tab = Tab
settings-keyboard-key-left-bracket = बायाँ ब्रैकेट
settings-keyboard-key-right-bracket = दायाँ ब्रैकेट
settings-keyboard-key-enter = Enter
settings-keyboard-key-ctrl = Ctrl
settings-keyboard-key-semicolon = अर्धविराम
settings-keyboard-key-apostrophe = एपॉस्ट्रॉफ़ी
settings-keyboard-key-grave = ग्रेव
settings-keyboard-key-shift = Shift
settings-keyboard-key-backslash = बैकस्लैश
settings-keyboard-key-comma = अल्पविराम
settings-keyboard-key-full-stop = पूर्ण विराम
settings-keyboard-key-slash = स्लैश
settings-keyboard-key-right-shift = दायाँ Shift
settings-keyboard-key-keypad-star = कीपैड स्टार
settings-keyboard-key-alt = Alt
settings-keyboard-key-space = Space
settings-keyboard-key-caps-lock = Caps Lock
settings-keyboard-key-num-lock = Num Lock
settings-keyboard-key-scroll-lock = Scroll Lock
settings-keyboard-key-keypad-minus = कीपैड माइनस
settings-keyboard-key-keypad-plus = कीपैड प्लस
settings-keyboard-key-keypad-full-stop = कीपैड पूर्ण विराम
settings-keyboard-key-extra-backslash = अतिरिक्त बैकस्लैश
settings-keyboard-key-keypad-enter = कीपैड Enter
settings-keyboard-key-right-ctrl = दायाँ Ctrl
settings-keyboard-key-keypad-slash = कीपैड स्लैश
settings-keyboard-key-print-screen = Print Screen
settings-keyboard-key-right-alt = दायाँ Alt
settings-keyboard-key-home = Home
settings-keyboard-key-up = ऊपर तीर
settings-keyboard-key-page-up = Page Up
settings-keyboard-key-left = बायाँ तीर
settings-keyboard-key-right = दायाँ तीर
settings-keyboard-key-end = End
settings-keyboard-key-down = नीचे तीर
settings-keyboard-key-page-down = Page Down
settings-keyboard-key-insert = Insert
settings-keyboard-key-delete = Delete
settings-keyboard-key-mute = म्यूट
settings-keyboard-key-volume-down = आवाज़ कम
settings-keyboard-key-volume-up = आवाज़ ज़्यादा
settings-keyboard-key-power = पावर
settings-keyboard-key-keypad-equals = कीपैड बराबर
settings-keyboard-key-pause = Pause
settings-keyboard-key-super = Super
settings-keyboard-key-right-super = दायाँ Super
settings-keyboard-key-menu = मेन्यू
settings-keyboard-key-stop = रोकें
settings-keyboard-key-undo = पूर्ववत
settings-keyboard-key-copy = कॉपी
settings-keyboard-key-paste = पेस्ट
settings-keyboard-key-find = खोजें
settings-keyboard-key-cut = कट
settings-keyboard-key-help = सहायता
settings-keyboard-key-calculator = कैलकुलेटर
settings-keyboard-key-sleep = स्लीप
settings-keyboard-key-mail = मेल
settings-keyboard-key-back = पीछे
settings-keyboard-key-forward = आगे
settings-keyboard-key-next-track = अगला ट्रैक
settings-keyboard-key-play-pause = चलाएँ या रोकें
settings-keyboard-key-previous-track = पिछला ट्रैक
settings-keyboard-key-stop-playing = चलाना बंद करें
settings-keyboard-key-home-page = होम पेज
settings-keyboard-key-brightness-down = चमक कम
settings-keyboard-key-brightness-up = चमक ज़्यादा
settings-keyboard-key-left-click = बायाँ क्लिक
settings-keyboard-key-right-click = दायाँ क्लिक
settings-keyboard-key-middle-click = बीच का क्लिक
settings-keyboard-key-back-button = पीछे वाला बटन
settings-keyboard-key-forward-button = आगे वाला बटन
# Name of a number key on the keypad; { $digit } is the number.
settings-keyboard-key-keypad-digit = कीपैड { $digit }
# Name of an extra mouse button; { $n } is its number.
settings-keyboard-key-button = बटन { $n }
# Name of a key or button the list does not know; { $code } is its number.
settings-keyboard-key-unknown = कुंजी { $code }
# What a key becomes when it is one thing tapped and another held; { $tap } and { $hold } are the keys.
settings-keyboard-tap-hold = टैप करने पर { $tap }, दबाए रखने पर { $hold }
# Title of the card with the keys that take a screenshot and show the shortcut list.
settings-keyboard-shortcuts-title = स्क्रीनशॉट, रिपोर्ट और शॉर्टकट

# Name of the shortcut and its line that starts the screenshot.
settings-keyboard-shortcuts-screenshot = स्क्रीनशॉट लें

# Name of the shortcut and its line that shows every shortcut in a list.
settings-keyboard-shortcuts-list = शॉर्टकट दिखाएँ

# Tip of the round button that starts the screenshot now.
settings-keyboard-shortcuts-screenshot-tip = अभी स्क्रीनशॉट लें

# Tip of the round button that shows the shortcut list now.
settings-keyboard-shortcuts-list-tip = अभी सूची दिखाएँ

# Title of the card with the two shortcuts that restart the desktop.
settings-keyboard-restart-title = डेस्कटॉप रीस्टार्ट करें

# Name of the shortcut and its line that restarts the ring and the helper parts only.
settings-keyboard-restart-parts = रिंग और सहायक रीस्टार्ट करें
# Name of the shortcut and its line that restarts the ring and the helper parts only.
# Shown instead of settings-keyboard-restart-parts when the desktop has the bar.
settings-keyboard-restart-parts-bar = बार और सहायक रीस्टार्ट करें

# Name of the shortcut and its line that restarts everything, the compositor too.
settings-keyboard-restart-all = सब कुछ रीस्टार्ट करें

# Name of the box for a restart shortcut's keys; { $label } is the shortcut.
settings-keyboard-restart-keys-name = { $label } के लिए कुंजियाँ

# Tip of the round button that restarts the ring and the helper parts now; open windows are left as they are.
settings-keyboard-restart-parts-tip = अभी रीस्टार्ट करें, खुली विंडो रहने दें

# Tip of the round button that asks whether to restart everything now.
settings-keyboard-restart-all-tip = पूछकर सब कुछ रीस्टार्ट करें

# Said under the line after the parts were restarted.
settings-keyboard-restart-parts-done = दोबारा शुरू हुआ

# Said in red under a restart shortcut whose keys another shortcut has; { $keys } is the keys.
settings-keyboard-restart-clash = { $keys } का इस्तेमाल पहले से कोई दूसरा शॉर्टकट कर रहा है।

# Said in red under a restart shortcut that could not be kept; { $why } is the reason.
settings-keyboard-restart-not-saved = सहेजा नहीं जा सका। { $why }

# Name of the shortcut and its line that opens the window to report a problem.
settings-keyboard-shortcuts-report = समस्या बताएँ या फ़ीडबैक दें

# Tip of the round button that opens the report window now.
settings-keyboard-shortcuts-report-tip = अभी समस्या बताएँ या फ़ीडबैक दें

# Shown beside a change that was not saved because the file of changed keys could not be read.
settings-keyboard-keys-not-saved-unread = बदलाव सहेजा नहीं जा सका, क्योंकि बदली गई कुंजियाँ पढ़ी नहीं जा सकीं। कुछ नहीं बदला।
