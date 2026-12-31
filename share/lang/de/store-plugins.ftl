
# machine translated (German), not yet reviewed by a person.

# Tip of the round button that opens a plugin's settings.
store-plugins-open-settings = Einstellungen öffnen

# Red words under the plugin catalogue when starting again did not work; the reason follows.
store-plugins-not-done = Neustart fehlgeschlagen: { $why }

# Line of the built-in Pocketkey row.

# Said on a plugin's row when its update asks for a new permission and so waits for the person.
store-plugins-waits-for-you = Das Update braucht eine neue Berechtigung und wartet daher auf Freigabe.

# On a plugin's row: the version it has and the one that is ready.
store-plugins-waiting = { $new } ist bereit. { $mine } ist installiert.

# On a plugin's row: the same, and what the new one asks for that the old one did not; the list and the note that it waits follow.
store-plugins-waiting-more = Version { $mine } ist installiert. Version { $new } braucht mehr Berechtigungen: { $more }. { $waits }

# Said after who is putting updates in, on the Updates and Plugins pages.
store-plugins-come-back = Die Schaltflächen kommen zurück, wenn es fertig ist.

# Line under the title of the Plugins page while the lists are read.
store-plugins-looking = Plugins werden gesucht…

# Line under the title of the Plugins page when there are no plugins at all.
store-plugins-none = Noch keine Plugins installiert oder verfügbar

# Line under the title of the Plugins page when none are installed and some are on offer.
store-plugins-none-ready =
    { $n ->
        [one] Es sind noch keine Plugins installiert. 1 ist bereit zur Installation.
       *[other] Es sind noch keine Plugins installiert. { $n } sind bereit zur Installation.
    }

# How many plugins are installed, as part of a line.
store-plugins-count-installed =
    { $n ->
        [one] 1 Plugin ist installiert
       *[other] { $n } Plugins sind installiert
    }

# How many plugins have an update waiting, as part of a line.
store-plugins-count-have-update =
    { $n ->
        [one] 1 hat ein Update
       *[other] { $n } haben ein Update
    }

# How many plugins have an update held back, as part of a line.
store-plugins-count-held =
    { $n ->
        [one] 1 Update wird zurückgehalten
       *[other] { $n } Updates werden zurückgehalten
    }

# Line under the title of the Plugins page: how many are installed, with some updates held back.
store-plugins-line-held = { $installed }. { $held }.

# Line under the title of the Plugins page: how many are installed.
store-plugins-line-installed = { $installed }.

# Line under the title of the Plugins page: all are up to date.
store-plugins-line-current = { $installed }, alle auf dem neuesten Stand.

# Line under the title of the Plugins page: some have updates waiting.
store-plugins-line-updates = { $installed }, und { $have }.

# The same, with some updates held back.
store-plugins-line-updates-held = { $installed }, und { $have }. { $held }.

# On a plugin's card when it asks for nothing.
store-plugins-asks-nothing = Fordert nichts an

# On a plugin's card: what it asks for.
store-plugins-asks = Fordert an: { $list }

# Title of the Plugins page.
store-plugins-title = Plugins

# On a plugin's card: the new version is ready and held back is not said.
store-plugins-version-ready = Version { $mine } ist installiert. Version { $new } ist bereit.

# On a plugin's card: its installed version.
store-plugins-version-installed = Version { $version } installiert

# On a plugin's card: the version on offer.
store-plugins-version-offered = Version { $version }

# On a plugin's card: the version held back, with the end of the sentence.
store-plugins-version-held = { $words }.

# Tip of the round button that installs a plugin.
# SAFETY: needs a human review before it ships
store-plugins-install = { $name } installieren

# Tip of the round button that releases a plugin whose updates are held back.
# SAFETY: needs a human review before it ships
store-plugins-release = Updates für { $name } erlauben

# Tip of the round button that updates a plugin to a version.
# SAFETY: needs a human review before it ships
store-plugins-update-to = Auf { $version } aktualisieren

# Heading of the card that says where plugins come from.
store-plugins-where = Plugin-Quellen

# Red words under a plugin that went in but whose background part is not running; the reason follows.
store-plugins-not-running = Es ist installiert, aber der Teil, der im Hintergrund läuft, läuft nicht: { $why }

# Red words under a plugin that could not be removed; the reason follows.
store-plugins-not-removed = Es konnte nicht entfernt werden: { $why }

# Heading of the card on the Plugins page that lists the optional extras.
store-extras-title = Optionale Extras

# Name of the optional extra that lets an AI assistant work Trindle.
store-extras-mcp-name = Assistentenverbindung

# The line under the assistant connection's name.
store-extras-mcp-about = Lässt einen KI-Assistenten auf dem Computer lesen, wie er eingerichtet ist, und ihn nach erteilter Erlaubnis ändern.

# Tip of the round button that installs an optional extra. { $name } is its name.
store-extras-install = { $name } installieren

# Tip of the round button that removes an optional extra. { $name } is its name.
store-extras-remove = { $name } deinstallieren
# Red words at the top of Apps when a plugin asked for by its id is not in the catalogue.
store-plugins-not-found = Plugin nicht gefunden
