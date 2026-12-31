
# machine translated (Urdu), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = ان منصوبوں کا جائزہ کوئی نہیں لیتا۔ ہر ڈاؤن لوڈ کو GitHub کے چیک سم سے ملایا جاتا ہے، اگر ہو؛ دستخط نہیں جانچے جاتے۔

# What a project with nothing to install here is told as.
store-gh-no-files = منصوبے کی ریلیزز میں کمپیوٹر کے لیے کوئی AppImage، Flatpak یا .deb فائل نہیں ہے۔

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub پر منصوبے کی کوئی ریلیز نہیں ہے۔

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = کی رنگ میں کلید تلاش کی جا رہی ہے

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = ایک کلید محفوظ ہے

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = کوئی کلید محفوظ نہیں

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = کی رنگ نہیں ہے، اس لیے کلید محفوظ نہیں ہو سکتی

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = GitHub کلید ابھی ایک پرانی سادہ فائل میں ہے، جسے Trindle اب نہیں پڑھتا۔ { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } اس لیے Trindle GitHub کو بغیر کلید کے استعمال کرتا ہے، چاہے کوئی کلید محفوظ ہو۔

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle محفوظ GitHub کلید نہیں بھیج سکتا کیونکہ اس میں خالی جگہ یا نئی سطر ہے، اس لیے GitHub بغیر کلید کے استعمال ہوتا ہے۔ کلید ہٹائیں اور دوبارہ چسپاں کریں۔

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = فائل ہٹائی نہیں جا سکی۔

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = کی رنگ نے اسے محفوظ نہیں کیا، اس لیے Trindle GitHub کو کلید کے بغیر استعمال کرتا ہے۔

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = کلید ایک سطر ہوتی ہے جس میں خالی جگہ نہیں ہوتی۔ چسپاں کی گئی کلید میں نئی سطر یا خالی جگہ ہے۔ صرف کلید چسپاں کریں۔

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub نے فی الحال جواب دینا بند کر دیا ہے، کیونکہ { $which }۔ { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub نے فی الحال جواب دینا بند کر دیا ہے، کیونکہ { $which }۔ { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = بعد میں دوبارہ کوشش کریں۔

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] یہ تقریباً ایک منٹ میں دوبارہ جواب دے گا۔
       *[other] یہ تقریباً { $n } منٹ میں دوبارہ جواب دے گا۔
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = یہ فی منٹ 30 تلاشوں کی اجازت دیتا ہے

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = یہ فی منٹ 10 تلاشوں کی اجازت دیتا ہے

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = کلید کی اجازت والی فی گھنٹہ 5,000 درخواستیں استعمال ہو چکی ہیں

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = یہ بغیر کلید کے ایک پتے سے فی گھنٹہ 60 درخواستوں کی اجازت دیتا ہے

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = GitHub کلید سے یہ حد 5,000 ہو جاتی ہے۔ GitHub پر تلاش کریں کے اوپر دائیں کلید والا بٹن دبائیں۔

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub نے کلید قبول نہیں کی۔ GitHub پر تلاش کریں کے اوپر دائیں کلید والے بٹن سے نئی بنائیں یا پرانی ہٹائیں۔

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub سے { $code } موصول ہوا۔

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub نے درخواست روک دی، حالانکہ حد پوری نہیں ہوئی۔

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub نے درخواست روک دی: { $why }۔

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] Trindle ملا ہوا 1 منصوبہ نہیں دیکھ سکا، اس لیے وہ فہرست میں نہیں ہے
       *[other] Trindle ملے ہوئے { $n } منصوبے نہیں دیکھ سکا، اس لیے وہ فہرست میں نہیں ہیں
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }۔

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which }: { $why }۔

# Red words when GitHub could not be reached.
store-gh-unreached = GitHub تک رسائی نہیں ہو سکی۔

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = AppImage کا ذکر کرنے والے منصوبے تلاش نہیں کیے گئے، کیونکہ GitHub نے جواب نہیں دیا۔ { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = ڈاؤن لوڈ ہو رہی ہے

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = انسٹال ہو رہی ہے

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = ڈاؤن لوڈ مکمل نہیں ہوا۔ { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = ڈاؤن لوڈ GitHub کے چیک سم سے نہیں ملتا، اس لیے اسے انسٹال نہیں کیا گیا۔
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = پتا https سے شروع نہیں ہوتا۔

# The size of a download that is under a megabyte.
store-size-under = 1 MB سے کم
