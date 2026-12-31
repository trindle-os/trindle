
# machine translated (German), not yet reviewed by a person.

# Sentence at the top of the page when there are no printers.
settings-printers-sum-none = Noch keine Drucker. Im Netzwerk gefundene Drucker stehen unten.

# Sentence at the top of the page when the printer used first is paused.
settings-printers-sum-paused = { $name } ist angehalten, daher wird vorerst nichts darauf gedruckt.

# Sentence at the top of the page when the printer used first is printing.
settings-printers-sum-printing = { $name } druckt.

# Sentence at the top of the page when the printer used first is ready.
settings-printers-sum-ready = Bereit zum Drucken auf { $name }.

# Sentence at the top of the page for any other state of the printer used first; the state is a word CUPS gives.
settings-printers-sum-state = { $name } ist { $state }.

# Sentence at the top of the page when one printer is set up and none is chosen to print on first.
settings-printers-sum-one-unchosen = { $name } ist eingerichtet, aber kein Standarddrucker gewählt.

# Sentence at the top of the page when several printers are set up and none is chosen to print on first.
settings-printers-sum-many-unchosen = { $n } Drucker sind eingerichtet, aber kein Standarddrucker gewählt.

# Red words under the Print jobs line when a job number is not one CUPS knows.
settings-printers-bad-job = Diesen Auftrag gibt es nicht mehr.

# Shown beside a print job after it was cancelled.
# SAFETY: needs a human review before it ships
settings-printers-cancelled = Abgebrochen

# Red words when CUPS fails and says nothing more.
settings-printers-lpstat-failed = Drucker ließen sich nicht prüfen. Erneut versuchen.

# Red words when Trindle cannot reach CUPS at all, after trying twice.
printers-unreachable = Der Druckdienst läuft nicht oder ist nicht erreichbar.

# Words in the ring while the network is searched for printers.
settings-printers-searching = Suche läuft

# Words in the ring when the search is finished.
settings-printers-search-done = Fertig

# Shown beside a printer after it was made the one used first.
settings-printers-default-now = Jetzt Standard

# Shown beside a printer after a test page was sent.
settings-printers-sent = Gesendet

# Shown beside a printer after it was removed.
# SAFETY: needs a human review before it ships
settings-printers-removed = Entfernt

# Red words under the By its address line when nothing was typed.
settings-printers-type-address = Gib zuerst die Adresse des Druckers ein.

# Shown under the By its address line while the printer is added.
settings-printers-adding = Wird hinzugefügt …

# Shown beside a printer or the address line after it was added.
settings-printers-added = Hinzugefügt

# Shown beside a found printer while a driver is looked for.
settings-printers-finding-driver = Der Treiber wird gesucht …

# Heading of a print job in the queue: its number and the printer.
settings-printers-job = Auftrag { $number } auf { $printer }

# Small line under a print job: who sent it, how big it is and when.
settings-printers-job-sub = { $user }, { $size }, { $when }

# Tip of the cross button that cancels a print job.
settings-printers-cancel-job = Drucken anhalten

# Heading of the card that lists waiting print jobs.
settings-printers-jobs = Druckaufträge

# Line in the Print jobs card when CUPS does not answer.
settings-printers-cups-silent = CUPS antwortet nicht

# Small line under "CUPS is not answering" in the Print jobs card.
settings-printers-queue-unreadable = Die Warteschlange ließ sich nicht lesen.

# Line in the Print jobs card while the queue is first read, and on the page while it is read.
settings-printers-looking = Suche läuft …

# Line in the Print jobs card when no job is waiting.
settings-printers-nothing-waiting = Nichts wartet

# State of a printer shown in its small line when it is paused.
settings-printers-state-paused = Angehalten

# State of a printer shown in its small line when it is idle.
settings-printers-state-idle = Untätig

# State of a printer shown in its small line when it is printing.
settings-printers-state-printing = Druckt

# Small line under a printer that is the one used first: "Default" and its state.
settings-printers-default-state = Standard, { $state }

# Tip of the star button that makes a printer the one used first.
settings-printers-make-default = Als Standard festlegen

# Tip of the button that prints a test page.
settings-printers-test-page = Testseite

# Tip of the bin button that removes a printer.
settings-printers-remove = Drucker entfernen

# Line in the Add a printer card when the search needs a program that is missing.
settings-printers-needs-filters = Die Suche braucht cups-filters

# Small line under it; the command is to be typed as it is.
settings-printers-install-filters = Zum Installieren führe aus: sudo apt install cups-filters

# Tip of the plus button that adds a printer that was found.
settings-printers-add-found = Drucker hinzufügen

# Line in the Add a printer card when the search found nothing new.
settings-printers-nothing-new = Nichts Neues gefunden

# Placeholder of the box where a printer's address is typed.
settings-printers-address-placeholder = 192.168.1.50

# Tip of the button that adds the printer whose address was typed.
settings-printers-add-it = Drucker hinzufügen

# Heading of the line where a printer's address is typed.
settings-printers-by-address = Über die Adresse hinzufügen

# Heading of the card for adding printers.
settings-printers-add-card = Einen Drucker hinzufügen

# Name of the page in the list of settings pages.
settings-printers-title = Drucker

# Words the settings search looks for on this page (not shown).
settings-printers-keywords = drucker drucken scanner

# Headline of the page when printing is not installed.
settings-printers-top-not-installed = Drucken ist nicht installiert.

# Headline of the page when printing has not answered yet.
settings-printers-top-looking = Suche läuft …

# Headline of the page when the printing service does not answer.
settings-printers-top-silent = Trindle erreicht den Druckdienst nicht, darum kann gerade nichts gedruckt werden.

# Heading of the card shown when printing is not installed.
settings-printers-printing = Drucken

# Help text (i button) of that card.
settings-printers-printing-about = Drucken braucht CUPS, das nicht installiert ist. Danach findet Trindle Drucker im Netzwerk von selbst.

# Line in that card.
settings-printers-unavailable = Drucken ist nicht verfügbar

# Small line under it; the command is to be typed as it is.
settings-printers-install-cups = Installiere es mit: sudo apt install cups

# Line in that card.
settings-printers-then-found = Drucker finden

# Small line under "CUPS is not answering" in the Printers card.
settings-printers-service = Druckdienst

# Line in the Printers card when there are none.
settings-printers-none = Noch keine Drucker

# Heading of the card that lists the printers.
settings-printers-card = Drucker

# Red words under a page range box that cannot be used.
printers-bad-range = Seitenzahlen verwenden, etwa 1-3, 5

# Red words under a copies box that cannot be used.
printers-bad-copies = 1 bis 99 Kopien verwenden

# Name of the choice to print on one side of the paper.
printers-sides-one = Eine Seite

# Name of the choice to print on both sides, turning the page on its long edge.
printers-sides-long = Beide, lange Kante

# Name of the choice to print on both sides, turning the page on its short edge.
printers-sides-short = Beide, kurze Kante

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
printers-orientation-portrait = Hochformat

# Name of the choice to print the page sideways (landscape).
printers-orientation-landscape = Querformat

# Red words when a printing error is a refusal because the account is not in the lpadmin group.
printers-not-allowed = Nicht erlaubt. Das Konto muss in der Gruppe lpadmin sein. Hinzufügen, dann ab- und wieder anmelden.

# Red words when CUPS refuses and gives no reason.
printers-refused = CUPS hat die Anfrage nicht angenommen.

# Red words when the printer name chosen is not one CUPS accepts.
printers-bad-name = Dieser Druckername ist nicht erlaubt. Einen anderen wählen.

# Red words when printing is not installed on the computer.
printers-not-installed = Drucken ist nicht installiert.

# Red words when the printer chosen has been removed since.
printers-gone = { $name } ist nicht mehr eingerichtet.

# Red words when the printer chosen is paused.
printers-paused = { $name } ist angehalten.

# Red words when sending the document to CUPS took too long.
printers-too-slow = Das Senden des Dokuments hat zu lange gedauert. Erneut versuchen.

# Red words when a print job could not be cancelled.
settings-printers-not-cancelled = Auftrag ließ sich nicht abbrechen. Erneut versuchen.

# Red words when a printer could not be made the default.
settings-printers-not-default = Standarddrucker ließ sich nicht festlegen. Erneut versuchen.

# Red words when the test page could not be sent.
settings-printers-not-sent = Testseite ließ sich nicht senden. Prüfen, ob der Drucker eingeschaltet ist, dann erneut versuchen.

# Red words when a printer could not be removed.
settings-printers-not-removed = Drucker ließ sich nicht entfernen. Erneut versuchen.

# Red words when a printer could not be added.
settings-printers-not-added = Drucker ließ sich nicht hinzufügen. Prüfen, ob er eingeschaltet ist, dann erneut versuchen.

# Red words when the list of printers could not be read.
settings-printers-not-read = Druckerliste nicht lesbar. Erneut versuchen.
# Name of a print job with no title, listed on the Printers page.
printers-job-untitled = Unbenanntes Dokument
# Name given to a print queue when none can be made from the printer's address. Plain letters and digits only.
printers-queue-unnamed = Drucker
# Red words when a document could not be printed. { $why } is what CUPS said.
printers-failed-with-reason = Drucken fehlgeschlagen. { $why }
