# machine translated (Urdu), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = یہ لاگ اِن نام استعمال نہیں ہو سکتا۔

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = یہ لاگ ان نام بہت لمبا ہے۔

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = { $name } نام کا کوئی شخص نہیں ہے۔

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } سسٹم کا اکاؤنٹ ہے، اس لیے Trindle نے اسے تبدیل نہیں کیا۔

# SAFETY: needs a human review before it ships
# Red words in Settings when no password reached the helper that sets it.
admin-password-none = کوئی پاس ورڈ نہیں دیا گیا۔

# SAFETY: needs a human review before it ships
# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
admin-password-short =
    { $n ->
        [one] پاس ورڈ میں کم از کم { $n } حرف ہونا چاہیے۔
       *[other] پاس ورڈ میں کم از کم { $n } حروف ہونے چاہییں۔
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = پاس ورڈ میں نئی سطر نہیں ہو سکتی۔

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } پہلے سے موجود ہے۔

# SAFETY: needs a human review before it ships
# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
admin-user-only-admin = { $name } واحد منتظم ہے، اس لیے اسے منتظم ہی رہنا ہوگا۔

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = لاگ اِن شدہ اکاؤنٹ حذف نہیں ہو سکتا۔

# SAFETY: needs a human review before it ships
# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
admin-delete-picture-kept = Trindle نے { $name } کا اکاؤنٹ حذف کر دیا، لیکن اس کی لاگ ان اسکرین کی تصویر نہیں ہٹا سکا: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = یہ تصویر بہت بڑی ہے۔

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = یہ Trindle کی بنائی ہوئی تصویر نہیں ہے۔

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle لاگ ان اسکرین کو تصاویر کے فولڈر تک رسائی نہیں دے سکا: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = یہ زبان کا نام نہیں ہے۔

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle، Debian کی زبانوں کی فہرست نہیں پڑھ سکا: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian زبان { $code } کو نہیں پہچانتا۔

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = کمپیوٹر کے نام میں صرف حروف، ہندسے اور ہائفن ہو سکتے ہیں۔ وہ زیادہ سے زیادہ 63 حروف کا ہو سکتا ہے اور ہائفن سے شروع یا ختم نہیں ہو سکتا۔

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = چارجنگ کی حد فی الحال لگی ہے، لیکن کمپیوٹر بند ہونے پر ختم ہو جاتی ہے: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = پوری چارجنگ فی الحال چالو ہے، لیکن اگلی بار کمپیوٹر شروع ہونے پر حد واپس آ جاتی ہے: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
admin-sharing-still-on = دوسرے کمپیوٹر اب بھی جڑ سکتے ہیں، کیونکہ Trindle شیئرنگ بند نہیں کر سکا: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = یہ پلگ ان آئی ڈی نہیں ہے۔

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = ایسا کوئی شخص نہیں۔

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = اس شخص کا کوئی فولڈر نہیں۔

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle اجازت یافتہ پلگ انز کی فہرست محفوظ نہیں کر سکا: { $why }۔

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = ایسا کوئی پلگ ان نہیں۔

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = کچھ اپڈیٹ نہیں ہوا۔ Trindle یہ معلوم نہیں کر سکا کہ اس کا اپنا کون سا ورژن انسٹال ہے، اس لیے وہ اپنی اپڈیٹ کو الگ نہیں رکھ سکا۔

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = اپڈیٹس انسٹال ہو رہی ہیں

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = آخری اپ ڈیٹ کے چند منٹ بعد تک انتظار

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = صفائی ہو رہی ہے

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Trindle انسٹال ہو رہا ہے

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = یہ پیکیج کا نام نہیں ہے۔

# Red words when the package to remove is not installed.
admin-package-not-installed = وہ پیکیج انسٹال نہیں ہے۔

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = یہ ایسا آلہ نہیں جسے fwupd جانتا ہو۔

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }؛ { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle نہیں جان سکتا کہ Tailscale چالو کرنے کو کس نے کہا۔

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = بلاکنگ وقت پر شروع نہیں ہوئی۔

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = بلاکنگ پوری طرح بند نہیں ہوئی: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle { $path } کو واپس نہیں رکھ سکا: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = یہ سائٹ کا نام نہیں ہے۔

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = ایسا کوئی سرور نہیں ہے۔

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } کو جو کچھ درکار تھا وہ ملنے سے پہلے رک گیا، اس لیے کام مکمل نہیں ہوا: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } ناکام ہو گیا۔

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-file-not-removed = Trindle { $path } کو ہٹا نہیں سکا: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = کچھ نہیں بدلا، کیونکہ Trindle { $path } کو پڑھ نہیں سکا: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle چیزوں کو پہلے جیسا بھی نہیں کر سکا: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = یہ مدت دستیاب انتخاب میں شامل نہیں۔

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle کو ہوم فولڈر کے سنیپ شاٹس نہیں مل رہے۔

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = جہاں ہوم فولڈر کے سنیپ شاٹس کا فولڈر ہونا چاہیے، وہاں ایک فائل ہے۔

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle نہیں جان سکتا کہ کس نے کہا۔

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = صرف pkexec کے ذریعے چلتا ہے۔

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = یہ کمپیوٹر کا نام نہیں ہے۔

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = یہ مشترکہ فولڈر کا نام نہیں ہے۔

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = یہ کمپیوٹر کا پتہ نہیں ہے۔

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = یہ مشترکہ فولڈر کا راستہ نہیں ہے۔

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = یہاں صرف اپنے ہی مشترکہ فولڈر بند کیے جا سکتے ہیں۔

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = وہاں کوئی مشترکہ فولڈر کھلا نہیں ہے۔

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Trindle کے ترتیب دینے کے بعد کسی نے { $path } کو بدل دیا ہے، اس لیے وہاں کچھ جڑا ہوا نہیں ہے۔

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } ویسا نہیں جیسا Trindle نے چھوڑا تھا۔

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = بہت زیادہ مشترکہ فولڈر کھلے ہیں۔

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } انسٹال نہیں ہے۔ یہ Debian کے { $package } پیکیج کے ساتھ آتا ہے۔

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle لاگ ان کی تفصیل پڑھ نہیں سکا۔

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle یہ نہیں پڑھ سکا کہ کیا ماؤنٹ ہے: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = کوئی پروگرام اب بھی فولڈر میں کچھ استعمال کر رہا ہے۔ پروگرام بند کریں، پھر دوبارہ کوشش کریں۔

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = وہ کمپیوٹر جواب نہیں دے رہا۔ مشترکہ فولڈر لاگ آؤٹ پر بند ہو جاتا ہے۔

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = مقامی نیٹ ورک سے باہر کے کمپیوٹر کے لیے منتظم کا پاس ورڈ درکار ہے۔

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = یہ صارف کی شناخت نہیں ہے۔

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle sambashare گروپ بنا نہیں سکا۔

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Samba حاصل کیا جا رہا ہے

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = اشتراک ترتیب دیا جا رہا ہے

# SAFETY: needs a human review before it ships
# Red words in Settings when a sharing password is set before sharing is set up.
admin-sharing-not-set-up = اشتراک ابھی ترتیب نہیں دیا گیا۔ پہلے کوئی فولڈر شیئر کریں۔

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = کمپیوٹر اب بھی نیٹ ورک پر نظر آتا ہے: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = یہ اسنیپ شاٹ کا نمبر نہیں ہے۔

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = ترتیبات میں لیا گیا

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle یہ معلوم نہیں کر سکا کہ سسٹم کس ڈسک پر ہے۔

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = سسٹم اپنے الگ Btrfs سب والیوم میں نہیں ہے، اس لیے Trindle اسے اسنیپ شاٹ سے بدل نہیں سکتا۔

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle { $url } سے دستخطی کلید حاصل نہیں کر سکا۔

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = اس پتے نے دستخطی کلید واپس نہیں بھیجی۔

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = { $url } سے ملی دستخطی کلید معلوم کلید سے مطابقت نہیں رکھتی۔ کچھ بھی شامل نہیں کیا گیا۔

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = کچھ نہیں بدلا، کیونکہ Trindle { $path } کو پڑھ نہیں سکا: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = اس کی دستخطی کلید حاصل کی جا رہی ہے

# Second line of the progress while a source is added.
admin-step-adding-source = اسے شامل کیا جا رہا ہے اور اس کی فہرست پڑھی جا رہی ہے

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle ذریعہ استعمال نہیں کر سکا۔ { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle ذریعہ استعمال نہیں کر سکا، اس لیے اسے دوبارہ ہٹا دیا۔ { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = { $user } ابھی اسے چالو یا بند نہیں کر سکتا: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle اسے { $user } کے لیے شروع نہیں کر سکا: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
admin-source-claude-kvm = Trindle { $user } کو ورچوئل مشینیں استعمال کرنے کی اجازت نہیں دے سکا، جو Cowork کو چاہییں: { $why }

# SAFETY: needs a human review before it ships
# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
admin-source-docker = Trindle { $user } کو بغیر پاس ورڈ کے اسے استعمال کرنے کی اجازت نہیں دے سکا: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } انسٹال ہو گیا ہے، لیکن Trindle اسے ترتیب دینا مکمل نہیں کر سکا: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = انسٹال ہو رہا ہے

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = یہ تیار شدہ ذرائع میں سے نہیں ہے۔

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } اس قسم کے کمپیوٹر ({ $arch }) کے لیے نہیں بنا۔

# Last line of the progress while a program is installed.
admin-step-setting-up = ترتیب دیا جا رہا ہے

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = ہر پتہ سادہ ویب پتہ ہونا چاہیے جو https:// سے شروع ہو۔

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = سوئٹ اور اجزا سادہ الفاظ ہونے چاہییں۔

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = یہ پیکیج کا نام نہیں ہے۔

# First line of the progress while a source and its program are taken away.
admin-step-removing = ہٹایا جا رہا ہے

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = فہرستیں دوبارہ پڑھی جا رہی ہیں

# SAFETY: needs a human review before it ships
# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = یہاں صرف وہی ذرائع ہٹائے جا سکتے ہیں جو Trindle نے شامل کیے۔

# SAFETY: needs a human review before it ships
# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = ذریعہ اب بھی موجود ہے: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = اسنیپ شاٹ { $n } ڈسک پر موجود نہیں ہے۔

# SAFETY: needs a human review before it ships
# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
admin-restore-not-ready = کچھ نہیں بدلا، کیونکہ Trindle اسنیپ شاٹ تیار نہیں کر سکا۔ { $why }

# SAFETY: needs a human review before it ships
# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
admin-restore-aside = Trindle موجودہ سسٹم کو الگ نہیں رکھ سکا: { $why }

# SAFETY: needs a human review before it ships
# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
admin-restore-stranded = موجودہ سسٹم کا نام اب { $aside } ہے، { $sub } نہیں، اور جب تک اس کا نام دوبارہ { $sub } نہیں ہوگا کمپیوٹر شروع نہیں ہوگا: { $why }

# SAFETY: needs a human review before it ships
# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = Trindle اسنیپ شاٹس منتقل نہیں کر سکا: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }؛ { $second }

# SAFETY: needs a human review before it ships
# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
admin-restore-in-place = Trindle اسنیپ شاٹ کو اس کی جگہ پر نہیں رکھ سکا: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle الگ رکھے گئے سسٹموں کی فہرست اپڈیٹ نہیں کر سکا: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
# SAFETY: needs a human review before it ships
admin-restore-not-removed = Trindle { $names } کو ہٹا نہیں سکا۔

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = ہٹا دیے گئے، اب ضرورت نہیں: { $list }۔

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = تمام اپ ڈیٹس انسٹال نہیں ہوئیں۔ روکی گئیں: { $list }۔

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = { $feature } اس لیے بند ہے کہ اس کا ڈرائیور ({ $driver }, DKMS) ابھی نئے Linux کرنل کے لیے نہیں بنے گا۔

admin-driver-off = ڈرائیور ({ $driver }, DKMS) ابھی نئے Linux کرنل کے لیے نہیں بنے گا۔ جن خصوصیات کو اس کی ضرورت ہے وہ بند ہیں۔

# Said once after the drivers that are off.
admin-driver-off-rest = کرنل اور اپ ڈیٹ کا باقی حصہ انسٹال ہو گیا۔

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = ورچوئل کیمرا

admin-language-in-use = { $code } وہ زبان ہے جس میں کمپیوٹر شروع ہوتا ہے، اس لیے اسے ہٹایا نہیں جا سکتا۔

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = بند کرنے کے لیے split-lock کی سست روی نہیں ہے۔

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle کو وہ ڈرائیو نہیں ملی، یا وہ سسٹم ڈرائیو ہے۔

# The drive could not be closed where it was open.
admin-games-drive-busy = ڈرائیو استعمال میں ہے۔ اس پر کھلی کوئی بھی فائل یا پروگرام بند کریں، پھر دوبارہ کوشش کریں: { $why }

# Another software change has the read-only system open.
admin-system-busy = سافٹ ویئر میں کوئی اور تبدیلی ہو رہی ہے۔ اس کے ختم ہونے پر دوبارہ کوشش کریں۔

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = کچھ نہیں بدلا، کیونکہ Trindle سسٹم کو کھول نہیں سکا: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle سسٹم کو دوبارہ لاک نہیں کر سکا۔ اگلی بار شروع ہونے پر لاک ہو جاتا ہے: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle /usr/local کو قابلِ تحریر نہیں رکھ سکا: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = صرف root اسے چلا سکتا ہے، اور pkexec کے ذریعے نہیں۔

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Btrfs درکار ہے۔

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = اسنیپ شاٹ اپنی جگہ پر ہے، اور کمپیوٹر اسی سے شروع ہوتا ہے۔ Trindle پرانے سسٹم کی صفائی مکمل نہیں کر سکا اور کمپیوٹر کے اگلی بار شروع ہونے پر دوبارہ کوشش کرتا ہے: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = زیادہ سے زیادہ { $most } پورٹ کھلے رہ سکتے ہیں۔

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle کھلے پورٹوں کی فہرست محفوظ نہیں کر سکا: { $why }۔

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = فائر وال اب بھی چل رہی ہے: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = پلگ ان اب اجازت شدہ پورٹس کے علاوہ دوسرے نیٹ ورک پورٹس مانگتا ہے۔ انہیں کھولنے کے لیے دوبارہ اجازت دیں۔

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = پروگرام صرف اسی شخص کے لیے شامل کیا جا سکتا ہے جو اسے مانگے۔

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = ایک لمحہ پہلے ایک اور بحالی نے یہی نام استعمال کیا۔ چند سیکنڈ رکیں، پھر دوبارہ کوشش کریں۔

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle { $path } کو منقطع نہیں کر سکا: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [one] 1 مشترکہ فولڈر نے جواب نہیں دیا، اس لیے وہ ابھی جڑا ہوا ہے۔ کمپیوٹر بند ہونے پر وہ الگ ہو جاتا ہے۔
       *[other] { $n } مشترکہ فولڈروں نے جواب نہیں دیا، اس لیے وہ ابھی جڑے ہوئے ہیں۔ کمپیوٹر بند ہونے پر وہ الگ ہو جاتے ہیں۔
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle سواپ فائل { $path } کو بند نہیں کر سکا: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle سواپ فائل { $path } کو دوبارہ چالو نہیں کر سکا: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } سسٹم کی سواپ فائلوں میں شامل نہیں۔

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle سواپ فائل { $path } استعمال نہیں کرے گا، کیونکہ دوسرے { $why } کو بدل یا پڑھ سکتے ہیں۔

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle کو سواپ فائل کی نئی جگہ نہیں ملی۔ ہائبرنیشن سے جاگنا شاید نہ چلے۔

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = ری سٹارٹ کے بعد ہائبرنیشن دوبارہ کام کرتا ہے۔

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = چپ پہلے ہی سیٹ ہو رہی ہے۔ اس کے ختم ہونے کا انتظار کریں۔

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = ڈسک کا پاس ورڈ درست نہیں ہے۔

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = بہت زیادہ غلط پاس ورڈ۔ ایک منٹ رکیں، پھر دوبارہ کوشش کریں۔

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = پچھلی بار چپ نے ڈسک کھول دی تھی، اس لیے کچھ کرنے کی ضرورت نہیں۔

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = ڈسک بدل گئی ہے۔ ری سٹارٹ کریں، پھر دوبارہ کوشش کریں۔

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = سیکیورٹی چپ نہیں ملی۔ اسے BIOS میں آن کریں، پھر دوبارہ کوشش کریں۔

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = چپ سیٹ کرنے والا ٹول clevis انسٹال نہیں ہے۔

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = ڈسک میں ایک اور کلید کی جگہ نہیں ہے۔

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = چپ سیٹ نہیں ہو سکی۔ ڈسک اب بھی پاس ورڈ سے کھلتی ہے۔
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = اسٹارٹ اپ فائلیں اپ ڈیٹ کے باہر بدلیں، اس لیے چپ سیٹ نہیں کی گئی۔
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = اس آغاز میں موجودہ اسٹارٹ اپ فائلیں استعمال نہیں ہوئیں۔ ری اسٹارٹ کریں، پھر دوبارہ کوشش کریں۔
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS، Trindle سے پہلے کسی ڈسک سے ڈرائیور یا پروگرام لوڈ کرتا ہے، اس لیے چپ سیٹ نہیں ہوئی۔ BIOS میں اسے بند کریں، پھر ری اسٹارٹ کریں۔
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = یہ Trindle کا معمول کا آغاز نہیں، اس لیے چپ سیٹ نہیں ہوئی۔ ڈسک اب بھی اپنے پاس ورڈ سے کھلتی ہے۔
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Secure Boot بند ہے، اس لیے چپ سیٹ نہیں ہوئی۔ BIOS میں اسے آن کریں، پھر ری اسٹارٹ کریں۔
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Secure Boot کی کلیدیں بدل گئیں، اس لیے چپ سیٹ نہیں ہوئی۔
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = چپ اب ڈسک نہیں کھولتی، اس لیے بھولا ہوا پاس ورڈ بدلا نہیں جا سکتا۔


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = کمپیوٹر اسنیپ شاٹ سے چل رہا ہو تو بوٹ مینو نہیں بدلا جا سکتا۔ پہلے اسے عام طور پر ری اسٹارٹ کریں۔

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = ایسا کوئی بوٹ مینو نہیں جسے Trindle بدل سکے۔

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = بوٹ مینو پہلے ہی بدلا جا رہا ہے۔ تھوڑی دیر بعد دوبارہ کوشش کریں۔

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle بوٹ مینو کی پسند محفوظ نہیں کر سکا: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = بوٹ مینو بنانے میں بہت دیر لگی، اس لیے اسے جیسا تھا ویسا ہی چھوڑ دیا گیا۔

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle بوٹ مینو نہیں بنا سکا: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = انسٹال نہیں ہوئی، کیونکہ اس سے { $list } ہٹ جائیں گے۔

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = یہ ایکسٹرا میں سے نہیں ہے۔

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = ہٹایا نہیں گیا، کیونکہ اس سے { $list } بھی ہٹ جائیں گے۔

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = { $place } ہٹایا نہیں جا سکا: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = { $name } کا ہوم فولڈر ان کا اپنا نہیں ہے، اس لیے اس میں Flatpak کا ڈیٹا چھوڑ دیا گیا۔

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = { $name } کا ہوم فولڈر کھولا نہیں جا سکا، اس لیے اس میں Flatpak کا ڈیٹا چھوڑ دیا گیا: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = Wi-Fi ڈرائیور کی کاپی کمپیوٹر پر نہیں ہے۔

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = انسٹال نہیں ہوا، کیونکہ { $path } بدلی جا سکتی تھی۔

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = انسٹال نہیں ہوا، کیونکہ Wi-Fi ڈرائیور کی کاپی خراب ہے۔

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = انسٹال نہیں ہوا، کیونکہ اسے انٹرنیٹ سے { $list } بھی چاہیے ہوں گے۔

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Wi-Fi ڈرائیور کی کاپی کسی اور Linux کرنل کے لیے ہے۔ کیبل لگائیں، یا فون USB سے جوڑیں، پھر مزید کھولیں۔

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Wi-Fi ڈرائیور موجودہ کرنل کے لیے نہیں بن سکتا، اس لیے اسے دوبارہ ہٹا دیا گیا۔

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = Secure Boot چالو ہو تو ڈرائیور Trindle انسٹال ہونے کے بعد ہی کام کرتا ہے۔ Trindle انسٹال کریں، پھر وہاں ڈرائیور انسٹال کریں۔

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = صرف حروف اور ہندسے استعمال کریں، زیادہ سے زیادہ 64۔

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = ڈرائیور کی کلید کمپیوٹر پر نہیں ہے۔ پہلے ڈرائیور انسٹال کریں۔

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = ایسی کوئی کمپریسڈ میموری نہیں جسے Trindle بدل سکے۔

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = کمپریسڈ میموری چالو نہیں ہو سکی: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = کمپریسڈ میموری بند نہیں ہو سکی: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = { $seconds } سیکنڈ بعد بھی ایک سیکیورٹی اپ ڈیٹ انسٹال ہو رہی تھی، اس لیے کمپیوٹر مزید انتظار کیے بغیر بند ہو گیا۔

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Flatpak ایپس کھلی ہیں: { $list }۔ پہلے انہیں بند کریں، پھر Flatpak بند کریں۔

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = یہ پیکیج Flatpak لگانے سے پہلے کمپیوٹر پر نہیں تھے، اور اب بھی موجود ہیں: { $list }۔

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Flatpak لگانے سے پہلے محفوظ کی گئی پیکیجز کی فہرست پڑھی نہیں جا سکی، اس لیے جو باقی رہ گیا اس کی جانچ نہیں ہوئی: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = اس کے اندر کوئی ڈرائیو یا شیئر ماؤنٹ ہے

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = کچھ اپ ڈیٹ نہیں ہوا۔ اپ ڈیٹ کے ذرائع پڑھے نہیں جا سکے۔

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN میں 6 سے 12 ہندسے ہونے چاہییں۔

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } لاگ ان نہیں کر سکتا، اس لیے Trindle نے کچھ نہیں بدلا۔

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = خودکار لاگ ان سیٹ نہیں ہو سکا۔ لاگ ان اسکرین کی سیٹنگز نہیں ملیں۔

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = خودکار لاگ ان پہلے ہی کسی اور طریقے سے سیٹ ہے، اس لیے Trindle نے کچھ نہیں بدلا۔

admin-cache-changed = { $path } کی فائلیں نقل ہوتے وقت بدل گئیں، اس لیے کچھ منتقل نہیں ہوا۔
admin-cache-kept = { $path } رکھا گیا: اس کی ہر چیز نئے فولڈر میں نہیں ہے۔
admin-cache-refused = { $path } جیسا تھا ویسا ہی چھوڑا گیا: یہ لنک ہے، ماؤنٹ ہے یا اس شخص کا اپنا فولڈر نہیں ہے۔
admin-cache-failed = { $name } کا کیش سب والیوم نہیں بنایا گیا: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = پن غلط ہے۔

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = نیا پاس ورڈ کام کرتا ہے۔ پرانا ہٹایا نہیں جا سکا۔
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = اسٹارٹ اپ فائلیں انسٹال شدہ پیکجز سے میل نہیں کھاتیں، اس لیے کچھ بھی ٹھیک نہیں کیا گیا۔
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = متبادل اسٹارٹ اپ فولڈر میں کسی دوسرے سسٹم کا لوڈر موجود ہے، اس لیے کچھ بھی ٹھیک نہیں کیا گیا۔
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS پہلے Trindle کے بجائے کچھ اور شروع کرتا ہے، اس لیے کچھ بھی ٹھیک نہیں کیا گیا۔
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS Trindle سے پہلے کسی ڈسک سے کوئی ڈرائیور یا پروگرام لوڈ کرتا ہے، اس لیے کچھ بھی ٹھیک نہیں کیا گیا۔
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = اسنیپ شاٹ سے اسٹارٹ اپ فائلیں ٹھیک نہیں کی جا سکتیں۔ پہلے عام طور پر ری اسٹارٹ کریں۔
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = پہلے استعمال نہ کیے گئے کمپیوٹر کے لیے منتظم کا پاس ورڈ درکار ہے۔

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = دکھائے جانے کے بعد آلہ بدل گیا۔ کچھ نہیں جوڑا گیا۔

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = صرف یہی کی بورڈ جڑا ہے۔ پہلے کوئی دوسرا کی بورڈ جوڑیں۔

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = پہلے آلے کو جوڑنے کے موڈ میں رکھیں۔ کچھ نہیں ہٹایا گیا۔

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = جوڑنے کا کوڈ دکھانے کے لیے کوئی اسکرین نہیں۔ کچھ نہیں ہٹایا گیا۔

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = بلوٹوتھ دوسرے پروگراموں کے لیے کھلا ہے۔ کچھ نہیں جوڑا گیا۔
