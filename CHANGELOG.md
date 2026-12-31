# Changelog

Newest first, in plain words.

## 0.9.5 (beta 5, 31 December 2026)

A fresh install from the new image is recommended for beta 5, rather than updating beta 4.

### New

- The Welcome has Firefox ticked to begin with and installs it unless it is unticked, also when the Welcome is closed early or there is no network yet. It is installed once: removed later, it does not come back.
- The few switches that let another program act as the person ask for the administrator's password every time, in Trindle's own password box, which names the act and what it is done to: switching on read aloud or the on-screen keyboard, counting a keyboard or mouse a program made as a real one, pairing or removing a Bluetooth device or making the computer visible, letting a plugin control the mouse and keyboard, and sharing a folder with AI programs. Cancel or a wrong password does nothing, and a red line says why.
- Read aloud, the on-screen keyboard and a keyboard or mouse counted as a real one are kept in a record only the administrator's step writes, as the password is given, so no program can switch them on by writing a file. Switching them off asks for nothing. Any switched on before this update start off: switch each on again, with the password. Super, Alt and S still start read aloud, but its presses count as the person's own only once it is switched on in Settings.
- An app in its sandbox cannot take the names Firefox and other common programs receive links and files on, nor one given to another sandboxed app.
- An app installed under the name of a removed one gets none of the files that were picked for that one.
- A Bluetooth keyboard counts as the person's own only once Trindle itself pairs it, behind the administrator's password, and it is given the code Trindle shows over everything and typed on it over a pairing protected from a device in the middle. A mouse counts for its pointer alone once Trindle pairs it; other devices never count. Only the administrator's step can pair, remove, answer a pairing or make the computer pairable or visible; no other program can, and no Bluetooth setting a program changes makes a device count. Any bond Trindle's step did not make, such as one the kernel makes for a program's own Bluetooth connection, is removed as soon as it appears. The password box names the kind of device and the name the device gives itself, and the pairing is refused if either changed since. A device removed and paired again by anything else, even on the same address, no longer counts. Until a device counts it types as a keyboard a program made does and cannot press protected buttons, except that it always types and clicks into the administrator's password box and anywhere on the login and lock screens, so a computer with no other keyboard is never locked out. Devices paired before this update start off not counting: Pair on the line in Settings pairs them again, with the device in pairing mode first. Pairing a device that types again needs another keyboard connected and the code shown on the screen, and never removes a device not yet in pairing mode. Bluetooth is not switched off while one of its keyboards is the only one. An older keyboard or mouse is taken only over an encrypted link. An old keyboard that asks for a PIN, or a keyboard paired with an older kind of code, still types but does not count: a device can work such a code out.
- A keyboard or mouse a program made is counted as a real one by its maker and model, never by its name.
- No program can block Bluetooth: only the administrator's steps write the radios' switch, and switching Bluetooth on in Settings or the ring takes any block off with no password. No program can block, distrust or rename a paired Bluetooth device either, and one blocked before is unblocked.
- At the login and lock screens and in the password box, a Bluetooth keyboard or mouse that does not count types only if Trindle paired it. A wireless receiver or a mouse that lists keyboard keys no longer passes for another keyboard when a Bluetooth keyboard is paired again or Bluetooth is switched off.
- The record of what counts as a person's own hands is readable by that person alone, not by others sharing their group.
- A phone, headset or other device Trindle paired no longer types at the login and lock screens. If Trindle cannot finish checking the pairings, for example on a full disk, no Bluetooth device counts until a check finishes.
- Bluetooth's settings are Trindle's own files, so BlueZ updates no longer ask about changed settings files.
- Settings' and the keyring's password checks use a list of steps of their own: only the account's own password, never an empty one, and nothing else the login screen runs.
- The password box for a pairing shows the kind of device and its address first and whole, and cuts a long name instead. A long folder is cut in the middle, so its end shows.
- Sharing a folder with AI programs, or letting them write in one, asks for the password in Settings and from Folders too, and the AI program's request window keeps drawing while the box is up.
- A plugin is given control or sharing of the mouse and keyboard only once the password is given, never while the box is up.
- An administrator's password is no longer kept for five minutes: each change that needs one asks again.
- The administrator password box says what it is for in plain words: the action and the thing, such as Update 3 Debian packages: claude-desktop, vlc, curl, Remove gimp or Mount Media share. A program that gives only a path is named by its program and what the action is.
- Plugins: a plugin can ask for a small button kept above the windows. Trindle draws it, shows what the plugin is doing, and keeps the place it is dragged to. It is off until allowed.
- Plugins: a plugin can ask to type its words into the window in use, for ten minutes after its button is pressed. It never sees what is typed, and it cannot press Enter. It is off until allowed.
- Settings, Hardware, Security chip: a computer whose disk the chip opens the older way moves to the chip's new way with the disk password; where it has a PIN shorter than 6 digits, the start that moves it asks for a new PIN of 6 to 12 digits. A forgotten disk password can be replaced from Settings only while the disk is still on the chip's older way, before it has moved. On the new way each new kernel or start-up loader asks for the disk password once, then the chip unlocks again; the card says so beside Move. After a change outside an update, or a change to the firmware or a card's driver, Use the chip again approves the start with the disk password. A firmware change is approved only at a second press, and the card says that without a firmware update or a new card someone may have tampered with the computer.
- A computer updated from beta 4 keeps opening as before. It moves to the chip's new way once the disk password has been typed in Settings, Hardware, Security chip, or a new one set there: the start after that moves the disk, with nothing typed. An administrator is told by a notification at log in, until it is closed; pressing it opens Settings, Hardware. Where a start-up file changed between the two, each start asks for the disk password and says why, until Use the chip again in Settings moves the disk. Beta 4 has no chip PIN, so no computer moves with one.
- Settings, Hardware, Security chip: a computer with a PIN can show a code for a phone's authenticator app, as a QR code and as letters to type, so the start screen's changing code can be checked against the phone. Showing it again makes a new one.
- The restart box says when the next start asks for the disk password, after an update to the kernel or the boot loader. Settings, Hardware, Security chip says it too, and so does the boot menu switch in Settings, Power once it has made a new menu.
- Apps, Updates: an Auto update switch above Security updates, on for every new install. Once a day, quietly and with no password, Debian's packages, the apps and plugins go in by themselves; only Debian's own sources and Trindle's are used, never a third party's. Trindle's own update is fetched by day and goes in early at the next boot, before the login screen, from what was fetched and never fetching, and only on mains power or a battery at 50% or more. The package scripts queue service starts without waiting while that install runs. Firmware never does, and what is held back stays held.
- Motion: everything that opens, closes or changes size moves gracefully over one time and one easing from the style sheet, with nothing that snaps: windows glide as they fill the screen, half of it or the whole of it and back, desktops slide aside, the level pill and the lock screen fade, every card and menu over the ring fades in and out, notifications fade in, grow, slide and fade out, and pages and search results in Apps fade in. Reduce motion ends each at once.
- Bar: a bar along the foot of the screen in place of the ring, chosen on the stick's first window, while installing or in Settings.
- With the bar, no page, Help topic or message speaks of the ring, and with the ring none speaks of the bar, in every language.
- One icon and one word for each action everywhere: Remove takes a thing off a list, Delete destroys it, Uninstall is for programs alone in the ring and Apps, Cancel backs out of a question and Close shuts a window; Forget and Clear are gone, the Clipboard, Apps, Discover, Preview, Keep both, Check for faults and a drive's Switch off have icons of their own, and a drive's eye shows what it does, in every language.
- Trindle has its own mouse pointer, in a normal and a big set. The GNOME icon set is no longer installed.
- No GTK and no GNOME program is installed with Trindle. Six small library packages of the GNOME family remain (gsettings-desktop-schemas, glib-networking and libsoup), because Debian's xdg-desktop-portal package needs them; nothing in Trindle uses them. Flatpak is a choice: the installer asks Yes or No, and Apps has a switch under Software sources. Switched off, it is removed completely with its apps, their data and everything it brought with it.
- The stick starts on computers with a 64-bit processor and 32-bit UEFI firmware, and installs there on a whole disk (not beside another system). Tried in a virtual machine, not yet on such a computer.
- An app from Debian's list in Apps goes in a box of its own, as a downloaded .deb does, with no administrator's password and nothing put on the whole computer.
- The login screen's on-screen keyboard is Trindle's own.
- Security fixes still install every day, but nothing stays in memory all day to guard them, and mobile broadband starts only when a modem is plugged in. Together that frees about 43 MB.
- The bar has a menu that rises out of it like a folder tab, favourites, a button for each open window, tools that can be hidden, the battery, notifications and the clock.
- The bar's menu has a letter line from A to Z. Pointing at a letter shows the apps that begin with it, and letters with no app are greyed.
- Favourites on the bar are dragged along it to a new place, and the ring's order follows.
- The bar's power button opens Lock, Sleep, Log out, Restart and Shut down in a small tab over the button, in one line. With the bar, nothing opens at a login.
- Windows, favourites, tools and tray icons on the bar have right-click and long-press menus. Tray menus say Hide or Add to the bar.
- The bar has a tray strip with three dots for the icons not shown.
- Super and T bring the keyboard onto the bar, and the Menu key opens each button's menu.
- With more than one screen, the bar can be on every screen, on the main screen or on one chosen screen. Each bar lists its own screen's windows.
- A window that wants attention carries a dot on the bar.
- Up to nine desktops: Settings, The ring chooses how many. Super, Ctrl and an arrow step between them, and Shift takes the front window along.
- A row of dots on the level pill shows which desktop is showing. The ring has a desktops button, and a window's menu has a row that moves the window.
- Settings, Display has Main screen. Apps open on the chosen screen, which is remembered by its maker, model and serial, or on the screen the pointer is on.
- Settings lists each touch screen and pen device under Display, with a choice of which screen it goes to.
- Apps finds Debian's own desktop apps beside Flathub and AppImageHub. One is installed or removed for everyone after the administrator's password.
- Apps lists Optional extras, with Install and Remove for the assistant connection.
- The first time an app is opened, a window beside it lists what it is allowed, each with its switch. It comes again only when an update brings the app more.
- An app that does not open in its sandbox asks whether to turn the sandbox off for that app. Yes opens it and is remembered; No leaves it closed. The switch is in Apps, Permissions too, and the app's settings stay either way. Flatpak cannot turn its sandbox off, so an app from Flathub gets everything Flatpak can allow instead. Removing the app takes that back, and no backup holds it.
- Settings, AI programs has a card that saves an AI program's folders, settings and chosen project folders in one dated file, with sign-ins left out. One button puts the newest copy back after a strict check.
- A fingerprint reader can unlock the lock screen beside the password. Fingerprints are added and removed in Settings, Users. While a finger is added, a ring round a fingerprint grows with each touch and closes at the top when it is done.
- Settings has a Compressed memory switch, on by default.
- Settings has a switch to show or hide the boot menu. A hidden menu still comes up with Esc or after a failed start.
- A laptop with two graphics cards can start an app on the other card from its menu.
- New window in an app's menu runs the app's own new-window action where it has one.

### Changed

- The version shows only in the windows of the apps: Apps, Settings, Text, Activity and Disks, as in Folders and Help. The installer, the stick's first window, the sign-in, the Welcome, every question and every other window show none. It reads as the release's number, the build's and the word Beta, and nothing else, such as 0.9.5.134 Beta, in the corner, in Settings, About and in Apps, Updates.
- The stick's first window asks Ring or bar first, under its title: two cards, each with a picture and its name, and the one the desktop has is lit. It was a small strip in the foot.
- The installer's Flatpak question starts on Yes. Choosing No says, where the page tells what is missing, that no web browser will be installed.
- A wrong Wi-Fi password is said as Incorrect password, in the same words in the ring, the bar and Settings, and within a few seconds: the join no longer sits out its whole wait before saying only that it could not join. The box stays open for another try. A network saved before is never removed by a wrong password.
- Settings, Network says why a join failed (an incorrect password, a network not found) where it could say only Couldn't join, and the red words go when the password box is closed or opened again, or another network's box is opened.
- An app whose own icon is a PNG shows it on its badge. It showed as a plain white circle or square, in every place Trindle draws app icons.
- An app made with Electron starts from its .deb (tried with T3 Code). It ended at once with nothing on the screen, because its own inner sandbox cannot be made inside Trindle's box, and because it was not told that its screen is Wayland. The inner sandbox is now left off, for a browser's .deb too, and Trindle's box alone holds the app: a web page that breaks into it reaches everything the app is allowed and everything the app holds. In a web browser that is every site signed in to, its cookies and its saved passwords.
- The bar shows an app's new icon at once, with no restart.
- An app only added to those that can open a kind of file no longer takes the place of the usual one, in Settings, Default apps and where Trindle asks which app to use.
- A report lists touch screens with the keyboards and pointers, by name and bus.
- A report states the version as the apps show it, with the build number.
- On the ring, the Wi-Fi password box takes the keyboard as it opens, also after a search.
- A report's part about the computer lists the keyboards, touchpads, pointing sticks and mice by name and by the bus each is read over, so a touchpad fault can be read from a report. No serial numbers or addresses, and the name of a Bluetooth device is left out.
- Touchpad taps made quickly one after another each count: dragging after a tap is off to begin with, where it used to join two quick taps into a drag and spend the second tap on ending it. Settings, Keyboard and mouse, Touchpad has the switch Drag after a tap for those who use it.
- A touch on the screen no longer spoils the pointer. A finger thought still down, because its lift never came, is let go at the next touch, at a pointer press or when the screen is unplugged, and it no longer stops a press taking a window. The first press after a touch is placed afresh and is never counted as the second of a double click. The double press that opens the ring counts pointer presses and touches apart, so a stray touch between the two no longer breaks the pair.
- The compositor keeps a count of touches, lifts, cancelled and dropped touches, and of presses by kind of device, as numbers only, and a report sent by hand carries the newest line, so a lost tap can be told from one that never arrived.
- A name cut short that a program paints itself, as Folders does its files, shows the whole name in a tip on a window drawn by the graphics card as well, and the tip sits by the name.
- Look around first, on the stick's first window, is a full-size button with its words, beside Install.
- Lists of languages say English UK and English US, short enough to be read whole; a search for Kingdom or States still finds them.
- Shared folders: a computer agreed to at home is not trusted on another network that hands out the same address. The password box asks again there, on a new connection even behind the same gateway address, on a connection NetworkManager made by itself (such as the automatic wired one), on Wi-Fi with a password (anyone given a shared password can copy the network), on Wi-Fi with no password, on a sign-in (802.1X) that does not check the network's certificate and server name, on a wired connection that does not sign in, and where the network cannot be told.
- Shared folders: where a server cannot encrypt, what is sent is still signed, so it cannot be changed on the way. A share that opened without encryption says so.
- The password box reads differently for keeping the clicking aid on and for switching it off, and likewise for a plugin's mouse and keyboard choice.
- After an update, a clicking aid that was on keeps clicking, but counts as the person's own only once Keep is pressed and the administrator's password given; until then it still types a password, and presses the PIN once a real key or button has been pressed at that lock.
- The ring says and listens only for a keyboard shortcut the person pressed, and a plugin's typing turn begins only at the person's own key: no program, Trindle's own started from a command line among them, can ask for either.
- Switching the clicking helper, giving a plugin control or capture, and naming a plugin's box as Trindle's are taken only from Trindle's own parts the desktop started, known by the connection the desktop handed them, never by a look at the program.
- A press on Settings, Apps or a permission window counts as the person's only once the window has stood under the pointer, or held the keyboard, for a moment: one that comes out or comes forward under a click about to land never takes it. Settings, Apps or a plugin's question opened at another program's asking opens behind the window in use, without the keyboard.
- Opening Settings, Apps, the screenshot tool, the ring, Activity, Drives, Text, Report or the colour picker again passes its page or words to the one already open through the desktop alone, never the session bus. Opened by another program, Settings, Apps, Text, Activity, Drives, Report and the colour picker stay behind the window in use and show they want attention, whether they were open already or not. When the person's press in that program just asked, they come to the front but take no typing until clicked. When the window in use closes or is minimised, the typing goes back to the window chosen before, never to one of these until it is clicked or chosen. Raised, restored or made active by another program, one of these comes to the front without the typing; only the person's own click, Alt and Tab, or a press on its own button or entry on the bar or in the ring chooses it, as does opening it again from the ring, the bar, All apps or its own shortcut. A press on the bar or in the ring chooses only once what it lands on has stood still for 400 ms: sooner after a window opened, closed or changed, or a tray icon came or went, it only brings the window to the front. Showing the desktop and bringing the windows back never chooses one. The ring opened this way takes a press only once it has settled under the pointer. A key typed on from another window counts on Settings, Apps or the permission window only once the typing has paused. Files named to Text or Apps from a terminal are found in the terminal's folder, and Text says how many it left out when given more than it can pass on at once. The Print key's screenshot tool, and an app plugin opened from the ring, the bar, All apps, favourites, search or its own Settings page, are started as the desktop's own, so the tool shows over a full-screen window and the plugin keeps the control and capture it was allowed. Opened from Folders, a terminal, at login or by any other program, a plugin opens without them; a plugin's background part keeps what it was allowed, from login and when it is restarted, whoever asked. The leave a plugin has to take the mouse and keyboard, just after the person's press on Trindle's own, is kept in the desktop's memory, no longer in a file, and is given once for that press: a plugin's background part has none at login, or when it starts again by itself, so Flow crosses at the screen's edge from login but switches computer on request only after the person's press on its ring item or shortcut. A Trindle part another program opened starts nothing as the person's own, and a login launcher in the autostart folders starts a Trindle part as the desktop's only with words any program may ask the desktop for. Under control, the permission window says when a plugin's background part can move the mouse and type at any time.
- With Flatpak off, nothing of it is left registered for opening files: its launcher and the two file defaults are put in when Flatpak is switched on, at install or in Apps, and taken away when it is switched off. A computer that already has Flatpak keeps them through the update.
- Folders: shared folders at Tailscale addresses are checked more closely.
- Updates: an update that waits for the security chip's first setup to finish says so, and waits three minutes at most.
- The clicking helper, and a plugin's control and capture, are switched on only by a press in Settings, Apps or the permission window, and kept for the next login only with the administrator's password. A plugin's control and capture are asked for again.
- Keyboard input is better protected: the first account made by Trindle's installer moves out of the input group at the next update and from the next login. Game controllers still work. Anyone put back in the group by hand stays in.
- The updates button on the ring and the bar only opens Apps at its Updates page. Nothing installs until Install is pressed there. The button says See, not Install, and its spoken answer says how many wait.
- With the bar, every pop-up (All apps, the favourites and tools lists, the tray's three dots, battery, clipboard, notifications, desktops and power) opens when the pointer rests on its button as well as on a click. One opened by resting goes again once the pointer has left it and its button; a click or a press inside keeps it open. Each rises or fades in and out, never snapping, and none takes typing from a window until clicked. Moving from one to another sinks the first back into the bar as the next rises. Escape closes a pop-up and puts the keyboard back on the button that opened it. The lists show up to 20 rows with no scroll bar and are as wide as their longest name; every pop-up stands centred on its button; a list's right-click menu goes when the pointer leaves its row and the menu; Hide and Unhide are eye icons. Every pop-up rises from the bar in one piece, a folder tab the bar's own colour. The bar keeps any number of favourites and tools (Folders and Settings at first); those that do not fit show in their lists, and a list's button leaves the bar when everything in it is kept. Kept icons, the two list buttons and list rows can be dragged to a new place, or moved with Ctrl and an arrow.
- The bar keeps up to three favourites as icons, chosen with Keep on bar and Take off bar at the head of a favourite's menu. A star button opens a tall list of every favourite, with a grey dot on those with a window open and a pin on those kept.
- The bar's tools are in one list behind a spanner button. Right-click a tool for Hide; the eye at the top of the list shows hidden tools greyed, and right-click one for Unhide. The minus and plus above the tools and the tools' three dots are gone.
- The bar's desktops button opens its card of desktops again.
- With the bar, a letter kept from the All apps letter line makes the tab only as tall as the apps it shows, gliding there; a letter only pointed at still keeps the height, so the line never moves under the pointer.
- A notification is only as tall as its words, with no empty band above its button strip; it grows only while its Snooze choices are open. The bar's notifications card is its style sheet width and as tall as its rows, with no empty space under the last one.
- Notifications are rounded squares instead of circles, only as big as their words need: the program's icon tight above the title, then the words, then a strip along the foot, a slightly different shade, with Pin, Snooze and Copy at the left and Close at the right. The words are no smaller.
- An opened notification is only as tall as its words, with back, pin and delete at the bottom left and Close at the bottom right on one row, and the notifications list keeps less empty space between its parts.
- With the bar, one click at the very edge of the screen is the window's, so a maximised window's scroll bar works; a double click there opens All apps. The menu also opens from its button, Super, and a double click on the empty desktop.
- The bar's clipboard button no longer carries a count; the bell keeps its count of notifications waiting.
- Apps that Folders or Apps starts can use the person's folders from the start. A .deb app is given what it asks for at install, except the whole computer, which is still asked.
- A boxed app reaches the file chooser and link opening, so a picked file reaches the app wherever it is.
- Removing an AppImage removes its box, and boxes whose app is gone are cleared at login and after an update.
- An app's name sits closer under its icon in the ring and on the bar.
- A maximised or snapped window has no gap round it.
- A notification no longer shows a tooltip. A row on the notifications page opens the whole message and grows with it.
- A window is maximised, tabbed or made full screen on the screen holding most of it. A window split evenly between screens uses the first screen in the space's own order.
- Updates never run back to back. An update waits until three minutes after the last package run ended and says so, and every update asked for in that wait starts together.
- Installs run behind the person's work, with lower CPU and disk priority, and a second install waits instead of failing on the lock.
- Snapshots are no longer taken at every start, so those around software changes last longer. The boot menu's snapshot list is rebuilt once after a burst of snapshots.
- A game set to a community Proton that is gone or out of date is moved to the installed one or back to Steam's choice.
- UK English uses Bin for deleted files again.
- Wording across the whole app is plainer and shorter, with short labels, buttons that start with a verb, and warnings that say what will happen. All sixteen languages follow.
- No Saved, Changed or Added line shows after a change that already shows.

### Faster

- Logging out and shutting down no longer wait for the chime, and a service that will not stop is killed after 30 seconds.
- Apps opens from a small saved index instead of reading the whole catalogue.
- Jobs that catch up after the computer was off run behind the login, and the image has no ifupdown or e2scrub timers.
- Settings makes only the pages asked for, and the firewall's state is read off the drawing thread.
- Debian's hourly firmware refresh no longer wakes the network.

### Fixed

- A plugin allowed everything in its first window has everything: Flow lost two of its eight permissions there. What cannot be allowed is said in the window, which stays until it is answered.
- After login the pointer is in the middle of the screen, so a push to the edge crosses to the other computer straight away. In the corner, where it was, it never crossed.
- A plugin allowed both to control this computer and to share its mouse and keyboard is given both, and keeps them over a restart. Settings shows either as on only while it is; one that shows off after updating is switched on once more, with the password.
- Apps, Updates: the Auto update and Security updates switches change only once the administrator's password is given; refused, they stay as they were. The clicking aid is switched on only once its password is given; cancelled, it stays off and Settings says "Password not given".
- Choosing a file or folder works again from Settings, Apps and Screenshot's Save as.
- A .deb, AppImage or Flatpak file dragged onto Apps from another program opens as a double click on it does, on every page; an AppImage shows its warning card first.
- A file opened with Apps that it cannot install is refused in words.
- Apps: what is said about a file that was not taken has a line of its own under the search box, which keeps its width; typing, another page or a file that is taken clears it.
- An AppImage read for its name and icon is given no desktop, so it can show no window, and it stops when Apps does.
- A package opened from Folders comes out in front whether Apps is open, minimised or closed, each time without the keyboard: a click on it or Alt+Tab gives it the keyboard, so an Enter typed elsewhere never presses Install.
- A package opened by a program, with no press behind it, never takes the keyboard from the window in use.
- Installing a file opened with Apps takes two presses of its button, so that no program can get a package installed with one stray click.
- An AppImage that arrives by a drag, a command or the bus is added on the second press of Continue on its card.
- A .deb is installed from a copy Apps makes at the second press, and is refused if the file changed after it was shown.
- Disks: a double click or a held Enter no longer passes for the second press that Format, Resize and Repair ask for.
- A first start that cannot set up the security chip tries three times, writes the chip's own answer to the system log, and leaves the Security chip card in Settings, Hardware with "Use the chip again".
- Opening a .deb or a page of Apps or Settings while it is open, and the ring's key, reach the copy already running again.
- Settings switches the clicking helper again.
- Settings, Apps or a plugin's question opened from a terminal or another program opens as the desktop's own, so the clicking aid and a plugin's control and capture switch there too; with no desktop to ask, those switches are greyed and say why.
- A plugin's control and capture switch from Apps' permissions page.
- A plugin's box keeps its name again, so a plugin allowed control, capture or unlocking has them.
- An app's window keeps exactly one page gap of the style sheet between its last button and the version in the corner, at every scale, instead of a fixed distance.
- Game controllers: Sony, Nintendo, Xbox and 8BitDo pads joined by Bluetooth can be read by Steam and games, as by cable.
- Removing or reinstalling a program stops every copy of it and what it started, and waits until they are gone, however busy the computer is.
- Settings and Apps are better protected from other programs.
- Administrator approval lasts five minutes for one window. Turning automatic updates off, and opening a share outside the home network or Tailscale, ask for the password. Install all asks once.
- Notifications, the desktop portal, the Bluetooth and password agents and screen-sharing questions have tighter limits. Notifications from boxed apps show the app's own name.
- The lock screen is safer.
- Typed passwords are cleared once used.
- Programs can no longer take the front on their own.
- Windows wait behind a password or keyring question.
- Boxed apps have tighter limits.
- The firewall is tighter for the private network link and for printer and computer searches. Shared folders, printers, SSH and Flow still work over it.
- Keyboard input is better protected. 8BitDo pads still work.
- The login screen uses the screen size and key swaps of the last person to log in.
- A Wi-Fi network that could not be joined never takes a saved network and its password with it.
- Help quotes every button and message in the words the screen shows.
- A browser no longer pastes its own old words, or nothing, after a page in it tried to copy while another window was in use. A program whose copy is refused is now told so.
- The icon set chosen in Settings is followed by every Trindle program, and Folders and Help have all their icons, on a computer without Flatpak.
- Apps, Discover on a computer without Flatpak shows Debian's and AppImageHub's apps at once and no longer waits for Flathub.
- Apps: the controls in a card's heading (Update, spinner, Stop, switch) stand at the card's right edge on every card.
- Apps, Updates: the cards stand in equal columns that line up at every window width, with no empty hole between them.
- Apps, Updates: Debian's one Update button is in its card's heading and its packages are plain lines under the status, with nothing repeated, and the Plugins card says Up to date like the others, in every language.
- Apps: removing a Flatpak from a long Installed list asks under its own row, so the question is never out of sight above the list and Remove no longer seems to do nothing.
- A USB microphone plugged in before the computer starts is woken at login. Some can still be silent until they are unplugged and put back.
- A USB microphone that reports an impossibly small volume range now has its hardware level held at full and its volume set in software, from the next time it is plugged in or the computer is started.
- With System files locked turned on, apps from `.deb` files start.
- More apps from Debian and from `.deb` files start: those that need their own name on the message bus, such as Mousepad and Transmission, and those that bring their own settings, such as GNOME Calculator. Their icons are drawn too.
- Settings changed in an app from a Debian package or an AppImage are kept the next time it opens.
- Apps in a sandbox open dark on a dark desktop. Newer ones follow the highlight colour and the fonts too, and change with them while open.
- Programs written in Java, and those that calculate with BLAS or LAPACK, find them when they are installed from Debian or a `.deb` file.
- Steam and Evince are no longer refused as drivers. Only a package that is a driver or a service of the system is.
- An upgrade from beta 4 no longer removes Flatpak. Where Flatpak apps are found and Flatpak is missing, the next update puts it back.
- A program set to start at login that ends at once with an error is tried again twice, and Start at login (in Apps) says in red why it did not start.
- An app's menu opens beside its own icon in the bar's All apps, as in the ring.
- The round i of a page, a plugin or a card is always at the right-hand end of the row its name is in.
- A driver or a background service from a `.deb` file can be installed for the whole computer. A warning first says what it holds, what else changes and what could go wrong, and Uninstall takes it off again.
- A GitHub project that has only a `.deb` file can be installed, from the file's own page with its warning.
- A Debian app with a large download is no longer refused: its size is said, and Install once more fetches it.
- An app whose file or folder is gone, that was not given a file it was opened with, or that has no tray icon or file window says so. An install names the launchers it left out.
- Apps shows the size of a Flatpak app and of its update again, where a question mark stood in it.
- An app in its sandbox that wants to record asks first: Always allow, Allow, No or Never allow. Apps shows it, and turning it off there stops a recording at once. The camera has a switch of its own, off to begin with, which counts from the next opening. An app from Flathub with sound can record without asking.
- A plugin or app in its sandbox that checks its runtime folder is no longer refused.
- Talk 1.3.1 hears and speaks again. It says so when the microphone is off, missing or lost while it listens.
- Window titles, the volume and microphone display and the desktop's own notices show every language: Arabic, Urdu, Hindi, Bengali, Chinese, Japanese and Korean are written properly instead of as empty boxes, and a long Arabic title is cut at its end.
- Every question Trindle puts over the screen is one card with an edge, a shadow and even room inside, and nothing in it moves when a line is added.
- A computer on beta 3 swaps the old Crash Reports add-on for Reporting on its next update.
- A plugin installed before beta 4 keeps its network ports after an update. Flow's ports had stayed shut.
- GIMP and some other programs follow light or dark right after an update, not only at the next login.
- The ring lists windows again while the compositor from before an update still runs.
- A maximised window that leaves full screen, such as a browser after a full-screen video, is given back its room. Chromium no longer shrinks to a speck or stops drawing.
- A window that opened as big as the screen, such as a chat app, goes back to a smaller size in the middle when its own title bar is double-clicked or its own restore button is pressed, gliding there, instead of seeming to stay maximised. The same for older (X11) programs.
- The report screen no longer opens at start for crashes of test builds, and crash files from boxed programs hold less.
- A laptop's own screen goes dark and out of the arrangement with the lid shut and another screen on.
- A touch monitor or pen display works on its own screen without stretching.
- A screen whose link failed training is set up again instead of staying black.
- A projector that reports a made-up screen size no longer gets a huge scale, and a phone-sized panel keeps its sharp-screen scale.
- Crossing to another computer takes half the push, and a push at a slant counts.
- The keyring is safer, including after a password change.
- Steam keeps its 32-bit video codecs.
- Tray menus of plugins, such as Flow's, open again on the bar.
- A folder or file pinned from Folders shows on the bar within a second.
- Apps no longer ends when two results share a key, such as two AppImages from one website.
- Every microphone is woken at login, when a sound card is plugged in and after sleep, with its kept mute and level written back.
- No password ever goes through the assistant to join Wi-Fi, and app crashes stay on the machine.
- With a second screen beside a laptop's, a window whose shadow reached the other screen no longer twitches: it was told a new scale many times a second, which shifted its text and lost the pointer's shape.
- A tray icon that says it has changed many times a second, as a cloud drive does while it copies, is read once a second. The bar no longer uses a whole processor core for it.
- The bar reads the sound level when the sound system says it changed, not every two seconds.
- A program that ends no longer crashes on its way out on some graphics drivers.
- A cancelled keyring password window tells the asking program the keyring is locked, not that it is empty.
- GNOME Terminal and GTK 3 no longer come with the image. Programs that ask for a terminal get the chosen one.
- The installer's short tour shows today's Trindle: new pictures, each slide with its own, and the voice slide shows the ring or the bar, as chosen.
- The installer's account page asks for Ring or Bar, and for Flatpak, side by side. Next waits for Ring or Bar.
- The grey words in the installer's empty boxes are examples, not the label again.
- In the welcome tour, Enter joins the Wi-Fi network once its password is typed, also after leaving the step and coming back. It no longer skips the connection or installs apps unless that button is chosen.
- The installer's Ready page no longer promises a swap file on a disk too small for one.
- Buttons at the foot of Help's window keep clear space from the version under them.
- The flash drive no longer shows harmless hardware notes while it starts.
- A crash report names every part of Trindle's own code in its list of calls, not only the main program.

### Hardware

- Laptop sound jacks and microphones, Wi-Fi country rules and the NVIDIA install steps are complete.
- The brightness keys reach external screens, the keyboard light and switch screen keys work, and the screen turns with a tablet.
- A USB keyboard on a dock works at the disk password screen.
- Broadcom Wi-Fi chips get their driver from the install stick with no cable. Hardware names the chip and installs it, with Secure Boot key steps when needed.
- The installer says a laptop's BIOS may be hiding the disk, and warns that Windows must be set to AHCI first.

### Languages

- All new words are in every language, including the desktops, the bar, Apps permissions and reminder lines.
- Arabic and Urdu mirror the bar.
- A screen reader hears the bar, each window's state and the time. Every control on every Settings page has a name and role.

### Known limits

- A web browser installed from a .deb has not been tried in its box with its inner sandbox left off. Debian's own Chromium package, and a browser kept as an AppImage, are not told to leave theirs off, and may still end as they start.
- On a computer installed with the security chip, the first update asks for the disk password once at the next start, as it adds the snapshots' entry to the boot menu. Settings, Hardware says so beforehand. Later updates do not.
- The move to the chip's new way keeps no copy of the disk's old header. The disk password opens the disk whatever the chip does.
- A start that asks for the disk password cannot go on without it. Nothing is taken from the disk until a move is done. A forgotten disk password can be replaced from Settings only while the disk is still on the chip's older way, before it has moved.
- Where the boot menu's list of snapshots cannot be made for 15 minutes because software is being changed, it is made after the next snapshot. Only the system log says so.
- A window left wider than the screen after the scale is set higher or a screen is taken away keeps its size, so its buttons can lie off the right edge. Closing and opening it again fits it.
- In a Settings window narrower than about 610 points, a few buttons on Keyboard and About run past their card, and on a screen of 512 points so do the sliders of Audio, Display and Sounds and Games' Profiles.
- On a disk with no phone code, a start-up file changed by hand is met at the next start with "Normal after an update." beside the request for the disk password. Settings, Hardware says after the login that the files changed outside an update.
- On a computer with no Bluetooth adapter, Settings, Bluetooth says Bluetooth is not installed and names a command to install it, though it is installed. Nothing needs installing.
- While a copy runs, Folders does not close and takes no second paste of the same files, and does not say why. Both work once the copy ends.
- Audacity's own save window can open taller than a small screen, with Save and Cancel out of sight. Maximising the window shows them.
- In Arabic and Urdu the words read right to left, but windows are still laid out left to right.
- Flow's and Talk's own settings are in English only.
- A call app in its sandbox cannot change the microphone's volume.
- Where the bar is chosen while Talk runs, Talk's button can sit over the bar's power button. A restart puts it right.
- If Apps was started at login or by a command, a package opened from Folders may open behind it; its window is on the bar.
- More than four files dragged onto Apps at once: the first four are taken and nothing is said of the rest. Dragging the rest again takes them.
- A minimised Apps may stay minimised when Apps is started again. Its button on the bar or the ring brings it back.
- A double click or a held Enter on a Remove or Delete button passes for both of its presses, also for a partition in Disks.

## 0.9.1-beta.4 (20 November 2026)

- A report keeps words like "x<y and y>z"; only real markup is taken out of what a person types.
- The report window says that nothing is sent until Send is pressed.
- The translations no longer carry a line for a switched-off report window.

## 0.9.0-beta.1

The first beta: everything the README describes is new in it. Test versions 1.0.0 to 1.0.16 went out before it, so its package carries an epoch to sort above them.
