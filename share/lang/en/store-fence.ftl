# Apps: the fence AI programs run in, and the window that asks the person (src/store/fence.rs, fence_window.rs).

## The fence's settings (src/store/fence.rs)

# Red words under the box that names a program for the fence when the name cannot be used; also why a Debian package is not installed or started, when another kind of app is known by its name.
store-fence-bad-name = That isn't a program name Trindle can use.
# Red words when a fence setting could not be written to its file.
store-fence-not-saved = That wasn't saved.
# Red words when the folder chosen to share does not exist.
store-fence-no-folder = Choose a folder that exists.
# Red words when the whole home folder is chosen to share.
store-fence-whole-home = The whole home folder stays private.
# Red words when a folder that holds the home folder is chosen to share.
store-fence-holds-home = The folder contains the home folder, so it stays private.
# Red words when a folder outside the home folder is chosen to share.
store-fence-outside-home = Only folders inside the home folder can be shared.
# Red words when a hidden folder is chosen to share.
store-fence-hidden = Hidden folders always stay private.
# Red words when a folder that keeps passwords or mail is chosen to share.
store-fence-passwords = The folder has passwords or mail, so it stays private.
# Red words when a program has no folder of settings of its own to use.
store-fence-no-settings = That program has no settings folder to use.
# Red words under the box that names a site AI programs may reach, when the name is not one.
store-fence-bad-site = Type a site's name, such as api.example.com, or *.example.com for every site under that name.
# Red words under the box that names a computer AI programs may reach by ssh, when the name is not one.
store-fence-bad-computer = Type a computer's name, such as nas.local.
# Red words under the box of settings for AI programs, when a line is not NAME=value.
store-fence-bad-env = Write each as NAME=value.
# Red words under the box of settings for AI programs, when a name has no capitals.
store-fence-bad-env-capitals = Write each as NAME=value, with capitals.

## The window that asks about an AI program (src/store/fence_window.rs)

# Words above the question when an AI program asks to use a folder.
store-fence-ask-share = An AI program is asking to use the folder. It can't see it at the moment.
# Words above the question when an AI program asks to run something as the administrator.
store-fence-ask-admin = An AI program is asking to run the command as the administrator. It would run outside the fence and could see everything the account can.
# Small heading of the window that asks about an AI program.
store-fence-ai-program = AI program
# Words beside the switch that lets an AI program only read a folder, and the switch's spoken name.
store-fence-read-only = Read only
# Note under the question about a folder.
store-fence-sees-next = The program sees the folder from its next start.
# Tip of the round button that refuses a folder.
store-fence-no = Cancel
# Tip of the round button that shares a folder until the session ends.
store-fence-share-session = Share for session
# Main button that shares a folder for good.
store-fence-share-always = Always share
# Tip of the round button that refuses to run something as the administrator.
store-fence-dont-allow = Don't allow
# Main button that lets something run as the administrator.
store-fence-allow = Allow

# Said to an AI program: the command it asked to run as administrator is too long to show in full.
store-fence-ask-too-long = That command is too long to show in full, so Trindle didn't run it.

# Said to an AI program: another request is waiting for the person to answer.
store-fence-ask-busy = Another request is waiting for a response.

# Said to an AI program: the person did not allow its command.
store-fence-ask-refused = The request wasn't allowed.

# Said to an AI program that asked for a program the fence does not offer. { $name } is its name.
store-fence-not-here = { $name } is not available inside the fence.

# Said to an AI program: the command it asked for could not be started outside the fence.
store-fence-not-started = Trindle couldn't start it outside the fence.

# Said to an AI program that asked to share a folder without giving its full path.
store-fence-share-path = Enter the full path of the folder.

# Said to an AI program: the person did not share the folder it asked for.
store-fence-share-refused = The folder wasn't shared.

# Said to an AI program: the folder it asked for is shared.
store-fence-shared = Shared. The folder is available from the program's next start.

# Said to an AI program that asked for ssh without naming a computer.
store-fence-ssh-name = Name the computer to reach.

# Said to an AI program that asked for ssh to a name that is not a computer ssh may reach from the fence.
store-fence-ssh-bad = AI programs in the fence can't reach that computer with ssh.

# Said to an AI program: the ssh key for AI programs could not be made. { $why } is the reason.
store-fence-key-failed = Trindle couldn't make the key for AI programs: { $why }

# Said to an AI program that asked to run something as administrator without naming a command.
store-fence-sudo-name = Name a command to run.

# Printed by a stand-in command inside the fence when the fence cannot reach the outside. { $name } is the command.
store-fence-stand-in-gone = { $name } is not available.

# Printed by a stand-in command inside the fence for a command it does not offer. { $name } is the command.
store-fence-stand-in-outside = { $name } is not available inside the fence. Ask for it to be run outside.

# Printed by a stand-in command inside the fence when its line to the outside is missing. { $name } is the command.
store-fence-stand-in-line = { $name }: Trindle couldn't reach the fence to send the request.

# Printed by a stand-in command inside the fence when its request could not be sent. { $name } is the command.
store-fence-stand-in-unsent = { $name }: the request was not sent.

# Printed when the kernel refused the fence's file limits. { $why } is the kernel's reason.
store-fence-landlock = The fence couldn't lock down its folders: { $why }

# Printed when the fence could not start. { $why } is the reason.
store-fence-start-sockets = The fence did not start: { $why }.

# Printed when the fence could not make a private home. { $path } is the folder, { $why } the reason.
store-fence-start-home = The fence did not start: { $path }: { $why }

# Printed when an AI program starts in a folder it cannot see.
store-fence-private = Folders are private from AI programs. To allow one to work in a folder, share the folder in Settings, under AI programs.

# Printed once for each shared folder that is gone, or has a link on the way, when an AI program starts.
store-fence-share-left-out = A shared folder could not be opened safely, so it is excluded.

# Printed when the fence could not start because its system call filter could not be made.
store-fence-start-filter = The fence didn't start because Trindle couldn't set up its safety filter.

# Printed when the fence could not start because its network limit could not be set up.
store-fence-start-net = The fence did not start: the network limit could not be set up.

# Printed when the fence could not start because bubblewrap would not run. { $why } is the reason.
store-fence-start-bwrap = The fence didn't start because bubblewrap couldn't run: { $why }

# Printed when the program asked for is not found outside the fence. { $name } is its name.
store-fence-not-found = { $name } isn't on the computer outside the fence.

# Printed when the fence could not start because the kernel is too old.
store-fence-kernel-old = the kernel is older than Linux 6.12
# Reply to an AI program whose request header is too long.
store-fence-head-long = The request header is too long.
# Reply to an AI program that asks for anything but a secure connection.
store-fence-https-only = The fence only allows secure (https) connections to listed hosts.
# Reply to an AI program whose host and port cannot be read.
store-fence-bad-target = The host and port are not valid.
# Reply to an AI program asking for a host that is not on the list. { $host } is the host.
store-fence-host-refused = { $host } is not on the list of allowed hosts. Add it in Settings, AI programs.
# Reply to an AI program when a listed host cannot be reached. { $host } is the host.
store-fence-host-unreachable = Trindle couldn't reach { $host }.
# Reply to an AI program using an ssh option the fence does not allow. { $name } is the option.
store-fence-ssh-option = The ssh option { $name } is not allowed in the fence.
# Reply to an AI program using an ssh flag with no value. { $flag } is the letter.
store-fence-ssh-needs-value = The ssh flag -{ $flag } needs a value.
# Reply to an AI program using an ssh flag with a value that is not allowed.
store-fence-ssh-flag-value = The ssh flag -{ $flag } { $value } is not allowed in the fence.
# Reply to an AI program using an ssh flag that is not allowed. { $flag } is the letter.
store-fence-ssh-flag = The ssh flag -{ $flag } is not allowed in the fence.
# Reply to an AI program asking ssh to reach a computer that is not on the list.
store-fence-ssh-host-refused = { $host } is not on the list of allowed computers. Add it in Settings, AI programs.
# Reply to an AI program using a sudo option the fence does not allow. { $kind } is the command, { $option } the option.
store-fence-sudo-option = { $kind } { $option } is not available in the fence.
