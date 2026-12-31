
# machine translated (German), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = KI-Programme

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ki programme künstliche intelligenz claude codex cursor gemini aider agent zaun sandbox privat ordner freigeben ssh schlüssel token sudo

# Headline of the AI programs page.
settings-ai-note = Der Zaun hält KI-Programme von persönlichen Dateien fern. Er verhindert zum Beispiel, dass ein hereingelegtes Programm Kontoauszüge einsammelt und wegschickt. Der Schutz hat Grenzen und ist keine Garantie. Etwas kann trotzdem durchkommen, wenn ein Programm entschlossen ist, wenn die Software des Computers einen Fehler hat oder wenn eine Anfrage bestätigt oder ein Ordner freigegeben wird.

# Red words when a change to the fence could not be made.
settings-ai-not-changed = Die Einstellung konnte nicht geändert werden. Erneut versuchen.

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Gespeichert

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Ordner zum Freigeben wählen

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = Der Schlüssel konnte nicht erstellt werden. Erneut versuchen.

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Nur aufgeführte Seiten

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Seite entfernen

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Seite hinzufügen

# Heading of the line for adding a site.
settings-ai-add-site = Seite hinzufügen

# Heading of the card that limits the network of AI programs.
settings-ai-network = Netzwerk

# Help text of the Network card (the information button).
settings-ai-network-about = Wenn aus, nutzen KI-Programme das Netzwerk wie gewohnt. Wenn an, erreichen sie nur die Seiten unten, über https, und der Zaun hat kein eigenes Netzwerk. Die Werkzeuge eines Programms müssen die Proxy-Einstellungen verwenden, die sie bekommen. Die Seite des KI-Dienstes hinzufügen und jede Paketquelle, die eine Installation braucht.

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Im Zaun halten

# Under the fence switch when it is off.
settings-ai-fence-off = Der Zaun ist aus. KI-Programme können jetzt alles sehen, was der Benutzer sehen kann.

# Heading of the card with the fence switch.
settings-ai-the-fence = Der Zaun

# Help text of The fence card (the information button).
settings-ai-fence-about = KI-Programme können das System weiterhin nutzen. Statt des Home-Ordners bekommen sie einen leeren privaten Ordner, der zwischen den Läufen erhalten bleibt. Nur freigegebene Ordner erscheinen darin. Andere Programme, die Sitzung, Schlüssel und Passwörter sehen sie nicht. Ein Programm, das auf anderem Weg gestartet wird, nicht über einen Namen in der Liste, steckt nicht im Zaun.

# Label of the switch that fences one AI program: its name is { $name }.
# SAFETY: needs a human review before it ships
settings-ai-fence-name = { $name } einzäunen

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = { $name } entfernen

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = Vorhandenen Ordner für { $name } verwenden

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Vorhandenen Ordner verwenden

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Programm hinzufügen

# Help text of the AI programs card (the information button).
settings-ai-programs-about = Die Programme starten im Zaun. Wenn „Vorhandenen Ordner verwenden“ aus ist, startet ein Programm mit einem frischen privaten Ordner. Jedes Programm meldet sich selbst an, im Zaun.

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = Nichts ist freigegeben

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Nur Lesen

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Ordner entfernen

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Nur Lesen

# Tip of the button that shares a folder, and heading of its line.
# SAFETY: needs a human review before it ships
settings-ai-share-folder = Ordner hinzufügen

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Freigegebene Ordner

# Help text of the shared folders card (the information button).
settings-ai-shared-about = Andere Ordner im Home-Ordner bleiben privat. Versteckte Ordner und Ordner mit Schlüsseln, Passwörtern oder E-Mails lassen sich nie freigeben. Ein freigegebener Ordner ist beim nächsten Start des Programms verfügbar.

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Computer entfernen

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Computer hinzufügen

# Heading of the line for adding a computer.
settings-ai-add-computer = Computer hinzufügen

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Schlüssel auf jedem Computer ablegen: { $key }

# Tip of the button that makes a key for AI programs.
settings-ai-make-key = Schlüssel erstellen

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Schlüssel erstellen

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Computer (ssh)

# Help text of the ssh card (the information button).
settings-ai-ssh-about = Im Zaun verbindet sich ssh über Trindle, mit einem eigenen Schlüssel und nur für die aufgeführten Computer. KI-Programme sehen persönliche Schlüssel nie.

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Schlüssel entfernen

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = NAME=Wert

# Tip of the button that gives AI programs a key.
settings-ai-give-key = Schlüssel hinzufügen

# Heading of the line for adding a key.
settings-ai-add-key = Schlüssel hinzufügen

# Heading of the card listing keys given to AI programs.
settings-ai-keys = Schlüssel

# Help text of the keys card (the information button).
settings-ai-keys-about = KI-Programme bekommen nie die Schlüssel und Tokens der Sitzung, nur Schlüssel aus der Liste.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = Keine KI-Programme installiert
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = Programm ist nicht installiert. Namen prüfen.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Kopie von Claude

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Speichert die Ordner und Einstellungen von Claude und alle hinzugefügten Projektordner in einer Datei mit Datum im Ordner für Claude-Sicherungen. Anmeldedaten bleiben draußen. Claude darf nicht laufen. Dateien, die ersetzt würden, bleiben neben den neuen erhalten.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Kopie speichern

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = Neueste Kopie zurückspielen

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Projektordner hinzufügen

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Entfernen

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Projektordner wählen

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = Wird ausgeführt

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = Konnte nicht abgeschlossen werden. Erneut versuchen.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Fertig. { $count } Dateien wurden nicht aufgenommen.

# Red words when Claude is running.
settings-ai-backup-running = Claude läuft. Schließe es und versuche es noch einmal.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Eine andere Kopie wird gerade gespeichert oder zurückgespielt. Später erneut versuchen.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Nichts zu speichern oder zurückzuspielen

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = Diese Kopie kann nicht verwendet werden. Nichts wurde geändert.

# Red words when there is too much to save.
settings-ai-backup-too-much = Zu viel zum Speichern. Einige Projektordner entfernen, dann erneut versuchen.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = Der Ordner konnte nicht hinzugefügt werden. Einen anderen wählen.
