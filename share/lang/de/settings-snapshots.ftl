
# machine translated (German), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Schnappschüsse

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = schnappschüsse schnappschuss snapshot snapshots wiederherstellen rückgängig zurücksetzen zurückrollen sicherung backup update kaputt btrfs snapper bootmenü grub frühere versionen ältere version vorherige gelöschte datei zurückholen home kopien persönlicher ordner täglicher versteckte punktdateien

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Trindle hat keinen Schnappschuss gemacht, weil die Festplatte fast voll ist.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = heute um { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = gestern um { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = am { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Der Computer ließ sich nicht neu starten. Stattdessen über den Ring neu starten.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Der Computer ließ sich nicht neu starten. Stattdessen über die Leiste neu starten.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Ein Schnappschuss wird gemacht

# Said beside the set aside line while the space is freed.
settings-snap-freeing = Wird freigegeben …

# Said beside the set aside line once the space is freed.
settings-snap-freed = Freigegeben

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = Wird wiederhergestellt

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = Nach dem nächsten Neustart kehrt das System zu Schnappschuss { $n } zurück. Änderungen seitdem werden beiseitegelegt, nicht gelöscht.

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = Wird gelöscht

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = Gelöscht

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Warten auf das Passwort …

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Jeden Tag wird ein Schnappschuss gemacht

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = Keine weiteren Schnappschüsse

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Behalten

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Wird gelöscht

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Gelöscht

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Noch keine Schnappschüsse
        [one] Ein Schnappschuss
       *[other] { $n } Schnappschüsse
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = Die erste wird innerhalb eines Tages gemacht.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = Sie belegen { $size }, gemessen { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Alle löschen

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Schnappschüsse des persönlichen Ordners

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Macht jeden Tag einen Schnappschuss des ganzen persönlichen Ordners jeder Person an diesem Computer, auch versteckter Ordner wie .config. Jeder Schnappschuss wird die gewählte Zahl von Tagen behalten und dann entfernt. Folders kann eine ältere Version jeder Datei oder eine versehentlich gelöschte Datei zurückholen: Rechtsklick darauf und Frühere Versionen wählen. Jede Person sieht nur, was sie an dem Tag sehen konnte, daher bleiben private persönliche Ordner privat. Eine Datei, die andere öffnen konnten, bleibt in diesem Schnappschuss für sie offen, bis er entfernt wird. Ein persönlicher Ordner auf einer eigenen Festplatte ist nicht enthalten. Diese Schnappschüsse sind getrennt von denen des Systems. Sie belegen Festplattenplatz: Eine gelöschte oder geänderte Datei belegt Platz, bis der letzte Schnappschuss mit ihr entfernt wird. Sie zu löschen gibt den Platz sofort für alle frei und lässt sich nicht rückgängig machen. Solange die Festplatte fast voll ist, wird kein Schnappschuss gemacht. Für jede Änderung hier ist das Passwort eines Administrators nötig.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Täglicher Schnappschuss des persönlichen Ordners

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Jeder persönliche Ordner vollständig, auch versteckte Ordner, einmal am Tag. { $time } aufbewahrt.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Schnappschüsse behalten für

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Aufbewahrungsdauer

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Die Schnappschüsse werden geprüft …

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Die Schnappschüsse konnten nicht gelesen werden.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Von Schnappschuss { $n } gestartet, daher wird nichts behalten, was jetzt geschieht.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } Schnappschuss, erstellt { $when }.
       *[other] { $n } Schnappschüsse. Der neueste wurde { $when } erstellt.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Noch keine Schnappschüsse. Vor jeder Softwareänderung wird einer gemacht.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, behalten bis zum Löschen

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Schnappschuss wiederherstellen

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Schnappschuss löschen

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Jetzt neu starten

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Sie sind noch nicht eingerichtet.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Schnappschüsse sind nicht eingerichtet. Wenn du das Paket trindle neu installierst, werden sie eingerichtet: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = eine andere Art

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Schnappschüsse brauchen Btrfs. Das System nutzt { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Schnappschüsse brauchen Btrfs. Das System nutzt { $fs }. Beim Installieren von Debian Btrfs für das System wählen.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = Keine Schnappschüsse

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Keine Schnappschüsse

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Keine Schnappschüsse

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Wird geladen …

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Die Schnappschüsse konnten nicht gelesen werden

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Noch keine

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Jetzt Schnappschuss machen

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Zuerst normal neu starten.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] Ein altes System nach einer Wiederherstellung beiseitegelegt
       *[other] { $n } alte Systeme nach Wiederherstellungen beiseitegelegt
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Löschen

# Heading of the card for taking a snapshot.
settings-snap-take-one = Neuer Schnappschuss

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Von Schnappschuss { $n } gestartet

# Under the Started from snapshot heading.
settings-snap-nothing-kept = Änderungen bleiben nicht erhalten.

# Heading of a line on the Before restoring card.
settings-snap-files-too = Eigene Dateien in Schnappschüssen

# Heading of the card about what to know before restoring.
settings-snap-before = Vor dem Wiederherstellen

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Von einem Schnappschuss gestartet, daher wird nichts behalten, was jetzt geschieht. Um das System so zu behalten, in der Liste daneben auf „Schnappschuss wiederherstellen“ klicken und dann neu starten. Der Home-Ordner kann Teil des Systems sein. In dem Fall setzt das Wiederherstellen auch eigene Dateien auf den damaligen Stand zurück, daher zuerst alles Neue an einen sicheren Ort kopieren.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = Systemdateien gesperrt

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Gesperrt

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Entsperrt
