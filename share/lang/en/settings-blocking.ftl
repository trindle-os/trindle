# Settings, Blocking page: adverts and bad sites kept out for the whole computer, and private name lookups.

## Blocking page (src/settings/panels/blocking.rs)

# Time since the lists were fetched, when it was under a minute ago.
settings-blocking-ago-now = just now
# Time since the lists were fetched, in minutes.
settings-blocking-ago-minutes =
    { $n ->
        [one] { $n } minute ago
       *[other] { $n } minutes ago
    }
# Time since the lists were fetched, in hours.
settings-blocking-ago-hours =
    { $n ->
        [one] { $n } hour ago
       *[other] { $n } hours ago
    }
# Time since the lists were fetched, in days.
settings-blocking-ago-days =
    { $n ->
        [one] { $n } day ago
       *[other] { $n } days ago
    }
# Shown beside the Block adverts and bad sites switch while the person is asked for the password.
settings-blocking-waiting = Waiting for the password…
# Shown beside the switch after blocking is turned on.
settings-blocking-done-on = Blocking on
# Shown beside the switch after blocking is turned off.
settings-blocking-done-off = Blocking off
# Shown beside a control after a change to blocking was saved.
settings-blocking-saved = Saved
# Red words under the Add a site box when what was typed is not a site name.
settings-blocking-bad-site = Type a site's name, such as example.com.
# Headline of the page when blocking is off.
settings-blocking-top-off = Blocking is off. Websites use the network's own servers.
# Headline of the page while blocking is starting.
settings-blocking-top-starting = Blocking is starting.
# Headline of the page when blocking works and lookups go privately to the chosen server.
settings-blocking-top-private = Adverts and bad sites are blocked, and websites are looked up privately through { $provider }.
# Headline of the page when the private server cannot be reached on this network.
settings-blocking-top-fallback = Can't reach the private server on the network, so the network's own servers are used for now. Blocking still works.
# Headline of the page when lookups go to the network's own servers.
settings-blocking-top-network = Adverts and bad sites are blocked. Websites are looked up through the network's own servers, which can see each site visited.
# Headline of the page when lookups go through the VPN.
settings-blocking-top-vpn = Adverts and bad sites are blocked. Websites are looked up through the VPN's own servers.
# Headline of the page when blocking is on and the lookups are still being set up.
settings-blocking-top-on = Adverts and bad sites are blocked.
# Small word in the two tiles while blocking is starting.
settings-blocking-tile-starting = Starting
# Small word in the two tiles while blocking is off.
settings-blocking-tile-off = Off
# Line under the two tiles while blocking is starting.
settings-blocking-tile-starting-note = blocking is starting
# Line under the two tiles while blocking is off.
settings-blocking-tile-off-note = blocking is off
# Name of the tile that counts the lookups blocked today.
settings-blocking-tile-today = Blocked today
# Line under the count of lookups blocked today.
settings-blocking-tile-today-note = lookups blocked today
# Name of the tile about the lists of sites.
settings-blocking-tile-lists = Lists
# Number of the lists tile while the lists are being fetched.
settings-blocking-tile-fetching = Updating
# Number of the lists tile when no list has been fetched yet.
settings-blocking-tile-none = None
# Line under the lists tile when no list has been fetched yet.
settings-blocking-tile-lists-note = the lists of sites
# Line under the lists tile: how many sites are listed and how long ago they were fetched.
settings-blocking-tile-listed-note = sites listed, updated { $ago }
# Line in the Recently blocked card when nothing has been blocked.
settings-blocking-nothing = Nothing blocked
# Tip of the plus button on a blocked site, and beside the Add a site box: lets the site through.
settings-blocking-let-through = Always allow the site
# Heading of the card that lists recently blocked sites.
settings-blocking-recent = Recently blocked
# Shown on the Recently blocked card while blocking is off.
settings-blocking-recent-waits = Switch on blocking to see what it blocks.
# Placeholder of the box where a site name is typed.
settings-blocking-site-placeholder = example.com
# Heading of the line with the box for adding a site.
settings-blocking-add = Add a site
# Tip of the minus button on a site that is let through: blocks it again.
settings-blocking-block-again = Remove site
# Heading of the card that lists the sites that are let through.
settings-blocking-allowed = Always allowed
# Name of the page in the list of settings pages and its heading.
settings-blocking-title = Firewall and blocking
# Words the settings search looks for on this page (not shown).
settings-blocking-keywords = block adverts ads trackers malware scams dns private lookups quad9 mullvad cloudflare allow
# Text of the switch that turns blocking on or off.
settings-blocking-switch = Block adverts and bad sites
# Tip of the dropdown that picks where lookups go.
settings-blocking-where = Lookup server
# Heading of the line with the private server dropdown.
settings-blocking-private = Private server
# Name of the choice in Private server that uses the network's own servers.
settings-blocking-provider-network = Network

# Heading of the Firewall card, first on the Firewall and blocking page.
settings-firewall = Firewall


# Name of the firewall's on and off switch.
settings-firewall-switch = Firewall


# Small line under the switch while the firewall is off.
settings-firewall-off-sub = Other computers can reach programs that are listening for connections.

# Said beside the switch once the firewall is on.
settings-firewall-done-on = Firewall on

# Said beside the switch once the firewall is off.
settings-firewall-done-off = Firewall off

# Heading of the card that blocks adverts and bad sites, on the Firewall and blocking page.
settings-blocking-card = Blocking

# Small line under the firewall switch when it is on but its rules are not loaded.
settings-firewall-not-in-force = The firewall is on but isn't working, because its rules didn't load when the computer started. Switch it off and on again.
