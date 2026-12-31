# Words of the administrator's helper (trindle-admin), which Settings and Apps show when a step behind the administrator's password fails or is refused. The 'usage:' lines it prints to its maker, and the words it hands to other programs to read, are not here.

## Accounts and passwords (src/admin/mod.rs)

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = That login name can't be used.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = That login name is too long.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = There's no person called { $name }.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } is a system account, so Trindle hasn't changed it.

# Red words in Settings when no password reached the helper that sets it.
admin-password-none = No password was given.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
admin-password-short =
    { $n ->
        [one] The password needs at least { $n } character.
       *[other] The password needs at least { $n } characters.
    }

# Red words in Settings when a new password has a line break in it.
admin-password-line-break = A password can't have a line break.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } already exists.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
admin-user-only-admin = { $name } is the only administrator, so they must stay an administrator.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = The account that is logged in can't be deleted.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
admin-delete-picture-kept = Trindle deleted { $name }'s account, but couldn't remove their login screen picture: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = That picture is too large.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = That isn't a picture Trindle made.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle couldn't give the login screen access to the pictures folder: { $why }

## Language, computer name and charging (src/admin/mod.rs)

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = That isn't a language name.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle couldn't read Debian's list of languages: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian doesn't recognise the language { $code }.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = A computer name can only use letters, numbers and hyphens. It can be up to 63 characters long and can't start or end with a hyphen.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = The charging limit is on for now, but it is lost when the computer is switched off: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = Charging to full is on for now, but the limit applies again the next time the computer starts: { $why }

## The boot menu (src/admin/boot_menu.rs)

# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = The boot menu can't be changed while the computer is running from a snapshot. Restart it normally first.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = No boot menu that Trindle can change.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = The boot menu is already being changed. Try again shortly.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle couldn't save the boot menu choice: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = Making the boot menu took too long, so it was not changed.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle couldn't make the boot menu: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

## Sharing and plugins through the firewall (src/admin/mod.rs)

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
admin-sharing-still-on = Other computers can still connect, because Trindle couldn't switch sharing off: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = That isn't a plugin ID.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = There's no such person.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = There's no folder for that person.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle couldn't save the list of allowed plugins: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = There's no such plugin.

## Updates, apps, firmware and Tailscale (src/admin/mod.rs)

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = Nothing was updated. Trindle couldn't tell which version of itself is installed, so it couldn't leave its own update out.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = Installing the updates

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = Waiting a few minutes after the last update

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = Tidying up

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Installing Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = That isn't a package name.

# Red words when the package to remove is not installed.
admin-package-not-installed = That package isn't installed.

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = Not installed, because it would remove { $list }.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = That isn't one of the extras.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = Not removed, because it would also remove { $list }.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = Couldn't remove { $place }: { $why }
# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = { $name }'s home folder isn't their own, so Flatpak's data in it was not changed.
# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = { $name }'s home folder couldn't be opened, so Flatpak's data in it was not changed: { $why }

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = That isn't a device fwupd knows.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle can't tell who asked to switch on Tailscale.

## Blocking sites and tools it runs (src/admin/mod.rs)

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = Blocking didn't start in time.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = Blocking isn't fully off: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle couldn't restore { $path }: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = That isn't a site name.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = There's no such server.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } stopped before it had all it needed, so the job isn't finished: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } failed.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
admin-file-not-removed = Trindle couldn't remove { $path }: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = Nothing was changed, because Trindle couldn't read { $path }: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle also couldn't restore the previous state: { $problem }

## Snapshots of the home folder (src/admin/home_snapshots.rs)

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = That length of time isn't one of the choices.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle can't find the home folder snapshots.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = There's a file where the folder for home folder snapshots should be.

## Shared folders on other computers (src/admin/shares.rs)

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle can't tell who asked.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = It only runs through pkexec.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = Not a valid computer name.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = Not a valid shared folder name.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = That isn't a computer's address.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = Not a valid shared folder path.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = Only the person's own shared folders can be closed here.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = No shared folder is open there.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Something has changed { $path } since Trindle set it up, so nothing is connected there.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } has changed since Trindle set it up.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = There are too many shared folders open.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } isn't installed. It is provided by Debian's { $package } package.

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle couldn't read the login details.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle couldn't read what is mounted: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = A program is still using something in the folder. Close the program, then try again.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = That computer isn't answering. The shared folder closes at log out.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = Administrator password required for a computer outside the local network.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = Administrator password required for a computer not used before.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = That isn't a user ID.

## Sharing folders from this computer (src/admin/sharing.rs)

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle couldn't create the sambashare group.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Getting Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = Setting up sharing

# Red words in Settings when a sharing password is set before sharing is set up.
admin-sharing-not-set-up = Sharing isn't set up yet. Share a folder first.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = The computer is still visible on the network: { $why }

## Snapshots of the system (src/admin/snapshots.rs)

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = That isn't a snapshot number.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = Taken in Settings

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle couldn't tell which disk the system is on.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = The system isn't in a Btrfs subvolume of its own, so Trindle can't swap it for a snapshot.

## Extra software sources and their programs (src/admin/sources.rs)

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
admin-key-fetch = Trindle couldn't get the signing key from { $url }.

# Red words in Apps when the address given for a signing key gave back something else.
admin-key-invalid = That address didn't send back a signing key.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = The signing key from { $url } does not match the known key. Nothing was added.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = Nothing was changed, because Trindle couldn't read { $path }: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = Getting its signing key

# Second line of the progress while a source is added.
admin-step-adding-source = Adding it and reading its list

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle couldn't use the source. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle couldn't use the source, so it removed it again. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = { $user } can't switch it on or off yet: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle couldn't start it for { $user }: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
admin-source-claude-kvm = Trindle couldn't let { $user } use virtual machines, which Cowork needs: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
admin-source-docker = Trindle couldn't let { $user } use it without a password: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } is installed, but Trindle couldn't finish setting it up: { $why }


# Line of the progress while a program is installed.
admin-step-installing-it = Installing it

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = That isn't one of the ready-made sources.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } isn't made for that kind of computer ({ $arch }).


# Last line of the progress while a program is installed.
admin-step-setting-up = Setting it up

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = Each address must be a plain web address that starts with https://.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = The suite and components must be plain words.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = That isn't a package name.

# First line of the progress while a source and its program are taken away.
admin-step-removing = Removing it

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = Reading the lists again

# Red words in Apps when the source to remove was not added by Trindle.
admin-source-not-ours = Only sources that Trindle added can be removed here.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = The source is still there: { $why }

## Restoring a snapshot (src/admin/snapshots.rs)

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
admin-snapshot-missing = Snapshot { $n } isn't on the disk.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
admin-restore-not-ready = Nothing was changed, because Trindle couldn't get the snapshot ready. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
admin-restore-aside = Trindle couldn't set the current system aside: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
admin-restore-stranded = The current system is now called { $aside } instead of { $sub }, and the computer won't start until it is called { $sub } again: { $why }

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = The snapshot is in place, and the computer starts from it. Trindle couldn't finish tidying up the old system and tries again when the computer next starts: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
admin-restore-snapshots-across = Trindle couldn't move the snapshots across: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
admin-restore-in-place = Trindle couldn't put the snapshot in place: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle couldn't update the list of systems that were set aside: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
admin-restore-not-removed = Trindle couldn't remove { $names }.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = Removed, no longer needed: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = Not all updates were installed. Kept back: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = The { $feature } is off because its driver ({ $driver }, DKMS) will not build for the new Linux kernel yet.
admin-driver-off = The driver ({ $driver }, DKMS) will not build for the new Linux kernel yet. Features that need it are off.
# Said once after the drivers that are off.
admin-driver-off-rest = The kernel and the rest of the update were installed.
# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = virtual camera
# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

## Broadcom's Wi-Fi driver put in from the copy on this computer (src/admin/wifi_driver.rs)

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = The Wi-Fi driver copy isn't on the computer.
# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = Not installed, because { $path } could have been changed.
# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = Not installed, because the copy of the Wi-Fi driver is damaged.
# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = Not installed, because it would also need { $list } from the internet.
# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = The copy of the Wi-Fi driver is for another Linux kernel. Connect a cable, or a phone by USB, then open More.
# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = The Wi-Fi driver can't be built for the current kernel, so it was removed again.
# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = With Secure Boot on, the driver only works once Trindle is installed. Install Trindle, then install the driver there.
# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = Use only letters and numbers, up to 64.
# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = The driver's key isn't on the computer. Install the driver first.

admin-language-in-use = { $code } is the language the computer starts in, so it can't be removed.
# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = No split-lock slowdown to switch off.
# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle couldn't find that drive, or it's the system drive.
# The drive could not be closed where it was open.
admin-games-drive-busy = The drive is in use. Close any files or programs on it, then try again: { $why }
# Another software change has the read-only system open.
admin-system-busy = Another software change is under way. Try again when it has finished.
# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = Nothing was changed, because Trindle couldn't unlock the system: { $why }
# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle couldn't lock the system again. It is locked at the next start: { $why }
# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle couldn't keep /usr/local writable: { $why }
# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = Only root can run it, and not through pkexec.
# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Needs Btrfs.

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = At most { $most } ports can be open.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle couldn't save the list of open ports: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = The firewall is still on: { $why }
# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = The plugin now asks for other network ports than the ones allowed. Allow it again to open them.
# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = A program can only be added for the person who asks.
# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = Another restore has just used the same name. Wait a few seconds, then try again.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle couldn't disconnect { $path }: { $error }
# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [one] 1 shared folder didn't respond, so it's still connected. It's disconnected when the computer shuts down.
       *[other] { $n } shared folders didn't respond, so they're still connected. They're disconnected when the computer shuts down.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle couldn't switch off the swap file { $path }: { $why }
# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle couldn't switch the swap file { $path } back on: { $why }
# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } isn't one of the system's swap files.
# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle won't use the swap file { $path }, because others could change or read { $why }.
# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle couldn't find where the swap file is now. Waking from hibernation may not work.
# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = Hibernation works again after a restart.
# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = The chip is already being set up. Wait for that to finish.
# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = Incorrect disk password.
# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = Too many incorrect passwords. Try again in a minute.
# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = The chip unlocked the disk at the last start, so no action is needed.
# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = The disk has changed since the computer started. Restart, then try again.
# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = The security chip wasn't found. Switch it on in the BIOS, then try again.
# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = The tool that sets up the chip, clevis, isn't installed.
# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = The disk has no free key slot.
# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = The chip couldn't be set up. The disk still opens with its password.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = Start-up files don't match the installed packages, so nothing was repaired.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = Start-up files can't be repaired from a snapshot. Restart normally first.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = The fallback start-up folder holds another system's loader, so nothing was repaired.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = The BIOS starts something other than Trindle first, so nothing was repaired.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = The BIOS loads a driver or program from a disk before Trindle, so nothing was repaired.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = Start-up files changed outside an update, so the chip wasn't set up.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = This start didn't use the current start-up files. Restart, then try again.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = The BIOS loads a driver or program from a disk before Trindle, so the chip wasn't set up. Turn that off in the BIOS, then restart.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = This start isn't Trindle's usual one, so the chip wasn't set up. The disk still opens with its password.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Secure Boot is off, so the chip wasn't set up. Turn it on in the BIOS, then restart.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Secure Boot's keys changed, so the chip wasn't set up.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = The chip no longer opens the disk, so a forgotten password can't be replaced.
# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = The PIN must be 6 to 12 digits.

## Compressed memory (src/admin/zram.rs)

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = No compressed memory that Trindle can change.
# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = Compressed memory couldn't be switched on: { $why }
# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = Compressed memory couldn't be switched off: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = A security update was still installing after { $seconds } seconds, so the computer shut down without waiting any longer.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Flatpak apps are open: { $list }. Close them first, then switch Flatpak off.
# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = These packages were not installed before Flatpak was switched on, and are still installed: { $list }.
# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Couldn't read the list of packages installed before Flatpak was switched on, so the packages that remain installed weren't checked: { $why }
# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = a drive or a share is mounted inside it

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = Nothing was updated. Where updates come from could not be read.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } can't log in, so Trindle hasn't changed it.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = Automatic login couldn't be set. The login screen's settings are missing.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = Automatic login is already set another way, so Trindle hasn't changed it.

## A person's cache folder as a subvolume of its own (src/admin/home_cache.rs), said in the log

admin-cache-changed = Files in { $path } changed while being copied, so nothing was moved.
admin-cache-kept = { $path } was kept: not everything in it is in the new folder.
admin-cache-refused = { $path } was not changed: it is a link, a mount or not the person's own folder.
admin-cache-failed = The cache of { $name } was not made a subvolume: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = Incorrect PIN.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = The new password works. The old one could not be removed.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = Device changed since it was shown. Nothing was paired.

# Red words when pairing again, or switching Bluetooth off, would leave no keyboard connected.
admin-bt-only-keyboard = Only keyboard connected. Connect another keyboard first.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = Put the device in pairing mode first. Nothing was removed.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = No screen to show the pairing code on. Nothing was removed.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = Bluetooth is open to other programs. Nothing was paired.
