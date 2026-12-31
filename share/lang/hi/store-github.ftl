# SAFETY: needs a human review before it ships
# machine translated (Hindi), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = इन प्रोजेक्ट की समीक्षा कोई नहीं करता। हर डाउनलोड को GitHub के चेकसम से मिलाया जाता है, जब वह हो; हस्ताक्षर नहीं जाँचे जाते।

# What a project with nothing to install here is told as.
store-gh-no-files = प्रोजेक्ट की रिलीज़ में कंप्यूटर के लिए कोई AppImage, Flatpak या .deb फ़ाइल नहीं है।

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub पर प्रोजेक्ट की कोई रिलीज़ नहीं है।

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = कीरिंग में की खोजी जा रही है

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = एक की रखी है

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = कोई की रखी नहीं है

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = कोई कीरिंग नहीं है, इसलिए की रखी नहीं जा सकती

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = GitHub कुंजी अब भी एक पुरानी सादी फ़ाइल में है, जिसे Trindle अब नहीं पढ़ता। { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } इसलिए Trindle GitHub को बिना की के इस्तेमाल करता है, चाहे कोई सहेजी हो या नहीं।

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle सहेजी हुई GitHub की नहीं भेज सकता, क्योंकि उसमें स्पेस या नई पंक्ति है, इसलिए GitHub बिना की के इस्तेमाल होता है। की हटाएँ और उसे फिर से चिपकाएँ।

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = फ़ाइल हटाई नहीं जा सकी।

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = कीरिंग ने इसे सहेजा नहीं, इसलिए Trindle GitHub को बिना कुंजी के इस्तेमाल करता है।

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = की एक पंक्ति की होती है जिसमें स्पेस नहीं होता। चिपकाई गई की में नई पंक्ति या स्पेस है। केवल की ही चिपकाएँ।

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub ने अभी के लिए जवाब देना बंद कर दिया है, क्योंकि { $which }। { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub ने अभी के लिए जवाब देना बंद कर दिया है, क्योंकि { $which }। { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = बाद में फिर कोशिश करें।

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] यह लगभग एक मिनट में फिर जवाब देगा।
       *[other] यह लगभग { $n } मिनट में फिर जवाब देगा।
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = यह एक मिनट में 30 खोजों की अनुमति देता है

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = यह एक मिनट में 10 खोजों की अनुमति देता है

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = की से मिलने वाले एक घंटे के 5,000 अनुरोध पूरे हो चुके हैं

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = यह बिना की के एक पते से एक घंटे में 60 अनुरोधों की अनुमति देता है

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = GitHub कुंजी से यह सीमा 5,000 हो जाती है। GitHub खोजें के ऊपर दाईं ओर कुंजी वाला बटन दबाएँ।

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub ने कुंजी स्वीकार नहीं की। GitHub खोजें के ऊपर दाईं ओर कुंजी वाले बटन से नई बनाएँ, या पुरानी हटाएँ।

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub ने { $code } लौटाया।

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub ने अनुरोध रोक दिया, जबकि सीमा पूरी नहीं हुई है।

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub ने अनुरोध रोक दिया: { $why }।

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] Trindle मिले 1 प्रोजेक्ट को देख नहीं सका, इसलिए वह सूची में नहीं है
       *[other] Trindle मिले { $n } प्रोजेक्ट को देख नहीं सका, इसलिए वे सूची में नहीं हैं
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }।

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }।

# Red words when GitHub could not be reached.
store-gh-unreached = GitHub तक पहुँचा नहीं जा सका।

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = AppImage का ज़िक्र करने वाले प्रोजेक्ट नहीं खोजे गए, क्योंकि GitHub ने जवाब नहीं दिया। { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = डाउनलोड हो रहा है

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = इंस्टॉल हो रहा है

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = डाउनलोड पूरा नहीं हुआ। { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = डाउनलोड GitHub के चेकसम से मेल नहीं खाता, इसलिए इसे इंस्टॉल नहीं किया गया।
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = पता https से शुरू नहीं होता।

# The size of a download that is under a megabyte.
store-size-under = 1 MB से कम
