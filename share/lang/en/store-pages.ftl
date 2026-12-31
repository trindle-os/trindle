# Apps: the pages of apps, the installed list, sources and moving apps (src/store/pages/).

## Pages of apps (src/store/pages/)

# How many apps there are, as part of a line under a page title.
store-grid-apps-count =
    { $n ->
        [one] { $count } app
       *[other] { $count } apps
    }
# How many updates wait, as part of the line under the front page's title.
store-grid-updates-waiting =
    { $n ->
        [one] { $count } update is waiting
       *[other] { $count } updates are waiting
    }
# Line under the title of the front page; says how many apps there are and what waits.
store-grid-home-line = { $apps } to choose from on Flathub; { $more }.
# Line under the front page's title when it lists Flathub's apps and AppImageHub's; says how many there are and what waits.
store-grid-home-both = { $apps } to choose from on Flathub and AppImageHub; { $more }.
# Line under the front page's title when it lists only AppImageHub's apps.
store-grid-home-images = { $apps } to choose from on AppImageHub.
# Line under the front page's title when it lists Flathub's apps and Debian's own; says how many there are and what waits.
store-grid-home-flathub-debian = { $apps } to choose from on Flathub and in Debian; { $more }.
# Line under the front page's title when it lists AppImageHub's apps and Debian's own; says how many there are and what waits.
store-grid-home-images-debian = { $apps } to choose from on AppImageHub and in Debian; { $more }.
# Line under the front page's title when it lists Flathub's, AppImageHub's and Debian's apps; says how many there are and what waits.
store-grid-home-all = { $apps } to choose from on Flathub, AppImageHub and in Debian; { $more }.
# Line under the front page's title when it lists only Debian's own apps.
store-grid-home-debian = { $apps } to choose from in Debian.
# Line under the title when only Debian's apps are chosen and its list of them is not on this computer.
store-debian-no-list = Debian's list of apps isn't on the computer yet. It arrives with the next check for updates.
# Part of the front page's line when nothing is known to wait and looking for updates by itself is switched off in Settings.
store-grid-home-unchecked = checking for updates is off
# Part of the front page's line when nothing waits to be updated.
store-grid-home-uptodate = everything is up to date
# Line under the title of a search that found nothing.
store-grid-none-found = No apps match “{ $text }”
# One line at the foot of Apps' results when the search asks for ChatGPT, OpenAI or Codex.
store-chatgpt-returns = ChatGPT is unavailable until OpenAI signs its download.
# Line under the title of an empty page of apps.
store-grid-none-here = No apps in the list yet
# Under a page of apps: how many are shown of how many there are.
store-grid-showing = Showing { $shown } of { $apps }
# Link under a page of apps that shows more of them.
store-grid-show-more = Show { $next } more
# Under the title of the page that waits for Flathub's list of apps.
store-wait-fetching = Fetching the list of apps from Flathub. The first time takes a minute.
# Under the title of the waiting page when Flathub could not be reached though the computer is online.
store-wait-no-reach = Apps couldn't reach Flathub.
# Under the title of the waiting page when the computer is not connected.
store-wait-offline = Not connected to the internet. The list is fetched again once it is.
# Main button of the waiting page that tries again to fetch Flathub's list.
store-wait-try-again = Try again
# Name of the way back from an app's page that was opened from the results of a search.
store-back-results = Results
# Red words under the search box when no web browser opens a link.
store-no-browser = There's no web browser to open { $url }. Install one from Apps first.

## The Installed page (src/store/pages/)

# Said in the card or under the title while the lists are being read.
store-looking = Looking…
# Said under an app's row when it was taken off, and the word on its dial.
store-done-removed = Removed
# The word on an app's dial when installing or removing did not work.
store-done-not = Failed
# The word on an app's dial when it was installed.
store-done-installed = Installed
# Red words under an app when Flatpak gave no reason it would not work.
store-flatpak-refused = Flatpak failed.
# Tab of the Installed page that shows everything.
store-tab-all = All
# Tab of the Installed page that shows apps from Flatpak files.
store-tab-flatpak-files = Flatpak files
# Tab of the Installed page that shows AppImages.
store-tab-appimages = AppImages
# Tab of the Installed page that shows programs from .deb files.
store-tab-deb-files = Deb files
# Tab of the Installed page that shows plugins.
store-tab-plugins = Plugins
# Line under the title of the Installed page when nothing is installed.
store-installed-nothing = Nothing installed yet. Find apps in Discover.
# Line under the title of the Installed page when only plugins are installed.
store-installed-only-plugins =
    { $n ->
        [one] 1 plugin is installed
       *[other] { $n } plugins are installed
    }
# Start of the Installed page's line when programs are installed.
store-installed-programs =
    { $n ->
        [one] 1 program is installed
       *[other] { $n } programs are installed
    }
# Start of the Installed page's line when plugins are installed with other things.
store-installed-things = { $n } items are installed
# Installed line when every program is from Flathub.
store-installed-all-flathub =
    { $n ->
        [one] { $start }, from Flathub
       *[other] { $start }, all from Flathub
    }
# Installed line when every program is from a Flatpak file.
store-installed-all-files =
    { $n ->
        [one] { $start }, from a Flatpak file
       *[other] { $start }, all from Flatpak files
    }
# Installed line when every program is an AppImage.
store-installed-all-appimages =
    { $n ->
        [one] { $start }, an AppImage
       *[other] { $start }, all AppImages
    }
# Installed line when every program is from a .deb file.
store-installed-all-debs =
    { $n ->
        [one] { $start }, from a .deb file
       *[other] { $start }, all from .deb files
    }
# Installed line when programs come from several places; the places are listed after the comma.
store-installed-mixed-list = { $start }, { $parts }
# Installed line when plugins or .deb programs are among the apps; the kinds are listed after the colon.
store-installed-mixed-kinds = { $start }: { $parts }
# Part of the Installed line: how many apps are from Flathub.
store-installed-part-flathub = { $n } from Flathub
# Part of the Installed line: how many apps are from Flatpak files.
store-installed-part-files =
    { $n ->
        [one] 1 from a Flatpak file
       *[other] { $n } from Flatpak files
    }
# Part of the Installed line: how many AppImages there are.
store-installed-part-appimages =
    { $n ->
        [one] 1 AppImage
       *[other] { $n } AppImages
    }
# Part of the Installed line: how many apps there are.
store-installed-part-apps =
    { $n ->
        [one] 1 app
       *[other] { $n } apps
    }
# Part of the Installed line: how many programs are from .deb files.
store-installed-part-debs =
    { $n ->
        [one] 1 from a .deb file
       *[other] { $n } from .deb files
    }
# Part of the Installed line: how many plugins there are.
store-installed-part-plugins =
    { $n ->
        [one] 1 plugin
       *[other] { $n } plugins
    }
# The whole Installed line: what is installed, then how up to date it is.
store-installed-line = { $said }. { $state }
# End of the Installed line when the one thing installed is up to date.
store-installed-state-one = It is up to date.
# End of the Installed line when everything is up to date.
store-installed-state-all = All are up to date.
# End of the Installed line when some have updates waiting.
store-installed-state-waiting =
    { $n ->
        [one] 1 has an update waiting.
       *[other] { $n } have updates waiting.
    }
# Line under the Installed title when the list is narrowed by a search, for programs.
store-installed-match-programs = { $shown } of { $total } programs match “{ $find }”.
# The same when plugins are among the things.
store-installed-match-things = { $shown } of { $total } items match “{ $find }”.
# Line under the Installed title while updates go in elsewhere: who is updating, then when the buttons come back.
store-installed-other-busy = { $who } { $back }
# Button at the top of the Installed page that adds an AppImage.
store-installed-add-appimage = Add AppImage
# Placeholder of the typing box on the Installed page.
store-installed-search = Search installed
# Line under the Installed title when an AppImage could not be added.
store-installed-appimage-failed = The AppImage couldn't be added.
# In the card of the Installed page when the search matches nothing.
store-installed-no-match = Nothing installed matches “{ $find }”.
# On an installed thing's line: its version.
store-installed-version = version { $version }
# On an installed thing's line: its updates are held back.
store-installed-held = held back
# On an installed thing's line: its updates are held back and a newer one waits.
store-installed-held-waits = held back; { $waits }
# Tip and spoken name of the button while an app is updating.
store-installed-updating = Updating { $name }
# Tip and spoken name of the button that updates an app or plugin.
store-installed-update = Update { $name }
# Tip of the round button that shows an installed app's page.
store-installed-about = About
# Under an installed thing's row while it is being taken off.
store-installed-removing = Removing…

## Adding an AppImage or a Flatpak file (src/store/pages/)

# Red words in the Installed card when the session bus cannot be asked for a file.
store-add-no-bus = Trindle can't open the file chooser right now.
# Title of the window that asks which AppImage to add.
store-add-choose-title = Choose AppImage
# Name of the filter in the window that asks which AppImage to add.
store-add-filter = AppImages
# Red words in the Installed card when the file chooser could not be asked.
store-add-no-chooser = Trindle can't open the file chooser.
# Words in the Installed card while an AppImage is being added.
store-add-adding = Adding…
# Words under the search box when an AppImage let go on the window is already there.
store-add-already = { $name } is already installed. Find it in Installed.
# Words once an AppImage is in the ring.
store-add-in-ring = Added to the list.
# Red words under the search box when a dropped file is not a Flatpak reference this computer can use.
store-add-bad-ref = That isn't a Flatpak reference the computer can use.
# Red words under the search box when more files to install were asked for than may wait at once. $most is how many may wait.
store-too-many-installs = Only { $most } files can wait to be installed at once.
# Words under the search box once a Flatpak reference is installed.
store-add-installed-ref = Installed { $name }
# Red words when Flatpak gave no reason it would not install a reference.
store-add-ref-refused = Flatpak couldn't install it.
# Red words under the search box when a Flatpak reference could not be installed; the reason follows.
store-add-ref-failed = Trindle couldn't install { $name }. { $why }
# Words in the Installed card while an AppImage replaces another.
store-add-replacing = Replacing…
# Red words under the search box when an AppImage is built for Intel or AMD and this computer is not.
store-add-intel = Built for Intel or AMD computers, not this one.
# Red words under the search box when an AppImage is built for ARM and this computer is not.
store-add-arm = Built for ARM computers, not this one.
# Red words under the search box when an AppImage is built for 32-bit computers.
store-add-32bit = Built for 32-bit computers, not this one.
# Red words under the search box when an AppImage is built for some other kind of computer.
store-add-other-machine = Built for a different kind of computer.
# Red words under the search box when a file is no AppImage program.
store-add-not-appimage = Not an AppImage.
store-add-link = Links are not opened. Choose the AppImage itself.
store-add-unreadable = Can't read the file.
# Heading of the question when an AppImage has the name of one already there.
store-replace-head = { $name } is already there
# Small heading over the AppImage being brought.
store-replace-new = New one
# Small heading over the AppImage already there.
store-replace-old = Existing one
# Tip of the round button that keeps the AppImage already there.
store-replace-skip = Keep current version
# Button that replaces the AppImage already there with the new one.
store-replace-do = Replace
# Heading of the card that asks what to do with a Flatpak being removed.
store-flatpak-ask-head = Uninstall { $name }?
# Under that heading: how much saved data the app has.
store-flatpak-ask-size = Its saved data uses { $size }.
# Under that heading when the app has saved no data.
store-flatpak-ask-none = It has no saved data.
# Under that heading when the folder of the saved data cannot be read, so its size is not known.
store-flatpak-ask-uncounted = Its saved data couldn't be measured.
# Under that heading while the size of the saved data is being counted.
store-flatpak-ask-measuring = Measuring its saved data…
# Under the choices: the two that delete data cannot be undone.
store-flatpak-ask-undone = Deleted data can't be recovered.
# Button: remove the app and leave the data it saved.
store-flatpak-keep = Uninstall but keep data
# Button (red): remove the app and delete its saved data.
store-flatpak-wipe = Uninstall with data
# Button (red): delete only the saved data and keep the app.
store-flatpak-data-only = Delete data only
# Why Delete its data only is greyed.
store-flatpak-data-only-none = It has no saved data to delete.
# Tip of the round button that shuts the card with nothing done.
store-flatpak-cancel = Cancel
# Said under the card or the row once only the data has been deleted.
store-flatpak-data-gone = Saved data deleted
# Words while only the data is being deleted.
store-flatpak-data-going = Deleting its saved data…
# Red words under a button when a job ended and gave no reason.
store-job-no-reason = It didn't finish. No reason was given.
# Tip of the round i button beside a refusal that shows what is behind it.
store-show-behind = Show problem

## GitHub's search results (src/store/pages/)

# Note in the Search GitHub card when the computer has no internet.
store-gh-offline-note = Trindle couldn't search GitHub without an internet connection.
# Note in the Search GitHub card while GitHub is being asked.
store-gh-asking = Checking GitHub…
# Note in the Search GitHub card when GitHub knows nothing more.
store-gh-nothing-more = Nothing more on GitHub.
# Note in the Search GitHub card while the projects found are looked through.
store-gh-looking =
    { $n ->
        [one] Looking for AppImage and Flatpak files in { $n } project…
       *[other] Looking for AppImage and Flatpak files in { $n } projects…
    }
# Note in the Search GitHub card when no match has a file for this computer.
store-gh-none-fit = None of the matches on GitHub has an AppImage or Flatpak file for the computer.
# Heading of the card of matches from GitHub.
store-gh-on = On GitHub
# Heading of the card that holds the search box.
store-gh-search-card = Search GitHub
# Line under the title of GitHub's results when the computer has no internet.
store-gh-offline = GitHub can't be searched without an internet connection.

## A project on GitHub and the GitHub key (src/store/pages/)

# On a GitHub project's line: it has a Flatpak file and an AppImage.
store-gh-both-kinds = Flatpak and AppImage
# Tip of the round button that shows or hides a project's files.
store-gh-see-files = See files
# Button that installs a GitHub project or file.
store-gh-install = Install
# Link to a project's page on GitHub.
store-gh-open = Open on GitHub
# Under a file of a GitHub project: its kind, its size and its release.
store-gh-file-line = { $kind }, { $size }, release { $tag }
# Name of the GitHub key's button and of its box.
store-gh-key = GitHub key
# Name of the GitHub key's button when a key is stored.
store-gh-key-stored = A GitHub key is saved
# In the GitHub key's box: what the key is for.
store-gh-key-words = A key is not normally needed. Without one, GitHub allows 60 requests an hour from the computer. With one, it allows 5,000. The key is used to look at public files and nothing else, and gives Trindle no access to the GitHub account. It is stored in the keyring and sent only to GitHub.
# Red words under the GitHub key's box when the key could not be removed.
store-gh-key-not-removed = It wasn't removed: { $why }
# Red words under the GitHub key's box when the key could not be kept.
store-gh-key-not-kept = It wasn't saved: { $why }
# Placeholder of the GitHub key's box when a key is stored already.
store-gh-key-keep-empty = Leave empty to keep it
# Placeholder of the GitHub key's box.
store-gh-key-paste = Paste key
# Tip of the round button that removes the stored GitHub key.
store-gh-key-remove = Remove key
# Link in the GitHub key's box to the page where a key is made.
store-gh-key-make = Make key on GitHub
# Tip of the round button that keeps the GitHub key typed.
store-gh-key-keep = Save key
# Red words when a project's newest release has nothing for this computer.
store-gh-nothing-installs = Nothing in its newest release can be installed on the computer.

## The Move your apps page (src/store/pages/)

# Word on the file's dial and under a GitHub file when it was added.
store-added = Added
# Heading of the card that makes a backup.
store-bk-card = Back up
# Tip of the round button while the backup is being made.
store-bk-making-tip = Making the backup
# Main button that makes the backup.
store-bk-make = Make backup
# Tip of the round button that shows the backup in Folders.
store-bk-show = Open folder
# Name of the switch for the list of apps in a backup.
store-bk-apps = Apps
# Under the Apps switch: how many Flatpak apps are listed.
store-bk-apps-list =
    { $n ->
        [one] The list of 1 Flatpak app.
       *[other] The list of { $n } Flatpak apps.
    }
# Under the Apps switch: the list, then why the file stays small.
store-bk-apps-sub = { $list }
# Name of the switch for the apps' own data in a backup.
store-bk-data = Apps' own data
# Name of the switch for AppImages in a backup.
store-bk-appimages = AppImages
# Name of the switch for Trindle's settings in a backup.
store-bk-settings = Trindle settings
# Under a switch: what it holds, then how big it is now.
store-bk-now = { $sub } Now { $size }.
# Name of the row that says where the backup goes.
store-bk-where = Backup location
# Under that row: the folder and the file's name.
store-bk-where-sub = The home folder, as { $name }
# Heading of the card that puts a backup back.
store-bk-back-card = Restore backup
# Tip of the round button, and name of the row, that choose a backup file.
store-bk-choose = Choose backup file
# Note in the card that puts a backup back.
store-bk-back-note = Restoring installs the apps and restores their data and settings. Documents and pictures aren't in the backup, so copy those over separately.
# Said while a backup is being made.
store-bk-making = Backing up. It may take a few minutes.
# Said when a backup is made: the file and its size.
store-bk-made = The backup is { $path } ({ $size }). Copy it to a USB stick or cloud storage to use it on another computer.
# Red words when no connection to the file chooser exists.
store-bk-no-bus = No backup was chosen, because Trindle can't connect to the file chooser.
# Title of the window that asks which backup to use.
store-bk-choose-title = Choose backup
# Name of the filter in the window that asks which backup to use.
store-bk-filter = Trindle and Flat backups
# Red words when the file chooser gave no answer.
store-bk-no-answer = No backup was chosen, because the file chooser didn't respond.
# Said while a backup file is read.
store-bk-reading = Reading the backup…
# Said when a backup was put back, after what was done; the first part is given.
store-bk-logout-after = { $last } Log out and back in to see every setting.
# Said once a Flat backup is read: how many apps and how many have settings.
store-bk-found =
    { $apps ->
        [one] Found 1 app, { $with } with settings. Starting…
       *[other] Found { $apps } apps, { $with } with settings. Starting…
    }

## The Software sources page (src/store/pages/)

# Line under the title of the Software sources page: how many makers' sources are added.
store-src-line =
    { $n ->
        [0] No software sources added yet.
        [one] 1 software source added, kept up to date with Debian's updates.
       *[other] { $n } software sources added, kept up to date with Debian's updates.
    }
# Under a maker's source that is added and installed.
store-src-added = { $what } is added and kept updated.
# Under a maker's source that is added but whose program is not installed.
store-src-no-program = { $what }. The source is added, but the program is not installed.
# Under a maker's source whose program is installed another way.
store-src-other-way = { $what }. Installed another way.
# Tip of the round button that removes a maker's source and its program.
store-src-remove-both = Remove with source
# Link to a maker's page, naming the program.
store-src-open = Open { $name }
# Tip of the round button that signs in to Tailscale.
store-src-tailscale-sign-in = Log in to Tailscale
# Tip of the round button that adds a maker's source, naming the program.
store-src-add = Add { $name }
# Heading of the card of makers' sources that can be added.
store-src-ready = Ready to add
# Name of the field for the address of a source.
store-src-address = Address
# Name of the field for the suite of a source.
store-src-suite = Suite
# Name of the field for the components of a source.
store-src-components = Components
# Name of the field for a source's signing key.
store-src-key = Signing key
# Name of the field for the program to install from a source.
store-src-program = Program to install
# Placeholder of the program field.
store-src-program-hint = Optional
# Tip of the round button that adds the source typed.
store-src-add-this = Add source
# Heading of the card that adds another source.
store-src-another = Add another source
# Note in that card.
store-src-another-note = A source can install updates for the whole computer, so only add trusted makers. Each one asks for an administrator's password.
# Tip of the round button that removes a source that is already on the computer.
store-src-remove-this = Remove source
# Heading of the card of sources already on the computer.
store-src-already = Already on the computer
# Red words when the addresses of a new source are not secure.
store-src-bad-address = Both addresses must start with https://
# Red words when the suite or components are not plain words.
store-src-bad-words = The suite and components must be plain words.
# Red words when the program is not a package name.
store-src-bad-package = That isn't a package name.
# Word on a source's dial while its job starts.
store-src-starting = Starting
# Said under Tailscale's row while its sign-in page is opened.
store-src-opening = Opening Tailscale's login page…
# Said under Tailscale's row when it is connected.
store-src-connected = Connected

# Said under the backup row when its apps come from an http address on the local network: the link is not encrypted, and the restore goes on.
store-bk-http-line = The link to the apps isn't encrypted.
# Title of the card shown before a restore from an http address over the internet.
store-bk-http-title = Not encrypted
# Words of that card.
store-bk-http-card = The connection isn't encrypted. Someone could see what is sent along the way, or swap the backup for a different one.
# Label of the tick box on that card; the restore button works only once it is on.
store-bk-http-tick = Accept risk
# Button on that card that restores the backup.
store-bk-http-go = Restore
# Button on that card that gives the restore up.
store-bk-http-cancel = Cancel
# Said before every Add of an AppImage from AppImageHub, in plain ink: what is and is not checked, and how Trindle boxes it.
store-hub-warning = AppImageHub only lists projects. Nobody reviews or scans them, and they don't have to be signed. Trindle runs each AppImage in a box with its own private home folder. At first it can use the internet, sound and the Documents, Downloads, Pictures, Music, Videos and Desktop folders. Any of them can be switched off in Permissions.
# Said once where AppImages are listed: the line saying where each comes from is not checked.
store-from-hint = Where an AppImage says it comes from is only a guide. Trindle doesn't check it.
# Where an AppImage comes from: a project on GitHub, by its owner and name.
store-from-github = On GitHub: { $repo }
# The same, with how many stars the project has.
store-from-github-stars =
    { $n ->
        [one] On GitHub: { $repo }, { $stars } star
       *[other] On GitHub: { $repo }, { $stars } stars
    }
# Where an AppImage comes from: a website, by its name.
store-from-site = Not on GitHub. It comes from { $site }
# Where an AppImage comes from, for one added by hand.
store-from-unknown = Source not known
# Round button that opens the website an AppImage is fetched from.
store-from-site-open = Open website
# When an app was last updated.
store-age-updated = Last updated { $date }
# The same, said in red, when that is more than six months ago.
store-age-updated-old = Last updated { $date }. It hasn't been updated for more than six months, so it may have security problems that aren't fixed.
# When the source does not say when an app was last updated.
store-age-updated-unknown = Last updated: not known
# When an app's project was made.
store-age-created = Created { $date }
# When the source does not say when an app's project was made.
store-age-created-unknown = Created: not known
# A date the source does not give, on a line of Facts.
store-age-not-known = Not known
# Title of the Browse AppImages page's first card, with the plain warning.
store-browse-about = Before adding
# Title of the card that lists the AppImages.
store-browse-list = AppImages
# The same while AppImageHub's list is being fetched.
store-browse-fetching = Fetching AppImageHub's list…
# The same when the list could not be fetched.
store-browse-failed = Trindle couldn't get AppImageHub's list.
# The same with no internet and no copy kept.
store-browse-offline = AppImageHub's list can't be fetched without an internet connection.
# In the list when the kind chosen has none.
store-browse-none = No AppImages listed
# Under the rows: how many are shown of how many.
store-browse-showing = Showing { $shown } of { $n }
# Round button that fetches an AppImage and adds it to Trindle's apps.
store-browse-add = Add to apps
# Round button that asks GitHub for a project's dates, stars and files.
store-browse-details = Details and files
# Selector by the title of Discover, a kind and results: every kind of app together.
store-show-all = All
# The same: only Flatpaks.
store-show-flatpaks = Flatpaks
# The same: only AppImages.
store-show-appimages = AppImages
# The same: only Debian's own apps.
store-show-debian = Debian
# Line under the name of an AppImage on a tile, with what it does.
store-appimage-line = AppImage: { $summary }
# The same when the list says nothing of what it does.
store-appimage-line-bare = AppImage
# Line under the name of one of Debian's own apps on a tile, with what it does.
store-debian-line = Debian: { $summary }
# Line under the name of a Flatpak on a tile of results, with what it does.
store-flatpak-line = Flatpak: { $summary }
# Said under results when one place searched did not answer, so the others' results still show.
store-source-failed = { $source } didn't respond
# Said in place of "No apps match" while a list of a search of several places is still being fetched.
store-source-fetching = Fetching results
# Tip of the round button that installs one of Debian's apps in a box of its own, with no password.
store-debian-install = Install { $name }
# Tip of the round button that takes one of Debian's apps out of its box, with everything it saved.
store-debian-remove = Uninstall { $name }
# Tip of the round button that takes off the computer one of Debian's apps that an older Trindle installed for everyone, after the administrator's password.
store-debian-remove-all = Uninstall { $name } for everyone
# Red words under the search box when the app asked for is not in Debian's list of apps on this computer.
store-debian-not-listed = That app isn't in Debian's list of apps.
# Red words when Debian's lists have not been fetched to this computer, so no app can be installed from them.
store-debian-no-lists = Debian's list of apps isn't on this computer yet. Check for updates, then try again.
# Red words when the computer could not reach Debian's servers to download an app.
store-debian-offline = Debian's servers couldn't be reached. Check the internet connection, then try again.
# Red words when apt's download of an app did not give a file. { $name } is the app's name.
store-debian-not-fetched = Couldn't download { $name } from Debian. Try again in a few minutes.
# Under an app whose download is over 1 GB: pressing Install once more fetches it. { $name } is the app's name and { $size } how big the download is, such as 1.4 GB.
store-debian-large = { $name } is a large download: { $size }. Install again to download it.
# Red words when the file that came for an app was not the size Debian's lists give. { $name } is the app's name.
store-debian-cut-short = The download of { $name } stopped part of the way. Try again.
# Red words when the file that came for an app was not that app's package. { $name } is the app's name.
store-debian-wrong-file = The downloaded file for { $name } didn't match the expected one, so nothing was installed.
# Red words when the disk has no room for an app and what it needs. { $name } is the app's name.
store-debian-disk-full = There isn't enough disk space for { $name }. Free up some space, then try again.
# Head of the card shown before any AppImage is installed.
store-appimage-warn-head = AppImages are not checked. Nobody reviews or scans them.
# Under it: how Trindle boxes an AppImage.
store-appimage-warn-box = Trindle runs each AppImage in a box with its own private home folder. At first it can use the internet, sound and the Documents, Downloads, Pictures, Music, Videos and Desktop folders. Any of them can be switched off in Permissions.
# Label of the small tick in that card's corner; once it is set the card never comes again.
store-appimage-warn-hide = Don't show again
# Button on that card that goes on with the install.
store-appimage-warn-ok = Continue
# Button on that card that gives the install up.
store-appimage-warn-cancel = Cancel

# Printed by the command line after a backup. { $size } is how big the file is.
store-cli-backed-up = backed up ({ $size })

# Printed by the command line after Trindle's own settings were put back.
store-cli-settings-back = Trindle's settings were restored

## The Flatpak switch on the Software sources page (src/store/pages/flatpak_switch.rs)

# The row's name, its switch's name, and the ring's tooltip while it works.
store-flatpak-name = Flatpak
# Tooltip of the button, pressed twice, that removes Flatpak completely.
store-flatpak-remove = Uninstall Flatpak
# Red words under the row after the switch is pressed while Flatpak is on: what removing it deletes.
store-flatpak-warning = Deletes Flatpak, every app installed with it, and the data of those apps, for every account. It cannot be undone.
# Red words under the row when the switch is pressed to turn Flatpak on with no internet connection.
store-flatpak-offline = No internet connection. Flatpak is installed from the internet.

# Red words under the Flatpak row when the switch is pressed to turn it off while a Flatpak app is open.
store-flatpak-apps-open = Flatpak apps are open. Close them first.
