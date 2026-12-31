
# machine translated (Urdu), not yet reviewed by a person.

# Sentence at the top of the page when there are no printers.
settings-printers-sum-none = ابھی کوئی پرنٹر نہیں۔ نیٹ ورک پر ملنے والے پرنٹر نیچے درج ہیں۔

# Sentence at the top of the page when the printer used first is paused.
settings-printers-sum-paused = { $name } رکا ہوا ہے، اس لیے فی الحال اس پر کچھ نہیں چھپتا۔

# Sentence at the top of the page when the printer used first is printing.
settings-printers-sum-printing = { $name } چھاپ رہا ہے۔

# Sentence at the top of the page when the printer used first is ready.
settings-printers-sum-ready = { $name } پر چھاپنے کے لیے تیار۔

# Sentence at the top of the page for any other state of the printer used first; the state is a word CUPS gives.
settings-printers-sum-state = { $name } { $state } ہے۔

# Sentence at the top of the page when one printer is set up and none is chosen to print on first.
settings-printers-sum-one-unchosen = { $name } لگا ہوا ہے، مگر کوئی ڈیفالٹ پرنٹر نہیں چنا گیا۔

# Sentence at the top of the page when several printers are set up and none is chosen to print on first.
settings-printers-sum-many-unchosen = { $n } پرنٹر لگے ہوئے ہیں، مگر کوئی ڈیفالٹ پرنٹر نہیں چنا گیا۔

# Red words under the Print jobs line when a job number is not one CUPS knows.
settings-printers-bad-job = یہ کام اب موجود نہیں۔

# Shown beside a print job after it was cancelled.
# SAFETY: needs a human review before it ships
settings-printers-cancelled = منسوخ ہو گیا

# Red words when CUPS fails and says nothing more.
settings-printers-lpstat-failed = پرنٹر جانچے نہیں جا سکے۔ دوبارہ کوشش کریں۔

# Red words when Trindle cannot reach CUPS at all, after trying twice.
printers-unreachable = پرنٹنگ سروس چل نہیں رہی یا اس تک پہنچا نہیں جا سکتا۔

# Words in the ring while the network is searched for printers.
settings-printers-searching = تلاش جاری

# Words in the ring when the search is finished.
settings-printers-search-done = مکمل

# Shown beside a printer after it was made the one used first.
settings-printers-default-now = اب ڈیفالٹ

# Shown beside a printer after a test page was sent.
settings-printers-sent = بھیج دیا

# Shown beside a printer after it was removed.
# SAFETY: needs a human review before it ships
settings-printers-removed = ہٹا دیا گیا

# Red words under the By its address line when nothing was typed.
settings-printers-type-address = پہلے پرنٹر کا پتا لکھیں۔

# Shown under the By its address line while the printer is added.
settings-printers-adding = شامل ہو رہا ہے...

# Shown beside a printer or the address line after it was added.
settings-printers-added = شامل ہو گیا

# Shown beside a found printer while a driver is looked for.
settings-printers-finding-driver = اس کا ڈرائیور ڈھونڈا جا رہا ہے...

# Heading of a print job in the queue: its number and the printer.
settings-printers-job = { $printer } پر کام { $number }

# Small line under a print job: who sent it, how big it is and when.
settings-printers-job-sub = { $user }، { $size }، { $when }

# Tip of the cross button that cancels a print job.
settings-printers-cancel-job = پرنٹنگ روکیں

# Heading of the card that lists waiting print jobs.
settings-printers-jobs = چھپائی کے کام

# Line in the Print jobs card when CUPS does not answer.
settings-printers-cups-silent = CUPS جواب نہیں دے رہا

# Small line under "CUPS is not answering" in the Print jobs card.
settings-printers-queue-unreadable = قطار پڑھی نہیں جا سکی۔

# Line in the Print jobs card while the queue is first read, and on the page while it is read.
settings-printers-looking = تلاش جاری…

# Line in the Print jobs card when no job is waiting.
settings-printers-nothing-waiting = کچھ انتظار میں نہیں

# State of a printer shown in its small line when it is paused.
settings-printers-state-paused = رکا ہوا

# State of a printer shown in its small line when it is idle.
settings-printers-state-idle = فارغ

# State of a printer shown in its small line when it is printing.
settings-printers-state-printing = چھاپ رہا ہے

# Small line under a printer that is the one used first: "Default" and its state.
settings-printers-default-state = ڈیفالٹ، { $state }

# Tip of the star button that makes a printer the one used first.
settings-printers-make-default = ڈیفالٹ بنائیں

# Tip of the button that prints a test page.
settings-printers-test-page = ٹیسٹ صفحہ

# Tip of the bin button that removes a printer.
settings-printers-remove = پرنٹر ہٹائیں

# Line in the Add a printer card when the search needs a program that is missing.
settings-printers-needs-filters = تلاش کے لیے cups-filters چاہیے

# Small line under it; the command is to be typed as it is.
settings-printers-install-filters = اسے انسٹال کرنے کے لیے یہ چلائیں: sudo apt install cups-filters

# Tip of the plus button that adds a printer that was found.
settings-printers-add-found = پرنٹر شامل کریں

# Line in the Add a printer card when the search found nothing new.
settings-printers-nothing-new = کچھ نیا نہیں ملا

# Placeholder of the box where a printer's address is typed.
settings-printers-address-placeholder = 192.168.1.50

# Tip of the button that adds the printer whose address was typed.
settings-printers-add-it = پرنٹر شامل کریں

# Heading of the line where a printer's address is typed.
settings-printers-by-address = پتے سے شامل کریں

# Heading of the card for adding printers.
settings-printers-add-card = پرنٹر شامل کریں

# Name of the page in the list of settings pages.
settings-printers-title = پرنٹر

# Words the settings search looks for on this page (not shown).
settings-printers-keywords = پرنٹر چھاپنا پرنٹ سکینر

# Headline of the page when printing is not installed.
settings-printers-top-not-installed = چھپائی انسٹال نہیں ہے۔

# Headline of the page when printing has not answered yet.
settings-printers-top-looking = تلاش جاری…

# Headline of the page when the printing service does not answer.
settings-printers-top-silent = Trindle چھپائی کی سروس تک نہیں پہنچ پا رہا، اس لیے ابھی کچھ نہیں چھپ سکتا۔

# Heading of the card shown when printing is not installed.
settings-printers-printing = چھپائی

# Help text (i button) of that card.
settings-printers-printing-about = چھپائی کے لیے CUPS چاہیے، جو انسٹال نہیں ہے۔ انسٹال ہونے کے بعد Trindle نیٹ ورک کے پرنٹر خود ڈھونڈ لیتا ہے۔

# Line in that card.
settings-printers-unavailable = چھپائی دستیاب نہیں

# Small line under it; the command is to be typed as it is.
settings-printers-install-cups = اسے یوں انسٹال کریں: sudo apt install cups

# Line in that card.
settings-printers-then-found = پرنٹر ڈھونڈے جاتے ہیں

# Small line under "CUPS is not answering" in the Printers card.
settings-printers-service = چھپائی کی سروس

# Line in the Printers card when there are none.
settings-printers-none = ابھی کوئی پرنٹر نہیں

# Heading of the card that lists the printers.
settings-printers-card = پرنٹر

# Red words under a page range box that cannot be used.
printers-bad-range = صفحہ نمبر لکھیں، جیسے 1-3, 5

# Red words under a copies box that cannot be used.
printers-bad-copies = 1 سے 99 کاپیاں لکھیں

# Name of the choice to print on one side of the paper.
printers-sides-one = ایک طرف

# Name of the choice to print on both sides, turning the page on its long edge.
printers-sides-long = دونوں، لمبے کنارے سے

# Name of the choice to print on both sides, turning the page on its short edge.
printers-sides-short = دونوں، چھوٹے کنارے سے

# Name of the A4 paper size.
printers-paper-a4 = A4

# Name of the A3 paper size.
printers-paper-a3 = A3

# Name of the A5 paper size.
printers-paper-a5 = A5

# Name of the US Letter paper size.
printers-paper-letter = Letter

# Name of the US Legal paper size.
printers-paper-legal = Legal

# Name of the choice to print the page upright (portrait).
printers-orientation-portrait = سیدھا

# Name of the choice to print the page sideways (landscape).
printers-orientation-landscape = آڑا

# Red words when a printing error is a refusal because the account is not in the lpadmin group.
printers-not-allowed = اجازت نہیں ہے۔ اکاؤنٹ کو lpadmin گروپ میں ہونا چاہیے۔ اسے شامل کریں، پھر لاگ آؤٹ ہو کر دوبارہ لاگ ان کریں۔

# Red words when CUPS refuses and gives no reason.
printers-refused = CUPS نے درخواست قبول نہیں کی۔

# Red words when the printer name chosen is not one CUPS accepts.
printers-bad-name = پرنٹر کے نام کی اجازت نہیں۔ کوئی اور نام چنیں۔

# Red words when printing is not installed on the computer.
printers-not-installed = چھپائی انسٹال نہیں ہے۔

# Red words when the printer chosen has been removed since.
printers-gone = { $name } اب لگا ہوا نہیں ہے۔

# Red words when the printer chosen is paused.
printers-paused = { $name } رکا ہوا ہے۔

# Red words when sending the document to CUPS took too long.
printers-too-slow = دستاویز بھیجنے میں بہت دیر لگی۔ دوبارہ کوشش کریں۔

# Red words when a print job could not be cancelled.
settings-printers-not-cancelled = کام منسوخ نہیں ہو سکا۔ دوبارہ کوشش کریں۔

# Red words when a printer could not be made the default.
settings-printers-not-default = ڈیفالٹ پرنٹر نہیں بنایا جا سکا۔ دوبارہ کوشش کریں۔

# Red words when the test page could not be sent.
settings-printers-not-sent = ٹیسٹ صفحہ نہیں بھیجا جا سکا۔ دیکھیں کہ پرنٹر چالو ہے، پھر دوبارہ کوشش کریں۔

# Red words when a printer could not be removed.
settings-printers-not-removed = پرنٹر ہٹایا نہیں جا سکا۔ دوبارہ کوشش کریں۔

# Red words when a printer could not be added.
settings-printers-not-added = پرنٹر شامل نہیں ہو سکا۔ دیکھیں کہ وہ چالو ہے، پھر دوبارہ کوشش کریں۔

# Red words when the list of printers could not be read.
settings-printers-not-read = پرنٹرز کی فہرست پڑھی نہیں جا سکی۔ دوبارہ کوشش کریں۔
# Name of a print job with no title, listed on the Printers page.
printers-job-untitled = بے عنوان دستاویز
# Name given to a print queue when none can be made from the printer's address. Plain letters and digits only.
printers-queue-unnamed = پرنٹر
# Red words when a document could not be printed. { $why } is what CUPS said.
printers-failed-with-reason = چھاپا نہیں جا سکا۔ { $why }
