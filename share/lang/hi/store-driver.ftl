store-driver-head = { $name } में एक ड्राइवर या बैकग्राउंड सेवा है, इसलिए यह सैंडबॉक्स में नहीं चल सकता।
store-driver-install = इंस्टॉल करें
store-driver-ask = { $name } को पूरे कंप्यूटर के लिए इंस्टॉल करें?
store-driver-warning-driver = इसमें एक ड्राइवर है, इसलिए यह सैंडबॉक्स में नहीं चल सकता। यह सिस्टम का हिस्सा बन जाता है और इस कंप्यूटर की हर चीज़ पढ़, बदल और मिटा सकता है। ख़राब ड्राइवर कंप्यूटर को चालू होने से रोक सकता है।
store-driver-warning-service = इसमें एक बैकग्राउंड सेवा है, इसलिए यह सैंडबॉक्स में नहीं चल सकता। यह सिस्टम का हिस्सा बन जाता है और इस कंप्यूटर की हर चीज़ पढ़, बदल और मिटा सकता है।
store-driver-warning-both = इसमें एक ड्राइवर और एक बैकग्राउंड सेवा है, इसलिए यह सैंडबॉक्स में नहीं चल सकता। यह सिस्टम का हिस्सा बन जाता है और इस कंप्यूटर की हर चीज़ पढ़, बदल और मिटा सकता है। ख़राब ड्राइवर कंप्यूटर को चालू होने से रोक सकता है।
store-driver-row-file = फ़ाइल
store-driver-row-holds = इसमें है
store-driver-row-also = साथ में इंस्टॉल होता है
store-driver-row-removes = हटाता है
store-driver-row-snapshot = स्नैपशॉट
store-driver-row-updates = अपडेट
store-driver-updates-none = कोई नहीं
store-driver-updates-source = इसके अपने स्रोत से
store-driver-also =
    { $count ->
        [0] कुछ नहीं
        [one] Debian से { $count } पैकेज
       *[other] Debian से { $count } पैकेज
    }
store-driver-nothing = कुछ नहीं
store-driver-snapshot-made = पहले बनाया जाएगा
store-driver-snapshot-none = उपलब्ध नहीं
store-driver-holds-driver = ड्राइवर
store-driver-holds-service = बैकग्राउंड सेवा
store-driver-holds-startup = चालू होते समय की स्क्रिप्ट
store-driver-holds-kernel = कर्नेल का हिस्सा
store-driver-holds-source = सॉफ़्टवेयर स्रोत
store-driver-holds-key = साइनिंग की
store-driver-holds-setuid = एडमिन प्रोग्राम: { $file }
store-driver-holds-sudo = Sudo नियम: { $file }
store-driver-holds-polkit = अनुमति नियम: { $file }
store-driver-holds-cron = तय समय का काम: { $file }
store-driver-holds-more = { $count } और
store-driver-cancel = रद्द करें
store-driver-go = इंस्टॉल करें
store-driver-reading = पैकेज पढ़ा जा रहा है…
store-driver-installing = इंस्टॉल हो रहा है
store-driver-installed = { $name } पूरे कंप्यूटर के लिए इंस्टॉल हो गया है।
store-driver-restart = पूरा करने के लिए रीस्टार्ट करें।
store-driver-secure-key = Secure Boot चालू होने पर, इस कंप्यूटर की ड्राइवर की को मंज़ूरी मिलने तक यह ड्राइवर लोड नहीं होगा।
store-driver-secure-module = Secure Boot चालू होने पर, हो सकता है यह ड्राइवर लोड न हो।
store-driver-no-snapshot = स्नैपशॉट नहीं बन सका। इसके बिना इंस्टॉल करें?
store-driver-changed = इंस्टॉल होने वाली चीज़ें बदल गई हैं। फिर से जाँचें।
store-driver-row-driver = ड्राइवर, पूरे कंप्यूटर के लिए
store-driver-row-service = सेवा, पूरे कंप्यूटर के लिए
store-driver-row-both = ड्राइवर और सेवा, पूरे कंप्यूटर के लिए
store-driver-row-half = पूरा नहीं हुआ
store-driver-uninstall = अनइंस्टॉल करें
store-driver-stays = रहेगा: { $what }
store-driver-stays-headers = Linux हेडर
store-driver-removed = हटाया गया: { $what }
store-driver-un-ask = { $name } अनइंस्टॉल करें?
store-driver-un-driver =
    { $count ->
        [0] ड्राइवर हटा दिया जाएगा। इसके बाद कंप्यूटर को रीस्टार्ट करना होगा।
        [one] ड्राइवर और उसके साथ इंस्टॉल हुआ { $count } पैकेज हटा दिए जाएँगे। इसके बाद कंप्यूटर को रीस्टार्ट करना होगा।
       *[other] ड्राइवर और उसके साथ इंस्टॉल हुए { $count } पैकेज हटा दिए जाएँगे। इसके बाद कंप्यूटर को रीस्टार्ट करना होगा।
    }
store-driver-un-both =
    { $count ->
        [0] ड्राइवर और उसकी बैकग्राउंड सेवा हटा दी जाएगी। इसके बाद कंप्यूटर को रीस्टार्ट करना होगा।
        [one] ड्राइवर, उसकी बैकग्राउंड सेवा और उसके साथ इंस्टॉल हुआ { $count } पैकेज हटा दिए जाएँगे। इसके बाद कंप्यूटर को रीस्टार्ट करना होगा।
       *[other] ड्राइवर, उसकी बैकग्राउंड सेवा और उसके साथ इंस्टॉल हुए { $count } पैकेज हटा दिए जाएँगे। इसके बाद कंप्यूटर को रीस्टार्ट करना होगा।
    }
store-driver-un-service =
    { $count ->
        [0] बैकग्राउंड सेवा हटा दी जाएगी।
        [one] बैकग्राउंड सेवा और उसके साथ इंस्टॉल हुआ { $count } पैकेज हटा दिए जाएँगे।
       *[other] बैकग्राउंड सेवा और उसके साथ इंस्टॉल हुए { $count } पैकेज हटा दिए जाएँगे।
    }
store-driver-not-offered = फ़ाइल में कोई ड्राइवर या बैकग्राउंड सेवा नहीं है।
store-driver-unreadable = पैकेज पढ़ा नहीं जा सका।
store-driver-bad-path = पैकेज में ऐसा फ़ाइल पथ है जो उसकी जगह से बाहर ले जाता है।
store-driver-arch = पैकेज { $arch } कंप्यूटरों के लिए है।
store-driver-trindle = पैकेज Trindle का हिस्सा है।
store-driver-essential = पैकेज खुद को आवश्यक बताता है।
store-driver-debian-name = Debian में { $name } नाम का एक पैकेज है।
store-driver-no-lists = Debian के पैकेजों की सूची मौजूद नहीं है। पहले अपडेट जाँचें।
store-driver-removes-needed = यह { $name } को हटा देगा, जिसकी कंप्यूटर को ज़रूरत है।
store-driver-changes-needed = इसे नया { $name } चाहिए। पहले कंप्यूटर अपडेट करें।
store-driver-replaces = यह { $name } की जगह लेता है।
store-driver-downgrade = यह पैकेजों के पुराने संस्करण इंस्टॉल करेगा।
store-driver-elsewhere = इसे { $name } चाहिए, जो Debian से नहीं है।
store-driver-overwrites = यह { $file } के ऊपर लिख देगा।
store-driver-diverts = यह दूसरे पैकेज की फ़ाइलें एक तरफ़ कर देता है।
store-driver-apt = इंस्टॉल नहीं हो सकता: { $why }
store-driver-not-regular = फ़ाइल सौंपी नहीं जा सकी।
store-driver-too-big = पैकेज बहुत बड़ा है।
store-driver-not-same = यह वह फ़ाइल नहीं है जो दिखाई गई थी।
store-driver-snapshot-failed = स्नैपशॉट नहीं बन सका।
store-driver-failed = { $name } इंस्टॉल नहीं हुआ, और उसे फिर से हटा दिया गया है।
store-driver-build = ड्राइवर इस कंप्यूटर के लिए बन नहीं सका, इसलिए उसे फिर से हटा दिया गया है।
store-driver-stuck = { $name } आधा ही इंस्टॉल हुआ है। उसे इंस्टॉल किए हुए में से अनइंस्टॉल करें।
store-driver-diverted = { $name } ने सिस्टम फ़ाइलें एक तरफ़ कर दी थीं, इसलिए उसे फिर से हटा दिया गया है।
store-driver-not-listed = वह किसी फ़ाइल से इंस्टॉल नहीं हुआ था।
store-driver-other-version = इंस्टॉल किया हुआ संस्करण बदल गया है, इसलिए उसे हटाया नहीं गया।
store-driver-takes-more = इसे हटाने पर { $name } भी हट जाएगा।
store-driver-left = इसके अपने हटाने के चरण विफल रहे और छोड़ दिए गए। इसकी कुछ फ़ाइलें रह सकती हैं।
polkit-step-driver-take = ड्राइवर पैकेज पढ़ना
polkit-step-driver-install = { $file } से { $name } को पूरे कंप्यूटर के लिए इंस्टॉल करें ({ $code })
polkit-step-driver-remove = { $name } को पूरे कंप्यूटर से अनइंस्टॉल करें
store-driver-snapshot-name = { $name } इंस्टॉल करने से पहले
