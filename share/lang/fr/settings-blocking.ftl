
# machine translated (French), not yet reviewed by a person.

# Time since the lists were fetched, when it was under a minute ago.
settings-blocking-ago-now = à l'instant

# Time since the lists were fetched, in minutes.
settings-blocking-ago-minutes =
    { $n ->
        [one] il y a { $n } minute
        [many] il y a { $n } minutes
       *[other] il y a { $n } minutes
    }

# Time since the lists were fetched, in hours.
settings-blocking-ago-hours =
    { $n ->
        [one] il y a { $n } heure
        [many] il y a { $n } heures
       *[other] il y a { $n } heures
    }

# Time since the lists were fetched, in days.
settings-blocking-ago-days =
    { $n ->
        [one] il y a { $n } jour
        [many] il y a { $n } jours
       *[other] il y a { $n } jours
    }

# Shown beside the Block adverts and bad sites switch while the person is asked for the password.
settings-blocking-waiting = En attente du mot de passe…

# Shown beside the switch after blocking is turned on.
settings-blocking-done-on = Blocage activé

# Shown beside the switch after blocking is turned off.
settings-blocking-done-off = Blocage désactivé

# Shown beside a control after a change to blocking was saved.
settings-blocking-saved = Enregistré

# Red words under the Add a site box when what was typed is not a site name.
settings-blocking-bad-site = Saisissez le nom d'un site, par exemple example.com.

# Headline of the page when blocking is off.
settings-blocking-top-off = Le blocage est désactivé. Les sites passent par les serveurs du réseau.

# Headline of the page while blocking is starting.
settings-blocking-top-starting = Le blocage démarre.

# Headline of the page when blocking works and lookups go privately to the chosen server.
settings-blocking-top-private = Les publicités et les sites dangereux sont bloqués, et les adresses des sites sont demandées en privé via { $provider }.

# Headline of the page when the private server cannot be reached on this network.
settings-blocking-top-fallback = Impossible de joindre le serveur privé sur le réseau, donc les serveurs du réseau sont utilisés pour l'instant. Le blocage fonctionne toujours.

# Headline of the page when lookups go to the network's own servers.
settings-blocking-top-network = Les publicités et les sites dangereux sont bloqués. Les adresses des sites sont demandées aux serveurs du réseau, qui peuvent voir chaque site visité.

# Headline of the page when lookups go through the VPN.
settings-blocking-top-vpn = Les publicités et les sites dangereux sont bloqués. Les adresses des sites sont demandées aux serveurs du VPN.

# Headline of the page when blocking is on and the lookups are still being set up.
settings-blocking-top-on = Les publicités et les sites dangereux sont bloqués.

# Small word in the two tiles while blocking is starting.
settings-blocking-tile-starting = Démarrage

# Small word in the two tiles while blocking is off.
settings-blocking-tile-off = Désactivé

# Line under the two tiles while blocking is starting.
settings-blocking-tile-starting-note = le blocage démarre

# Line under the two tiles while blocking is off.
settings-blocking-tile-off-note = le blocage est désactivé

# Name of the tile that counts the lookups blocked today.
settings-blocking-tile-today = Bloqués aujourd'hui

# Line under the count of lookups blocked today.
settings-blocking-tile-today-note = recherches bloquées aujourd'hui

# Name of the tile about the lists of sites.
settings-blocking-tile-lists = Listes

# Number of the lists tile while the lists are being fetched.
settings-blocking-tile-fetching = Mise à jour

# Number of the lists tile when no list has been fetched yet.
settings-blocking-tile-none = Aucune

# Line under the lists tile when no list has been fetched yet.
settings-blocking-tile-lists-note = les listes de sites

# Line under the lists tile: how many sites are listed and how long ago they were fetched.
settings-blocking-tile-listed-note = sites listés, mis à jour { $ago }

# Line in the Recently blocked card when nothing has been blocked.
settings-blocking-nothing = Rien de bloqué

# Tip of the plus button on a blocked site, and beside the Add a site box: lets the site through.
settings-blocking-let-through = Toujours laisser passer le site

# Heading of the card that lists recently blocked sites.
settings-blocking-recent = Récemment bloqués

# Shown on the Recently blocked card while blocking is off.
settings-blocking-recent-waits = Activez le blocage pour voir ce qu'il bloque.

# Placeholder of the box where a site name is typed.
settings-blocking-site-placeholder = example.com

# Heading of the line with the box for adding a site.
settings-blocking-add = Ajouter un site

# Tip of the minus button on a site that is let through: blocks it again.
settings-blocking-block-again = Retirer le site

# SAFETY: needs a human review before it ships
# Heading of the card that lists the sites that are let through.
settings-blocking-allowed = Toujours autorisés

# Name of the page in the list of settings pages and its heading.
settings-blocking-title = Blocage

# Words the settings search looks for on this page (not shown).
settings-blocking-keywords = block adverts ads trackers malware scams dns private lookups quad9 mullvad cloudflare allow blocage publicités pubs traqueurs logiciels malveillants arnaques recherches privées autoriser

# Text of the switch that turns blocking on or off.
settings-blocking-switch = Bloquer les publicités et les sites dangereux

# Tip of the dropdown that picks where lookups go.
settings-blocking-where = Serveur de recherche

# Heading of the line with the private server dropdown.
settings-blocking-private = Serveur privé

# Name of the choice in Private server that uses the network's own servers.
settings-blocking-provider-network = Réseau

# Heading of the Firewall card, first on the Firewall and blocking page.
settings-firewall = Pare-feu

# Name of the firewall's on and off switch.
settings-firewall-switch = Pare-feu

# Small line under the switch while the firewall is off.
settings-firewall-off-sub = Les autres ordinateurs peuvent atteindre les programmes qui les attendent.

# Said beside the switch once the firewall is on.
settings-firewall-done-on = Pare-feu activé

# Said beside the switch once the firewall is off.
settings-firewall-done-off = Pare-feu désactivé

# Heading of the card that blocks adverts and bad sites, on the Firewall and blocking page.
settings-blocking-card = Blocage

# Small line under the firewall switch when it is on but its rules are not loaded.
settings-firewall-not-in-force = Le pare-feu est activé mais ne fonctionne pas, car ses règles ne se sont pas chargées au démarrage de l'ordinateur. Désactivez-le puis réactivez-le.
