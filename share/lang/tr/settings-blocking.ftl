
# machine translated (Turkish), not yet reviewed by a person.

# Time since the lists were fetched, when it was under a minute ago.
settings-blocking-ago-now = az önce

# Time since the lists were fetched, in minutes.
settings-blocking-ago-minutes =
    { $n ->
        [one] { $n } dakika önce
       *[other] { $n } dakika önce
    }

# Time since the lists were fetched, in hours.
settings-blocking-ago-hours =
    { $n ->
        [one] { $n } saat önce
       *[other] { $n } saat önce
    }

# Time since the lists were fetched, in days.
settings-blocking-ago-days =
    { $n ->
        [one] { $n } gün önce
       *[other] { $n } gün önce
    }

# Shown beside the Block adverts and bad sites switch while the person is asked for the password.
settings-blocking-waiting = Parola bekleniyor…

# Shown beside the switch after blocking is turned on.
settings-blocking-done-on = Engelleme açık

# Shown beside the switch after blocking is turned off.
settings-blocking-done-off = Engelleme kapalı

# Shown beside a control after a change to blocking was saved.
settings-blocking-saved = Kaydedildi

# Red words under the Add a site box when what was typed is not a site name.
settings-blocking-bad-site = Bir sitenin adını yazın, örneğin example.com.

# Headline of the page when blocking is off.
settings-blocking-top-off = Engelleme kapalı. Web siteleri ağın kendi sunucularını kullanır.

# Headline of the page while blocking is starting.
settings-blocking-top-starting = Engelleme başlıyor.

# Headline of the page when blocking works and lookups go privately to the chosen server.
settings-blocking-top-private = Reklamlar ve kötü siteler engelleniyor; web sitelerinin adresleri { $provider } üzerinden özel olarak sorgulanıyor.

# Headline of the page when the private server cannot be reached on this network.
settings-blocking-top-fallback = Ağdaki özel sunucuya ulaşılamıyor, bu yüzden şimdilik ağın kendi sunucuları kullanılıyor. Engelleme yine de çalışıyor.

# Headline of the page when lookups go to the network's own servers.
settings-blocking-top-network = Reklamlar ve kötü siteler engelleniyor. Web siteleri ağın kendi sunucuları üzerinden sorgulanıyor; bu sunucular ziyaret edilen her siteyi görebilir.

# Headline of the page when lookups go through the VPN.
settings-blocking-top-vpn = Reklamlar ve kötü siteler engelleniyor. Web siteleri VPN'in kendi sunucuları üzerinden sorgulanıyor.

# Headline of the page when blocking is on and the lookups are still being set up.
settings-blocking-top-on = Reklamlar ve kötü siteler engelleniyor.

# Small word in the two tiles while blocking is starting.
settings-blocking-tile-starting = Başlıyor

# Small word in the two tiles while blocking is off.
settings-blocking-tile-off = Kapalı

# Line under the two tiles while blocking is starting.
settings-blocking-tile-starting-note = engelleme başlıyor

# Line under the two tiles while blocking is off.
settings-blocking-tile-off-note = engelleme kapalı

# Name of the tile that counts the lookups blocked today.
settings-blocking-tile-today = Bugün engellenen

# Line under the count of lookups blocked today.
settings-blocking-tile-today-note = bugün engellenen sorgu

# Name of the tile about the lists of sites.
settings-blocking-tile-lists = Listeler

# Number of the lists tile while the lists are being fetched.
settings-blocking-tile-fetching = Güncelleniyor

# Number of the lists tile when no list has been fetched yet.
settings-blocking-tile-none = Yok

# Line under the lists tile when no list has been fetched yet.
settings-blocking-tile-lists-note = site listeleri

# Line under the lists tile: how many sites are listed and how long ago they were fetched.
settings-blocking-tile-listed-note = site listede, { $ago } güncellendi

# Line in the Recently blocked card when nothing has been blocked.
settings-blocking-nothing = Hiçbir şey engellenmedi

# Tip of the plus button on a blocked site, and beside the Add a site box: lets the site through.
settings-blocking-let-through = Siteye her zaman izin ver

# Heading of the card that lists recently blocked sites.
settings-blocking-recent = Son engellenenler

# Shown on the Recently blocked card while blocking is off.
settings-blocking-recent-waits = Neleri engellediğini görmek için engellemeyi açın.

# Placeholder of the box where a site name is typed.
settings-blocking-site-placeholder = example.com

# Heading of the line with the box for adding a site.
settings-blocking-add = Site ekle

# Tip of the minus button on a site that is let through: blocks it again.
settings-blocking-block-again = Siteyi kaldır

# Heading of the card that lists the sites that are let through.
# SAFETY: needs a human review before it ships
settings-blocking-allowed = Her zaman izin verilenler

# Name of the page in the list of settings pages and its heading.
settings-blocking-title = Engelleme

# Words the settings search looks for on this page (not shown).
settings-blocking-keywords = engelle reklam reklamlar izleyici izleyiciler kötü amaçlı yazılım dolandırıcılık dns özel sorgular quad9 mullvad cloudflare izin ver

# Text of the switch that turns blocking on or off.
# SAFETY: needs a human review before it ships
settings-blocking-switch = Reklamları ve kötü siteleri engelle

# Tip of the dropdown that picks where lookups go.
settings-blocking-where = Sorgu sunucusu

# Heading of the line with the private server dropdown.
settings-blocking-private = Özel sunucu

# Name of the choice in Private server that uses the network's own servers.
settings-blocking-provider-network = Ağ

# Heading of the Firewall card, first on the Firewall and blocking page.
settings-firewall = Güvenlik duvarı

# Name of the firewall's on and off switch.
settings-firewall-switch = Güvenlik duvarı

# Small line under the switch while the firewall is off.
settings-firewall-off-sub = Diğer bilgisayarlar, kendilerini bekleyen programlara ulaşabilir.

# Said beside the switch once the firewall is on.
settings-firewall-done-on = Güvenlik duvarı açık

# Said beside the switch once the firewall is off.
settings-firewall-done-off = Güvenlik duvarı kapalı

# Heading of the card that blocks adverts and bad sites, on the Firewall and blocking page.
settings-blocking-card = Engelleme

# Small line under the firewall switch when it is on but its rules are not loaded.
settings-firewall-not-in-force = Güvenlik duvarı açık ama çalışmıyor, çünkü kuralları bilgisayar açılırken yüklenmedi. Kapatıp yeniden açın.
