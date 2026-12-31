# machine translated (Swahili), not yet reviewed by a person.

# How many apps there are, as part of a line under a page title.
store-grid-apps-count =
    { $n ->
        [one] programu { $count }
       *[other] programu { $count }
    }

# How many updates wait, as part of the line under the front page's title.
store-grid-updates-waiting =
    { $n ->
        [one] sasisho { $count } linasubiri
       *[other] masasisho { $count } yanasubiri
    }

# Line under the title of the front page; says how many apps there are and what waits.
store-grid-home-line = { $apps } za kuchagua kwenye Flathub; { $more }.

# Part of the front page's line when nothing waits to be updated.
store-grid-home-uptodate = kila kitu kimesasishwa


# Line under the title of a search that found nothing.
store-grid-none-found = Hakuna programu zinazolingana na “{ $text }”

# Line under the title of an empty page of apps.
store-grid-none-here = Bado hakuna programu kwenye orodha

# Under a page of apps: how many are shown of how many there are.
store-grid-showing = Inaonyesha { $shown } kati ya { $apps }

# Link under a page of apps that shows more of them.
store-grid-show-more = Onyesha { $next } zaidi

# Under the title of the page that waits for Flathub's list of apps.
store-wait-fetching = Inapakua orodha ya programu kutoka Flathub. Mara ya kwanza huchukua dakika moja.

# Under the title of the waiting page when Flathub could not be reached though the computer is online.
store-wait-no-reach = Programu hazikuweza kufikia Flathub.

# Under the title of the waiting page when the computer is not connected.
store-wait-offline = Haijaunganishwa na intaneti. Orodha italetwa tena itakapounganishwa.

# Main button of the waiting page that tries again to fetch Flathub's list.
store-wait-try-again = Jaribu tena

# Name of the way back from an app's page that was opened from the results of a search.
store-back-results = Matokeo

# Red words under the search box when no web browser opens a link.
store-no-browser = Hakuna kivinjari cha kufungua { $url }. Sakinisha kimoja kutoka Programu kwanza.

# Said in the card or under the title while the lists are being read.
store-looking = Inatafuta…

# Said under an app's row when it was taken off, and the word on its dial.
store-done-removed = Imeondolewa

# The word on an app's dial when installing or removing did not work.
store-done-not = Imeshindwa

# The word on an app's dial when it was installed.
store-done-installed = Imesakinishwa

# Red words under an app when Flatpak gave no reason it would not work.
store-flatpak-refused = Flatpak imeshindwa.

# Tab of the Installed page that shows everything.
store-tab-all = Zote

# Tab of the Installed page that shows apps from Flatpak files.
store-tab-flatpak-files = Faili za Flatpak

# Tab of the Installed page that shows AppImages.
store-tab-appimages = AppImage

# Tab of the Installed page that shows programs from .deb files.
store-tab-deb-files = Faili za Deb

# Tab of the Installed page that shows plugins.
store-tab-plugins = Programu jalizi

# Line under the title of the Installed page when nothing is installed.
store-installed-nothing = Bado hakuna kilichosakinishwa. Tafuta programu kwenye Gundua.

# Line under the title of the Installed page when only plugins are installed.
store-installed-only-plugins =
    { $n ->
        [one] programu jalizi 1 imesakinishwa
       *[other] programu jalizi { $n } zimesakinishwa
    }

# Start of the Installed page's line when programs are installed.
store-installed-programs =
    { $n ->
        [one] programu 1 imesakinishwa
       *[other] programu { $n } zimesakinishwa
    }

# Start of the Installed page's line when plugins are installed with other things.
store-installed-things = vitu { $n } vimesakinishwa

# Installed line when every program is from Flathub.
store-installed-all-flathub =
    { $n ->
        [one] { $start }, kutoka Flathub
       *[other] { $start }, zote kutoka Flathub
    }

# Installed line when every program is from a Flatpak file.
store-installed-all-files =
    { $n ->
        [one] { $start }, kutoka faili ya Flatpak
       *[other] { $start }, zote kutoka faili za Flatpak
    }

# Installed line when every program is an AppImage.
store-installed-all-appimages =
    { $n ->
        [one] { $start }, AppImage
       *[other] { $start }, zote ni AppImage
    }

# Installed line when every program is from a .deb file.
store-installed-all-debs =
    { $n ->
        [one] { $start }, kutoka faili ya .deb
       *[other] { $start }, zote kutoka faili za .deb
    }

# Installed line when programs come from several places; the places are listed after the comma.
store-installed-mixed-list = { $start }, { $parts }

# Installed line when plugins or .deb programs are among the apps; the kinds are listed after the colon.
store-installed-mixed-kinds = { $start }: { $parts }

# Part of the Installed line: how many apps are from Flathub.
store-installed-part-flathub = { $n } kutoka Flathub

# Part of the Installed line: how many apps are from Flatpak files.
store-installed-part-files =
    { $n ->
        [one] 1 kutoka faili ya Flatpak
       *[other] { $n } kutoka faili za Flatpak
    }

# Part of the Installed line: how many AppImages there are.
store-installed-part-appimages =
    { $n ->
        [one] AppImage 1
       *[other] AppImage { $n }
    }

# Part of the Installed line: how many apps there are.
store-installed-part-apps =
    { $n ->
        [one] programu 1
       *[other] programu { $n }
    }

# Part of the Installed line: how many programs are from .deb files.
store-installed-part-debs =
    { $n ->
        [one] 1 kutoka faili ya .deb
       *[other] { $n } kutoka faili za .deb
    }

# Part of the Installed line: how many plugins there are.
store-installed-part-plugins =
    { $n ->
        [one] programu jalizi 1
       *[other] programu jalizi { $n }
    }

# The whole Installed line: what is installed, then how up to date it is.
store-installed-line = { $said }. { $state }

# End of the Installed line when the one thing installed is up to date.
store-installed-state-one = Imesasishwa.

# End of the Installed line when everything is up to date.
store-installed-state-all = Zote zimesasishwa.

# End of the Installed line when some have updates waiting.
store-installed-state-waiting =
    { $n ->
        [one] 1 ina sasisho linalosubiri.
       *[other] { $n } zina masasisho yanayosubiri.
    }

# Line under the Installed title when the list is narrowed by a search, for programs.
store-installed-match-programs = Programu { $shown } kati ya { $total } zinalingana na “{ $find }”.

# The same when plugins are among the things.
store-installed-match-things = Vitu { $shown } kati ya { $total } vinalingana na “{ $find }”.

# Line under the Installed title while updates go in elsewhere: who is updating, then when the buttons come back.
store-installed-other-busy = { $who } { $back }

# Button at the top of the Installed page that adds an AppImage.
store-installed-add-appimage = Ongeza AppImage

# Placeholder of the typing box on the Installed page.
store-installed-search = Tafuta zilizosakinishwa

# Line under the Installed title when an AppImage could not be added.
store-installed-appimage-failed = AppImage haikuweza kuongezwa.

# In the card of the Installed page when the search matches nothing.
store-installed-no-match = Hakuna kilichosakinishwa kinacholingana na “{ $find }”.

# On an installed thing's line: its version.
store-installed-version = toleo { $version }

# On an installed thing's line: its updates are held back.
store-installed-held = imezuiliwa

# On an installed thing's line: its updates are held back and a newer one waits.
store-installed-held-waits = imezuiliwa; { $waits }

# Tip and spoken name of the button while an app is updating.
store-installed-updating = Inasasisha { $name }

# Tip and spoken name of the button that updates an app or plugin.
store-installed-update = Sasisha { $name }

# Tip of the round button that shows an installed app's page.
store-installed-about = Kuhusu

# Under an installed thing's row while it is being taken off.
store-installed-removing = Inaondoa…

# Red words in the Installed card when the session bus cannot be asked for a file.
store-add-no-bus = Trindle haiwezi kufungua kichaguzi cha faili kwa sasa.

# Title of the window that asks which AppImage to add.
store-add-choose-title = Chagua AppImage

# Name of the filter in the window that asks which AppImage to add.
store-add-filter = AppImage

# Red words in the Installed card when the file chooser could not be asked.
store-add-no-chooser = Trindle haiwezi kufungua kichaguzi cha faili.

# Words in the Installed card while an AppImage is being added.
store-add-adding = Inaongeza…

# Words under the search box when an AppImage let go on the window is already there.
store-add-already = { $name } tayari imesakinishwa. Itafute kwenye Zilizosakinishwa.

# Words once an AppImage is in the ring.
store-add-in-ring = Imeongezwa kwenye orodha.

# Red words under the search box when a dropped file is not a Flatpak reference this computer can use.
store-add-bad-ref = Hilo si rejeleo la Flatpak ambalo kompyuta inaweza kutumia.

# Words under the search box once a Flatpak reference is installed.
store-add-installed-ref = { $name } imesakinishwa

# Red words when Flatpak gave no reason it would not install a reference.
store-add-ref-refused = Flatpak haikuweza kuisakinisha.

# Red words under the search box when a Flatpak reference could not be installed; the reason follows.
store-add-ref-failed = Trindle haikuweza kusakinisha { $name }. { $why }

# Words in the Installed card while an AppImage replaces another.
store-add-replacing = Inabadilisha…
# Red words under the search box when an AppImage is built for Intel or AMD and this computer is not.
store-add-intel = Imetengenezwa kwa kompyuta za Intel au AMD, si hii.
# Red words under the search box when an AppImage is built for ARM and this computer is not.
store-add-arm = Imetengenezwa kwa kompyuta za ARM, si hii.
# Red words under the search box when an AppImage is built for 32-bit computers.
store-add-32bit = Imetengenezwa kwa kompyuta za biti 32, si hii.
# Red words under the search box when an AppImage is built for some other kind of computer.
store-add-other-machine = Imetengenezwa kwa aina nyingine ya kompyuta.
# Red words under the search box when a file is no AppImage program.
store-add-not-appimage = Si AppImage.
store-add-link = Viungo havifunguliwi. Chagua AppImage yenyewe.
store-add-unreadable = Faili haiwezi kusomwa.

# Heading of the question when an AppImage has the name of one already there.
# SAFETY: needs a human review before it ships
store-replace-head = { $name } tayari iko hapo

# Small heading over the AppImage being brought.
store-replace-new = Mpya

# Small heading over the AppImage already there.
store-replace-old = Iliyopo

# Tip of the round button that keeps the AppImage already there.
store-replace-skip = Weka ya zamani

# Button that replaces the AppImage already there with the new one.
# SAFETY: needs a human review before it ships
store-replace-do = Badilisha

# Heading of the card that asks what to do with a Flatpak being removed.
# SAFETY: needs a human review before it ships
store-flatpak-ask-head = Kuondoa programu { $name }?

# Under that heading: how much saved data the app has.
# SAFETY: needs a human review before it ships
store-flatpak-ask-size = Data yake iliyohifadhiwa inatumia { $size }.

# Under that heading when the app has saved no data.
# SAFETY: needs a human review before it ships
store-flatpak-ask-none = Haina data iliyohifadhiwa.

# Under that heading while the size of the saved data is being counted.
store-flatpak-ask-measuring = Inapima data yake iliyohifadhiwa…

# Under the choices: the two that delete data cannot be undone.
# SAFETY: needs a human review before it ships
store-flatpak-ask-undone = Data iliyofutwa haiwezi kurejeshwa.

# Button: remove the app and leave the data it saved.
# SAFETY: needs a human review before it ships
store-flatpak-keep = Ondoa programu lakini weka data

# Button (red): remove the app and delete its saved data.
store-flatpak-wipe = Ondoa programu pamoja na data

# Button (red): delete only the saved data and keep the app.
store-flatpak-data-only = Futa data tu

# Why Delete its data only is greyed.
# SAFETY: needs a human review before it ships
store-flatpak-data-only-none = Haina data iliyohifadhiwa ya kufuta.

# Tip of the round button that shuts the card with nothing done.
# SAFETY: needs a human review before it ships
store-flatpak-cancel = Ghairi

# Said under the card or the row once only the data has been deleted.
store-flatpak-data-gone = Data iliyohifadhiwa imefutwa

# Words while only the data is being deleted.
# SAFETY: needs a human review before it ships
store-flatpak-data-going = Inafuta data yake iliyohifadhiwa…

# Red words under a button when a job ended and gave no reason.
store-job-no-reason = Haikukamilika. Sababu haikutolewa.

# Tip of the round i button beside a refusal that shows what is behind it.
store-show-behind = Onyesha tatizo

# Note in the Search GitHub card when the computer has no internet.
store-gh-offline-note = Trindle imeshindwa kutafuta GitHub bila muunganisho wa intaneti.

# Note in the Search GitHub card while GitHub is being asked.
store-gh-asking = Inakagua GitHub…

# Note in the Search GitHub card when GitHub knows nothing more.
store-gh-nothing-more = Hakuna zaidi kwenye GitHub.

# Note in the Search GitHub card while the projects found are looked through.
store-gh-looking =
    { $n ->
        [one] Inatafuta faili za AppImage na Flatpak katika mradi { $n }…
       *[other] Inatafuta faili za AppImage na Flatpak katika miradi { $n }…
    }

# Note in the Search GitHub card when no match has a file for this computer.
store-gh-none-fit = Hakuna kati ya matokeo kwenye GitHub lenye faili ya AppImage au Flatpak kwa kompyuta.

# Heading of the card of matches from GitHub.
store-gh-on = Kwenye GitHub

# Heading of the card that holds the search box.
store-gh-search-card = Tafuta GitHub


# Line under the title of GitHub's results when the computer has no internet.
store-gh-offline = GitHub haiwezi kutafutwa bila muunganisho wa intaneti.

# On a GitHub project's line: it has a Flatpak file and an AppImage.
store-gh-both-kinds = Flatpak na AppImage

# Tip of the round button that shows or hides a project's files.
store-gh-see-files = Tazama faili

# Button that installs a GitHub project or file.
store-gh-install = Sakinisha

# Link to a project's page on GitHub.
store-gh-open = Fungua kwenye GitHub

# Under a file of a GitHub project: its kind, its size and its release.
store-gh-file-line = { $kind }, { $size }, toleo { $tag }

# Name of the GitHub key's button and of its box.
# SAFETY: needs a human review before it ships
store-gh-key = Ufunguo wa GitHub

# Name of the GitHub key's button when a key is stored.
# SAFETY: needs a human review before it ships
store-gh-key-stored = Ufunguo wa GitHub umehifadhiwa

# In the GitHub key's box: what the key is for.
store-gh-key-words = Karibu hakika ufunguo hauhitajiki. Bila ufunguo, GitHub huruhusu maombi 60 kwa saa kutoka kompyuta. Kwa ufunguo, huruhusu 5,000. Ufunguo hutumika kutazama faili za umma tu, na hauipi Trindle njia yoyote ya kuingia kwenye akaunti ya GitHub. Huhifadhiwa kwenye keyring na hutumwa kwa GitHub pekee.

# Red words under the GitHub key's box when the key could not be removed.
# SAFETY: needs a human review before it ships
store-gh-key-not-removed = Haukuondolewa: { $why }

# Red words under the GitHub key's box when the key could not be kept.
# SAFETY: needs a human review before it ships
store-gh-key-not-kept = Haukuhifadhiwa: { $why }

# Placeholder of the GitHub key's box when a key is stored already.
# SAFETY: needs a human review before it ships
store-gh-key-keep-empty = Acha tupu ili kuuweka

# Placeholder of the GitHub key's box.
store-gh-key-paste = Bandika ufunguo

# Tip of the round button that removes the stored GitHub key.
store-gh-key-remove = Ondoa ufunguo

# Link in the GitHub key's box to the page where a key is made.
store-gh-key-make = Tengeneza ufunguo kwenye GitHub

# Tip of the round button that keeps the GitHub key typed.
store-gh-key-keep = Hifadhi ufunguo

# Red words when a project's newest release has nothing for this computer.
store-gh-nothing-installs = Hakuna kitu kwenye toleo lake jipya zaidi kinachoweza kusakinishwa kwenye kompyuta.

# Word on the file's dial and under a GitHub file when it was added.
store-added = Imeongezwa

# Heading of the card that makes a backup.
store-bk-card = Hifadhi nakala

# Tip of the round button while the backup is being made.
store-bk-making-tip = Inatengeneza nakala rudufu

# Main button that makes the backup.
store-bk-make = Tengeneza nakala rudufu

# Tip of the round button that shows the backup in Folders.
store-bk-show = Fungua folda

# Name of the switch for the list of apps in a backup.
store-bk-apps = Programu

# Under the Apps switch: how many Flatpak apps are listed.
store-bk-apps-list =
    { $n ->
        [one] Orodha ya programu 1 ya Flatpak.
       *[other] Orodha ya programu { $n } za Flatpak.
    }

# Under the Apps switch: the list, then why the file stays small.
store-bk-apps-sub = { $list }

# Name of the switch for the apps' own data in a backup.
store-bk-data = Data ya programu zenyewe

# Name of the switch for AppImages in a backup.
store-bk-appimages = AppImage

# Name of the switch for Trindle's settings in a backup.
store-bk-settings = Mipangilio ya Trindle

# Under a switch: what it holds, then how big it is now.
store-bk-now = { $sub } Sasa { $size }.

# Name of the row that says where the backup goes.
store-bk-where = Mahali pa nakala rudufu

# Under that row: the folder and the file's name.
store-bk-where-sub = Folda ya nyumbani, kama { $name }

# Heading of the card that puts a backup back.
store-bk-back-card = Rejesha nakala rudufu

# Tip of the round button, and name of the row, that choose a backup file.
store-bk-choose = Chagua faili ya nakala rudufu

# Note in the card that puts a backup back.
store-bk-back-note = Kurejesha husakinisha programu na kurudisha data na mipangilio yake. Hati na picha haziko kwenye nakala rudufu, kwa hiyo zinakili kando.

# Said while a backup is being made.
store-bk-making = Inatengeneza nakala rudufu. Inaweza kuchukua dakika chache.

# Said when a backup is made: the file and its size.
store-bk-made = Nakala rudufu ni { $path } ({ $size }). Inakili kwenye kijiti cha USB au hifadhi ya wingu ili kuipeleka mahali pengine.

# Red words when no connection to the file chooser exists.
store-bk-no-bus = Hakuna nakala rudufu iliyochaguliwa, kwa sababu Trindle haiwezi kuunganishwa na kichaguzi cha faili.

# Title of the window that asks which backup to use.
store-bk-choose-title = Chagua nakala rudufu

# Name of the filter in the window that asks which backup to use.
store-bk-filter = Nakala rudufu za Trindle na Flat

# Red words when the file chooser gave no answer.
store-bk-no-answer = Hakuna nakala rudufu iliyochaguliwa, kwa sababu kichaguzi cha faili hakikujibu.

# Said while a backup file is read.
store-bk-reading = Inasoma nakala rudufu…

# Said when a backup was put back, after what was done; the first part is given.
store-bk-logout-after = { $last } Toka kisha uingie tena ili kuona kila mpangilio.

# Said once a Flat backup is read: how many apps and how many have settings.
store-bk-found =
    { $apps ->
        [one] Programu 1 imepatikana, { $with } yenye mipangilio. Inaanza…
       *[other] Programu { $apps } zimepatikana, { $with } zenye mipangilio. Inaanza…
    }

# Line under the title of the Software sources page: how many makers' sources are added.
store-src-line =
    { $n ->
        [0] Hakuna vyanzo vya programu vilivyoongezwa bado.
        [one] Chanzo 1 cha programu kimeongezwa, kinasasishwa pamoja na masasisho ya Debian.
       *[other] Vyanzo { $n } vya programu vimeongezwa, vinasasishwa pamoja na masasisho ya Debian.
    }

# Under a maker's source that is added and installed.
store-src-added = { $what } imeongezwa na inasasishwa.

# Under a maker's source that is added but whose program is not installed.
store-src-no-program = { $what }. Chanzo kimeongezwa, lakini programu haijasakinishwa.

# Under a maker's source whose program is installed another way.
store-src-other-way = { $what }. Imesakinishwa tofauti.

# Tip of the round button that removes a maker's source and its program.
store-src-remove-both = Ondoa pamoja na chanzo

# Link to a maker's page, naming the program.
store-src-open = Fungua { $name }

# Tip of the round button that signs in to Tailscale.
store-src-tailscale-sign-in = Ingia kwenye Tailscale

# Tip of the round button that adds a maker's source, naming the program.
# SAFETY: needs a human review before it ships
store-src-add = Ongeza { $name }

# Heading of the card of makers' sources that can be added.
store-src-ready = Tayari kuongezwa

# Name of the field for the address of a source.
store-src-address = Anwani

# Name of the field for the suite of a source.
store-src-suite = Suite

# Name of the field for the components of a source.
store-src-components = Components

# Name of the field for a source's signing key.
# SAFETY: needs a human review before it ships
store-src-key = Ufunguo wa kusaini

# Name of the field for the program to install from a source.
store-src-program = Programu ya kusakinisha

# Placeholder of the program field.
store-src-program-hint = Hiari

# Tip of the round button that adds the source typed.
store-src-add-this = Ongeza chanzo

# Heading of the card that adds another source.
# SAFETY: needs a human review before it ships
store-src-another = Ongeza chanzo kingine

# Note in that card.
store-src-another-note = Chanzo kinaweza kusakinisha masasisho ya kompyuta nzima, kwa hiyo ongeza tu watengenezaji wanaoaminika. Kila kimoja huomba nenosiri la msimamizi.

# Tip of the round button that removes a source that is already on the computer.
store-src-remove-this = Ondoa chanzo

# Heading of the card of sources already on the computer.
store-src-already = Tayari kwenye kompyuta

# Red words when the addresses of a new source are not secure.
store-src-bad-address = Anwani zote mbili lazima zianze na https://

# Red words when the suite or components are not plain words.
store-src-bad-words = Suite na components lazima ziwe maneno ya kawaida.

# Red words when the program is not a package name.
store-src-bad-package = Hilo si jina la kifurushi.

# Word on a source's dial while its job starts.
store-src-starting = Inaanza

# Said under Tailscale's row while its sign-in page is opened.
store-src-opening = Inafungua ukurasa wa kuingia wa Tailscale…

# Said under Tailscale's row when it is connected.
store-src-connected = Imeunganishwa

# Said under the backup row when its apps come from an http address on the local network: the link is not encrypted, and the restore goes on.
# SAFETY: needs a human review before it ships
store-bk-http-line = Kiungo cha programu hakijasimbwa kwa njia fiche.

# Title of the card shown before a restore from an http address over the internet.
# SAFETY: needs a human review before it ships
store-bk-http-title = Haijasimbwa kwa njia fiche

# Words of that card.
store-bk-http-card = Muunganisho haujasimbwa kwa njia fiche. Mtu anaweza kuona kinachotumwa njiani, au kubadilisha nakala rudufu na nyingine.

# Label of the tick box on that card; the restore button works only once it is on.
store-bk-http-tick = Kubali hatari

# Button on that card that restores the backup.
# SAFETY: needs a human review before it ships
store-bk-http-go = Rudisha

# Button on that card that gives the restore up.
# SAFETY: needs a human review before it ships
store-bk-http-cancel = Ghairi

# Under that heading when the folder of the saved data cannot be read, so its size is not known.
# SAFETY: needs a human review before it ships
store-flatpak-ask-uncounted = Data yake iliyohifadhiwa haikuweza kupimwa.

# Said before every Add of an AppImage from AppImageHub, in plain ink: what is and is not checked, and how Trindle boxes it.
store-hub-warning = AppImageHub huorodhesha miradi tu. Hakuna anayeikagua wala kuichanganua, na haihitaji kusainiwa. Trindle huendesha kila AppImage ndani ya kisanduku chenye folda yake ya nyumbani ya faragha. Mwanzoni inaweza kutumia intaneti, sauti na folda za Nyaraka, Vipakuliwa, Picha, Muziki, Video na Eneo-kazi. Chochote kati ya hivyo kinaweza kuzimwa kwenye Ruhusa.

# Said once where AppImages are listed: the line saying where each comes from is not checked.
store-from-hint = AppImage inapojisema inatoka wapi ni mwongozo tu. Trindle haikagui hilo.

# Where an AppImage comes from: a project on GitHub, by its owner and name.
store-from-github = Kwenye GitHub: { $repo }

# The same, with how many stars the project has.
store-from-github-stars =
    { $n ->
        [one] Kwenye GitHub: { $repo }, nyota { $stars }
       *[other] Kwenye GitHub: { $repo }, nyota { $stars }
    }

# Where an AppImage comes from: a website, by its name.
store-from-site = Si kutoka GitHub. Inatoka { $site }

# Where an AppImage comes from, for one added by hand.
store-from-unknown = Chanzo hakijulikani

# Round button that opens the website an AppImage is fetched from.
store-from-site-open = Fungua tovuti

# When an app was last updated.
store-age-updated = Imesasishwa mwisho: { $date }

# The same, said in red, when that is more than six months ago.
store-age-updated-old = Imesasishwa mwisho: { $date }. Haijasasishwa kwa zaidi ya miezi sita, kwa hiyo inaweza kuwa na matatizo ya usalama ambayo hayajarekebishwa.

# When the source does not say when an app was last updated.
store-age-updated-unknown = Imesasishwa mwisho: haijulikani

# When an app's project was made.
store-age-created = Ilitengenezwa { $date }

# When the source does not say when an app's project was made.
store-age-created-unknown = Ilitengenezwa: haijulikani

# A date the source does not give, on a line of Facts.
store-age-not-known = Haijulikani

# Title of the Browse AppImages page's first card, with the plain warning.
store-browse-about = Kabla ya kuongeza

# Title of the card that lists the AppImages.
store-browse-list = AppImage

# The same while AppImageHub's list is being fetched.
store-browse-fetching = Inaleta orodha ya AppImageHub…

# The same when the list could not be fetched.
store-browse-failed = Trindle haikuweza kupata orodha ya AppImageHub.

# The same with no internet and no copy kept.
store-browse-offline = Orodha ya AppImageHub haiwezi kuletwa bila muunganisho wa intaneti.

# In the list when the kind chosen has none.
store-browse-none = Hakuna AppImage zilizoorodheshwa

# Under the rows: how many are shown of how many.
store-browse-showing = Inaonyesha { $shown } kati ya { $n }

# Round button that fetches an AppImage and adds it to Trindle's apps.
store-browse-add = Ongeza kwenye programu

# Round button that asks GitHub for a project's dates, stars and files.
store-browse-details = Maelezo na faili

# Part of the front page's line when nothing is known to wait and looking for updates by itself is switched off in Settings.
store-grid-home-unchecked = ukaguzi wa masasisho umezimwa

# One line at the foot of Apps' results when the search asks for ChatGPT, OpenAI or Codex.
store-chatgpt-returns = ChatGPT itarudi OpenAI itakapotia saini upakuaji wake.

# Line under the front page's title when it lists Flathub's apps and AppImageHub's; says how many there are and what waits.
store-grid-home-both = { $apps } za kuchagua kwenye Flathub na AppImageHub; { $more }.

# Line under the front page's title when it lists only AppImageHub's apps.
store-grid-home-images = { $apps } za kuchagua kwenye AppImageHub.

# The same: only Flatpaks.
store-show-flatpaks = Flatpak

# The same: only AppImages.
store-show-appimages = AppImage

# Line under the name of an AppImage on a tile, with what it does.
store-appimage-line = AppImage: { $summary }

# The same when the list says nothing of what it does.
store-appimage-line-bare = AppImage

# Head of the card shown before any AppImage is installed.
store-appimage-warn-head = AppImage hazikaguliwi. Hakuna anayezihakiki wala kuzichanganua.

# Under it: how Trindle boxes an AppImage.
store-appimage-warn-box = Trindle huendesha kila AppImage ndani ya kisanduku chenye folda yake ya nyumbani ya faragha. Mwanzoni inaweza kutumia intaneti, sauti na folda za Nyaraka, Vipakuliwa, Picha, Muziki, Video na Eneo-kazi. Chochote kati ya hivyo kinaweza kuzimwa kwenye Ruhusa.

# Label of the small tick in that card's corner; once it is set the card never comes again.
store-appimage-warn-hide = Usionyeshe tena

# Button on that card that goes on with the install.
store-appimage-warn-ok = Endelea

# Button on that card that gives the install up.
store-appimage-warn-cancel = Ghairi

# Printed by the command line after a backup. { $size } is how big the file is.
store-cli-backed-up = nakala rudufu imehifadhiwa ({ $size })

# Printed by the command line after Trindle's own settings were put back.
store-cli-settings-back = Mipangilio ya Trindle imerudishwa

# The row's name, its switch's name, and the ring's tooltip while it works.
store-flatpak-name = Flatpak

# Tooltip of the button, pressed twice, that removes Flatpak completely.
# SAFETY: needs a human review before it ships
store-flatpak-remove = Ondoa programu ya Flatpak

# Red words under the row after the switch is pressed while Flatpak is on: what removing it deletes.
# SAFETY: needs a human review before it ships
store-flatpak-warning = Inafuta Flatpak, kila programu iliyosakinishwa kwa Flatpak, na data ya programu hizo, kwa kila akaunti. Hakuna kinachoweza kuvirudisha.

# Red words under the row when the switch is pressed to turn Flatpak on with no internet connection.
store-flatpak-offline = Hakuna muunganisho wa intaneti. Flatpak inasakinishwa kutoka intaneti.

# Red words under the Flatpak row when the switch is pressed to turn it off while a Flatpak app is open.
store-flatpak-apps-open = Programu za Flatpak zimefunguliwa. Zifunge kwanza.

# Line under the front page's title when it lists Flathub's apps and Debian's own; says how many there are and what waits.
store-grid-home-flathub-debian = { $apps } za kuchagua kwenye Flathub na Debian; { $more }.

# Line under the front page's title when it lists AppImageHub's apps and Debian's own; says how many there are and what waits.
store-grid-home-images-debian = { $apps } za kuchagua kwenye AppImageHub na Debian; { $more }.

# Line under the front page's title when it lists Flathub's, AppImageHub's and Debian's apps; says how many there are and what waits.
store-grid-home-all = { $apps } za kuchagua kwenye Flathub, AppImageHub na Debian; { $more }.

# Line under the front page's title when it lists only Debian's own apps.
store-grid-home-debian = { $apps } za kuchagua kwenye Debian.

# Line under the title when only Debian's apps are chosen and its list of them is not on this computer.
store-debian-no-list = Orodha ya programu za Debian bado haipo kwenye kompyuta. Itakuja na ukaguzi ujao wa masasisho.

# Selector by the title of Discover, a kind and results: every kind of app together.
store-show-all = Zote

# The same: only Debian's own apps.
store-show-debian = Debian

# Line under the name of one of Debian's own apps on a tile, with what it does.
store-debian-line = Debian: { $summary }

# Line under the name of a Flatpak on a tile of results, with what it does.
store-flatpak-line = Flatpak: { $summary }

# Said under results when one place searched did not answer, so the others' results still show.
store-source-failed = { $source } haikujibu
store-source-fetching = Inapakua matokeo

# Tip of the round button that installs one of Debian's apps in a box of its own, with no password.
store-debian-install = Sakinisha { $name }

# Tip of the round button that takes one of Debian's apps out of its box, with everything it saved.
# SAFETY: needs a human review before it ships
store-debian-remove = Ondoa programu { $name }

# Tip of the round button that takes off the computer one of Debian's apps that an older Trindle installed for everyone, after the administrator's password.
# SAFETY: needs a human review before it ships
store-debian-remove-all = Ondoa programu { $name } kwa kila mtu

# Red words under the search box when the app asked for is not in Debian's list of apps on this computer.
store-debian-not-listed = Programu hiyo haimo katika orodha ya programu ya Debian.

# Red words when Debian's lists have not been fetched to this computer, so no app can be installed from them.
store-debian-no-lists = Orodha ya programu ya Debian bado haimo kwenye kompyuta hii. Angalia masasisho, kisha ujaribu tena.

# Red words when the computer could not reach Debian's servers to download an app.
store-debian-offline = Imeshindwa kufikia seva za Debian. Angalia muunganisho wa intaneti, kisha ujaribu tena.

# Red words when apt's download of an app did not give a file. { $name } is the app's name.
store-debian-not-fetched = Imeshindwa kupakua { $name } kutoka Debian. Jaribu tena baada ya dakika chache.
store-debian-large = { $name } ni upakuaji mkubwa: { $size }. Sakinisha tena ili kuipakua.


# Red words when the file that came for an app was not the size Debian's lists give. { $name } is the app's name.
store-debian-cut-short = Upakuaji wa { $name } ulikatika kabla ya kukamilika. Jaribu tena.

# Red words when the file that came for an app was not that app's package. { $name } is the app's name.
store-debian-wrong-file = Faili iliyofika kwa ajili ya { $name } haikuwa sahihi, kwa hivyo hakuna kilichosakinishwa.

# Red words when the disk has no room for an app and what it needs. { $name } is the app's name.
store-debian-disk-full = Hakuna nafasi ya kutosha kwenye diski kwa ajili ya { $name }. Futa baadhi ya vitu ili kupata nafasi, kisha ujaribu tena.
store-too-many-installs = Faili { $most } pekee zinaweza kusubiri kusakinishwa kwa wakati mmoja.
