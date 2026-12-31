
# machine translated (German), not yet reviewed by a person.

# Time since the lists were fetched, when it was under a minute ago.
settings-blocking-ago-now = gerade eben

# Time since the lists were fetched, in minutes.
settings-blocking-ago-minutes =
    { $n ->
        [one] vor { $n } Minute
       *[other] vor { $n } Minuten
    }

# Time since the lists were fetched, in hours.
settings-blocking-ago-hours =
    { $n ->
        [one] vor { $n } Stunde
       *[other] vor { $n } Stunden
    }

# Time since the lists were fetched, in days.
settings-blocking-ago-days =
    { $n ->
        [one] vor { $n } Tag
       *[other] vor { $n } Tagen
    }

# Shown beside the Block adverts and bad sites switch while the person is asked for the password.
settings-blocking-waiting = Warten auf das Passwort …

# Shown beside the switch after blocking is turned on.
settings-blocking-done-on = Blockieren ist an

# Shown beside the switch after blocking is turned off.
settings-blocking-done-off = Blockieren ist aus

# Shown beside a control after a change to blocking was saved.
settings-blocking-saved = Gespeichert

# Red words under the Add a site box when what was typed is not a site name.
settings-blocking-bad-site = Gib den Namen einer Website ein, zum Beispiel example.com.

# Headline of the page when blocking is off.
settings-blocking-top-off = Blockieren ist aus. Websites nutzen die eigenen Server des Netzwerks.

# Headline of the page while blocking is starting.
settings-blocking-top-starting = Blockieren wird gestartet.

# Headline of the page when blocking works and lookups go privately to the chosen server.
settings-blocking-top-private = Werbung und schlechte Websites werden blockiert, und Websites werden privat über { $provider } nachgeschlagen.

# Headline of the page when the private server cannot be reached on this network.
settings-blocking-top-fallback = Der private Server im Netzwerk ist nicht erreichbar, daher werden vorerst die eigenen Server des Netzwerks genutzt. Das Blockieren funktioniert weiterhin.

# Headline of the page when lookups go to the network's own servers.
settings-blocking-top-network = Werbung und schlechte Websites werden blockiert. Websites werden über die eigenen Server des Netzwerks nachgeschlagen, die jede besuchte Website sehen können.

# Headline of the page when lookups go through the VPN.
settings-blocking-top-vpn = Werbung und schlechte Websites werden blockiert. Websites werden über die eigenen Server des VPNs nachgeschlagen.

# Headline of the page when blocking is on and the lookups are still being set up.
settings-blocking-top-on = Werbung und schlechte Websites werden blockiert.

# Small word in the two tiles while blocking is starting.
settings-blocking-tile-starting = Startet

# Small word in the two tiles while blocking is off.
settings-blocking-tile-off = Aus

# Line under the two tiles while blocking is starting.
settings-blocking-tile-starting-note = Blockieren wird gestartet

# Line under the two tiles while blocking is off.
settings-blocking-tile-off-note = Blockieren ist aus

# Name of the tile that counts the lookups blocked today.
settings-blocking-tile-today = Heute blockiert

# Line under the count of lookups blocked today.
settings-blocking-tile-today-note = heute blockierte Abfragen

# Name of the tile about the lists of sites.
settings-blocking-tile-lists = Listen

# Number of the lists tile while the lists are being fetched.
settings-blocking-tile-fetching = Wird aktualisiert

# Number of the lists tile when no list has been fetched yet.
settings-blocking-tile-none = Keine

# Line under the lists tile when no list has been fetched yet.
settings-blocking-tile-lists-note = die Listen der Websites

# Line under the lists tile: how many sites are listed and how long ago they were fetched.
settings-blocking-tile-listed-note = Websites gelistet, aktualisiert { $ago }

# Line in the Recently blocked card when nothing has been blocked.
settings-blocking-nothing = Nichts blockiert

# Tip of the plus button on a blocked site, and beside the Add a site box: lets the site through.
settings-blocking-let-through = Website immer durchlassen

# Heading of the card that lists recently blocked sites.
settings-blocking-recent = Zuletzt blockiert

# Shown on the Recently blocked card while blocking is off.
settings-blocking-recent-waits = Schalte das Blockieren ein, um zu sehen, was es blockiert.

# Placeholder of the box where a site name is typed.
settings-blocking-site-placeholder = example.com

# Heading of the line with the box for adding a site.
settings-blocking-add = Eine Website hinzufügen

# Tip of the minus button on a site that is let through: blocks it again.
settings-blocking-block-again = Website entfernen

# Heading of the card that lists the sites that are let through.
# SAFETY: needs a human review before it ships
settings-blocking-allowed = Immer durchlassen

# Name of the page in the list of settings pages and its heading.
settings-blocking-title = Blockieren

# Words the settings search looks for on this page (not shown).
settings-blocking-keywords = blockieren werbung ads tracker malware betrug dns privat abfragen quad9 mullvad cloudflare erlauben

# Text of the switch that turns blocking on or off.
settings-blocking-switch = Werbung und schlechte Websites blockieren

# Tip of the dropdown that picks where lookups go.
settings-blocking-where = Abfrageserver

# Heading of the line with the private server dropdown.
settings-blocking-private = Privater Server

# Name of the choice in Private server that uses the network's own servers.
settings-blocking-provider-network = Netzwerk

# Heading of the Firewall card, first on the Firewall and blocking page.
settings-firewall = Firewall

# Name of the firewall's on and off switch.
settings-firewall-switch = Firewall

# Small line under the switch while the firewall is off.
settings-firewall-off-sub = Andere Computer können Programme erreichen, die auf Verbindungen warten.

# Said beside the switch once the firewall is on.
settings-firewall-done-on = Firewall an

# Said beside the switch once the firewall is off.
settings-firewall-done-off = Firewall aus

# Heading of the card that blocks adverts and bad sites, on the Firewall and blocking page.
settings-blocking-card = Blockieren

# Small line under the firewall switch when it is on but its rules are not loaded.
settings-firewall-not-in-force = Die Firewall ist eingeschaltet, wirkt aber nicht, weil ihre Regeln beim Start des Computers nicht geladen wurden. Schalte sie aus und wieder ein.
