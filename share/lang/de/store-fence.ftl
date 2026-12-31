
# machine translated (German), not yet reviewed by a person.

# Red words under the box that names a program for the fence when the name cannot be used.
store-fence-bad-name = Diesen Programmnamen kann Trindle nicht verwenden.

# Red words when a fence setting could not be written to its file.
store-fence-not-saved = Das wurde nicht gespeichert.

# Red words when the folder chosen to share does not exist.
store-fence-no-folder = Wähle einen Ordner, der existiert.

# Red words when the whole home folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-whole-home = Der gesamte persönliche Ordner bleibt privat.

# Red words when a folder that holds the home folder is chosen to share.
store-fence-holds-home = Der Ordner enthält den persönlichen Ordner und bleibt deshalb privat.

# Red words when a folder outside the home folder is chosen to share.
store-fence-outside-home = Nur Ordner innerhalb des persönlichen Ordners können geteilt werden.

# Red words when a hidden folder is chosen to share.
# SAFETY: needs a human review before it ships
store-fence-hidden = Versteckte Ordner bleiben immer privat.

# Red words when a folder that keeps passwords or mail is chosen to share.
store-fence-passwords = Der Ordner enthält Passwörter oder E-Mails und bleibt deshalb privat.

# Red words when a program has no folder of settings of its own to use.
store-fence-no-settings = Dieses Programm hat keinen Einstellungsordner, den es nutzen könnte.

# Red words under the box that names a site AI programs may reach, when the name is not one.
store-fence-bad-site = Gib den Namen einer Website ein, etwa api.example.com, oder *.example.com für alle Websites unter diesem Namen.

# Red words under the box that names a computer AI programs may reach by ssh, when the name is not one.
store-fence-bad-computer = Gib den Namen eines Computers ein, etwa nas.local.

# Red words under the box of settings for AI programs, when a line is not NAME=value.
store-fence-bad-env = Schreibe jede als NAME=Wert.

# Red words under the box of settings for AI programs, when a name has no capitals.
store-fence-bad-env-capitals = Schreibe jede als NAME=Wert, mit Großbuchstaben.

# Words above the question when an AI program asks to use a folder.
store-fence-ask-share = Ein KI-Programm möchte den Ordner verwenden. Im Moment kann es ihn nicht sehen.

# Words above the question when an AI program asks to run something as the administrator.
store-fence-ask-admin = Ein KI-Programm möchte den Befehl als Administrator ausführen. Er würde außerhalb der Absperrung laufen und könnte alles sehen, was das Konto sehen kann.

# Small heading of the window that asks about an AI program.
store-fence-ai-program = KI-Programm

# Words beside the switch that lets an AI program only read a folder, and the switch's spoken name.
store-fence-read-only = Nur lesen

# Note under the question about a folder.
store-fence-sees-next = Das Programm sieht den Ordner ab seinem nächsten Start.

# Tip of the round button that refuses a folder.
# SAFETY: needs a human review before it ships
store-fence-no = Abbrechen

# Tip of the round button that shares a folder until the session ends.
store-fence-share-session = Für Sitzung teilen

# Main button that shares a folder for good.
# SAFETY: needs a human review before it ships
store-fence-share-always = Immer teilen

# Tip of the round button that refuses to run something as the administrator.
# SAFETY: needs a human review before it ships
store-fence-dont-allow = Nicht erlauben

# Main button that lets something run as the administrator.
# SAFETY: needs a human review before it ships
store-fence-allow = Erlauben

# Said to an AI program: the command it asked to run as administrator is too long to show in full.
store-fence-ask-too-long = Dieser Befehl ist zu lang, um ganz angezeigt zu werden, deshalb hat Trindle ihn nicht ausgeführt.

# Said to an AI program: another request is waiting for the person to answer.
store-fence-ask-busy = Eine andere Anfrage wartet auf eine Antwort.

# Said to an AI program: the person did not allow its command.
store-fence-ask-refused = Die Anfrage wurde nicht erlaubt.

# Said to an AI program that asked for a program the fence does not offer. { $name } is its name.
store-fence-not-here = { $name } ist innerhalb der Absperrung nicht verfügbar.

# Said to an AI program: the command it asked for could not be started outside the fence.
store-fence-not-started = Trindle konnte es nicht außerhalb der Absperrung starten.

# Said to an AI program that asked to share a folder without giving its full path.
store-fence-share-path = Gib den vollständigen Pfad des Ordners an.

# Said to an AI program: the person did not share the folder it asked for.
store-fence-share-refused = Der Ordner wurde nicht geteilt.

# Said to an AI program: the folder it asked for is shared.
store-fence-shared = Geteilt. Der Ordner ist ab dem nächsten Start des Programms da.

# Said to an AI program that asked for ssh without naming a computer.
store-fence-ssh-name = Nenne den Computer, zu dem verbunden werden soll.

# Said to an AI program that asked for ssh to a name that is not a computer ssh may reach from the fence.
store-fence-ssh-bad = KI-Programme im Zaun können diesen Computer nicht per ssh erreichen.

# Said to an AI program: the ssh key for AI programs could not be made. { $why } is the reason.
store-fence-key-failed = Trindle konnte den Schlüssel für KI-Programme nicht erstellen: { $why }

# Said to an AI program that asked to run something as administrator without naming a command.
store-fence-sudo-name = Nenne einen Befehl zum Ausführen.

# Printed by a stand-in command inside the fence when the fence cannot reach the outside. { $name } is the command.
store-fence-stand-in-gone = { $name } ist nicht verfügbar.

# Printed by a stand-in command inside the fence for a command it does not offer. { $name } is the command.
store-fence-stand-in-outside = { $name } ist innerhalb der Absperrung nicht verfügbar. Bitte darum, es außerhalb auszuführen.

# Printed by a stand-in command inside the fence when its line to the outside is missing. { $name } is the command.
store-fence-stand-in-line = { $name }: Trindle konnte die Absperrung nicht erreichen, um die Anfrage zu senden.

# Printed by a stand-in command inside the fence when its request could not be sent. { $name } is the command.
store-fence-stand-in-unsent = { $name }: Die Anfrage wurde nicht gesendet.

# Printed when the kernel refused the fence's file limits. { $why } is the kernel's reason.
store-fence-landlock = Die Absperrung konnte ihre Ordner nicht sperren: { $why }

# Printed when the fence could not start. { $why } is the reason.
store-fence-start-sockets = Die Absperrung wurde nicht gestartet: { $why }.

# Printed when the fence could not make a private home. { $path } is the folder, { $why } the reason.
store-fence-start-home = Die Absperrung wurde nicht gestartet: { $path }: { $why }

# Printed when an AI program starts in a folder it cannot see.
store-fence-private = Ordner sind für KI-Programme privat. Damit eines in einem Ordner arbeiten kann, den Ordner in den Einstellungen unter KI-Programme teilen.

# Printed when the fence could not start because its system call filter could not be made.
store-fence-start-filter = Die Absperrung wurde nicht gestartet, weil Trindle ihren Sicherheitsfilter nicht einrichten konnte.

# Printed when the fence could not start because its network limit could not be set up.
store-fence-start-net = Die Absperrung wurde nicht gestartet: Die Netzwerkgrenze konnte nicht eingerichtet werden.

# Printed when the fence could not start because bubblewrap would not run. { $why } is the reason.
store-fence-start-bwrap = Die Absperrung wurde nicht gestartet, weil bubblewrap nicht laufen konnte: { $why }

# Printed when the program asked for is not found outside the fence. { $name } is its name.
store-fence-not-found = { $name } ist außerhalb der Absperrung nicht auf dem Computer.
# Printed when the fence could not start because the kernel is too old.
store-fence-kernel-old = der Kernel ist älter als Linux 6.12
# Reply to an AI program whose request header is too long.
store-fence-head-long = Der Anfrage-Header ist zu lang.
# Reply to an AI program that asks for anything but a secure connection.
store-fence-https-only = Die Absperrung erlaubt nur sichere (https) Verbindungen zu gelisteten Hosts.
# Reply to an AI program whose host and port cannot be read.
store-fence-bad-target = Host und Port sind ungültig.
# Reply to an AI program asking for a host that is not on the list. { $host } is the host.
store-fence-host-refused = { $host } steht nicht auf der Liste erlaubter Hosts. In den Einstellungen unter KI-Programme hinzufügen.
# Reply to an AI program when a listed host cannot be reached. { $host } is the host.
store-fence-host-unreachable = Trindle konnte { $host } nicht erreichen.
# Reply to an AI program using an ssh option the fence does not allow. { $name } is the option.
store-fence-ssh-option = Die ssh-Option { $name } ist in der Absperrung nicht erlaubt.
# Reply to an AI program using an ssh flag with no value. { $flag } is the letter.
store-fence-ssh-needs-value = Der ssh-Schalter -{ $flag } braucht einen Wert.
# Reply to an AI program using an ssh flag with a value that is not allowed.
store-fence-ssh-flag-value = Der ssh-Schalter -{ $flag } { $value } ist in der Absperrung nicht erlaubt.
# Reply to an AI program using an ssh flag that is not allowed. { $flag } is the letter.
store-fence-ssh-flag = Der ssh-Schalter -{ $flag } ist in der Absperrung nicht erlaubt.
# Reply to an AI program asking ssh to reach a computer that is not on the list.
store-fence-ssh-host-refused = { $host } steht nicht auf der Liste erlaubter Computer. In den Einstellungen unter KI-Programme hinzufügen.
# Reply to an AI program using a sudo option the fence does not allow. { $kind } is the command, { $option } the option.
store-fence-sudo-option = { $kind } { $option } ist in der Absperrung nicht verfügbar.

# Printed once for each shared folder that is gone, or has a link on the way, when an AI program starts.
store-fence-share-left-out = Ein geteilter Ordner ließ sich nicht sicher öffnen und bleibt deshalb außen vor.
