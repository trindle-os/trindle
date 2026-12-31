# A driver or a background service from a .deb file, installed for the whole computer: the window, the row in Installed,
# the password box and the refusals (src/store/driver.rs, src/admin/driver.rs, src/common/driver/).

# Words at the top of the .deb window for a driver or a background service.
store-driver-head = { $name } holds a driver or a background service, so it cannot run in a sandbox.
# Main button of the .deb window for a driver or a service.
store-driver-install = Install
# Heading of the warning.
store-driver-ask = Install { $name } for the whole computer?
# The warning's words, for a driver.
store-driver-warning-driver = It holds a driver, so it cannot run in a sandbox. It becomes part of the system and can read, change and delete everything on this computer. A faulty driver can stop the computer from starting.
# The warning's words, for a background service.
store-driver-warning-service = It holds a background service, so it cannot run in a sandbox. It becomes part of the system and can read, change and delete everything on this computer.
store-driver-warning-both = It holds a driver and a background service, so it cannot run in a sandbox. It becomes part of the system and can read, change and delete everything on this computer. A faulty driver can stop the computer from starting.
store-driver-row-file = File
store-driver-row-holds = Holds
store-driver-row-also = Also installs
store-driver-row-removes = Removes
store-driver-row-snapshot = Snapshot
store-driver-row-updates = Updates
store-driver-updates-none = None
store-driver-updates-source = From its own source
store-driver-also =
    { $count ->
        [0] Nothing
        [one] 1 package from Debian
       *[other] { $count } packages from Debian
    }
store-driver-nothing = Nothing
store-driver-snapshot-made = Made first
store-driver-snapshot-none = Not available
store-driver-holds-driver = Driver
store-driver-holds-service = Background service
store-driver-holds-startup = Start-up scripts
store-driver-holds-kernel = Kernel part
store-driver-holds-source = Software source
store-driver-holds-key = Signing key
store-driver-holds-setuid = Administrator program: { $file }
store-driver-holds-sudo = Sudo rule: { $file }
store-driver-holds-polkit = Permission rule: { $file }
store-driver-holds-cron = Scheduled task: { $file }
# After the first few files of one kind.
store-driver-holds-more = { $count } more
store-driver-cancel = Cancel
store-driver-go = Install
store-driver-reading = Reading the package…
store-driver-installing = Installing
store-driver-installed = { $name } is installed for the whole computer.
store-driver-restart = Restart to finish.
# Secure Boot, said before installing.
store-driver-secure-key = With Secure Boot on, this driver will not load until this computer's driver key is approved.
store-driver-secure-module = With Secure Boot on, this driver may not load.
# The snapshot could not be made.
store-driver-no-snapshot = The snapshot failed. Install without one?
store-driver-changed = The installation changed. Check it again.

# Row in Installed.
store-driver-row-driver = Driver, for the whole computer
store-driver-row-service = Service, for the whole computer
store-driver-row-both = Driver and service, for the whole computer
store-driver-row-half = Not finished
store-driver-uninstall = Uninstall
# What stays after Uninstall, said before agreeing.
store-driver-stays = Stays: { $what }
store-driver-stays-headers = Linux headers
# Said after a failed installation that had removed something.
store-driver-removed = Removed: { $what }
# The question before Uninstall.
store-driver-un-ask = Uninstall { $name }?
store-driver-un-driver =
    { $count ->
        [0] The driver is removed. The computer needs a restart afterwards.
        [one] The driver and 1 package installed with it are removed. The computer needs a restart afterwards.
       *[other] The driver and { $count } packages installed with it are removed. The computer needs a restart afterwards.
    }
store-driver-un-both =
    { $count ->
        [0] The driver and its background service are removed. The computer needs a restart afterwards.
        [one] The driver, its background service and 1 package installed with it are removed. The computer needs a restart afterwards.
       *[other] The driver, its background service and { $count } packages installed with it are removed. The computer needs a restart afterwards.
    }
store-driver-un-service =
    { $count ->
        [0] The background service is removed.
        [one] The background service and 1 package installed with it are removed.
       *[other] The background service and { $count } packages installed with it are removed.
    }

# Refusals.
store-driver-not-offered = The file holds no driver or background service.
store-driver-unreadable = The package could not be read.
store-driver-bad-path = The package holds a file path that leads outside its place.
store-driver-arch = The package is for { $arch } computers.
store-driver-trindle = The package is part of Trindle.
store-driver-essential = The package calls itself essential.
store-driver-debian-name = Debian has a package called { $name }.
store-driver-no-lists = The list of Debian's packages is missing. Check for updates first.
store-driver-removes-needed = It would remove { $name }, which the computer needs.
store-driver-changes-needed = It needs a newer { $name }. Update the computer first.
store-driver-replaces = It takes the place of { $name }.
store-driver-downgrade = It would install older versions of packages.
store-driver-elsewhere = It needs { $name }, which is not from Debian.
store-driver-overwrites = It would overwrite { $file }.
store-driver-diverts = It moves another package's files aside.
store-driver-apt = Not installable: { $why }

# Said by the administrator's helper.
store-driver-not-regular = The file could not be handed over.
store-driver-too-big = The package is too large.
store-driver-not-same = The file is not the one shown.
store-driver-snapshot-failed = The snapshot failed.
store-driver-failed = { $name } was not installed, and has been taken off again.
store-driver-build = The driver could not be built for this computer, so it has been taken off again.
store-driver-stuck = { $name } is only partly installed. Uninstall it from Installed.
store-driver-diverted = { $name } moved system files aside, so it has been taken off again.
store-driver-not-listed = That was not installed from a file.
store-driver-other-version = The installed version has changed, so it was not removed.
store-driver-takes-more = Removing it would also remove { $name }.
store-driver-left = Its own removal steps failed and were skipped. Some of its files may remain.

# The password box.
polkit-step-driver-take = Read a driver package
polkit-step-driver-install = Install { $name } for the whole computer from { $file } ({ $code })
polkit-step-driver-remove = Uninstall { $name } from the whole computer

# What the snapshot made before is called.
store-driver-snapshot-name = Before installing { $name }
