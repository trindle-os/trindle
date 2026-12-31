# machine translated (Japanese), not yet reviewed by a person.

# Settings, Blocking page: adverts and bad sites kept out for the whole computer, and private name lookups.

## Blocking page (src/settings/panels/blocking.rs)

# Time since the lists were fetched, when it was under a minute ago.
settings-blocking-ago-now = たった今
# Time since the lists were fetched, in minutes.
settings-blocking-ago-minutes =
    { $n ->
       *[other] { $n } 分前
    }
# Time since the lists were fetched, in hours.
settings-blocking-ago-hours =
    { $n ->
       *[other] { $n } 時間前
    }
# Time since the lists were fetched, in days.
settings-blocking-ago-days =
    { $n ->
       *[other] { $n } 日前
    }
# Shown beside the Block adverts and bad sites switch while the person is asked for the password.
settings-blocking-waiting = パスワードを待っています…
# Shown beside the switch after blocking is turned on.
settings-blocking-done-on = ブロックをオンにしました
# Shown beside the switch after blocking is turned off.
settings-blocking-done-off = ブロックをオフにしました
# Shown beside a control after a change to blocking was saved.
settings-blocking-saved = 保存しました
# Red words under the Add a site box when what was typed is not a site name.
settings-blocking-bad-site = example.com のように、サイトの名前を入力してください。
# Headline of the page when blocking is off.
settings-blocking-top-off = ブロックはオフです。ウェブサイトはネットワーク側のサーバーで調べます。
# Headline of the page while blocking is starting.
settings-blocking-top-starting = ブロックを開始しています。
# Headline of the page when blocking works and lookups go privately to the chosen server.
settings-blocking-top-private = 広告と危険なサイトをブロックしています。ウェブサイトは { $provider } を通して非公開で調べます。
# Headline of the page when the private server cannot be reached on this network.
settings-blocking-top-fallback = ネットワーク上のプライベートサーバーに接続できないため、今はネットワーク側のサーバーを使っています。ブロックは引き続き働きます。
# Headline of the page when lookups go to the network's own servers.
settings-blocking-top-network = 広告と危険なサイトをブロックしています。ウェブサイトはネットワーク側のサーバーで調べるため、そのサーバーには見たサイトが分かります。
# Headline of the page when lookups go through the VPN.
settings-blocking-top-vpn = 広告と危険なサイトをブロックしています。ウェブサイトはVPN側のサーバーで調べます。
# Headline of the page when blocking is on and the lookups are still being set up.
settings-blocking-top-on = 広告と危険なサイトをブロックしています。
# Small word in the two tiles while blocking is starting.
settings-blocking-tile-starting = 開始中
# Small word in the two tiles while blocking is off.
settings-blocking-tile-off = オフ
# Line under the two tiles while blocking is starting.
settings-blocking-tile-starting-note = ブロックを開始しています
# Line under the two tiles while blocking is off.
settings-blocking-tile-off-note = ブロックはオフです
# Name of the tile that counts the lookups blocked today.
settings-blocking-tile-today = 今日のブロック
# Line under the count of lookups blocked today.
settings-blocking-tile-today-note = 今日ブロックした問い合わせ
# Name of the tile about the lists of sites.
settings-blocking-tile-lists = リスト
# Number of the lists tile while the lists are being fetched.
settings-blocking-tile-fetching = 更新中
# Number of the lists tile when no list has been fetched yet.
settings-blocking-tile-none = なし
# Line under the lists tile when no list has been fetched yet.
settings-blocking-tile-lists-note = サイトのリスト
# Line under the lists tile: how many sites are listed and how long ago they were fetched.
settings-blocking-tile-listed-note = 件のサイトを登録、{ $ago }に更新
# Line in the Recently blocked card when nothing has been blocked.
settings-blocking-nothing = ブロックしたものはありません
# Tip of the plus button on a blocked site, and beside the Add a site box: lets the site through.
settings-blocking-let-through = サイトを常に許可
# Heading of the card that lists recently blocked sites.
settings-blocking-recent = 最近ブロックしたもの
# Shown on the Recently blocked card while blocking is off.
settings-blocking-recent-waits = ブロックをオンにすると、ブロックしたものが見られます。
# Placeholder of the box where a site name is typed.
settings-blocking-site-placeholder = example.com
# Heading of the line with the box for adding a site.
settings-blocking-add = サイトを追加
# Tip of the minus button on a site that is let through: blocks it again.
settings-blocking-block-again = サイトを外す
# Heading of the card that lists the sites that are let through.
settings-blocking-allowed = 常に許可
# Name of the page in the list of settings pages and its heading.
settings-blocking-title = ファイアウォールとブロック
# Words the settings search looks for on this page (not shown).
settings-blocking-keywords = ブロック 広告 トラッカー マルウェア 詐欺 dns プライベート 問い合わせ quad9 mullvad cloudflare 許可 block adverts ads trackers malware scams dns private lookups quad9 mullvad cloudflare allow
# Text of the switch that turns blocking on or off.
settings-blocking-switch = 広告と危険なサイトをブロック
# Tip of the dropdown that picks where lookups go.
settings-blocking-where = 問い合わせ先サーバー
# Heading of the line with the private server dropdown.
settings-blocking-private = プライベートサーバー
# Name of the choice in Private server that uses the network's own servers.
settings-blocking-provider-network = ネットワーク

# Heading of the Firewall card, first on the Firewall and blocking page.
settings-firewall = ファイアウォール

# Name of the firewall's on and off switch.
settings-firewall-switch = ファイアウォール

# Small line under the switch while the firewall is off.
settings-firewall-off-sub = ほかのコンピューターが、接続を待つプログラムに届きます。

# Said beside the switch once the firewall is on.
settings-firewall-done-on = ファイアウォールをオンにしました

# Said beside the switch once the firewall is off.
settings-firewall-done-off = ファイアウォールをオフにしました

# Heading of the card that blocks adverts and bad sites, on the Firewall and blocking page.
settings-blocking-card = ブロック

# Small line under the firewall switch when it is on but its rules are not loaded.
settings-firewall-not-in-force = ファイアウォールはオンですが、コンピューターの起動時にルールが読み込まれなかったため、働いていません。いったんオフにして、もう一度オンにしてください。
