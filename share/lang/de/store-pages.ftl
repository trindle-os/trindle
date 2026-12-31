
# machine translated (German), not yet reviewed by a person.

# How many apps there are, as part of a line under a page title.
store-grid-apps-count =
    { $n ->
        [one] { $count } App
       *[other] { $count } Apps
    }

# How many updates wait, as part of the line under the front page's title.
store-grid-updates-waiting =
    { $n ->
        [one] { $count } Update wartet
       *[other] { $count } Updates warten
    }

# Line under the title of the front page; says how many apps there are and what waits.
store-grid-home-line = { $apps } zur Auswahl auf Flathub; { $more }.

# Part of the front page's line when nothing waits to be updated.
store-grid-home-uptodate = alles ist auf dem neuesten Stand


# Line under the title of a search that found nothing.
store-grid-none-found = Keine Apps passen zu „{ $text }“

# Line under the title of an empty page of apps.
store-grid-none-here = Noch keine Apps in der Liste

# Under a page of apps: how many are shown of how many there are.
store-grid-showing = { $shown } von { $apps } angezeigt

# Link under a page of apps that shows more of them.
store-grid-show-more = { $next } weitere anzeigen

# Under the title of the page that waits for Flathub's list of apps.
store-wait-fetching = Die App-Liste wird von Flathub abgerufen. Beim ersten Mal dauert das eine Minute.

# Under the title of the waiting page when Flathub could not be reached though the computer is online.
store-wait-no-reach = Apps konnte Flathub nicht erreichen.

# Under the title of the waiting page when the computer is not connected.
store-wait-offline = Nicht mit dem Internet verbunden. Die Liste wird erneut geladen, sobald eine Verbindung besteht.

# Main button of the waiting page that tries again to fetch Flathub's list.
store-wait-try-again = Erneut versuchen

# Name of the way back from an app's page that was opened from the results of a search.
store-back-results = Ergebnisse

# Red words under the search box when no web browser opens a link.
store-no-browser = Es gibt keinen Webbrowser, der { $url } öffnen könnte. Installiere zuerst einen über Apps.

# Said in the card or under the title while the lists are being read.
store-looking = Es wird nachgesehen…

# Said under an app's row when it was taken off, and the word on its dial.
store-done-removed = Entfernt

# The word on an app's dial when installing or removing did not work.
store-done-not = Fehlgeschlagen

# The word on an app's dial when it was installed.
store-done-installed = Installiert

# Red words under an app when Flatpak gave no reason it would not work.
store-flatpak-refused = Flatpak ist fehlgeschlagen.

# Tab of the Installed page that shows everything.
store-tab-all = Alle

# Tab of the Installed page that shows apps from Flatpak files.
store-tab-flatpak-files = Flatpak-Dateien

# Tab of the Installed page that shows AppImages.
store-tab-appimages = AppImages

# Tab of the Installed page that shows programs from .deb files.
store-tab-deb-files = Deb-Dateien

# Tab of the Installed page that shows plugins.
store-tab-plugins = Plugins

# Line under the title of the Installed page when nothing is installed.
store-installed-nothing = Noch nichts installiert. Apps unter Entdecken finden.

# Line under the title of the Installed page when only plugins are installed.
store-installed-only-plugins =
    { $n ->
        [one] 1 Plugin ist installiert
       *[other] { $n } Plugins sind installiert
    }

# Start of the Installed page's line when programs are installed.
store-installed-programs =
    { $n ->
        [one] 1 Programm ist installiert
       *[other] { $n } Programme sind installiert
    }

# Start of the Installed page's line when plugins are installed with other things.
store-installed-things = { $n } Dinge sind installiert

# Installed line when every program is from Flathub.
store-installed-all-flathub =
    { $n ->
        [one] { $start }, von Flathub
       *[other] { $start }, alle von Flathub
    }

# Installed line when every program is from a Flatpak file.
store-installed-all-files =
    { $n ->
        [one] { $start }, aus einer Flatpak-Datei
       *[other] { $start }, alle aus Flatpak-Dateien
    }

# Installed line when every program is an AppImage.
store-installed-all-appimages =
    { $n ->
        [one] { $start }, ein AppImage
       *[other] { $start }, alle AppImages
    }

# Installed line when every program is from a .deb file.
store-installed-all-debs =
    { $n ->
        [one] { $start }, aus einer .deb-Datei
       *[other] { $start }, alle aus .deb-Dateien
    }

# Installed line when programs come from several places; the places are listed after the comma.
store-installed-mixed-list = { $start }, { $parts }

# Installed line when plugins or .deb programs are among the apps; the kinds are listed after the colon.
store-installed-mixed-kinds = { $start }: { $parts }

# Part of the Installed line: how many apps are from Flathub.
store-installed-part-flathub = { $n } von Flathub

# Part of the Installed line: how many apps are from Flatpak files.
store-installed-part-files =
    { $n ->
        [one] 1 aus einer Flatpak-Datei
       *[other] { $n } aus Flatpak-Dateien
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
        [one] 1 App
       *[other] { $n } Apps
    }

# Part of the Installed line: how many programs are from .deb files.
store-installed-part-debs =
    { $n ->
        [one] 1 aus einer .deb-Datei
       *[other] { $n } aus .deb-Dateien
    }

# Part of the Installed line: how many plugins there are.
store-installed-part-plugins =
    { $n ->
        [one] 1 Plugin
       *[other] { $n } Plugins
    }

# The whole Installed line: what is installed, then how up to date it is.
store-installed-line = { $said }. { $state }

# End of the Installed line when the one thing installed is up to date.
store-installed-state-one = Es ist auf dem neuesten Stand.

# End of the Installed line when everything is up to date.
store-installed-state-all = Alle sind auf dem neuesten Stand.

# End of the Installed line when some have updates waiting.
store-installed-state-waiting =
    { $n ->
        [one] 1 hat ein wartendes Update.
       *[other] { $n } haben wartende Updates.
    }

# Line under the Installed title when the list is narrowed by a search, for programs.
store-installed-match-programs = { $shown } von { $total } Programmen passen zu „{ $find }“.

# The same when plugins are among the things.
store-installed-match-things = { $shown } von { $total } Dingen passen zu „{ $find }“.

# Line under the Installed title while updates go in elsewhere: who is updating, then when the buttons come back.
store-installed-other-busy = { $who } { $back }

# Button at the top of the Installed page that adds an AppImage.
store-installed-add-appimage = AppImage hinzufügen

# Placeholder of the typing box on the Installed page.
store-installed-search = Installiertes durchsuchen

# Line under the Installed title when an AppImage could not be added.
store-installed-appimage-failed = Das AppImage konnte nicht hinzugefügt werden.

# In the card of the Installed page when the search matches nothing.
store-installed-no-match = Nichts Installiertes passt zu „{ $find }“.

# On an installed thing's line: its version.
store-installed-version = Version { $version }

# On an installed thing's line: its updates are held back.
store-installed-held = zurückgehalten

# On an installed thing's line: its updates are held back and a newer one waits.
store-installed-held-waits = zurückgehalten; { $waits }

# Tip and spoken name of the button while an app is updating.
store-installed-updating = { $name } wird aktualisiert

# Tip and spoken name of the button that updates an app or plugin.
store-installed-update = { $name } aktualisieren

# Tip of the round button that shows an installed app's page.
store-installed-about = Info

# Under an installed thing's row while it is being taken off.
# SAFETY: needs a human review before it ships
store-installed-removing = Wird entfernt …

# Red words in the Installed card when the session bus cannot be asked for a file.
store-add-no-bus = Trindle kann die Dateiauswahl gerade nicht öffnen.

# Title of the window that asks which AppImage to add.
store-add-choose-title = AppImage wählen

# Name of the filter in the window that asks which AppImage to add.
store-add-filter = AppImages

# Red words in the Installed card when the file chooser could not be asked.
store-add-no-chooser = Trindle kann die Dateiauswahl nicht öffnen.

# Words in the Installed card while an AppImage is being added.
store-add-adding = Wird hinzugefügt …

# Words under the search box when an AppImage let go on the window is already there.
store-add-already = { $name } ist schon installiert. Unter Installiert zu finden.

# Words once an AppImage is in the ring.
store-add-in-ring = Zur Liste hinzugefügt.

# Red words under the search box when a dropped file is not a Flatpak reference this computer can use.
store-add-bad-ref = Das ist keine Flatpak-Referenz, die der Computer verwenden kann.

# Words under the search box once a Flatpak reference is installed.
store-add-installed-ref = { $name } installiert

# Red words when Flatpak gave no reason it would not install a reference.
store-add-ref-refused = Flatpak konnte es nicht installieren.

# Red words under the search box when a Flatpak reference could not be installed; the reason follows.
store-add-ref-failed = Trindle konnte { $name } nicht installieren. { $why }

# Words in the Installed card while an AppImage replaces another.
store-add-replacing = Wird ersetzt …
# Red words under the search box when an AppImage is built for Intel or AMD and this computer is not.
store-add-intel = Für Intel- oder AMD-Computer gebaut, nicht für diesen.
# Red words under the search box when an AppImage is built for ARM and this computer is not.
store-add-arm = Für ARM-Computer gebaut, nicht für diesen.
# Red words under the search box when an AppImage is built for 32-bit computers.
store-add-32bit = Für 32-Bit-Computer gebaut, nicht für diesen.
# Red words under the search box when an AppImage is built for some other kind of computer.
store-add-other-machine = Für eine andere Art von Computer gebaut.
# Red words under the search box when a file is no AppImage program.
store-add-not-appimage = Kein AppImage.
store-add-link = Verknüpfungen werden nicht geöffnet. Die AppImage-Datei selbst wählen.
store-add-unreadable = Die Datei kann nicht gelesen werden.

# Heading of the question when an AppImage has the name of one already there.
store-replace-head = { $name } ist schon da

# Small heading over the AppImage being brought.
store-replace-new = Neue Version

# Small heading over the AppImage already there.
store-replace-old = Vorhandene Version

# Tip of the round button that keeps the AppImage already there.
store-replace-skip = Alte behalten

# Button that replaces the AppImage already there with the new one.
# SAFETY: needs a human review before it ships
store-replace-do = Ersetzen

# Heading of the card that asks what to do with a Flatpak being removed.
# SAFETY: needs a human review before it ships
store-flatpak-ask-head = { $name } deinstallieren?

# Under that heading: how much saved data the app has.
store-flatpak-ask-size = Ihre gespeicherten Daten belegen { $size }.

# Under that heading when the app has saved no data.
store-flatpak-ask-none = Sie hat keine gespeicherten Daten.

# Under that heading while the size of the saved data is being counted.
store-flatpak-ask-measuring = Ihre gespeicherten Daten werden gemessen …

# Under the choices: the two that delete data cannot be undone.
# SAFETY: needs a human review before it ships
store-flatpak-ask-undone = Gelöschte Daten lassen sich nicht wiederherstellen.

# Button: remove the app and leave the data it saved.
# SAFETY: needs a human review before it ships
store-flatpak-keep = Deinstallieren, Daten behalten

# Button (red): remove the app and delete its saved data.
store-flatpak-wipe = Mit Daten deinstallieren

# Button (red): delete only the saved data and keep the app.
store-flatpak-data-only = Nur Daten löschen

# Why Delete its data only is greyed.
store-flatpak-data-only-none = Es gibt keine gespeicherten Daten zum Löschen.

# Tip of the round button that shuts the card with nothing done.
# SAFETY: needs a human review before it ships
store-flatpak-cancel = Abbrechen

# Said under the card or the row once only the data has been deleted.
store-flatpak-data-gone = Gespeicherte Daten gelöscht

# Words while only the data is being deleted.
# SAFETY: needs a human review before it ships
store-flatpak-data-going = Gespeicherte Daten werden gelöscht …

# Red words under a button when a job ended and gave no reason.
store-job-no-reason = Es wurde nicht fertig. Es wurde kein Grund genannt.

# Tip of the round i button beside a refusal that shows what is behind it.
store-show-behind = Problem anzeigen

# Note in the Search GitHub card when the computer has no internet.
store-gh-offline-note = Ohne Internetverbindung konnte Trindle GitHub nicht durchsuchen.

# Note in the Search GitHub card while GitHub is being asked.
store-gh-asking = GitHub wird geprüft …

# Note in the Search GitHub card when GitHub knows nothing more.
store-gh-nothing-more = Auf GitHub gibt es nichts weiter.

# Note in the Search GitHub card while the projects found are looked through.
store-gh-looking =
    { $n ->
        [one] In { $n } Projekt wird nach AppImage- und Flatpak-Dateien gesucht …
       *[other] In { $n } Projekten wird nach AppImage- und Flatpak-Dateien gesucht …
    }

# Note in the Search GitHub card when no match has a file for this computer.
store-gh-none-fit = Keiner der Treffer auf GitHub hat eine AppImage- oder Flatpak-Datei für den Computer.

# Heading of the card of matches from GitHub.
store-gh-on = Auf GitHub

# Heading of the card that holds the search box.
store-gh-search-card = GitHub durchsuchen


# Line under the title of GitHub's results when the computer has no internet.
store-gh-offline = Ohne Internetverbindung kann GitHub nicht durchsucht werden.

# On a GitHub project's line: it has a Flatpak file and an AppImage.
store-gh-both-kinds = Flatpak und AppImage

# Tip of the round button that shows or hides a project's files.
store-gh-see-files = Dateien ansehen

# Button that installs a GitHub project or file.
# SAFETY: needs a human review before it ships
store-gh-install = Installieren

# Link to a project's page on GitHub.
store-gh-open = Auf GitHub öffnen

# Under a file of a GitHub project: its kind, its size and its release.
store-gh-file-line = { $kind }, { $size }, Version { $tag }

# Name of the GitHub key's button and of its box.
# SAFETY: needs a human review before it ships
store-gh-key = GitHub-Schlüssel

# Name of the GitHub key's button when a key is stored.
# SAFETY: needs a human review before it ships
store-gh-key-stored = Ein GitHub-Schlüssel ist gespeichert

# In the GitHub key's box: what the key is for.
store-gh-key-words = Ein Schlüssel wird fast sicher nicht gebraucht. Ohne Schlüssel erlaubt GitHub 60 Anfragen pro Stunde von dem Computer, mit einem 5.000. Der Schlüssel dient nur dazu, öffentliche Dateien anzusehen, und gibt Trindle keinen Zugang zum GitHub-Konto. Er wird im Schlüsselbund gespeichert und nur an GitHub gesendet.

# Red words under the GitHub key's box when the key could not be removed.
store-gh-key-not-removed = Er wurde nicht entfernt: { $why }

# Red words under the GitHub key's box when the key could not be kept.
store-gh-key-not-kept = Er wurde nicht gespeichert: { $why }

# Placeholder of the GitHub key's box when a key is stored already.
store-gh-key-keep-empty = Leer lassen, um ihn zu behalten

# Placeholder of the GitHub key's box.
store-gh-key-paste = Schlüssel einfügen

# Tip of the round button that removes the stored GitHub key.
store-gh-key-remove = Schlüssel entfernen

# Link in the GitHub key's box to the page where a key is made.
store-gh-key-make = Schlüssel auf GitHub erstellen

# Tip of the round button that keeps the GitHub key typed.
store-gh-key-keep = Schlüssel speichern

# Red words when a project's newest release has nothing for this computer.
store-gh-nothing-installs = Nichts in der neuesten Version lässt sich auf dem Computer installieren.

# Word on the file's dial and under a GitHub file when it was added.
store-added = Hinzugefügt

# Heading of the card that makes a backup.
store-bk-card = Sichern

# Tip of the round button while the backup is being made.
store-bk-making-tip = Die Sicherung wird erstellt

# Main button that makes the backup.
store-bk-make = Sicherung erstellen

# Tip of the round button that shows the backup in Folders.
store-bk-show = Ordner öffnen

# Name of the switch for the list of apps in a backup.
store-bk-apps = Apps

# Under the Apps switch: how many Flatpak apps are listed.
store-bk-apps-list =
    { $n ->
        [one] Die Liste von 1 Flatpak-App.
       *[other] Die Liste von { $n } Flatpak-Apps.
    }

# Under the Apps switch: the list, then why the file stays small.
store-bk-apps-sub = { $list }

# Name of the switch for the apps' own data in a backup.
store-bk-data = Eigene Daten der Apps

# Name of the switch for AppImages in a backup.
store-bk-appimages = AppImages

# Name of the switch for Trindle's settings in a backup.
store-bk-settings = Trindle-Einstellungen

# Under a switch: what it holds, then how big it is now.
store-bk-now = { $sub } Jetzt { $size }.

# Name of the row that says where the backup goes.
store-bk-where = Speicherort der Sicherung

# Under that row: the folder and the file's name.
store-bk-where-sub = Der Home-Ordner, als { $name }

# Heading of the card that puts a backup back.
store-bk-back-card = Sicherung zurückspielen

# Tip of the round button, and name of the row, that choose a backup file.
store-bk-choose = Sicherungsdatei wählen

# Note in the card that puts a backup back.
store-bk-back-note = Beim Zurückspielen werden die Apps installiert und ihre Daten und Einstellungen wiederhergestellt. Dokumente und Bilder sind nicht in der Sicherung, daher diese separat hinüberkopieren.

# Said while a backup is being made.
store-bk-making = Sicherung läuft. Das kann einige Minuten dauern.

# Said when a backup is made: the file and its size.
store-bk-made = Die Sicherung ist { $path } ({ $size }). Auf einen USB-Stick oder in einen Cloud-Speicher kopieren, um sie mitzunehmen.

# Red words when no connection to the file chooser exists.
store-bk-no-bus = Es wurde keine Sicherung gewählt, weil Trindle keine Verbindung zur Dateiauswahl herstellen kann.

# Title of the window that asks which backup to use.
store-bk-choose-title = Sicherung wählen

# Name of the filter in the window that asks which backup to use.
store-bk-filter = Trindle- und Flat-Sicherungen

# Red words when the file chooser gave no answer.
store-bk-no-answer = Es wurde keine Sicherung gewählt, weil die Dateiauswahl nicht geantwortet hat.

# Said while a backup file is read.
store-bk-reading = Die Sicherung wird gelesen …

# Said when a backup was put back, after what was done; the first part is given.
store-bk-logout-after = { $last } Melde dich ab und wieder an, um alle Einstellungen zu sehen.

# Said once a Flat backup is read: how many apps and how many have settings.
store-bk-found =
    { $apps ->
        [one] 1 App gefunden, { $with } mit Einstellungen. Start läuft …
       *[other] { $apps } Apps gefunden, { $with } mit Einstellungen. Start läuft …
    }

# Line under the title of the Software sources page: how many makers' sources are added.
store-src-line =
    { $n ->
        [0] Noch keine Softwarequellen hinzugefügt.
        [one] 1 Softwarequelle hinzugefügt, mit den Updates von Debian aktuell gehalten.
       *[other] { $n } Softwarequellen hinzugefügt, mit den Updates von Debian aktuell gehalten.
    }

# Under a maker's source that is added and installed.
store-src-added = { $what } ist hinzugefügt und wird aktuell gehalten.

# Under a maker's source that is added but whose program is not installed.
store-src-no-program = { $what }. Die Quelle ist hinzugefügt, aber das Programm ist nicht installiert.

# Under a maker's source whose program is installed another way.
store-src-other-way = { $what }. Anders installiert.

# Tip of the round button that removes a maker's source and its program.
store-src-remove-both = Mit Quelle entfernen

# Link to a maker's page, naming the program.
store-src-open = { $name } öffnen

# Tip of the round button that signs in to Tailscale.
store-src-tailscale-sign-in = Bei Tailscale anmelden

# Tip of the round button that adds a maker's source, naming the program.
# SAFETY: needs a human review before it ships
store-src-add = { $name } hinzufügen

# Heading of the card of makers' sources that can be added.
store-src-ready = Bereit zum Hinzufügen

# Name of the field for the address of a source.
store-src-address = Adresse

# Name of the field for the suite of a source.
store-src-suite = Suite

# Name of the field for the components of a source.
store-src-components = Komponenten

# Name of the field for a source's signing key.
# SAFETY: needs a human review before it ships
store-src-key = Signaturschlüssel

# Name of the field for the program to install from a source.
store-src-program = Zu installierendes Programm

# Placeholder of the program field.
store-src-program-hint = Optional

# Tip of the round button that adds the source typed.
store-src-add-this = Quelle hinzufügen

# Heading of the card that adds another source.
# SAFETY: needs a human review before it ships
store-src-another = Weitere Quelle hinzufügen

# Note in that card.
store-src-another-note = Eine Quelle kann Updates für den ganzen Computer installieren, daher nur vertrauenswürdige Hersteller hinzufügen. Jede fragt nach dem Passwort eines Administrators.

# Tip of the round button that removes a source that is already on the computer.
store-src-remove-this = Quelle entfernen

# Heading of the card of sources already on the computer.
store-src-already = Schon auf dem Computer

# Red words when the addresses of a new source are not secure.
store-src-bad-address = Beide Adressen müssen mit https:// beginnen

# Red words when the suite or components are not plain words.
store-src-bad-words = Suite und Komponenten müssen einfache Wörter sein.

# Red words when the program is not a package name.
store-src-bad-package = Das ist kein Paketname.

# Word on a source's dial while its job starts.
store-src-starting = Start

# Said under Tailscale's row while its sign-in page is opened.
store-src-opening = Die Anmeldeseite von Tailscale wird geöffnet …

# Said under Tailscale's row when it is connected.
store-src-connected = Verbunden

# Said under the backup row when its apps come from an http address on the local network: the link is not encrypted, and the restore goes on.
# SAFETY: needs a human review before it ships
store-bk-http-line = Die Verbindung zu den Apps ist nicht verschlüsselt.

# Title of the card shown before a restore from an http address over the internet.
# SAFETY: needs a human review before it ships
store-bk-http-title = Nicht verschlüsselt

# Words of that card.
store-bk-http-card = Die Verbindung ist nicht verschlüsselt. Jemand könnte unterwegs sehen, was gesendet wird, oder die Sicherung durch eine andere ersetzen.

# Label of the tick box on that card; the restore button works only once it is on.
store-bk-http-tick = Risiko akzeptieren

# Button on that card that restores the backup.
# SAFETY: needs a human review before it ships
store-bk-http-go = Zurückspielen

# Button on that card that gives the restore up.
# SAFETY: needs a human review before it ships
store-bk-http-cancel = Abbrechen

# Under that heading when the folder of the saved data cannot be read, so its size is not known.
# SAFETY: needs a human review before it ships
store-flatpak-ask-uncounted = Ihre gespeicherten Daten konnten nicht gemessen werden.

# Said before every Add of an AppImage from AppImageHub, in plain ink: what is and is not checked, and how Trindle boxes it.
store-hub-warning = AppImageHub listet nur Projekte auf. Niemand prüft oder scannt sie, und sie müssen nicht signiert sein. Trindle führt jedes AppImage in einer Box mit eigenem privaten Home-Ordner aus. Anfangs darf es das Internet, den Ton und die Ordner Dokumente, Downloads, Bilder, Musik, Videos und Schreibtisch nutzen. Jeder dieser Zugriffe lässt sich unter Berechtigungen ausschalten.

# Said once where AppImages are listed: the line saying where each comes from is not checked.
store-from-hint = Woher ein AppImage nach eigener Angabe kommt, ist nur ein Hinweis. Trindle prüft es nicht.

# Where an AppImage comes from: a project on GitHub, by its owner and name.
store-from-github = Auf GitHub: { $repo }

# The same, with how many stars the project has.
store-from-github-stars =
    { $n ->
        [one] Auf GitHub: { $repo }, { $stars } Stern
       *[other] Auf GitHub: { $repo }, { $stars } Sterne
    }

# Where an AppImage comes from: a website, by its name.
store-from-site = Nicht auf GitHub. Es stammt von { $site }

# Where an AppImage comes from, for one added by hand.
store-from-unknown = Herkunft unbekannt

# Round button that opens the website an AppImage is fetched from.
store-from-site-open = Website öffnen

# When an app was last updated.
store-age-updated = Zuletzt aktualisiert: { $date }

# The same, said in red, when that is more than six months ago.
store-age-updated-old = Zuletzt aktualisiert: { $date }. Seit mehr als sechs Monaten nicht aktualisiert, daher kann es unbehobene Sicherheitslücken haben.

# When the source does not say when an app was last updated.
store-age-updated-unknown = Zuletzt aktualisiert: unbekannt

# When an app's project was made.
store-age-created = Erstellt am { $date }

# When the source does not say when an app's project was made.
store-age-created-unknown = Erstellt: unbekannt

# A date the source does not give, on a line of Facts.
store-age-not-known = Unbekannt

# Title of the Browse AppImages page's first card, with the plain warning.
store-browse-about = Vor dem Hinzufügen

# Title of the card that lists the AppImages.
store-browse-list = AppImages

# The same while AppImageHub's list is being fetched.
store-browse-fetching = Liste von AppImageHub wird geholt…

# The same when the list could not be fetched.
store-browse-failed = Trindle konnte die Liste von AppImageHub nicht holen.

# The same with no internet and no copy kept.
store-browse-offline = Ohne Internetverbindung kann die Liste von AppImageHub nicht geladen werden.

# In the list when the kind chosen has none.
store-browse-none = Keine AppImages aufgeführt

# Under the rows: how many are shown of how many.
store-browse-showing = { $shown } von { $n } angezeigt

# Round button that fetches an AppImage and adds it to Trindle's apps.
store-browse-add = Zu Apps hinzufügen

# Round button that asks GitHub for a project's dates, stars and files.
store-browse-details = Details und Dateien

# Part of the front page's line when nothing is known to wait and looking for updates by itself is switched off in Settings.
store-grid-home-unchecked = die Suche nach Updates ist aus

# One line at the foot of Apps' results when the search asks for ChatGPT, OpenAI or Codex.
store-chatgpt-returns = ChatGPT kommt zurück, sobald OpenAI seinen Download signiert.

# Line under the front page's title when it lists Flathub's apps and AppImageHub's; says how many there are and what waits.
store-grid-home-both = { $apps } zur Auswahl bei Flathub und AppImageHub; { $more }.

# Line under the front page's title when it lists only AppImageHub's apps.
store-grid-home-images = { $apps } zur Auswahl bei AppImageHub.

# The same: only Flatpaks.
store-show-flatpaks = Flatpaks

# The same: only AppImages.
store-show-appimages = AppImages

# Line under the name of an AppImage on a tile, with what it does.
store-appimage-line = AppImage: { $summary }

# The same when the list says nothing of what it does.
store-appimage-line-bare = AppImage

# Head of the card shown before any AppImage is installed.
store-appimage-warn-head = AppImages werden nicht geprüft. Niemand kontrolliert oder scannt sie.

# Under it: how Trindle boxes an AppImage.
store-appimage-warn-box = Trindle führt jedes AppImage in einer Box mit eigenem privaten Home-Ordner aus. Anfangs darf es das Internet, den Ton und die Ordner Dokumente, Downloads, Bilder, Musik, Videos und Schreibtisch nutzen. Jeder dieser Zugriffe lässt sich unter Berechtigungen ausschalten.

# Label of the small tick in that card's corner; once it is set the card never comes again.
store-appimage-warn-hide = Nicht mehr anzeigen

# Button on that card that goes on with the install.
store-appimage-warn-ok = Weiter

# Button on that card that gives the install up.
store-appimage-warn-cancel = Abbrechen

# Printed by the command line after a backup. { $size } is how big the file is.
store-cli-backed-up = gesichert ({ $size })

# Printed by the command line after Trindle's own settings were put back.
store-cli-settings-back = Die Einstellungen von Trindle wurden wiederhergestellt

# The row's name, its switch's name, and the ring's tooltip while it works.
store-flatpak-name = Flatpak

# Tooltip of the button, pressed twice, that removes Flatpak completely.
# SAFETY: needs a human review before it ships
store-flatpak-remove = Flatpak deinstallieren

# Red words under the row after the switch is pressed while Flatpak is on: what removing it deletes.
# SAFETY: needs a human review before it ships
store-flatpak-warning = Löscht Flatpak, alle damit installierten Apps und deren Daten für alle Konten. Das lässt sich nicht rückgängig machen.

# Red words under the row when the switch is pressed to turn Flatpak on with no internet connection.
store-flatpak-offline = Keine Internetverbindung. Flatpak wird aus dem Internet installiert.

# Red words under the Flatpak row when the switch is pressed to turn it off while a Flatpak app is open.
store-flatpak-apps-open = Flatpak-Apps sind geöffnet. Erst schließen.

# Line under the front page's title when it lists Flathub's apps and Debian's own; says how many there are and what waits.
store-grid-home-flathub-debian = { $apps } zur Auswahl auf Flathub und in Debian; { $more }.

# Line under the front page's title when it lists AppImageHub's apps and Debian's own; says how many there are and what waits.
store-grid-home-images-debian = { $apps } zur Auswahl auf AppImageHub und in Debian; { $more }.

# Line under the front page's title when it lists Flathub's, AppImageHub's and Debian's apps; says how many there are and what waits.
store-grid-home-all = { $apps } zur Auswahl auf Flathub, AppImageHub und in Debian; { $more }.

# Line under the front page's title when it lists only Debian's own apps.
store-grid-home-debian = { $apps } zur Auswahl in Debian.

# Line under the title when only Debian's apps are chosen and its list of them is not on this computer.
store-debian-no-list = Die App-Liste von Debian ist noch nicht auf dem Computer. Sie kommt mit der nächsten Update-Prüfung.

# Selector by the title of Discover, a kind and results: every kind of app together.
store-show-all = Alle

# The same: only Debian's own apps.
store-show-debian = Debian

# Line under the name of one of Debian's own apps on a tile, with what it does.
store-debian-line = Debian: { $summary }

# Line under the name of a Flatpak on a tile of results, with what it does.
store-flatpak-line = Flatpak: { $summary }

# Said under results when one place searched did not answer, so the others' results still show.
store-source-failed = { $source } hat nicht geantwortet
store-source-fetching = Ergebnisse werden geholt

# Tip of the round button that installs one of Debian's apps in a box of its own, with no password.
store-debian-install = { $name } installieren

# Tip of the round button that takes one of Debian's apps out of its box, with everything it saved.
# SAFETY: needs a human review before it ships
store-debian-remove = { $name } deinstallieren

# Tip of the round button that takes off the computer one of Debian's apps that an older Trindle installed for everyone, after the administrator's password.
# SAFETY: needs a human review before it ships
store-debian-remove-all = { $name } für alle deinstallieren

# Red words under the search box when the app asked for is not in Debian's list of apps on this computer.
store-debian-not-listed = Diese App steht nicht in der App-Liste von Debian.

# Red words when Debian's lists have not been fetched to this computer, so no app can be installed from them.
store-debian-no-lists = Die App-Liste von Debian ist noch nicht auf diesem Computer. Nach Updates suchen und dann erneut versuchen.

# Red words when the computer could not reach Debian's servers to download an app.
store-debian-offline = Die Server von Debian sind nicht erreichbar. Internetverbindung prüfen und dann erneut versuchen.

# Red words when apt's download of an app did not give a file. { $name } is the app's name.
store-debian-not-fetched = { $name } konnte nicht von Debian heruntergeladen werden. In ein paar Minuten erneut versuchen.
store-debian-large = { $name } ist ein großer Download: { $size }. Zum Herunterladen erneut installieren.


# Red words when the file that came for an app was not the size Debian's lists give. { $name } is the app's name.
store-debian-cut-short = Der Download von { $name } wurde mittendrin abgebrochen. Bitte erneut versuchen.

# Red words when the file that came for an app was not that app's package. { $name } is the app's name.
store-debian-wrong-file = Die für { $name } erhaltene Datei war nicht die richtige, daher wurde nichts installiert.

# Red words when the disk has no room for an app and what it needs. { $name } is the app's name.
store-debian-disk-full = Auf dem Datenträger ist nicht genug Platz für { $name }. Speicherplatz freigeben und dann erneut versuchen.
store-too-many-installs = Nur { $most } Dateien können gleichzeitig auf die Installation warten.
