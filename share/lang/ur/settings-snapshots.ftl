
# machine translated (Urdu), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = سنیپ شاٹس

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = سنیپ شاٹس سنیپ شاٹ بحال واپس رول بیک بیک اپ اپ ڈیٹ خراب btrfs snapper بوٹ مینو grub پرانے ورژن پچھلا ورژن حذف شدہ فائل واپس رکھنا بازیافت ہوم نقول فولڈر روزانہ پوشیدہ فائلیں ڈاٹ hidden dot files daily snapshot home folder

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = ڈسک تقریباً بھری ہونے کی وجہ سے Trindle نے سنیپ شاٹ نہیں لیا۔

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = آج { $time } بجے

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = کل { $time } بجے

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = { $date } کو

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = کمپیوٹر دوبارہ شروع نہیں ہو سکا۔ اس کی بجائے حلقے سے دوبارہ شروع کریں۔
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = کمپیوٹر دوبارہ شروع نہیں ہو سکا۔ اس کی بجائے بار سے دوبارہ شروع کریں۔

# Said beside the Take a snapshot line while it works.
settings-snap-taking = سنیپ شاٹ لیا جا رہا ہے

# Said beside the set aside line while the space is freed.
settings-snap-freeing = جگہ خالی ہو رہی ہے…

# Said beside the set aside line once the space is freed.
settings-snap-freed = خالی ہو گئی

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = بحال ہو رہا ہے

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = اگلی بار دوبارہ شروع ہونے پر نظام سنیپ شاٹ { $n } پر واپس چلا جاتا ہے۔ اس کے بعد کی تبدیلیاں الگ رکھ دی جاتی ہیں، ضائع نہیں ہوتیں۔

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = حذف ہو رہا ہے

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = حذف ہو گیا

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = پاس ورڈ کا انتظار ہے…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = ہر روز ایک سنیپ شاٹ لیا جاتا ہے

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = مزید کوئی سنیپ شاٹ نہیں

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = رکھا گیا

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = حذف ہو رہا ہے

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = حذف ہو گیا

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] ابھی کوئی سنیپ شاٹ نہیں
        [one] ایک سنیپ شاٹ
       *[other] { $n } سنیپ شاٹس
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = پہلی ایک دن کے اندر بنتی ہے۔

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = یہ { $size } لیتی ہیں، { $when } ناپا گیا۔

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = سب حذف کریں

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = ہوم فولڈر کے سنیپ شاٹس

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = اس کمپیوٹر پر ہر شخص کے پورے ہوم فولڈر کا ہر روز ایک سنیپ شاٹ لیتا ہے، .config جیسے پوشیدہ فولڈرز سمیت۔ ہر سنیپ شاٹ چنے گئے دنوں تک رکھا جاتا ہے، پھر ہٹا دیا جاتا ہے۔ Folders کسی بھی فائل کا پرانا ورژن، یا غلطی سے حذف ہوئی فائل واپس لا سکتا ہے: اس پر دایاں کلک کریں اور پرانے ورژن منتخب کریں۔ ہر شخص صرف وہی دیکھتا ہے جو وہ اس دن دیکھ سکتا تھا، اس لیے نجی ہوم فولڈر نجی رہتے ہیں۔ جو فائل دوسرے کھول سکتے تھے وہ اس سنیپ شاٹ میں ان کے لیے تب تک کھلی رہتی ہے جب تک اسے ہٹا نہ دیا جائے۔ اپنی الگ ڈسک پر رکھا ہوم فولڈر شامل نہیں ہوتا۔ یہ سنیپ شاٹس سسٹم کے سنیپ شاٹس سے الگ ہیں۔ یہ ڈسک کی جگہ لیتے ہیں: حذف یا تبدیل شدہ فائل تب تک جگہ لیتی ہے جب تک اسے رکھنے والا آخری سنیپ شاٹ ہٹا نہ دیا جائے۔ انہیں حذف کرنے سے جگہ فوراً سب کے لیے خالی ہو جاتی ہے اور یہ واپس نہیں ہو سکتا۔ ڈسک تقریباً بھری ہو تو کوئی سنیپ شاٹ نہیں بنتا۔ یہاں کچھ بھی بدلنے کے لیے ایڈمنسٹریٹر کا پاس ورڈ چاہیے۔

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = ہوم فولڈر کا روزانہ سنیپ شاٹ

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = ہر ہوم فولڈر پورا، پوشیدہ فولڈرز بھی، دن میں ایک بار۔ { $time } تک رکھا جاتا ہے۔

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = سنیپ شاٹس رکھنے کی مدت

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = رکھنے کا وقت

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = سنیپ شاٹس کی جانچ ہو رہی ہے…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = سنیپ شاٹس پڑھے نہیں جا سکے۔

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = سنیپ شاٹ { $n } سے شروع ہوا ہے، اس لیے اب کیا گیا کچھ بھی رکھا نہیں جاتا۔

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } سنیپ شاٹ، { $when } بنا۔
       *[other] { $n } سنیپ شاٹس۔ سب سے نیا { $when } بنا۔
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = ابھی کوئی سنیپ شاٹ نہیں۔ ہر سافٹ ویئر تبدیلی سے پہلے ایک لیا جاتا ہے۔

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }، حذف کرنے تک رکھا گیا

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = سنیپ شاٹ بحال کریں

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = سنیپ شاٹ حذف کریں

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = ابھی دوبارہ شروع کریں

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = یہ ابھی ترتیب نہیں دیے گئے۔

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = سنیپ شاٹس ترتیب نہیں دیے گئے۔ trindle پیکیج دوبارہ انسٹال کرنے سے وہ ترتیب پا جاتے ہیں: sudo apt install --reinstall trindle۔

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = کوئی اور قسم

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = سنیپ شاٹس کے لیے Btrfs چاہیے۔ نظام { $fs } استعمال کرتا ہے۔

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = سنیپ شاٹس کے لیے Btrfs چاہیے۔ نظام { $fs } استعمال کرتا ہے۔ Debian انسٹال کرتے وقت نظام کے لیے Btrfs چنیں۔

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = کوئی سنیپ شاٹ نہیں

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = کوئی سنیپ شاٹ نہیں

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = کوئی سنیپ شاٹ نہیں

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = لوڈ ہو رہا ہے…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = سنیپ شاٹس پڑھے نہیں جا سکے

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = ابھی کوئی نہیں

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = ابھی سنیپ شاٹ لیں

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = پہلے عام طریقے سے دوبارہ شروع کریں۔

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] بحالی کے بعد الگ رکھا گیا ایک پرانا سسٹم
       *[other] بحالیوں کے بعد الگ رکھے گئے { $n } پرانے سسٹم
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = حذف کریں

# Heading of the card for taking a snapshot.
settings-snap-take-one = نیا سنیپ شاٹ

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = سنیپ شاٹ { $n } سے شروع ہوا

# Under the Started from snapshot heading.
settings-snap-nothing-kept = تبدیلیاں رکھی نہیں جائیں گی۔

# Heading of a line on the Before restoring card.
settings-snap-files-too = سنیپ شاٹس میں ذاتی فائلیں

# Heading of the card about what to know before restoring.
# SAFETY: needs a human review before it ships
settings-snap-before = بحال کرنے سے پہلے

# Help text of the Before restoring card (the information button).
settings-snap-before-about = سنیپ شاٹ سے شروع ہوا ہے، اس لیے اب کیا گیا کچھ بھی رکھا نہیں جاتا۔ نظام کو ایسا ہی رکھنے کے لیے فہرست میں اس کے ساتھ سنیپ شاٹ بحال کریں پر کلک کریں، پھر دوبارہ شروع کریں۔ ہوم فولڈر نظام کا حصہ ہو سکتا ہے۔ ایسا ہو تو بحال کرنے سے ذاتی فائلیں بھی پہلے جیسی ہو جاتی ہیں، اس لیے پہلے ہر نئی چیز کہیں محفوظ جگہ کاپی کر لیں۔
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = سسٹم فائلیں مقفل

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = مقفل

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = کھلا ہوا
