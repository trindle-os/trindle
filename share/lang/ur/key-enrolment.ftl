
# machine translated (Urdu), not yet reviewed by a person.

# Title of the Help topic about approving a driver's key.
key-enrol-title = ڈرائیور کی کلید منظور کریں

# Words people might search for that topic by, in lower case, separated by spaces.
key-enrol-keywords = secure boot key mok enroll enrol blue screen password driver nvidia virtualbox camera dkms mokutil black screen کلید پاس ورڈ ڈرائیور نیلی اسکرین

# First paragraph before the steps when the driver is NVIDIA's own.
key-enrol-why-nvidia = NVIDIA کا اپنا ڈرائیور کمپیوٹر پر ہی بنتا ہے، اس لیے Secure Boot اسے تب تک لوڈ نہیں کرے گا جب تک اس کی کلید منظور نہ ہو۔ یہ ری اسٹارٹ سے پہلے کریں، ورنہ اسکرین کالی رہ سکتی ہے۔

# First paragraph before the steps when the driver is an add-on driver from the Apps page or the Terminal.
key-enrol-why-addon = اضافی ڈرائیور کمپیوٹر پر ہی بنتا ہے، اس لیے Secure Boot اسے تب تک لوڈ نہیں کرے گا جب تک اس کی کلید منظور نہ ہو۔ یہ ری اسٹارٹ سے پہلے کریں۔

# Step 1: the password, made before the restart.
key-enrol-step1 = صرف حروف اور ہندسوں سے ایک پاس ورڈ بنائیں۔ نیلی اسکرین امریکی کی بورڈ لے آؤٹ استعمال کرتی ہے، اس لیے علامتیں دوسری کلیدوں پر ہو سکتی ہیں۔ پاس ورڈ لکھ لیں۔

# Step 2: the restart and how long the blue screen waits.
key-enrol-step2 = ری اسٹارٹ کریں۔ Trindle شروع ہونے سے پہلے Enroll MOK نامی نیلی اسکرین آتی ہے۔ تقریباً 10 سیکنڈ کے اندر کوئی کلید دبائیں۔

# Step 3: the first two screens.
key-enrol-step3 = Enroll MOK چنیں، پھر Continue۔

# Step 4: the third screen and the password.
key-enrol-step4 = Yes چنیں، پھر پاس ورڈ لکھیں۔

# Step 5: the last screen.
key-enrol-step5 = Reboot چنیں۔ کمپیوٹر ری اسٹارٹ ہونے پر ڈرائیور لوڈ ہو جاتا ہے۔

# Tip after the steps: what happens when the blue screen is missed and how to be asked again.
key-enrol-missed = اگر نیلی اسکرین چھوٹ جائے تو کمپیوٹر پہلے کی طرح ڈرائیور کے بغیر شروع ہوتا ہے۔ دوبارہ پوچھے جانے کے لیے sudo mokutil --import /var/lib/dkms/mok.pub چلائیں اور ری اسٹارٹ کریں۔
