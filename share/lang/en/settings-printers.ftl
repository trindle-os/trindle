# Settings, Printers page, and the words of the CUPS helper (src/common/cups.rs) that the print window of the screenshot program also shows.

## Printers page (src/settings/panels/printers.rs)

# Sentence at the top of the page when there are no printers.
settings-printers-sum-none = No printers yet. Printers found on the network are listed below.
# Sentence at the top of the page when the printer used first is paused.
settings-printers-sum-paused = { $name } is paused, so nothing prints on it for now.
# Sentence at the top of the page when the printer used first is printing.
settings-printers-sum-printing = { $name } is printing.
# Sentence at the top of the page when the printer used first is ready.
settings-printers-sum-ready = Ready to print on { $name }.
# Sentence at the top of the page for any other state of the printer used first; the state is a word CUPS gives.
settings-printers-sum-state = { $name } is { $state }.
# Sentence at the top of the page when one printer is set up and none is chosen to print on first.
settings-printers-sum-one-unchosen = { $name } is set up, but no default printer is chosen.
# Sentence at the top of the page when several printers are set up and none is chosen to print on first.
settings-printers-sum-many-unchosen = { $n } printers are set up, but no default printer is chosen.
# Red words under the Print jobs line when a job number is not one CUPS knows.
settings-printers-bad-job = That job no longer exists.
# Shown beside a print job after it was cancelled.
settings-printers-cancelled = Cancelled
# Red words when CUPS fails and says nothing more.
settings-printers-lpstat-failed = Couldn't check the printers. Try again.
# Red words when Trindle cannot reach CUPS at all, after trying twice.
printers-unreachable = The printing service isn't running or can't be reached.
# Words in the ring while the network is searched for printers.
settings-printers-searching = Looking
# Words in the ring when the search is finished.
settings-printers-search-done = Done
# Shown beside a printer after it was made the one used first.
settings-printers-default-now = Default now
# Shown beside a printer after a test page was sent.
settings-printers-sent = Sent
# Shown beside a printer after it was removed.
settings-printers-removed = Removed
# Red words under the By its address line when nothing was typed.
settings-printers-type-address = Type the printer's address first.
# Shown under the By its address line while the printer is added.
settings-printers-adding = Adding…
# Shown beside a printer or the address line after it was added.
settings-printers-added = Added
# Shown beside a found printer while a driver is looked for.
settings-printers-finding-driver = Looking for its driver…
# Heading of a print job in the queue: its number and the printer.
settings-printers-job = Job { $number } on { $printer }
# Small line under a print job: who sent it, how big it is and when.
settings-printers-job-sub = { $user }, { $size }, { $when }
# Tip of the cross button that cancels a print job.
settings-printers-cancel-job = Stop printing
# Heading of the card that lists waiting print jobs.
settings-printers-jobs = Print jobs
# Line in the Print jobs card when CUPS does not answer.
settings-printers-cups-silent = CUPS isn't responding
# Small line under "CUPS is not answering" in the Print jobs card.
settings-printers-queue-unreadable = Couldn't read the queue.
# Line in the Print jobs card while the queue is first read, and on the page while it is read.
settings-printers-looking = Looking…
# Line in the Print jobs card when no job is waiting.
settings-printers-nothing-waiting = Nothing waiting
# State of a printer shown in its small line when it is paused.
settings-printers-state-paused = Paused
# State of a printer shown in its small line when it is idle.
settings-printers-state-idle = Idle
# State of a printer shown in its small line when it is printing.
settings-printers-state-printing = Printing
# Small line under a printer that is the one used first: "Default" and its state.
settings-printers-default-state = Default, { $state }
# Tip of the star button that makes a printer the one used first.
settings-printers-make-default = Make default
# Tip of the button that prints a test page.
settings-printers-test-page = Test page
# Tip of the minus button that removes a printer.
settings-printers-remove = Remove printer
# Line in the Add a printer card when the search needs a program that is missing.
settings-printers-needs-filters = Searching needs cups-filters
# Small line under it; the command is to be typed as it is.
settings-printers-install-filters = To install it, run: sudo apt install cups-filters
# Tip of the plus button that adds a printer that was found.
settings-printers-add-found = Add printer
# Line in the Add a printer card when the search found nothing new.
settings-printers-nothing-new = Nothing new found
# Placeholder of the box where a printer's address is typed.
settings-printers-address-placeholder = 192.168.1.50
# Tip of the button that adds the printer whose address was typed.
settings-printers-add-it = Add printer
# Heading of the line where a printer's address is typed.
settings-printers-by-address = Add by address
# Heading of the card for adding printers.
settings-printers-add-card = Add a printer
# Name of the page in the list of settings pages.
settings-printers-title = Printers
# Words the settings search looks for on this page (not shown).
settings-printers-keywords = printer print scanner
# Headline of the page when printing is not installed.
settings-printers-top-not-installed = Printing isn't installed.
# Headline of the page when printing has not answered yet.
settings-printers-top-looking = Looking…
# Headline of the page when the printing service does not answer.
settings-printers-top-silent = Trindle can't reach the printing service, so nothing can print right now.
# Heading of the card shown when printing is not installed.
settings-printers-printing = Printing
# Help text (i button) of that card.
settings-printers-printing-about = Printing needs CUPS, which isn't installed. Once it is, Trindle finds printers on the network automatically.
# Line in that card.
settings-printers-unavailable = Printing isn't available
# Small line under it; the command is to be typed as it is.
settings-printers-install-cups = Install it with: sudo apt install cups
# Line in that card.
settings-printers-then-found = Finding printers
# Small line under "CUPS is not answering" in the Printers card.
settings-printers-service = Printing service
# Line in the Printers card when there are none.
settings-printers-none = No printers yet
# Heading of the card that lists the printers.
settings-printers-card = Printers

## The CUPS helper (src/common/cups.rs)

# Red words under a page range box that cannot be used.
printers-bad-range = Use page numbers, such as 1-3, 5
# Red words under a copies box that cannot be used.
printers-bad-copies = Use 1 to 99 copies
# Name of the choice to print on one side of the paper.
printers-sides-one = One side
# Name of the choice to print on both sides, turning the page on its long edge.
printers-sides-long = Both, long edge
# Name of the choice to print on both sides, turning the page on its short edge.
printers-sides-short = Both, short edge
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
printers-orientation-portrait = Upright
# Name of the choice to print the page sideways (landscape).
printers-orientation-landscape = Sideways
# Red words when a printing error is a refusal because the account is not in the lpadmin group.
printers-not-allowed = Not allowed. The account needs to be in the lpadmin group. Add it, then log out and back in.
# Red words when CUPS refuses and gives no reason.
printers-refused = CUPS didn't accept the request.
# Red words when the printer name chosen is not one CUPS accepts.
printers-bad-name = That printer name isn't allowed. Choose another.
# Red words when printing is not installed on the computer.
printers-not-installed = Printing isn't installed.
# Red words when the printer chosen has been removed since.
printers-gone = { $name } is no longer set up.
# Red words when the printer chosen is paused.
printers-paused = { $name } is paused.
# Red words when sending the document to CUPS took too long.
printers-too-slow = The document took too long to send. Try again.
# Red words when a print job could not be cancelled.
settings-printers-not-cancelled = Couldn't cancel the job. Try again.
# Red words when a printer could not be made the default.
settings-printers-not-default = Couldn't make it the default printer. Try again.
# Red words when the test page could not be sent.
settings-printers-not-sent = Couldn't send the test page. Check the printer is switched on, then try again.
# Red words when a printer could not be removed.
settings-printers-not-removed = Couldn't remove the printer. Try again.
# Red words when a printer could not be added.
settings-printers-not-added = Couldn't add the printer. Check it is switched on, then try again.
# Red words when the list of printers could not be read.
settings-printers-not-read = Couldn't read the list of printers. Try again.
# Name of a print job with no title, listed on the Printers page.
printers-job-untitled = Untitled document
# Name given to a print queue when none can be made from the printer's address. Plain letters and digits only.
printers-queue-unnamed = Printer
# Red words when a document could not be printed. { $why } is what CUPS said.
printers-failed-with-reason = Couldn't print. { $why }
