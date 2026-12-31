//! The administrator's helper never loses a failure without a reason.

use std::collections::{BTreeMap, BTreeSet};

const ELSEWHERE: [&str; 4] = ["voice/setup.rs", "common/charge.rs", "common/rfkill.rs", "common/chip_trust.rs"];
const ONLY_TESTS: [&str; 3] = ["kept.rs", "packaging.rs", "stand_in.rs"];

const THROWN: &str = "thrown away";
const EMPTIED: &str = "read as nothing";
const YES_OR_NO: &str = "read as yes or no";

const REWORDED: &str = "said in other words";

const KEPT: &[(&str, &str, &str, &str)] = &[
    ("admin/driver.rs", "asker", EMPTIED, "a caller pkexec gives no user number is refused and told so"),
    ("admin/driver.rs", "going", REWORDED, "a version dpkg cannot place as the same or newer is said to have changed, and nothing is taken off"),
    ("admin/driver.rs", "put_back", EMPTIED, "a package list that is not there names no file, so nothing is spared for it: what was not shown is taken out"),
    ("admin/driver.rs", "sha_of", REWORDED, "a copy that cannot be opened is not the one shown, and nothing is installed"),
    ("admin/driver.rs", "take_from", REWORDED, "an input that cannot be looked at or named is no plain file, and nothing is copied"),
    ("admin/driver.rs", "off_by_dpkg", YES_OR_NO, "the package's own removal steps failed, which is said, and it is taken off without them; dpkg's words are in root's log"),
    ("admin/driver.rs", "builds_gone", THROWN, "the folder above a driver's build stays when it still holds another version"),
    ("admin/bluetooth.rs", "adapters", EMPTIED, "with BlueZ's folder unreadable no bond can be checked, so every mark goes: the device is paired again, never counted unchecked"),
    ("admin/bluetooth.rs", "adapters", YES_OR_NO, "a folder name that is not an address is no adapter of BlueZ's and is passed over"),
    ("admin/bluetooth.rs", "afresh", EMPTIED, "with the kernel's list of input devices unread no other keyboard is known, so the device is never removed; a list BlueZ could not give is looked at again on the next turn, and in the end nothing is removed or the pairing says no such device"),
    ("admin/bluetooth.rs", "afresh", THROWN, "stopping the search: BlueZ stops it itself when the step's bus goes, and only radio time is lost"),
    ("admin/bluetooth.rs", "bluez", EMPTIED, "with the kernel's clocks of the boot or of bluetoothd unread, BlueZ is taken to have read input.conf as it stands, and its own setting still decides; a process whose files are gone is passed over"),
    ("admin/bluetooth.rs", "bonds", EMPTIED, "with BlueZ off the bus no Bluetooth device can type, and the keys alone are checked; root's list unread or never written holds no bond root's step made, so every mark goes"),
    ("admin/bluetooth.rs", "bonds", THROWN, "with BlueZ off the bus no bond can be swept or listed and no Bluetooth device can type; the next change of BlueZ's folder or device runs the check again"),
    ("admin/bluetooth.rs", "bonds_in", EMPTIED, "a record root's own reader refuses counts for nothing anywhere"),
    ("admin/bluetooth.rs", "bonds_in", YES_OR_NO, "a file whose name is no user id is no person's record and is passed over"),
    ("admin/bluetooth.rs", "settings_safe", EMPTIED, "input.conf's time unread: the file is taken as BlueZ read it, and its own setting still decides; a file there is none of is BlueZ's own safe defaults"),
    ("admin/bluetooth.rs", "bluez_owner", EMPTIED, "with no bus, no answer or one that is no yes or no, BlueZ's settings cannot be told: the check keeps every mark, writes no stamp and fails, so nothing Bluetooth counts"),
    ("admin/bluetooth.rs", "read_roots", REWORDED, "a file that cannot be opened, looked at or read whole is said only as there being none or it not being root's plain file; each caller refuses it or reads BlueZ's defaults only when there is none"),
    ("admin/bluetooth.rs", "device_in", EMPTIED, "a device BlueZ lists without an adapter is not found, and the pairing says no such device; a class BlueZ does not give is none, and the kind is read from the icon alone"),
    ("admin/bluetooth.rs", "drop", THROWN, "turning Pairable off as the step ends: left on, nothing pairs, as no agent answers once the step's goes"),
    ("admin/bluetooth.rs", "found_in", EMPTIED, "a device BlueZ lists without an address or adapter is no bond root could list or remove, and counts for nothing; one whose keys are unread has no digest, so it is never on root's list and is removed; a class BlueZ does not give is none, and the kind is read from the icon alone"),
    ("admin/bluetooth.rs", "has_keys", EMPTIED, "a word of the list that is no number ends it, so fewer keys are read and the device counts as no keyboard: nothing is removed"),
    ("admin/bluetooth.rs", "nodes", EMPTIED, "a field the kernel does not list reads as empty, and a device with no keys or lights listed is no other keyboard, so nothing is removed"),
    ("admin/bluetooth.rs", "pair", THROWN, "cancelling a pairing that already failed: the failure itself is what the person is told"),
    ("admin/bluetooth.rs", "power", EMPTIED, "with the kernel's list unread no Bluetooth keyboard is known to be the only one; root reads it always, so this is never reached"),
    ("admin/bluetooth.rs", "power", YES_OR_NO, "an adapter BlueZ has not shown again yet after the block came off is asked for again, and the last answer is said"),
    ("admin/bluetooth.rs", "process_start", EMPTIED, "a start time that cannot be read is no start, and BlueZ is taken to have read input.conf as it stands"),
    ("admin/bluetooth.rs", "radio_switch_settled", YES_OR_NO, "a path no C string can hold is no device of the kernel's, and holds no access list"),
    ("admin/bluetooth.rs", "read_info", EMPTIED, "BlueZ's file unreadable, a link, or not root's is no bond, so nothing counts: fails closed"),
    ("admin/bluetooth.rs", "text_of", EMPTIED, "a property BlueZ does not give reads as empty: the icon then counts nothing, the address no adapter"),
    ("admin/bluetooth.rs", "yes", EMPTIED, "a property BlueZ does not give reads as no: not paired, so the device is paired afresh"),
    ("admin/update_end.rs", "updaters_of", EMPTIED, "a process that ended while the list was read, or a /proc that cannot be listed, is no updater at work: there is then nothing to wait for"),
    ("admin/update_end.rs", "updaters_of", YES_OR_NO, "the same: a folder in /proc whose owner cannot be read has gone"),
    ("admin/boot_menu.rs", "remake_with", EMPTIED, "update-grub that said nothing is told as the tool having failed, by name"),
    ("admin/boot_menu.rs", "package_run_or_menu", YES_OR_NO, "dpkg's lock is already refused when this is asked, so a boot menu lock that cannot be opened changes only which busy words are said, never whether the step runs"),
    ("admin/boot_menu.rs", "switch", EMPTIED, "the folder above a fixed path always exists; the fallback is never taken"),
    ("admin/auto_login.rs", "auto_login_user", EMPTIED, "a login screen file that cannot be read starts nobody by itself, so the switch shows off; turning it on then says the file is missing"),
    ("admin/auto_login.rs", "login_account", EMPTIED, "a name with no account is taken as root's number, which is refused as a system account, so it is never set"),
    ("admin/auto_login.rs", "shell_of", YES_OR_NO, "a name that cannot be asked about has no shell, so the account is refused as one that cannot log in"),
    ("admin/chip_repair.rs", "boot_disk", EMPTIED, "a disk for /boot that cannot be found stops the repair before anything is made, which is said"),
    ("common/chip_trust.rs", "empty_settings", YES_OR_NO, "a settings file that cannot be read after making is not the empty one, so the repair stops, says so and records nothing"),
    ("common/chip_trust.rs", "image_made", YES_OR_NO, "a kernel that cannot be looked at is not a packaged plain file, so the image beside it is not vouched for: the repair stops and says so"),
    ("common/chip_trust.rs", "leads_to_menu", YES_OR_NO, "a small menu file that cannot be read is not taken as the one grub-install writes: the repair stops and says so, or another system's fallback is refused"),
    ("common/chip_trust.rs", "lower", EMPTIED, "a path with no name of its own (never one read from a folder) matches no folder or file Trindle keeps, so nothing is kept by it"),
    ("common/chip_trust.rs", "real", EMPTIED, "a path outside the computer's root is kept as it is, which no package vouches for, so the repair stops and says so"),
    ("admin/chip_repair.rs", "started_first", EMPTIED, "boot settings that cannot be read are not Trindle's first, so the repair stops before anything is made and says why"),
    ("common/chip_trust.rs", "of", YES_OR_NO, "a firmware size that cannot be read is taken as 64-bit, as the installer takes it"),
    ("common/chip_trust.rs", "vouched", EMPTIED, "a package check that cannot be made vouches for nothing: Repair stops and says so"),
    ("admin/chip.rs", "after_repair", YES_OR_NO, "a disk with no chip key that opens it, or one that cannot be read as this computer's, gets no word of the next start; the repair itself has worked and is said"),
    ("admin/chip.rs", "approvable", EMPTIED, "a start whose files or log cannot be read is never approved, which is said as the start-up files having changed"),
    ("admin/chip.rs", "add_password", YES_OR_NO, "a chip slot whose key does not open the disk is only tried past; when none does, the step fails as the chip not set up"),
    ("admin/chip.rs", "add_password", REWORDED, "the tools' own words name steps the person never sees; they are told the chip could not be set up, and the disk is as it was"),
    ("admin/chip.rs", "code_link", EMPTIED, "a time zone file that cannot be read is taken as a clock kept in UTC, and the clock's offset is kept again at each start and shutdown"),
    ("admin/chip.rs", "code_link", REWORDED, "the chip tools' own words name steps the person never sees; they are told the chip could not be set up"),
    ("admin/chip.rs", "lines", REWORDED, "a password that cannot be read is said as none given; the reason would only name a pipe"),
    ("admin/chip.rs", "move_on", REWORDED, "the chip tools' own words name steps the person never sees; they are told the chip could not be set up, and the older way is still there"),
    ("admin/chip.rs", "password_set", EMPTIED, "a PIN line that is not text is no PIN, which is said as the PIN being the wrong shape"),
    ("admin/chip.rs", "password_set", THROWN, "the new password's file is removed at once; the folder it is in goes with the room, and only root can enter it; and the new password is set whether or not this start is kept for the move, which every later start tries again and the card shows"),
    ("admin/chip.rs", "prove_password", EMPTIED, "a proof that cannot be read is no proof: the new slot is taken away again and that is said"),
    ("admin/chip.rs", "resealing", REWORDED, "the chip tools' own words name steps the person never sees; they are told the chip could not be set up"),
    ("admin/boot_menu.rs", "chip_step", THROWN, "keeps the chip's record of the start-up files; one that fails changes nothing else, and the next change of the boot menu does it again"),
    ("admin/chip.rs", "answered", THROWN, "the password fed to a tool that stopped early: the tool then ends badly, and that is said"),
    ("admin/chip.rs", "answered", EMPTIED, "a test's stand-in that prints nothing; never on the computer"),
    ("admin/chip.rs", "checked", EMPTIED, "a count of wrong passwords that cannot be read is taken as all used, so it only ever waits more"),
    ("admin/chip.rs", "noted_disk", REWORDED, "a disk that cannot be opened by its UUID is the disk having changed since the start, which is said"),
    ("admin/chip.rs", "password_and_pin", EMPTIED, "a PIN line that is not text is no PIN, which is said as the PIN being the wrong shape"),
    ("admin/chip.rs", "password", REWORDED, "a password that cannot be read is said as none given or as the wrong one; the reason would only name a pipe"),
    ("admin/chip_tests.rs", "the_password_is_taken_exactly_or_not_at_all", YES_OR_NO, "a test's own check that bad input is refused"),
    ("admin/said.rs", "watched", THROWN, "after the tool has ended and its pipes have closed there is nobody left to tell that the wait is over"),
    ("admin/said.rs", "watched", YES_OR_NO, "not a failure: nobody listens any more once the pipes have closed; how the tool ended was said before"),
    ("admin/said.rs", "listen", THROWN, "with nobody listening any more a line of a program left running is only read, and is not the tool's"),
    ("admin/said.rs", "failed", EMPTIED, "with no words to give a reason, the tool is said to have failed"),
    ("admin/said.rs", "without_login", EMPTIED, "not a failure: where an address has no space, path or query, it goes on to its end"),
    ("admin/said.rs", "read_line", YES_OR_NO, "a pipe that fails ends the reading as its end does; how the tool ended is what is said"),
    ("admin/install_gap.rs", "taken", EMPTIED, "with dpkg's lock file not there to open dpkg asks for its lock itself, and says so when it cannot have it"),
    ("admin/mod.rs", "apt_share", EMPTIED, "a line of apt's that is not a figure is not progress; only the filling ring is fed from it"),
    ("admin/mod.rs", "reading", EMPTIED, "a command that only reads and cannot run says nothing: the rehearsal of the update and the look at DKMS come after it succeeded, and are not made to fail for it"),
    ("admin/shares.rs", "mount_args", YES_OR_NO, "the answer is the question: whether the last word of a share's name reads as an address, refused as a name"),
    ("admin/accounts.rs", "valid_name_ok", YES_OR_NO, "the answer is the question: Settings asks whether a name would be taken, before it calls the helper"),
    ("admin/accounts.rs", "group_members", YES_OR_NO, "a group's name that cannot be a C string has no members; only ever asked of the fixed word sudo"),
    ("admin/accounts.rs", "login_defs", EMPTIED, "the ordinary uids: where login.defs cannot be read, Debian's own 1000 to 60000 stand, which only ever refuses more"),
    ("admin/accounts.rs", "uid_bounds", EMPTIED, "the ordinary uids: where login.defs does not say, Debian's own 1000 to 60000 stand, which only ever refuses more"),
    ("admin/accounts.rs", "password_from", EMPTIED, "not a failure: the line with or without its line end"),
    ("admin/accounts.rs", "password_from", REWORDED, "a line that cannot be read from the helper's input is no password given, and that is the refusal said"),
    ("admin/accounts.rs", "delete", EMPTIED, "who is asking: unknown, nobody is taken for the one being deleted, and deluser's own answer is carried"),
    ("admin/accounts.rs", "delete_checked", THROWN, "ends the person's sessions first; someone not logged in has none, and deluser's answer is the one carried"),
    ("admin/flatpak_kept.rs", "holds_something", YES_OR_NO, "a folder of Flatpak apps that is not there or cannot be listed holds no app that needs Flatpak put back; Flatpak is then left as it is, which is what the computer had"),
    ("admin/flatpak.rs", "homes", EMPTIED, "a passwd file that cannot be read names no home to look for Flatpak apps in; Flatpak is then not put back, which is what the computer had"),
    ("admin/flatpak.rs", "people_in", EMPTIED, "a passwd line with no readable number or too few fields is no account of a person, so there is no home of theirs to delete from"),
    ("admin/machine.rs", "charge_limit_with", THROWN, "switches the start-up service off; left on with its file gone it sets charging to full, which is what was asked"),
    ("admin/firewall.rs", "apply", EMPTIED, "who is let through, read at every start and after every change: a list that cannot be read lets no plugin through, so the firewall only keeps more out"),
    ("admin/firewall.rs", "adopt_unrecorded", YES_OR_NO, "run by the package as root with nobody to tell: a plugin whose files cannot be read is left without a port record and opens nothing, as before the update, and allowing it again in Settings records it"),
    ("admin/firewall.rs", "approved_now", EMPTIED, "the ports each plugin was approved for, read at every start and after every change: a record that cannot be read approves no plugin, so the firewall only keeps more out; approving or closing one reads it honestly (approved_kept)"),
    ("admin/firewall.rs", "parse_approved", EMPTIED, "a line of the record that is no approval is left out, and a plugin without one opens nothing"),
    ("admin/firewall.rs", "firewall_rules", EMPTIED, "the ports opened by hand, read at every start and after every change: a list that cannot be read opens no port, so the firewall only keeps more out; changing the list itself reads it honestly (firewall_port)"),
    ("admin/packages.rs", "tidy", THROWN, "marks the programs Trindle replaced as no longer chosen; unmarked they only stay, and what is removed is carried"),
    ("admin/packages.rs", "installed_version", EMPTIED, "no version is an answer of its own, and the step that needs one refuses without it (apt_upgrade_debian_at)"),
    ("admin/packages.rs", "is_installed", YES_OR_NO, "a package dpkg cannot be asked about is left out of the tidying, which removes nothing by mistake"),
    ("admin/updates.rs", "driver_off", EMPTIED, "no file is no driver that failed: the hook writes it only when a build failed"),
    ("admin/tailscale.rs", "tailscale_on", EMPTIED, "who is asking: turned into the refusal on the same line"),
    ("admin/tailscale.rs", "tailscale_set", YES_OR_NO, "tried again while the service wakes; the last answer is the one carried"),
    ("admin/dns.rs", "turn_on", THROWN, "asks NetworkManager to read its files again, which one not running does as it starts"),
    ("admin/dns.rs", "turn_on", YES_OR_NO, "whether Tailscale is running: it decides only whether it is told to leave DNS alone"),
    ("admin/dns.rs", "turn_on", EMPTIED, "not a failure: no lines of NetworkManager's to write"),
    ("admin/dns.rs", "point_resolv", YES_OR_NO, "whether resolv.conf is there to keep a second name for; one that is not has nothing to keep"),
    ("admin/dns.rs", "dns_off", YES_OR_NO, "whether each thing dns_on made is there to undo, and whether Tailscale is running to be told"),
    ("admin/dns.rs", "dns_off", EMPTIED, "the network's own list of servers, to stand in; with none readable an empty one is written and the network writes it again"),
    ("admin/dns.rs", "dns_off", THROWN, "asks NetworkManager to read its files again, which one not running does as it starts"),
    ("admin/dns.rs", "dns_allow", THROWN, "empties systemd-resolved's memory so the site opens at once; unemptied, it opens when the old answer runs out"),
    ("admin/sources.rs", "use_source", THROWN, "reads the lists again once a source that failed is taken away; the failure said is the one that caused it"),
    ("admin/sources.rs", "after", YES_OR_NO, "a second copy of the source a vendor's package adds: one that stays only has apt remark on it"),
    ("admin/sources.rs", "after", THROWN, "the lists read again after that, and a program's picture for the list of programs: it runs without"),
    ("admin/sources.rs", "before", THROWN, "asks a vendor's package not to add its own source; if it does, `after` takes it away"),
    ("admin/sources.rs", "remove", YES_OR_NO, "which services and packages are there to stop and purge; none found, none are, and the purge's answer is carried"),
    ("admin/sources.rs", "remove", THROWN, "stops a service of a program purged next, clears what it brought in and two files nothing reads once it is gone"),
    ("admin/snapshots.rs", "number", EMPTIED, "turned into the refusal on the same line"),
    ("admin/snapshots.rs", "root_place", EMPTIED, "which disk and subvolume the system is on: unknown, the step refuses in its own words and changes nothing"),
    ("admin/snapshots.rs", "unmount_top", THROWN, "lets go of the disk's top once the step is over; left mounted it is in nobody's way until the next start"),
    ("admin/snapshots.rs", "copy_snapshot", THROWN, "clears what an earlier restore left; it is followed by a step whose failure is carried"),
    ("admin/snapshots.rs", "undo", THROWN, "clears the copy made here once the restore has failed; the failure that caused it is the one carried"),
    ("admin/snapshots.rs", "finish", YES_OR_NO, "whether the old system and its snapshots are there to move; what is there is moved and a failure to move it is carried"),
    ("admin/snapshots.rs", "finish", THROWN, "the restored system's empty snapshots folder, which the real one is moved over; were it not empty that move fails and is carried"),
    ("admin/snapshots.rs", "put_in_place", YES_OR_NO, "whether this disk can swap two folders at once; if not, the older way runs and its failures are carried"),
    ("admin/snapshots.rs", "top", EMPTIED, "not a failure: a path made here always has a folder above it"),
    ("admin/snapshots.rs", "aside_name", EMPTIED, "not a failure: a path made here always has a last part"),
    ("admin/snapshots.rs", "forget_in", YES_OR_NO, "each system set aside that would not go is gathered, named and said at the end"),
    ("admin/snapshots.rs", "chrono_stamp", EMPTIED, "the date in a name: without the date program the name carries the seconds since 1970 instead"),
    ("admin/snapshots.rs", "swap_stamped", YES_OR_NO, "whether the name for the system set aside is already used: used or unreadable, the restore is refused before anything is changed"),
    ("admin/sharing.rs", "group_id", EMPTIED, "a fixed word that is always a C string; with no group found one is made, and that failure is carried"),
    ("admin/sharing.rs", "setup", THROWN, "switches off Samba's servers nothing here uses; one not on the computer cannot be, and the file server is stopped at every start while nothing is shared"),
    ("admin/home_cache.rs", "all", EMPTIED, "a /home that cannot be listed, or a folder in it that cannot be looked at, is left as it is until the next look"),
    ("admin/home_cache.rs", "all", YES_OR_NO, "whether a folder is one a copy of /home holds, which only chooses between moving its cache and leaving it"),
    ("admin/home_cache.rs", "login_if", YES_OR_NO, "a mount table that cannot be read stops the login step, so a mounted cache is never mistaken for a plain folder; the next log in tries again"),
    ("admin/home_cache.rs", "at_login", YES_OR_NO, "whether home snapshots are on and possible here, which only chooses between looking at the home folder and not"),
    ("admin/home_cache.rs", "busy", EMPTIED, "a /proc that cannot be read counts as a program running, so nothing is moved"),
    ("admin/home_cache.rs", "busy", YES_OR_NO, "the answer is the question: has the person a session or a program; a process that has gone is not theirs"),
    ("admin/home_cache.rs", "consider", YES_OR_NO, "whether a folder is one a copy of /home holds, which only chooses between moving its cache and leaving it"),
    ("admin/home_cache.rs", "all_there", EMPTIED, "a folder that cannot be read counts as not all there, so the old cache is kept"),
    ("admin/home_cache.rs", "all_there", YES_OR_NO, "the answer is the question: is everything of the old folder in the new one"),
    ("admin/home_cache.rs", "discard", THROWN, "the staging folder holds only copies, the cache itself being untouched; one left behind is removed again at the next look"),
    ("admin/home_cache.rs", "leftover", YES_OR_NO, "whether an old folder is there at all, which only chooses between finishing it and nothing"),
    ("admin/home_cache.rs", "make", EMPTIED, "a home folder always has a folder above it"),
    ("admin/install_gap.rs", "read_stamp", EMPTIED, "no stamp, or a bad one, only means the update does not wait"),
    ("admin/install_gap.rs", "note", THROWN, "a note that cannot be written only means the next update does not wait"),
    ("admin/home_snapshots.rs", "now", EMPTIED, "a clock set before 1970 reads as 1970"),
    ("admin/home_snapshots.rs", "days_of", EMPTIED, "turned into the refusal on the same line"),
    ("admin/home_snapshots.rs", "folder_there", YES_OR_NO, "the answer is the question: is the folder there"),
    ("admin/home_snapshots.rs", "ensure_config", YES_OR_NO, "whether anything is where the snapshots' folder goes, which only chooses between the step and its refusal"),
    ("admin/home_snapshots.rs", "ensure_config", EMPTIED, "snapper's pattern for a config: with none to go by, the config is the lines Trindle sets, and snapper's own answers stand for the rest"),
    ("admin/home_snapshots.rs", "on", THROWN, "starts the daily timer for today; the first copy was taken just above and the timer starts itself at every start"),
    ("admin/home_snapshots.rs", "daily", YES_OR_NO, "a computer that cannot keep home folder snapshots has nothing to do each day, and that is no failure of the timer"),
    ("admin/hands.rs", "read_under", EMPTIED, "an older Trindle's file that is missing, reached through a link, not the person's own or too big carries nothing over; the choice is made again with a press"),
    ("admin/hands.rs", "clicker_was_on", EMPTIED, "a file that was not read holds no choice to carry over"),
    ("admin/hands.rs", "keep_held", YES_OR_NO, "with nobody left to be told, what this step added is taken back and it ends as failed"),
    ("admin/home_room.rs", "open_folder", EMPTIED, "a folder that cannot be opened gives no figure, and Settings then shows none rather than a wrong one"),
    ("admin/home_room.rs", "without", YES_OR_NO, "not a failure: whether a search of a sorted list found the thing"),
    ("admin/home_room.rs", "only_in_snapshots", EMPTIED, "whether the snapshots lie inside the home folders, to pass them by in the walk"),
    ("admin/read_only.rs", "after_panic", YES_OR_NO, "a record that cannot be read is not this process's opening: the watchdog and the next start close the system whoever opened it"),
    ("admin/read_only.rs", "dpkg_at_work", YES_OR_NO, "no dpkg lock file is no dpkg at work; the watchdog then closes the system, which is its job"),
    ("admin/read_only.rs", "before_dpkg", EMPTIED, "a record of who opened it that cannot be had stops no dpkg: dpkg is opened for all the same, and its post-invoke or the watchdog closes it"),
    ("admin/read_only.rs", "folder", YES_OR_NO, "a place that is not a folder here (no /opt, no /usr/local, or a link) is not one there is to lock or keep writable"),
    ("admin/read_only.rs", "leave_open", THROWN, "the record of who opened it, cleared when the lock is switched off; a number left there is read only by this same process's fault hook"),
    ("admin/read_only.rs", "local_writable", YES_OR_NO, "the table of mounts unread, /usr was not bound afresh either, so the /usr/local there was stays as it is"),
    ("admin/read_only.rs", "relock", YES_OR_NO, "the table of mounts unread binds nothing more, and each close's answer is carried; a close that went is not tried again"),
    ("admin/shares.rs", "caller", EMPTIED, "turned into the refusal on the same line"),
    ("admin/shares.rs", "addresses", REWORDED, "a name that cannot be looked up is said in mount.cifs's own words for it, which Folders reads"),
    ("admin/shares.rs", "on_own_network", EMPTIED, "the address without its network's number, which an address has at most one of"),
    ("admin/shares.rs", "on_own_network", YES_OR_NO, "what is not an address is not on the person's network, so it asks for the password"),
    ("admin/shares.rs", "source_for", EMPTIED, "a route that cannot be read is not through Tailscale, so the share asks for the password"),
    ("admin/shares.rs", "known", EMPTIED, "addresses that cannot be read are none agreed to, so the administrator is asked again"),
    ("admin/shares.rs", "gateway_mac", EMPTIED, "a gateway that cannot be read or has no hardware address yet leaves the network unnamed, so the administrator is asked again"),
    ("admin/shares.rs", "network_of", EMPTIED, "a network that cannot be named leaves the address unagreed, so the administrator is asked again"),
    ("admin/shares.rs", "saved_connection", EMPTIED, "a folder or file that cannot be read is no saved connection, so the network is unnamed and the administrator is asked again"),
    ("admin/shares.rs", "saved_connection", YES_OR_NO, "whether the file is a saved connection of root's own: anything else leaves the network unnamed, so the administrator is asked again"),
    ("admin/shares.rs", "read_list", EMPTIED, "a file that cannot be read leaves the network unnamed, so the administrator is asked again"),
    ("admin/shares.rs", "keep_known", EMPTIED, "an address whose network is not known is not kept, so it is asked for again next time"),
    ("admin/shares.rs", "mount", THROWN, "an address agreed to that could not be kept is asked for again next time; the share is open as agreed"),
    ("admin/shares.rs", "allowed", EMPTIED, "a program whose start cannot be read is not allowed, and that is the refusal said"),
    ("admin/shares.rs", "allowed", YES_OR_NO, "whether polkit said yes: anything else is the refusal said"),
    ("admin/shares.rs", "allowed", REWORDED, "the asking program could not be looked at, so the share is not opened, and that is the refusal said"),
    ("admin/shares.rs", "take", YES_OR_NO, "whether the lock file is still the one held; if not it is taken again, a few times at most"),
    ("admin/shares.rs", "read_login", REWORDED, "the login is a password: what could not be read of it is said as that and no more, so nothing of it is ever printed"),
    ("admin/shares.rs", "unmount_all", REWORDED, "turned into the refusal on the same line: what is not a number is not a user id"),
    ("admin/shares.rs", "write", THROWN, "clears a file an earlier run left under the same name; were it still there, making it new fails and is carried"),
    ("admin/shares.rs", "drop", THROWN, "removes the login's file once mount has read it; left, it is root's alone in a folder only root opens, in /run, emptied at every start"),
    ("admin/shares.rs", "smb_mount", THROWN, "an empty folder left by a mount that failed, and the unit that closes shares at logging out, which logging out does another way as well"),
    ("admin/shares.rs", "nfs_mount", THROWN, "an empty folder left by a mount that failed, and the unit that closes shares at logging out, which logging out does another way as well"),
    ("admin/shares.rs", "unmount", THROWN, "the empty folder of a share that was closed as asked, and an answer nobody waits for any more"),
    ("admin/shares.rs", "detach", REWORDED, "a path with a NUL in it can name no mount: refused as that"),
    ("admin/shares.rs", "detach_all", YES_OR_NO, "whether the wait ended before every share answered; a share that did not is counted and said, with how many"),
    ("admin/shares.rs", "unmount", YES_OR_NO, "whether the umount ended within the wait; if not, the share is cut loose and a share that still would not close is said as not answering"),
    ("admin/shares.rs", "unmount", REWORDED, "a share that would not close in time is said as the computer not answering, which is all the person can act on"),
    ("admin/shares.rs", "detach_all", THROWN, "the empty folder of a share that has closed, and an answer nobody waits for any more after the time limit; a share that did not close is carried as the failure"),
    ("admin/shares.rs", "unmount_all", YES_OR_NO, "whether pkexec ran it, which decides who it is for"),
    ("voice/setup.rs", "run", EMPTIED, "not a failure: the first word of a command, for its error's words"),
    ("voice/setup.rs", "sha256", EMPTIED, "a fingerprint that could not be taken is the empty one, which matches nothing: the download is refused"),
    ("voice/setup.rs", "installed_package", YES_OR_NO, "a build tool dpkg cannot be asked about is taken as missing, put in, and removed again afterwards"),
    ("voice/setup.rs", "build_whisper", EMPTIED, "not a failure: a fixed path always has a folder"),
    ("voice/setup.rs", "build_whisper", YES_OR_NO, "whether this version is already built; unknown, it is built again"),
    ("voice/setup.rs", "build_whisper", THROWN, "the building's own leavings in the temporary folder"),
    ("voice/setup.rs", "build_in", EMPTIED, "how many cores to build on: unknown, two"),
    ("voice/setup.rs", "fetch_model", THROWN, "the download's own leavings in the temporary folder"),
    ("voice/setup.rs", "remove", EMPTIED, "not a failure: a fixed path always has a folder"),
    ("voice/setup.rs", "install", THROWN, "an old note of build tools that cannot be taken away is read again against what is installed, so it shows nothing false"),
    ("voice/setup.rs", "remove_tools", THROWN, "the same note, taken away after the tools: one left behind is read again against what is installed"),
    ("voice/setup.rs", "tools_left", EMPTIED, "no note that can be read is no tools left behind, which is all a missing note means"),
    ("voice/setup.rs", "main", THROWN, "the prompt and the wait for a key that keep a terminal open for reading, by hand only"),
    ("admin/auto_pins.rs", "drop", THROWN, "the pins file is only a temporary; one that cannot be removed is replaced by the next run, which writes it afresh"),
    ("admin/auto_pins.rs", "pin", EMPTIED, "a preferences file that is not there is the person having none"),
    ("admin/auto_pins.rs", "pin", REWORDED, "a pins file that cannot be written is said as sources that could not be used: nothing is updated, never an unpinned run"),
    ("admin/auto_pins.rs", "trusted_in", EMPTIED, "a list of sources that cannot be read, or has no Debian host in it, gives no trusted host and the run does not happen at all"),
    ("admin/packages.rs", "firmware_each", EMPTIED, "a device's failure with no words of its own is still said as failed on its line, and the step's own outcome carries the first failure in full"),
    ("admin/updates.rs", "system_then_devices", THROWN, "each device's outcome is said on its own line as it ends and read by Apps for that device's row; the step's own outcome is the system's"),
    ("admin/updates.rs", "staged_trindle_is_newer", EMPTIED, "no archive folder, or a file of it that cannot be read, is no fetched package: nothing is installed, which is the safe side"),
    ("admin/updates.rs", "staged_trindle_is_newer", YES_OR_NO, "a version dpkg cannot call newer is not newer: the install is left for another day"),
    ("common/charge.rs", "percent_in", EMPTIED, "a battery whose level cannot be read has no level: an install by itself then waits for mains power"),
    ("common/charge.rs", "percent_in", YES_OR_NO, "a power supply that cannot be read is not the computer's battery; read only to decide whether to wait"),
    ("common/charge.rs", "batteries_in", YES_OR_NO, "which power supplies are batteries: one that cannot be read is not one, and with none the step fails in its own words"),
    ("common/charge.rs", "batteries_in", EMPTIED, "an entry of that list that cannot be read is no battery, as above"),
    ("common/charge.rs", "laptop_in", YES_OR_NO, "read by Settings to decide whether to show the page; nothing is changed by it"),
    ("common/charge.rs", "laptop_in", EMPTIED, "an entry of the list of power supplies that cannot be read is passed over; read for showing only"),
    ("common/charge.rs", "plugged_in", YES_OR_NO, "read for showing; nothing is changed by it"),
    ("common/charge.rs", "plugged_in", EMPTIED, "an entry of the list of power supplies that cannot be read is passed over; read for showing only"),
    ("common/charge.rs", "framework_held", EMPTIED, "whether a Framework's limit is waiting to be woken; unknown, nothing is woken and the batteries are told as on any laptop"),
    ("common/charge.rs", "framework_wake", THROWN, "wakes a Framework's limit; whether it is there to use is found next, and a laptop that takes the limit no way is said then"),
    ("common/charge.rs", "framework", YES_OR_NO, "whether this is a Framework; unknown, its firmware is not spoken to, as on any other make"),
    ("common/charge.rs", "tell", EMPTIED, "the firmware door's error is turned into the step's own error when there is no battery to tell, and carried back; the start point is no longer read, it is written, and a failed write is carried"),
    ("common/rfkill.rs", "state_in", YES_OR_NO, "read for showing which radios are blocked; nothing is changed by it"),
    ("common/rfkill.rs", "state_in", EMPTIED, "a radio whose state cannot be read is passed over; read for showing only"),
    ("admin/wifi_driver.rs", "blue_screen_password", EMPTIED, "not a failure: the first line of what was read, which is empty when nothing was, and an empty password is refused"),
    ("admin/wifi_driver.rs", "blue_screen_password", REWORDED, "input that cannot be read is no password given, which is said"),
    ("admin/wifi_driver.rs", "queue_key", REWORDED, "a key file that is not root's alone is no key to approve, which is said"),
    ("admin/wifi_driver.rs", "owned", REWORDED, "a file that cannot be looked at is the copy being missing, which is said; the reason would only name an error number"),
    ("admin/wifi_driver.rs", "package_of", EMPTIED, "a name with no package part gives an empty name, which no listed or installed package has, so it is only refused more"),
    ("admin/wifi_driver.rs", "rehearsed", EMPTIED, "apt's package name with no kind after a colon is the name itself; not a failure"),
    ("admin/wifi_driver.rs", "start_now", EMPTIED, "the drivers loaded now, read only to take the old ones out first; unread, none are taken out and the next start does it"),
    ("admin/wifi_driver.rs", "start_now", THROWN, "starting the driver at once is a nicety: it is installed and built, and the next start loads it, which the page says"),
];

const LINES: &str = "admin/kept_lines.txt";

fn lost(line: &str) -> Vec<&'static str> {
    let code = line.trim();
    if code.starts_with("//") {
        return Vec::new();
    }
    let has = |parts: &[&str]| code.contains(&parts.concat());
    let mut found = Vec::new();
    if has(&["let ", "_ ="]) || has(&[".ok", "();"]) {
        found.push(THROWN);
    } else if has(&[".ok", "()"]) || has(&["unwrap_or", "_default()"]) || has(&[".unwrap_or", "("]) || has(&["unwrap_or", "_else("])
        || has(&[".flat", "ten()"]) || has(&["map_while(", "Result::ok)"]) {
        found.push(EMPTIED);
    }
    if has(&[".is_", "ok()"]) || has(&[".is_", "err()"]) || has(&["is_ok", "_and("]) || has(&["let ", "Ok("]) || has(&["Err", "(_)"]) {
        found.push(YES_OR_NO);
    }
    if has(&["_err(", "|_|"]) || has(&[".or_", "else(|_|"]) {
        found.push(REWORDED);
    }
    found
}

fn defines(line: &str) -> Option<&str> {
    let rest = line.trim_start();
    let rest = rest.strip_prefix("pub(crate) ").or_else(|| rest.strip_prefix("pub(super) ")).or_else(|| rest.strip_prefix("pub ")).unwrap_or(rest);
    let name = rest.strip_prefix("fn ")?;
    Some(&name[..name.find(['(', '<']).unwrap_or(name.len())])
}

fn findings(text: &str) -> (Vec<(String, Vec<&'static str>, String)>, Vec<usize>) {
    let (mut all, mut bare) = (Vec::new(), Vec::new());
    let end = text.find("\nmod tests {").unwrap_or(text.len());
    let mut function = String::new();
    let mut above = "";
    for (n, line) in text[..end].lines().enumerate() {
        if let Some(f) = defines(line) {
            function = f.to_string();
        }
        let ways = lost(line);
        if ways.contains(&THROWN) && !above.starts_with("//") {
            bare.push(n + 1);
        }
        if !ways.is_empty() {
            all.push((function.clone(), ways, line.trim().to_string()));
        }
        if !line.trim().is_empty() {
            above = line.trim();
        }
    }
    (all, bare)
}

fn files() -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(crate::common::source::path_of("admin")).unwrap().flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.ends_with(".rs") && !ONLY_TESTS.contains(&n.as_str()))
        .map(|n| format!("admin/{n}")).collect();
    all.extend(ELSEWHERE.iter().map(|f| f.to_string()));
    all.sort();
    all
}

#[test]
fn each_way_of_losing_a_failure_is_seen() {
    let line = |parts: &[&str]| parts.concat();
    assert_eq!(lost(&line(&["    let ", "_ = run(&[\"systemctl\", \"enable\", unit], None);"])), [THROWN]);
    assert_eq!(lost(&line(&["    std::fs::remove_file(path)", ".ok", "();"])), [THROWN]);
    assert_eq!(lost(&line(&["let text = std::fs::read_to_string(hosts).", "unwrap_or", "_default();"])), [EMPTIED]);
    assert_eq!(lost(&line(&["let out = Command::new(\"date\").output()", ".ok", "()?;"])), [EMPTIED]);
    assert_eq!(lost(&line(&["for line in lines.", "map_while(", "Result::ok) {"])), [EMPTIED]);
    assert_eq!(lost(&line(&["if std::fs::remove_file(&p)", ".is_", "ok() {"])), [YES_OR_NO]);
    assert_eq!(lost(&line(&["if ", "let ", "Ok(out) = Command::new(\"systemctl\").output() {"])), [YES_OR_NO]);
    assert_eq!(lost(&line(&["let n = text.parse()", ".ok", "().filter(|n| run(n)", ".is_", "ok());"])), [EMPTIED, YES_OR_NO]);
    assert!(lost("    run(&[\"systemctl\", \"enable\", unit], None)?;").is_empty());
    assert!(lost("    gone(&at(charge::STATE)).map_err(|e| format!(\"It will come back: {e}\"))?;").is_empty());
    assert!(lost(&line(&["    // ", "let ", "_ = old();"])).is_empty());
    let bare = line(&["fn step() {\n    let ", "_ = run(&[\"a\"], None);\n}\n"]);
    let thrown = |what: &str| ("step".to_string(), vec![THROWN], line(&["let ", "_ = ", what, "();"]));
    assert_eq!(findings(&bare), (vec![("step".to_string(), vec![THROWN], line(&["let ", "_ = run(&[\"a\"], None);"]))], vec![2]));
    let said = line(&["fn step() {\n    // Only tidying.\n    let ", "_ = run(&[\"a\"], None);\n}\n"]);
    assert_eq!(findings(&said), (vec![("step".to_string(), vec![THROWN], line(&["let ", "_ = run(&[\"a\"], None);"]))], Vec::new()));
    assert_eq!(lost(&line(&["    apt_run(&argv)", ".or_", "else(|_| {"])), [REWORDED]);
    assert_eq!(lost(&line(&["    rfkill::unblock(radio).map", "_err(", "|_| rfkill::refused_words(radio))"])), [REWORDED]);
    assert_eq!(lost(&line(&["    text.parse().map", "_err(", "|_| \"That is not a number.\")?;"])), [REWORDED]);
    assert!(lost("    apt_run(&argv).or_else(|first| again(first))").is_empty());
    assert!(lost("    run(&[\"a\"], None).map_err(|e| format!(\"It failed: {e}\"))?;").is_empty());
    assert!(lost("    write_source(id).and_then(|_| run(&[\"apt-get\", \"update\"], None))").is_empty());
    let twice = line(&["fn step() {\n    // Only tidying.\n    let ", "_ = a();\n    // And this.\n    let ", "_ = b();\n}\n"]);
    assert_eq!(findings(&twice).0, [thrown("a"), thrown("b")]);
}

#[test]
fn a_failure_lost_in_the_place_of_another_is_seen() {
    let line = |parts: &[&str]| parts.concat();
    let before = line(&["fn step() {\n    // Only tidying.\n    let ", "_ = run(&[\"systemctl\", \"daemon-reload\"], None);\n}\n"]);
    let after = line(&["fn step() {\n    // Only tidying.\n    let ", "_ = run(&[\"apt-get\", \"-y\", \"install\", name], None);\n}\n"]);
    assert_ne!(findings(&before).0, findings(&after).0);
}

fn more_in<'a>(one: &'a [(String, String, String)], other: &[(String, String, String)]) -> Vec<&'a (String, String, String)> {
    let mut left: BTreeMap<&(String, String, String), usize> = BTreeMap::new();
    for line in other {
        *left.entry(line).or_insert(0) += 1;
    }
    one.iter().filter(|line| match left.get_mut(line) {
        Some(n) if *n > 0 => {
            *n -= 1;
            false
        }
        _ => true,
    }).collect()
}

#[test]
fn the_helper_drops_no_failure_that_is_not_on_the_list() {
    let (mut found, mut bare) = (BTreeSet::new(), Vec::new());
    let mut lines: Vec<(String, String, String)> = Vec::new();
    for file in files() {
        let text = std::fs::read_to_string(crate::common::source::path_of(&file)).unwrap();
        let (all, uncommented) = findings(&text);
        for (function, ways, line) in all {
            for way in ways {
                found.insert((file.clone(), function.clone(), way));
            }
            lines.push((file.clone(), function, line));
        }
        bare.extend(uncommented.into_iter().map(|n| format!("{file}:{n}")));
    }
    let listed: BTreeSet<(String, String, &str)> = KEPT.iter().map(|(f, func, way, _)| (f.to_string(), func.to_string(), *way)).collect();
    assert_eq!(listed.len(), KEPT.len(), "a place is on the list twice");
    let new: Vec<_> = found.difference(&listed).collect();
    assert!(new.is_empty(), "the helper loses a failure here: carry it back and say it, or add the place to KEPT \
            in admin/kept.rs with why losing it changes nothing the person was told: {new:#?}");
    let gone: Vec<_> = listed.difference(&found).collect();
    assert!(gone.is_empty(), "these are on the list in admin/kept.rs and no longer in the helper: {gone:#?}");
    assert!(bare.is_empty(), "a result thrown away has no comment over it saying why: {bare:#?}");
    for (file, function, _, why) in KEPT {
        assert!(why.len() > 20, "{file}, {function}: the reason is to say why, not only that");
    }
    let kept = std::fs::read_to_string(crate::common::source::path_of(LINES)).unwrap();
    let said: Vec<(String, String, String)> = kept.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| {
        let mut parts = l.splitn(3, '\t');
        let mut part = || parts.next().unwrap_or_else(|| panic!("{LINES}: a line is to be a file, a function and a line of code, with a tab between: {l:?}")).to_string();
        (part(), part(), part())
    }).collect();
    let (new, gone) = (more_in(&lines, &said), more_in(&said, &lines));
    assert!(new.is_empty() && gone.is_empty(), "the helper loses a failure on a line that has not been looked at, or a line that was is gone or changed. \
            Decide each new line as any other, then bring {LINES} up to date.\nIn the helper and not on the list: {new:#?}\nOn the list and not in the helper: {gone:#?}");
}
