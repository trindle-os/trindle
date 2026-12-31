store-driver-head = { $name } میں ڈرائیور یا پس منظر کی سروس ہے، اس لیے یہ سینڈ باکس میں نہیں چل سکتا۔
store-driver-install = انسٹال کریں
store-driver-ask = { $name } کو پورے کمپیوٹر کے لیے انسٹال کریں؟
store-driver-warning-driver = اس میں ایک ڈرائیور ہے، اس لیے یہ سینڈ باکس میں نہیں چل سکتا۔ یہ سسٹم کا حصہ بن جاتا ہے اور اس کمپیوٹر کی ہر چیز پڑھ، بدل اور حذف کر سکتا ہے۔ خراب ڈرائیور کمپیوٹر کو چالو ہونے سے روک سکتا ہے۔
store-driver-warning-service = اس میں پس منظر کی ایک سروس ہے، اس لیے یہ سینڈ باکس میں نہیں چل سکتا۔ یہ سسٹم کا حصہ بن جاتا ہے اور اس کمپیوٹر کی ہر چیز پڑھ، بدل اور حذف کر سکتا ہے۔
store-driver-warning-both = اس میں ایک ڈرائیور اور پس منظر کی ایک سروس ہے، اس لیے یہ سینڈ باکس میں نہیں چل سکتا۔ یہ سسٹم کا حصہ بن جاتا ہے اور اس کمپیوٹر کی ہر چیز پڑھ، بدل اور حذف کر سکتا ہے۔ خراب ڈرائیور کمپیوٹر کو چالو ہونے سے روک سکتا ہے۔
store-driver-row-file = فائل
store-driver-row-holds = اس میں ہے
store-driver-row-also = ساتھ انسٹال ہوتا ہے
store-driver-row-removes = ہٹاتا ہے
store-driver-row-snapshot = سنیپ شاٹ
store-driver-row-updates = اپ ڈیٹس
store-driver-updates-none = کوئی نہیں
store-driver-updates-source = اس کے اپنے ماخذ سے
store-driver-also =
    { $count ->
        [0] کچھ نہیں
        [one] Debian سے { $count } پیکیج
       *[other] Debian سے { $count } پیکیجز
    }
store-driver-nothing = کچھ نہیں
store-driver-snapshot-made = پہلے بنایا جائے گا
store-driver-snapshot-none = دستیاب نہیں
store-driver-holds-driver = ڈرائیور
store-driver-holds-service = پس منظر کی سروس
store-driver-holds-startup = شروع ہوتے وقت کے اسکرپٹ
store-driver-holds-kernel = کرنل کا حصہ
store-driver-holds-source = سافٹ ویئر کا ماخذ
store-driver-holds-key = دستخط کی کلید
store-driver-holds-setuid = ایڈمن پروگرام: { $file }
store-driver-holds-sudo = Sudo قاعدہ: { $file }
store-driver-holds-polkit = اجازت کا قاعدہ: { $file }
store-driver-holds-cron = طے شدہ کام: { $file }
store-driver-holds-more = مزید { $count }
store-driver-cancel = منسوخ کریں
store-driver-go = انسٹال کریں
store-driver-reading = پیکیج پڑھا جا رہا ہے…
store-driver-installing = انسٹال ہو رہا ہے
store-driver-installed = { $name } پورے کمپیوٹر کے لیے انسٹال ہو گیا ہے۔
store-driver-restart = مکمل کرنے کے لیے ری اسٹارٹ کریں۔
store-driver-secure-key = Secure Boot چالو ہونے پر، یہ ڈرائیور تب تک لوڈ نہیں ہوگا جب تک اس کمپیوٹر کی ڈرائیور کلید منظور نہ ہو۔
store-driver-secure-module = Secure Boot چالو ہونے پر، ہو سکتا ہے یہ ڈرائیور لوڈ نہ ہو۔
store-driver-no-snapshot = سنیپ شاٹ نہیں بن سکا۔ اس کے بغیر انسٹال کریں؟
store-driver-changed = انسٹال ہونے والی چیزیں بدل گئی ہیں۔ دوبارہ جانچیں۔
store-driver-row-driver = ڈرائیور، پورے کمپیوٹر کے لیے
store-driver-row-service = سروس، پورے کمپیوٹر کے لیے
store-driver-row-both = ڈرائیور اور سروس، پورے کمپیوٹر کے لیے
store-driver-row-half = مکمل نہیں ہوا
store-driver-uninstall = ان انسٹال کریں
store-driver-stays = باقی رہے گا: { $what }
store-driver-stays-headers = Linux ہیڈرز
store-driver-removed = ہٹا دیا گیا: { $what }
store-driver-un-ask = { $name } کو ان انسٹال کریں؟
store-driver-un-driver =
    { $count ->
        [0] ڈرائیور ہٹا دیا جائے گا۔ اس کے بعد کمپیوٹر کو ری اسٹارٹ کرنا ہوگا۔
        [one] ڈرائیور اور اس کے ساتھ انسٹال ہوا { $count } پیکیج ہٹا دیے جائیں گے۔ اس کے بعد کمپیوٹر کو ری اسٹارٹ کرنا ہوگا۔
       *[other] ڈرائیور اور اس کے ساتھ انسٹال ہوئے { $count } پیکیجز ہٹا دیے جائیں گے۔ اس کے بعد کمپیوٹر کو ری اسٹارٹ کرنا ہوگا۔
    }
store-driver-un-both =
    { $count ->
        [0] ڈرائیور اور اس کی پس منظر کی سروس ہٹا دی جائے گی۔ اس کے بعد کمپیوٹر کو ری اسٹارٹ کرنا ہوگا۔
        [one] ڈرائیور، اس کی پس منظر کی سروس اور اس کے ساتھ انسٹال ہوا { $count } پیکیج ہٹا دیے جائیں گے۔ اس کے بعد کمپیوٹر کو ری اسٹارٹ کرنا ہوگا۔
       *[other] ڈرائیور، اس کی پس منظر کی سروس اور اس کے ساتھ انسٹال ہوئے { $count } پیکیجز ہٹا دیے جائیں گے۔ اس کے بعد کمپیوٹر کو ری اسٹارٹ کرنا ہوگا۔
    }
store-driver-un-service =
    { $count ->
        [0] پس منظر کی سروس ہٹا دی جائے گی۔
        [one] پس منظر کی سروس اور اس کے ساتھ انسٹال ہوا { $count } پیکیج ہٹا دیے جائیں گے۔
       *[other] پس منظر کی سروس اور اس کے ساتھ انسٹال ہوئے { $count } پیکیجز ہٹا دیے جائیں گے۔
    }
store-driver-not-offered = فائل میں کوئی ڈرائیور یا پس منظر کی سروس نہیں ہے۔
store-driver-unreadable = پیکیج پڑھا نہیں جا سکا۔
store-driver-bad-path = پیکیج میں فائل کا ایسا راستہ ہے جو اس کی جگہ سے باہر لے جاتا ہے۔
store-driver-arch = پیکیج { $arch } کمپیوٹرز کے لیے ہے۔
store-driver-trindle = پیکیج Trindle کا حصہ ہے۔
store-driver-essential = پیکیج خود کو لازمی بتاتا ہے۔
store-driver-debian-name = Debian میں { $name } نام کا ایک پیکیج ہے۔
store-driver-no-lists = Debian کے پیکیجز کی فہرست موجود نہیں۔ پہلے اپ ڈیٹس دیکھیں۔
store-driver-removes-needed = یہ { $name } کو ہٹا دے گا، جس کی کمپیوٹر کو ضرورت ہے۔
store-driver-changes-needed = اسے نیا { $name } چاہیے۔ پہلے کمپیوٹر اپ ڈیٹ کریں۔
store-driver-replaces = یہ { $name } کی جگہ لیتا ہے۔
store-driver-downgrade = یہ پیکیجز کے پرانے ورژن انسٹال کرے گا۔
store-driver-elsewhere = اسے { $name } چاہیے، جو Debian سے نہیں ہے۔
store-driver-overwrites = یہ { $file } کے اوپر لکھ دے گا۔
store-driver-diverts = یہ دوسرے پیکیج کی فائلیں ایک طرف کر دیتا ہے۔
store-driver-apt = انسٹال نہیں ہو سکتا: { $why }
store-driver-not-regular = فائل حوالے نہیں کی جا سکی۔
store-driver-too-big = پیکیج بہت بڑا ہے۔
store-driver-not-same = یہ وہ فائل نہیں جو دکھائی گئی تھی۔
store-driver-snapshot-failed = سنیپ شاٹ نہیں بن سکا۔
store-driver-failed = { $name } انسٹال نہیں ہوا، اور اسے دوبارہ ہٹا دیا گیا ہے۔
store-driver-build = ڈرائیور اس کمپیوٹر کے لیے نہیں بن سکا، اس لیے اسے دوبارہ ہٹا دیا گیا ہے۔
store-driver-stuck = { $name } صرف جزوی طور پر انسٹال ہوا ہے۔ اسے انسٹال شدہ سے ان انسٹال کریں۔
store-driver-diverted = { $name } نے سسٹم کی فائلیں ایک طرف کر دی تھیں، اس لیے اسے دوبارہ ہٹا دیا گیا ہے۔
store-driver-not-listed = وہ کسی فائل سے انسٹال نہیں ہوا تھا۔
store-driver-other-version = انسٹال شدہ ورژن بدل گیا ہے، اس لیے اسے نہیں ہٹایا گیا۔
store-driver-takes-more = اسے ہٹانے سے { $name } بھی ہٹ جائے گا۔
store-driver-left = اس کے اپنے ہٹانے کے مراحل ناکام رہے اور چھوڑ دیے گئے۔ اس کی کچھ فائلیں رہ سکتی ہیں۔
polkit-step-driver-take = ڈرائیور پیکیج پڑھنا
polkit-step-driver-install = { $file } سے { $name } کو پورے کمپیوٹر کے لیے انسٹال کریں ({ $code })
polkit-step-driver-remove = { $name } کو پورے کمپیوٹر سے ان انسٹال کریں
store-driver-snapshot-name = { $name } انسٹال کرنے سے پہلے
