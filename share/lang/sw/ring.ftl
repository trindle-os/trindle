# machine translated (Swahili), not yet reviewed by a person.

# Tip and name of the round button that closes or puts away a ring panel, a notice or a battery card.
ring-close = Funga

# Tip and name of a button that opens what is shown (a notification's drive, a notification's program).
ring-open = Fungua

# Said in the middle of the ring when Close is chosen on a plugin's icon and none of its windows are open.
ring-plugin-not-open = Hakuna kilichofunguliwa cha kufunga

# Name of the line or button that opens Settings from the ring (plugin menus, the ring's own tools).
ring-settings = Mipangilio


# Line of a plugin's tray icon menu that shows its floating button again after it was closed.
ring-float-show = Onyesha kitufe

# Button of the small window a plugin's menu line opens to ask for words: runs the line with the words typed.
ring-float-ask-save = Hifadhi

# Button of the same window: shuts it and runs nothing.
# SAFETY: needs a human review before it ships
ring-float-ask-cancel = Ghairi

# First line of the ring's --help, printed in a terminal.
ring-cli-usage = Matumizi:

# Second line of the ring's --help, printed in a terminal: the command and where options go; the command's name is filled in.
ring-cli-command = { $program } [CHAGUO…]

# Line of the ring's --help, printed in a terminal, above the list of options.
ring-cli-options = Machaguo:

# Help for the ring's --say option, printed in a terminal.
ring-cli-say = Endesha amri ya sauti kutoka kwa maandishi bila kutumia maikrofoni

# Help for the ring's --background option, printed in a terminal.
ring-cli-background = Anza bila kuonekana, ili ufunguke papo hapo mara ya kwanza

# Help for the ring's --show-desktop option, printed in a terminal.
ring-cli-show-desktop = Ficha kila dirisha ili kuonyesha eneo-kazi, au uyarudishe (Super+D)

# Help for the ring's --listen option, printed in a terminal.
ring-cli-listen = Fungua pete ikiwa tayari inasikiliza amri ya sauti, kama njia ya mkato ya kibodi inavyofanya
# Help for the ring's --listen option, printed in a terminal.
# Shown instead of ring-cli-listen when the desktop has the bar.
ring-cli-listen-bar = Fungua menyu ya upau ikiwa tayari inasikiliza amri ya sauti, kama njia ya mkato ya kibodi inavyofanya

# Help for the ring's --all option, printed in a terminal.
ring-cli-all = Fungua pete huku kila programu ikionyeshwa kuizunguka
# Help for the ring's --all option, printed in a terminal.
# Shown instead of ring-cli-all when the desktop has the bar.
ring-cli-all-bar = Fungua menyu ya upau huku kila programu ikionyeshwa

# Help for the ring's --power option, printed in a terminal.
ring-cli-power = Fungua chaguo za nguvu za pete: kuondoka, kuanzisha upya na kuzima
# Help for the ring's --power option, printed in a terminal.
# Shown instead of ring-cli-power when the desktop has the bar.
ring-cli-power-bar = Fungua chaguo za nguvu za upau: kuondoka, kuanzisha upya na kuzima

# Help for the ring's --favourites option, printed in a terminal.
ring-cli-favourites = Fungua ukurasa wa vipendwa kwenye Mipangilio

# Help for the ring's --restyle option, printed in a terminal.
ring-cli-restyle = Tumia mwonekano mpya kutoka Mipangilio mara moja (mwanga au giza, au rangi mpya ya kuangazia)

# Help for the ring's --corners option, printed in a terminal.
ring-cli-corners = Weka tena sehemu za kugusa kwenye pembe za juu

# Help for the ring's --notes option, printed in a terminal.
ring-cli-notes = Hamisha udhibiti wa kibodi kwenye arifa kwenye skrini (Super+N)

# Help for the ring's --float option, printed in a terminal.
ring-cli-float = Hamisha udhibiti wa kibodi kwenye kitufe kinachoelea cha programu jalizi, kisha kinachofuata (Super+B)

# Error printed in a terminal when the ring is given an option it does not know.
ring-cli-unknown = chaguo lisilojulikana { $option }

# Error printed in a terminal when --say is given no words.
ring-cli-missing-say = hoja inakosekana kwa --say
# Error printed in a terminal when --say or --listen is run other than by a keyboard shortcut.
ring-cli-key-only = --say na --listen hufanya kazi tu kutoka kwa njia ya mkato ya kibodi

# Tip of the round button on an app's menu that removes the app.
# SAFETY: needs a human review before it ships
ring-uninstall = Ondoa programu

# Line that replaces the uninstall button while the app is being removed.
# SAFETY: needs a human review before it ships
ring-uninstalling = Inaondoa

# Line that replaces the uninstall button once the app is removed.
# SAFETY: needs a human review before it ships
ring-uninstalled = Imeondolewa

# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
ring-take-off = Ondoa kwenye pete
# Tip of the round button on the menu of an app put there by hand: it only leaves the ring.
# Shown instead of ring-take-off when the desktop has the bar.
ring-take-off-bar = Ondoa kwenye upau

# Line that replaces that button while the app is being taken off the ring.
ring-taking-off = Inaondolewa

# Line that replaces that button once the app is off the ring.
ring-taken-off = Imeondolewa

# Name of the ring's round button that opens Apps.
ring-tool-apps = Programu

# Name of the ring's round button that opens Activity.
ring-tool-activity = Shughuli

# Name of the ring's round button that opens Drives.
ring-tool-drives = Diski

# Name of the ring's round button that takes a screenshot.
ring-tool-screenshot = Picha ya skrini

# Name of the ring's round button that opens the clipboard page.
ring-tool-clipboard = Ubao wa kunakili

# Name of the ring's round button that opens the notifications page.
ring-tool-notifications = Arifa

# Name of the ring's round button that starts the magnifier.
ring-tool-magnifier = Kikuza

# Name of the ring's round button that picks a colour from the screen.
ring-tool-eye-dropper = Kichukua rangi

# Name of the ring's round button that opens the report a problem window.
ring-tool-report = Ripoti tatizo au toa maoni

# Line in the ring when the item that was pressed is not there any more.
ring-gone = Hicho hakipo tena.

# Line in the ring when nothing could open the item that was pressed.
ring-could-not-open = Trindle haiwezi kufungua hicho.

# Line in the ring while it listens to a spoken command.
ring-listening = Inasikiliza… Sema amri.

# Line in the ring while it works out what was said.
ring-working-out = Inachakata…

# Answer to the spoken command to close windows when none are open.
ring-nothing-to-close = Hakuna cha kufunga

# Answer to the spoken question what the time is: the time as 24 hour clock, then the weekday, day and month.
ring-voice-time = Ni saa { $time } tarehe { $date }

# Answer to the spoken command to change brightness when the screen has no brightness control.
ring-brightness-fixed = Mwangaza hauwezi kubadilishwa kutoka kwenye pete
# Answer to the spoken command to change brightness when the screen has no brightness control.
# Shown instead of ring-brightness-fixed when the desktop has the bar.
ring-brightness-fixed-bar = Mwangaza hauwezi kubadilishwa kutoka kwenye upau

# Answer to the spoken command for the on-screen keyboard when it is not installed.
ring-keyboard-missing = Kibodi ya skrini haijasakinishwa

# Screen reader name of the ring of open windows.
ring-open-windows = Madirisha yaliyofunguliwa

# Tip of the button on a window's menu that brings a minimised window back.
ring-window-restore = Rejesha

# Tip of the button on a window's menu that minimises it.
ring-window-minimise = Punguza

# Tip of the button on a window's menu that brings a maximised window back to its size.
ring-window-restore-size = Rejesha ukubwa

# Tip of the button on a window's menu that maximises it.
ring-window-maximise = Kuza

# Tip of the button on a window's menu that moves the window to another desktop; { $n } is that desktop's number.
ring-window-move-desktop = Hamishia kwenye eneo-kazi { $n }
# Tip of the marked button on a window's menu for the desktop the window is on; { $n } is its number.
ring-window-on-desktop = Kwenye eneo-kazi { $n }
# Tip of the ring's desktops button; { $n } is the desktop showing and { $count } how many there are.
ring-desktops = Eneo-kazi { $n } kati ya { $count }
# Tip of a button in the ring's card of desktops that goes to that desktop; { $n } is its number.
ring-desktop-go = Nenda kwenye eneo-kazi { $n }
# Tip of the button on a window's menu that stops a program that does not answer.
# SAFETY: needs a human review before it ships
ring-window-force-close = Lazimisha kufunga

# Name and screen reader name of the button in the ring that shows every app.
ring-all-apps = Programu zote
ring-bar-letters = Programu kwa herufi ya kwanza

# Name of the ring's round button that opens the power page.
ring-power = Nguvu

# Screen reader description of the ring's power button.
ring-power-spoken = Ondoka, anzisha upya au zima

# Screen reader name of the ring's results while something is typed.
ring-finding = Inatafuta { $typed }

# Screen reader name of the time and date in the middle of the ring; pressing it opens Settings, Date and time.
ring-date-time = Tarehe na saa

# Tip of the button on an app's menu that opens another window of an app already running.
ring-new-window = Dirisha jipya

# Tip of the button on an app's menu that closes its windows.
ring-close-window =
    { $n ->
        [one] Funga dirisha
       *[other] Funga madirisha yote { $n }
    }

# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
ring-star-unpin = Ondoa kwenye pete
# Tip of the star on the menu of a folder or file pinned to the ring: takes it off the ring.
# Shown instead of ring-star-unpin when the desktop has the bar.
ring-star-unpin-bar = Ondoa pini kwenye upau

# Tip of the star on the menu of a favourite app: removes it from the favourites.
ring-star-remove = Ondoa kwenye vipendwa

# Tip of the star on the menu of an app: adds it to the favourites.
ring-star-add = Ongeza kwenye vipendwa

# Screen reader name of the red button that shows why an uninstall failed.
ring-not-done = Onyesha sababu

# Note on an app's menu when the middle of the ring has no room for another favourite; the number is how many it holds.
ring-middle-full = Kikomo cha vipendwa { $n } kimefikiwa

# Choice on the ring's power page: lock the screen.
ring-power-lock = Funga

# Choice on the ring's power page: start the screensaver.
ring-power-screensaver = Kiokoa skrini

# Choice on the ring's power page: put the computer to sleep.
# SAFETY: needs a human review before it ships
ring-power-suspend = Lala

# Choice on the ring's power page: hibernate.
# SAFETY: needs a human review before it ships
ring-power-hibernate = Hifadhi na uzime

# Choice on the ring's power page: log out.
# SAFETY: needs a human review before it ships
ring-power-log-out = Ondoka

# Choice on the ring's power page: restart the computer.
# SAFETY: needs a human review before it ships
ring-power-restart = Anzisha upya

# Choice on the ring's power page: turn the computer off.
# SAFETY: needs a human review before it ships
ring-power-shut-down = Zima

# Line in the ring when a spoken or typed power choice needs a click to confirm.
# SAFETY: needs a human review before it ships
ring-power-only-click = Bofya ili kuthibitisha.

# Line in the ring when something other than the person tried to shut the computer down.
ring-power-only-own = Zima kwa kipanya au kibodi ya kompyuta yenyewe.

# Line in the ring when the power page closed because a program pressed a key.
# SAFETY: needs a human review before it ships
ring-power-closed = Ukurasa wa nguvu ulifungwa kwa sababu programu ilituma mbonyezo wa kitufe.

ring-startup-add = Anza ukiingia

ring-startup-remove = Acha kuanza ukiingia

# Help for the option that opens the shortcut list, or closes it when it is showing.
ring-cli-shortcuts = Onyesha au ficha orodha ya njia za mkato za kibodi (Super na K, isipobadilishwa kwenye Mipangilio)

# Tip on the app menu's red button when removing the app did not work.
ring-uninstall-failed = Haikuweza kuondoa programu.

# Shorter name of the Sound and video piece of All apps, for when the full name does not fit along it.
ring-category-media-short = Sauti

# Line in the ring when a spoken command, such as turning the sound down, did not work.
ring-voice-failed = Haikuweza kuendesha amri hiyo.

# Said under the ring when sleep, log out, restart or shut down is pressed while Trindle is being installed.
ring-power-installing = Trindle inasakinishwa. Subiri hadi imalize.

# Help for the option that moves the keyboard onto the bar.
ring-cli-bar = Hamisha udhibiti wa kibodi kwenye upau, unapotumika (Super+T)

# Screen reader name of the bar.
ring-bar = Upau

# Choice on the right click of a tool in the bar's tools list: take it out of the list.
ring-bar-hide = Ficha

# Tip and screen reader name of the bar button with a spanner, which opens the list of tools; also the list's name.
ring-bar-tools = Zana
# Choice on the right click of a hidden tool in the bar's tools list: list it again.
ring-bar-unhide = Onyesha
# Tip of the eye at the top of the bar's tools list, which shows the hidden tools too, greyed; and while they show.
ring-bar-eye-on = Onyesha zilizofichwa
ring-bar-eye-off = Ficha zilizofichwa
# Said by the screen reader after the name of a hidden tool in the bar's tools list.
ring-bar-hidden-said = imefichwa

# Tip and screen reader name of the bar button with a star and a list, which opens the list of every favourite; also the list's name.
ring-bar-favourites = Vipendwa
# Tip of the button at the head of a favourite's menu with the bar: keep it on the bar as an icon, or take it off (it stays a favourite).
ring-bar-keep = Weka kwenye upau
ring-bar-take-off = Ondoa kwenye upau
# Said by the screen reader after the name of a favourite kept on the bar, in the favourites list.
ring-bar-kept-said = kwenye upau
# Red line above the bar when a tool was hidden or put back but the choice could not be saved, so the strip is as it was.
ring-bar-tools-not-kept = Haikuhifadhiwa. Upau uko kama ulivyokuwa.

# Choice on the menu of a tray icon the bar does not show: put it back on the bar.
ring-bar-add = Onyesha

# Said by the screen reader after a window's title on the bar, parted by commas: the window is in front, put away, or asking to be looked at.
ring-bar-window-front = mbele

ring-bar-window-minimised = imepunguzwa

ring-bar-window-attention = inahitaji umakini

# Tip of the button at the end of the bar's windows when they do not all fit; it opens the rest.
ring-bar-more-windows =
    { $count ->
        [one] Dirisha moja zaidi
       *[other] Madirisha { $count } zaidi
    }

# Screen reader name of the clock on the bar: the time, then the date.
ring-bar-clock = { $time }, { $date }

# Screen reader name of the bar's menu of apps.
ring-bar-menu = Programu

# Tip of the app menu button that starts the app on the second graphics card; shown only on a computer with two.
ring-other-gpu = Tumia kadi nyingine ya picha
ring-layout = Mpangilio: { $name }
