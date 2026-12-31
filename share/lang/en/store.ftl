# Apps: the window, its side bar and the front pages (src/store/mod.rs, catalogue.rs, dropped.rs).

## The window and its side bar (src/store/mod.rs)

# Title of the Apps window, and the program's name.
store-title = Apps
# Typing box at the top of Apps, shown quietly while empty.
store-search-placeholder = Search apps
# Typing box at the top of Apps while GitHub is the place to look: GitHub is asked at Enter.
store-search-placeholder-github = Search GitHub, then Enter
# Typing box at the top of Apps while GitHub is one of several places to look: an example search, and that GitHub waits for Enter.
store-search-placeholder-more = Photo editor, Enter for GitHub
# Tooltip of the round button beside Apps' search box: searches, as Enter does.
store-search-button = Search
# A place the search can look in: Flatpaks (only offered while Flatpak is on the computer).
store-in-flatpak = Flatpak
# A place the search can look in: AppImageHub's AppImages.
store-in-appimage = AppImage
# A place the search can look in: projects on GitHub; Enter asks it.
store-in-github = GitHub
# A place the search can look in: the desktop apps Debian itself offers.
store-in-debian = Debian
# A place the search can look in: every place on offer at once.
store-in-all = All
# Side bar place: the front page of apps to try.
store-nav-discover = Discover
# Side bar place: the apps that are installed.
store-nav-installed = Installed
# Side bar place: updates, when none are waiting.
store-nav-updates = Updates
# Side bar place: updates, with how many are waiting.
store-nav-updates-waiting = Updates ({ $n })
# Side bar place: plugins.
store-nav-plugins = Plugins
# Side bar place and title: the AppImages AppImageHub lists.
store-nav-browse = Browse AppImages
# Side bar place: where software comes from.
store-nav-sources = Software sources
# Side bar place, title of the page and its way back: moving apps and settings to another computer.
store-move = Move apps
# Small heading over the side bar's first group.
store-group-apps = Apps
# Small heading over the pages from Settings that are about apps.
store-group-settings = App settings
# Small heading over the categories of apps.
store-group-categories = Categories
# Title of a page of search results; the words searched for are in the quotes.
store-grid-results = Results for “{ $text }”
# Title of the front page of apps, and of a page before the catalogue has come.
store-grid-discover = Discover
# Heading of the apps most people want, on the front page.
store-grid-popular = Popular
# Title of the page of apps from a source, before the catalogue has come.
store-grid-apps = Apps
# Red words under the search box when an app asked for is not in the catalogue.
store-not-in-catalogue = { $id } isn't in the Flathub catalogue.

## Categories of apps (src/store/catalogue.rs)

# Side bar category: music, film and sound.
store-cat-audio-video = Sound and video
# Side bar category: drawing and photographs.
store-cat-graphics = Graphics and photos
# Side bar category: documents and spreadsheets.
store-cat-office = Office
# Side bar category: browsers and chat.
store-cat-network = Internet
# Side bar category: programming tools.
store-cat-development = Development
# Side bar category: teaching and learning.
store-cat-education = Learning
# Side bar category: games.
store-cat-game = Games
# Side bar category: science.
store-cat-science = Science
# Side bar category: small everyday tools.
store-cat-utility = Utilities
# Side bar category: tools for the computer itself.
store-cat-system = System
# Red words when the list of apps could not be read.
store-catalogue-unreadable = Trindle couldn't read the catalogue: { $why }
# Reason the catalogue could not be read: its file is over the size limit.
store-catalogue-too-big = The catalogue is too big.
# Reason the catalogue could not be read: it lists more apps than the limit.
store-catalogue-too-many = The catalogue lists too many apps.
# Red words when Flathub's list of apps could not be fetched. { $why } is what Flatpak said.
store-catalogue-not-fetched = Trindle couldn't get the list of apps from Flathub. Check the internet connection. { $why }

## Dropping a file on the window (src/store/dropped.rs)

# Red words under the search box when nothing that was dropped on the window is a kind Apps takes.
store-dropped-only = Only .deb, .AppImage and .flatpakref files can be dropped on the window.

## Why an app was not updated (src/store/mod.rs)

# Red words under an app that Flatpak did not update; what Flatpak said follows.
store-not-updated-said = Flatpak didn't update it: { $why }
# Red words under an app that Flatpak did not update and gave no reason for.
store-not-updated-none = It wasn't updated. No reason was given.
