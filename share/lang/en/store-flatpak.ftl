# The page shown before a Flatpak program is installed, with what it will be able to reach.
# Headline over the page; the source of the program is given.
store-fp-headline-from = Install { $name } from { $host }?
# Headline over the page for a program that has been downloaded.
store-fp-headline = Install { $name }?
# Name of the card that lists what the program will be able to reach.
store-fp-card = Access
# Tooltip of the round button that leaves without installing.
store-fp-cancel = Cancel
# The main button.
store-fp-install = Install
# Said while Flatpak is being asked what the program wants.
store-fp-reading = Reading what it asks for…
# Red words when what the program asks for could not be read.
store-fp-unread = Trindle couldn't read what it asks for.
# Red words after Install was pressed once for a program whose list could not be read.
store-fp-unread-again = Press Install again to continue.
# Said when the program is already on this computer; the name is given.
store-fp-have = { $name } is already installed.
# Said when the program asks to reach nothing outside its own box.
store-fp-none = Nothing outside its own box.
# Each line below is one thing the program will be able to reach.
store-fp-network = Internet and local network
store-fp-x11 = Windows of other apps, and what is typed in them
store-fp-sound = Sound and microphone
store-fp-devices = Camera and all plugged-in devices
store-fp-input = Game controllers and other input devices
store-fp-kvm = Fast virtual machines
store-fp-shm = Shared memory
store-fp-usb = USB devices
store-fp-canbus = CAN bus devices
store-fp-cups = Printers
store-fp-multiarch = Running 32-bit programs
store-fp-escape = Run any program on the computer
# A reference that also adds a second place to get apps from, named by its address.
store-fp-adds-source = Add { $host } to the app sources
# Last line, when the program asks for more than the lines above say.
store-fp-other = Plus other settings
store-fp-bluetooth = Bluetooth devices
store-fp-smartcard = Smart cards
store-fp-ssh = SSH keys
store-fp-gpg = GPG keys
store-fp-devel = Debugging tools, which let it watch and control programs it starts
store-fp-session-bus = Every program running in the session
store-fp-system-bus = Every service on the computer
# A place the program can open and change; the place is given, as below.
store-fp-files = Open and change { $what }
# The same for a place it can only look at.
store-fp-files-read = Look at { $what }
store-fp-where-host = every file on the computer
store-fp-where-system = the computer's system files
store-fp-where-home = the whole home folder, hidden files included
store-fp-where-path = the folder { $path }
# A program on your session that it can talk to; the name is given.
store-fp-talk = Talk to { $name }
# A service the program runs on your session.
store-fp-own = Run the service { $name }
store-fp-talk-system = Talk to the system service { $name }
store-fp-own-system = Run the system service { $name }
# Said in red when Install failed and taking the program out again failed too.
store-fp-undo-failed = It may be partly installed.
# Said in red when a bundle could not be copied for a safe read.
store-fp-copy-failed = Trindle couldn't copy the file to read it safely.

# Headline over the page opened for a Flatpak file on a computer where Flatpak is not installed; name is the file's name.
store-fp-off-headline = { $name } needs Flatpak
# Name of the card on that page.
store-fp-off-card = Flatpak
# The one line on that page: why nothing in the file was read or installed.
store-fp-off-why = Flatpak isn't installed, so nothing in the file can be read or installed.
# The main button on that page; it opens the Software sources page, where Flatpak is switched on.
store-fp-off-go = Open Flatpak switch
