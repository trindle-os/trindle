store-driver-head = { $name } enthält einen Treiber oder einen Hintergrunddienst und kann daher nicht in einer Sandbox laufen.
store-driver-install = Installieren
store-driver-ask = { $name } für den ganzen Computer installieren?
store-driver-warning-driver = Es enthält einen Treiber und kann daher nicht in einer Sandbox laufen. Es wird Teil des Systems und kann alles auf diesem Computer lesen, ändern und löschen. Ein fehlerhafter Treiber kann verhindern, dass der Computer startet.
store-driver-warning-service = Es enthält einen Hintergrunddienst und kann daher nicht in einer Sandbox laufen. Es wird Teil des Systems und kann alles auf diesem Computer lesen, ändern und löschen.
store-driver-warning-both = Es enthält einen Treiber und einen Hintergrunddienst und kann daher nicht in einer Sandbox laufen. Es wird Teil des Systems und kann alles auf diesem Computer lesen, ändern und löschen. Ein fehlerhafter Treiber kann verhindern, dass der Computer startet.
store-driver-row-file = Datei
store-driver-row-holds = Enthält
store-driver-row-also = Installiert außerdem
store-driver-row-removes = Entfernt
store-driver-row-snapshot = Schnappschuss
store-driver-row-updates = Updates
store-driver-updates-none = Keine
store-driver-updates-source = Aus eigener Quelle
store-driver-also =
    { $count ->
        [0] Nichts
        [one] { $count } Paket aus Debian
       *[other] { $count } Pakete aus Debian
    }
store-driver-nothing = Nichts
store-driver-snapshot-made = Wird vorher erstellt
store-driver-snapshot-none = Nicht verfügbar
store-driver-holds-driver = Treiber
store-driver-holds-service = Hintergrunddienst
store-driver-holds-startup = Startskripte
store-driver-holds-kernel = Kernel-Teil
store-driver-holds-source = Softwarequelle
store-driver-holds-key = Signaturschlüssel
store-driver-holds-setuid = Programm mit Administratorrechten: { $file }
store-driver-holds-sudo = Sudo-Regel: { $file }
store-driver-holds-polkit = Berechtigungsregel: { $file }
store-driver-holds-cron = Geplante Aufgabe: { $file }
store-driver-holds-more = { $count } weitere
store-driver-cancel = Abbrechen
store-driver-go = Installieren
store-driver-reading = Paket wird gelesen …
store-driver-installing = Wird installiert
store-driver-installed = { $name } ist für den ganzen Computer installiert.
store-driver-restart = Zum Abschließen neu starten.
store-driver-secure-key = Bei eingeschaltetem Secure Boot wird dieser Treiber erst geladen, wenn der Treiberschlüssel dieses Computers bestätigt ist.
store-driver-secure-module = Bei eingeschaltetem Secure Boot wird dieser Treiber möglicherweise nicht geladen.
store-driver-no-snapshot = Der Schnappschuss ist fehlgeschlagen. Ohne ihn installieren?
store-driver-changed = Die Installation hat sich geändert. Erneut prüfen.
store-driver-row-driver = Treiber, für den ganzen Computer
store-driver-row-service = Dienst, für den ganzen Computer
store-driver-row-both = Treiber und Dienst, für den ganzen Computer
store-driver-row-half = Nicht abgeschlossen
store-driver-uninstall = Deinstallieren
store-driver-stays = Bleibt: { $what }
store-driver-stays-headers = Linux-Header
store-driver-removed = Entfernt: { $what }
store-driver-un-ask = { $name } deinstallieren?
store-driver-un-driver =
    { $count ->
        [0] Der Treiber wird entfernt. Danach muss der Computer neu gestartet werden.
        [one] Der Treiber und { $count } damit installiertes Paket werden entfernt. Danach muss der Computer neu gestartet werden.
       *[other] Der Treiber und { $count } damit installierte Pakete werden entfernt. Danach muss der Computer neu gestartet werden.
    }
store-driver-un-both =
    { $count ->
        [0] Der Treiber und sein Hintergrunddienst werden entfernt. Danach muss der Computer neu gestartet werden.
        [one] Der Treiber, sein Hintergrunddienst und { $count } damit installiertes Paket werden entfernt. Danach muss der Computer neu gestartet werden.
       *[other] Der Treiber, sein Hintergrunddienst und { $count } damit installierte Pakete werden entfernt. Danach muss der Computer neu gestartet werden.
    }
store-driver-un-service =
    { $count ->
        [0] Der Hintergrunddienst wird entfernt.
        [one] Der Hintergrunddienst und { $count } damit installiertes Paket werden entfernt.
       *[other] Der Hintergrunddienst und { $count } damit installierte Pakete werden entfernt.
    }
store-driver-not-offered = Die Datei enthält keinen Treiber und keinen Hintergrunddienst.
store-driver-unreadable = Das Paket konnte nicht gelesen werden.
store-driver-bad-path = Das Paket enthält einen Dateipfad, der aus seinem Platz hinausführt.
store-driver-arch = Das Paket ist für { $arch }-Computer.
store-driver-trindle = Das Paket ist Teil von Trindle.
store-driver-essential = Das Paket bezeichnet sich selbst als unverzichtbar.
store-driver-debian-name = Debian hat ein Paket namens { $name }.
store-driver-no-lists = Die Liste der Debian-Pakete fehlt. Zuerst nach Updates suchen.
store-driver-removes-needed = Dabei würde { $name } entfernt, das der Computer braucht.
store-driver-changes-needed = Es braucht ein neueres { $name }. Zuerst den Computer aktualisieren.
store-driver-replaces = Es ersetzt { $name }.
store-driver-downgrade = Dabei würden ältere Versionen von Paketen installiert.
store-driver-elsewhere = Es braucht { $name }, das nicht aus Debian stammt.
store-driver-overwrites = Dabei würde { $file } überschrieben.
store-driver-diverts = Es schiebt Dateien eines anderen Pakets beiseite.
store-driver-apt = Nicht installierbar: { $why }
store-driver-not-regular = Die Datei konnte nicht übergeben werden.
store-driver-too-big = Das Paket ist zu groß.
store-driver-not-same = Die Datei ist nicht die angezeigte.
store-driver-snapshot-failed = Der Schnappschuss ist fehlgeschlagen.
store-driver-failed = { $name } wurde nicht installiert und wieder entfernt.
store-driver-build = Der Treiber ließ sich für diesen Computer nicht bauen und wurde wieder entfernt.
store-driver-stuck = { $name } ist nur teilweise installiert. Unter Installiert deinstallieren.
store-driver-diverted = { $name } hat Systemdateien beiseitegeschoben und wurde wieder entfernt.
store-driver-not-listed = Das wurde nicht aus einer Datei installiert.
store-driver-other-version = Die installierte Version hat sich geändert, daher wurde sie nicht entfernt.
store-driver-takes-more = Beim Entfernen würde auch { $name } entfernt.
store-driver-left = Die eigenen Schritte zum Entfernen sind fehlgeschlagen und wurden übersprungen. Einige Dateien bleiben möglicherweise zurück.
polkit-step-driver-take = Ein Treiberpaket lesen
polkit-step-driver-install = { $name } für den ganzen Computer aus { $file } installieren ({ $code })
polkit-step-driver-remove = { $name } vom ganzen Computer deinstallieren
store-driver-snapshot-name = Vor der Installation von { $name }
