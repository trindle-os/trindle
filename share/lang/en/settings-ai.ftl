# Settings: the AI programs page (src/settings/panels/ai_programs.rs).

## The AI programs page (src/settings/panels/ai_programs.rs)

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = AI programs
# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ai programs claude codex cursor gemini aider agent fence sandbox private folders share ssh keys token sudo
# Headline of the AI programs page.
settings-ai-note = The fence keeps AI programs away from personal files. For example, it stops a manipulated program from collecting bank statements and sending them out. The protection has limits and is not guaranteed. It can still be bypassed by a determined program, a flaw in the computer's software, an approved request or a shared folder.
# Red words when a change to the fence could not be made.
settings-ai-not-changed = Couldn't change the setting. Try again.
# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Saved
# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Choose a folder to share
# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = Couldn't make the key. Try again.
# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Only listed sites
# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Remove site
# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com
# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Add site
# Heading of the line for adding a site.
settings-ai-add-site = Add a site
# Heading of the card that limits the network of AI programs.
settings-ai-network = Network
# Help text of the Network card (the information button).
settings-ai-network-about = When off, AI programs use the network as normal. When on, they reach only the sites below, over https, and the fence has no network of its own. A program's tools must use the proxy settings they're given. Add the AI service's site, and any package source an install needs.
# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Keep fenced
# Under the fence switch when it is off.
settings-ai-fence-off = The fence is off. AI programs can now see everything the user can see.
# Heading of the card with the fence switch.
settings-ai-the-fence = The fence
# Help text of The fence card (the information button).
settings-ai-fence-about = AI programs can still use the system. Instead of the home folder, they use an empty private folder, which is kept between runs. Only shared folders appear in it. They can't see other programs, the session, keys or passwords. A program started in some other way, not by a name on the list, isn't fenced.
# Label of the switch that fences one AI program: its name is { $name }.
settings-ai-fence-name = Fence { $name }
# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = Remove { $name }
# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = Use existing folder for { $name }
# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Use existing folder
# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude
# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Add a program
# Help text of the AI programs card (the information button).
settings-ai-programs-about = The programs start inside the fence. If Use existing folder is off, a program starts with a fresh private folder. Each program logs in separately, inside the fence.
# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = Nothing is shared
# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Read only
# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Remove folder
# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Read only
# Tip of the button that shares a folder, and heading of its line.
settings-ai-share-folder = Add folder
# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Shared folders
# Help text of the shared folders card (the information button).
settings-ai-shared-about = Other folders in the home folder stay private. Hidden folders, and folders that contain keys, passwords or mail, can never be shared. A shared folder is available the next time the program starts.
# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Remove computer
# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local
# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Add computer
# Heading of the line for adding a computer.
settings-ai-add-computer = Add a computer
# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Add the key to each computer: { $key }
# Tip of the button that makes a key for AI programs.
settings-ai-make-key = Make the key
# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Make a key
# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Computers (ssh)
# Help text of the ssh card (the information button).
settings-ai-ssh-about = Inside the fence, ssh connects through Trindle, using its own key and only for the computers listed. AI programs never see personal keys.
# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Remove key
# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = NAME=value
# Tip of the button that gives AI programs a key.
settings-ai-give-key = Add key
# Heading of the line for adding a key.
settings-ai-add-key = Add a key
# Heading of the card listing keys given to AI programs.
settings-ai-keys = Keys
# Help text of the keys card (the information button).
settings-ai-keys-about = AI programs never get the keys and tokens in the session, only keys added to the list.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = No AI programs installed
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = Program isn't installed. Check the name.

## Copy of Claude (src/settings/panels/ai_programs.rs, claude_backup.rs)

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Copy of Claude
# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Saves Claude's folders and settings, and any project folders added, in one dated file in the Claude backups folder. Login details are left out. Claude must not be running. Files it would replace are kept beside the new ones.
# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Save a copy
# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = Restore newest copy
# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Add project folder
# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Remove
# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Choose a project folder
# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = Working
# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = Couldn't finish. Try again.
# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Done. { $count } files weren't included.
# Red words when Claude is running.
settings-ai-backup-running = Claude is running. Close it and try again.
# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Another copy is being saved or restored. Try again later.
# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Nothing to save or restore
# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = That copy can't be used. Nothing was changed.
# Red words when there is too much to save.
settings-ai-backup-too-much = Too much to save. Remove some project folders, then try again.
# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = Couldn't add the folder. Choose another.
