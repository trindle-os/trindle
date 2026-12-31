# machine translated (Hindi), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = { $app } की अनुमतियाँ

# Under the list of switches in the permission window when all start off.
store-ask-above-off = अभी किसी चीज़ की अनुमति नहीं

# SAFETY: needs a human review before it ships
# Tip of the button that turns every switch on.
store-ask-allow-all = सभी की अनुमति दें

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = चुनाव रखें
store-first-title = { $app } को इनकी अनुमति है
store-first-asks = पहले पूछता है
store-first-may-record = इस्तेमाल हो सकता है
store-first-next = अगली बार खुलने से
store-first-close = बंद करें
store-mic-asks = { $app } को माइक्रोफ़ोन इस्तेमाल करने की अनुमति दें?
store-mic-late = { $app } अब इंतज़ार नहीं कर रहा। अनुमति देने के बाद { $app } में फिर से कोशिश करें।
store-mic-never = कभी अनुमति न दें
store-mic-allow = अनुमति दें
store-mic-always = हमेशा अनुमति दें
store-sandbox-did-not-open = { $app } अपने सैंडबॉक्स में नहीं खुला
store-sandbox-off-can = सैंडबॉक्स बंद होने पर, { $app } इस खाते की हर चीज़ पढ़, बदल और मिटा सकता है, और यह भी बदल सकता है कि दूसरे ऐप को किस चीज़ की अनुमति है।
store-sandbox-on-may-not = इसके चालू रहते, हो सकता है { $app } न खुले।
store-sandbox-turn-off = सैंडबॉक्स बंद करें?
store-sandbox-flathub-can = Flatpak जिन सब चीज़ों की अनुमति दे सकता है, वे मिलने पर { $app } इस खाते की हर चीज़ पढ़, बदल और मिटा सकता है, और यह भी बदल सकता है कि दूसरे ऐप को किस चीज़ की अनुमति है। यह सैंडबॉक्स न होने जैसा नहीं है, और हो सकता है काफ़ी न हो।
store-sandbox-flathub-may-not = इसके बिना, हो सकता है { $app } न खुले।
store-sandbox-flathub-allow = Flatpak जिन सब चीज़ों की अनुमति दे सकता है, सब दें?
store-sandbox-from-flathub = { $app }, Flathub से
store-sandbox-no = नहीं
store-sandbox-yes = हाँ
store-sandbox-not-saved = सहेजा नहीं गया
store-sandbox-from-debian = { $package } { $version }, Debian से
store-sandbox-from-github = { $package } { $version }, github.com/{ $repo } से
store-sandbox-from-file = { $package } { $version }, एक फ़ाइल से
store-sandbox-from-image = { $file }, एक फ़ाइल से
store-sandbox-where = इसका सैंडबॉक्स सेटिंग, अनुमतियाँ में बंद किया जा सकता है।
store-sandbox-flathub-where = सेटिंग, अनुमतियाँ में और अनुमति दी जा सकती है।
store-boxed-not-there = { $app } इस कंप्यूटर पर नहीं है
store-boxed-not-there-package = इसे अनइंस्टॉल कर दिया गया था, पर इसका लॉन्चर पीछे रह गया।
store-boxed-not-there-file = इसकी फ़ाइल अब नहीं है: { $file }
store-boxed-did-not-open = { $app } नहीं खुला
store-boxed-part-missing = इसकी ज़रूरत की कोई चीज़ मौजूद नहीं है।
store-boxed-older-off = { $app } को शायद अपनी पुरानी विंडो चाहिए
store-boxed-older-off-where = सेटिंग, अनुमतियाँ में वे इसके लिए बंद हैं।
store-boxed-files-refused = { $n ->
        [one] { $app } को { $n } फ़ाइल नहीं दी गई
       *[other] { $app } को { $n } फ़ाइलें नहीं दी गईं
    }
store-boxed-files-refused-why = लिंक और सिस्टम फ़ाइलें इसे कभी नहीं सौंपी जातीं।
store-boxed-no-bus = { $app } कुछ हिस्सों के बिना खुला
store-boxed-no-bus-why = इसकी फ़ाइल विंडो, ट्रे आइकन और सूचनाएँ काम नहीं करेंगी।
store-boxed-launchers-left = ऐप में नहीं जोड़े गए, क्योंकि किसी दूसरे प्रोग्राम का यही नाम है या वे डिब्बे में नहीं चल सकते: { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } लिंक नहीं खोल सका
store-link-no-browser = कोई ब्राउज़र नहीं चुना गया है। इसे सेटिंग, डिफ़ॉल्ट ऐप में चुना जा सकता है।
store-link-no-mail = कोई मेल ऐप नहीं चुना गया है। इसे सेटिंग, डिफ़ॉल्ट ऐप में चुना जा सकता है।
store-link-no-app = कोई ऐप { $kind } लिंक नहीं खोलता।
store-link-not-started = { $opener } शुरू नहीं हुआ।
store-link-kind = उस तरह के लिंक सैंडबॉक्स से नहीं खुलते।
store-link-many = एक साथ बहुत ज़्यादा लिंक।
store-link-asks = { $app } { $opener } खोलना चाहता है
store-link-open = खोलें
