# machine translated (Swahili), not yet reviewed by a person.

# Red words in Settings when a new person's login name has letters, digits or marks that are not allowed.
admin-login-invalid = Jina hilo la kuingia haliwezi kutumika.

# Red words in Settings when a new person's login name is longer than 32 letters.
admin-login-too-long = Jina hilo la kuingia ni refu mno.

# Red words in Settings when the account asked about does not exist. { $name } is the login name.
admin-user-none = Hakuna mtu anayeitwa { $name }.

# Red words in Settings when the account asked about is the system's own and not a person's. { $name } is the login name.
admin-user-system = { $name } ni akaunti ya mfumo, kwa hiyo Trindle haijaibadilisha.

# Red words in Settings when no password reached the helper that sets it.
# SAFETY: needs a human review before it ships
admin-password-none = Hakuna nenosiri lililotolewa.

# Red words in Settings when a new password is too short. { $n } is the fewest letters allowed.
# SAFETY: needs a human review before it ships
admin-password-short =
    { $n ->
        [one] Nenosiri linahitaji angalau herufi { $n }.
       *[other] Nenosiri linahitaji angalau herufi { $n }.
    }

# Red words in Settings when a new password has a line break in it.
# SAFETY: needs a human review before it ships
admin-password-line-break = Nenosiri haliwezi kuwa na mstari mpya.

# Red words in Settings when the login name chosen for a new person is taken. { $name } is the login name.
admin-user-exists = { $name } ipo tayari.

# Red words in Settings when the only administrator is asked to stop being one. { $name } is the login name.
# SAFETY: needs a human review before it ships
admin-user-only-admin = { $name } ndiye msimamizi pekee, kwa hiyo lazima abaki msimamizi.

# Red words in Settings when a person tries to delete the account they are signed in to.
admin-delete-self = Akaunti iliyoingia haiwezi kufutwa.

# Red words in Settings when an account was deleted but its picture on the login screen could not be removed. { $name } is the login name; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-delete-picture-kept = Trindle imefuta akaunti ya { $name }, lakini haikuweza kuondoa picha yake ya skrini ya kuingia: { $why }

# Red words in Settings when the picture chosen for the login screen is too big.
admin-picture-large = Picha hiyo ni kubwa mno.

# Red words in Settings when the picture chosen for the login screen is not one Trindle made.
admin-picture-not-ours = Hiyo si picha iliyotengenezwa na Trindle.

# Red words in Settings when the folder of login pictures could not be opened to the login screen. { $why } is the system's reason.
admin-picture-folder = Trindle haikuweza kuipa skrini ya kuingia ufikiaji wa folda ya picha: { $why }

# Red words in Settings when the language chosen has a name that cannot be one.
admin-language-invalid = Hilo si jina la lugha.

# Red words in Settings when Debian's list of languages could not be read. { $why } is the system's reason.
admin-language-list = Trindle haikuweza kusoma orodha ya lugha ya Debian: { $why }

# Red words in Settings when the language chosen is not one Debian knows. { $code } is the language's code.
admin-language-unknown = Debian haitambui lugha { $code }.

# Red words in Settings when the computer name typed is not allowed.
admin-hostname-invalid = Jina la kompyuta linaweza kutumia herufi, namba na vistari tu. Linaweza kuwa na hadi herufi 63 na haliwezi kuanza wala kuishia na kistari.

# Red words in Settings when the 80% charging limit is on but could not be kept for the next start. { $why } is the system's reason.
admin-charge-limit-lost = Kikomo cha kuchaji kimewashwa kwa sasa, lakini hupotea kompyuta ikizimwa: { $why }

# Red words in Settings when charging was set to full but the limit could not be taken off for good. { $why } is the system's reason.
admin-charge-limit-returns = Kuchaji hadi kujaa kumewashwa kwa sasa, lakini kikomo hurudi kompyuta itakapowashwa tena: { $why }

# Red words in Settings when a radio's block would not come off. { $words } is why; { $said } is what the system added.
admin-radio-refused = { $words } { $said }

# Red words in Settings when the switch that lets other computers connect could not be put off. { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-sharing-still-on = Kompyuta nyingine bado zinaweza kuunganisha, kwa sababu Trindle haikuweza kuzima kushiriki: { $why }

# Red words in Settings when a plugin's id is not one.
admin-plugin-id-invalid = Hiyo si ID ya programu jalizi.

# Red words in Settings when the person a firewall step is for is not known.
admin-person-unknown = Hakuna mtu kama huyo.

# Red words in Settings when the folder of the person a step is for is not known.
admin-person-folder-unknown = Mtu huyo hana folda.

# Red words in Settings when the list of plugins let through the firewall could not be kept. { $why } is the system's reason.
admin-plugins-list-not-kept = Trindle haikuweza kuhifadhi orodha ya programu jalizi zilizoruhusiwa: { $why }.

# Red words in Settings when the plugin a firewall step is for was not found.
admin-plugin-not-found = Hakuna programu jalizi kama hiyo.

# Red words in Settings and Apps when Debian's updates were not installed because Trindle's own version could not be read.
admin-update-version-unknown = Hakuna kilichosasishwa. Trindle haikuweza kujua ni toleo gani lake lililowekwa, kwa hiyo haikuweza kuacha sasisho lake lenyewe.

# First line of the progress while Debian's updates go in.
admin-step-installing-updates = Inaweka masasisho

# Progress line while an update waits a few minutes after the last one finished, so two never run back to back.
admin-step-waiting-last-update = Inasubiri dakika chache baada ya sasisho la mwisho

# Last line of the progress after updates go in: what nothing needs any more is taken away.
admin-step-tidying = Inapanga vizuri

# First line of the progress while Trindle's own update goes in.
admin-step-installing-trindle = Inaweka Trindle

# Red words when the name of the package to remove is not a package's name.
admin-package-invalid = Hilo si jina la kifurushi.

# Red words when the package to remove is not installed.
admin-package-not-installed = Kifurushi hicho hakijasakinishwa.

# Red words in Settings when the firmware device asked for is not one fwupd knows.
admin-device-invalid = Hicho si kifaa kinachojulikana na fwupd.

# Red words when installing a package failed and fetching the lists failed too. { $first } is why the install failed; { $lists } is why the lists failed.
admin-install-and-lists = { $first }; { $lists }

# Red words in Settings when Tailscale cannot be turned on because it is not known who asked.
admin-tailscale-who = Trindle haijui nani aliomba kuwasha Tailscale.

# Red words in Settings when the site blocking did not start in time.
admin-blocking-late = Kuzuia hakukuanza kwa wakati.

# Red words in Settings when turning site blocking off left something on. { $why } lists what.
admin-blocking-not-off = Kuzuia hakujazimwa kabisa: { $why }

# Part of the red words when turning site blocking off could not put a file back. { $path } is the file; { $why } is the system's reason.
admin-file-not-put-back = Trindle haikuweza kurudisha { $path }: { $why }

# Red words in Settings when the site typed to never block is not a site name.
admin-site-invalid = Hilo si jina la tovuti.

# Red words in Settings when the private server chosen for lookups is not one.
admin-server-unknown = Hakuna seva kama hiyo.

# Red words when a tool a step runs could not be started. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-error = { $tool }: { $why }

# Red words when a tool stopped before it was given everything. { $tool } is the tool's name; { $why } is the system's reason.
admin-tool-stopped = { $tool } ilisimama kabla ya kupata kila ilichohitaji, kwa hiyo kazi haijakamilika: { $why }

# Red words when a tool a step runs failed and said nothing. { $tool } is the tool's name.
admin-tool-failed = { $tool } imeshindwa.

# Red words when a file could not be taken away. { $path } is the file; { $why } is the system's reason.
# SAFETY: needs a human review before it ships
admin-file-not-removed = Trindle haikuweza kuondoa { $path }: { $why }

# Red words when a system file could not be read, so nothing was changed. { $why } is the system's reason; { $path } is the file.
admin-file-not-read = Hakuna kilichobadilishwa, kwa sababu Trindle haikuweza kusoma { $path }: { $why }

# Red words when a step failed and what it had done could not be put back either. { $why } is the first failure; { $problem } is the second.
admin-undone-failed = { $why } Trindle pia haikuweza kurudisha vitu kama vilivyokuwa: { $problem }

# Red words in Settings when the time chosen for keeping home folder snapshots is not one on offer.
admin-home-keep-invalid = Muda huo si mojawapo ya chaguo.

# Red words in Settings when the folder the home folder snapshots are kept in is not there.
admin-home-folder-missing = Trindle haiwezi kupata vijipicha vya folda ya nyumbani.

# Red words in Settings when something that is not a folder is where the home folder snapshots would go.
admin-home-folder-blocked = Kuna faili mahali ambapo folda ya vijipicha vya folda ya nyumbani inapaswa kuwa.

# Red words in Folders when it is not known who asked for a step.
admin-caller-unknown = Trindle haijui nani aliomba.

# Red words when a step that must go through the administrator's password was started another way.
admin-pkexec-only = Huendeshwa kupitia pkexec tu.

# Red words in Folders when the name of the computer to connect to is not a computer's name.
admin-share-computer-invalid = Hilo si jina la kompyuta.

# Red words in Folders when the name of the shared folder is not one.
admin-share-name-invalid = Hilo si jina la folda iliyoshirikiwa.

# Red words in Folders when the address of the computer is not an address.
admin-share-address-invalid = Hiyo si anwani ya kompyuta.

# Red words in Folders when the path of the shared folder is not one.
admin-share-path-invalid = Hiyo si njia ya folda iliyoshirikiwa.

# Red words in Folders when the shared folder to close is not one of the person's own.
admin-share-not-yours = Folda zilizoshirikiwa za mtu mwenyewe pekee ndizo zinazoweza kufungwa hapa.

# Red words in Folders when no shared folder is open at the place named.
admin-share-not-open = Hakuna folda iliyoshirikiwa iliyofunguliwa hapo.

# Red words in Folders when the folder shares open in has been changed by something else. { $path } is the folder.
admin-share-folder-changed = Kuna kilichobadilisha { $path } tangu Trindle iliposhughulikia, kwa hiyo hakuna kinachounganishwa hapo.

# Red words in Folders when the private folder the login is kept in has been changed by something else. { $path } is the folder.
admin-share-private-changed = { $path } imebadilika.

# Red words when a folder could not be made. { $path } is the folder; { $why } is the system's reason.
admin-path-error = { $path }: { $why }

# Red words in Folders when no more shared folders can be opened.
admin-share-too-many = Folda nyingi mno zilizoshirikiwa zimefunguliwa.

# Red words in Folders when the program that connects to a share is not installed. { $tool } is its name; { $package } is the Debian package it comes in.
admin-tool-missing = { $tool } haijawekwa. Inakuja na kifurushi cha { $package } cha Debian.

# Red words in Folders when the login for a share could not be read.
admin-login-unreadable = Trindle haikuweza kusoma maelezo ya kuingia.

# Red words in Folders when the list of what is open on this computer could not be read. { $why } is the system's reason.
admin-mounts-unreadable = Trindle haikuweza kusoma kilichounganishwa: { $why }

# Red words in Folders when a shared folder cannot be closed because a program is using it.
admin-share-busy = Programu bado inatumia kitu kwenye folda. Funga programu, kisha jaribu tena.

# Red words in Folders when a shared folder's computer does not answer while it is being closed.
admin-share-not-answering = Kompyuta hiyo haijibu. Folda iliyoshirikiwa hufungwa wakati wa kutoka.

# Red words in Folders when a shared folder on a computer outside the local network was not opened, as no administrator's password was given.
admin-share-outside = Nenosiri la msimamizi linahitajika kwa kompyuta iliyo nje ya mtandao wa ndani.

# Red words when the number given for a person is not a user number.
admin-user-id-invalid = Hiyo si ID ya mtumiaji.

# Red words in Settings when the group that may share folders could not be made.
admin-sharing-group = Trindle haikuweza kutengeneza kundi la sambashare.

# First line of the progress while sharing is set up: the sharing software is fetched.
admin-step-fetching-samba = Inapata Samba

# Last line of the progress while sharing is set up.
admin-step-setting-up-sharing = Inaandaa kushiriki

# Red words in Settings when a sharing password is set before sharing is set up.
# SAFETY: needs a human review before it ships
admin-sharing-not-set-up = Kushiriki hakujaandaliwa bado. Shiriki folda kwanza.

# Red words in Settings when this computer could not be hidden from others on the network. { $why } is the system's reason.
admin-sharing-still-shown = Kompyuta bado inaonekana kwenye mtandao: { $why }

# Red words in Settings when the snapshot asked for has a number that cannot be one.
admin-snapshot-number-invalid = Hiyo si namba ya picha ya hali.

# Name given to a snapshot when the person did not type one; it is shown in the list of snapshots.
admin-snapshot-description = Imechukuliwa kwenye Mipangilio

# Red words in Settings when it could not be told which disk the system is on.
admin-disk-unknown = Trindle haikuweza kujua mfumo uko kwenye diski ipi.

# Red words in Settings when the system cannot be swapped for a snapshot because it is not in a subvolume of its own.
admin-system-subvolume = Mfumo haupo kwenye subvolume yake ya Btrfs, kwa hiyo Trindle haiwezi kuubadilisha na picha ya hali.

# Red words in Apps when a source's signing key could not be fetched. { $url } is the address.
# SAFETY: needs a human review before it ships
admin-key-fetch = Trindle haikuweza kupata ufunguo wa kutia saini kutoka { $url }.

# Red words in Apps when the address given for a signing key gave back something else.
# SAFETY: needs a human review before it ships
admin-key-invalid = Anwani hiyo haikurudisha ufunguo wa kutia saini.

# Red words in Apps when a known source's signing key is not the one Trindle was built with. { $url } is the address.
admin-key-changed = Ufunguo wa kusaini kutoka { $url } haulingani na ufunguo unaojulikana. Hakuna kilichoongezwa.

# Red words in Apps when a source's file could not be read, so nothing was changed. { $path } is the file; { $why } is the system's reason.
admin-source-file-unreadable = Hakuna kilichobadilishwa, kwa sababu Trindle haikuweza kusoma { $path }: { $why }

# First line of the progress while a source is added: the signing key is fetched.
admin-step-fetching-key = Inapata ufunguo wake wa kutia saini

# Second line of the progress while a source is added.
admin-step-adding-source = Inaiongeza na kusoma orodha yake

# Red words in Apps when a source could not be used and an earlier one was kept. { $why } is the reason.
admin-source-unusable = Trindle haikuweza kutumia chanzo. { $why }

# Red words in Apps when a source could not be used and so was taken away again. { $why } is the reason.
admin-source-unusable-removed = Trindle haikuweza kutumia chanzo hicho, kwa hiyo imekiondoa tena. { $why }

# Red words in Apps when the person could not be let switch Tailscale on or off. { $user } is the login name; { $why } is the reason.
admin-source-tailscale-operator = { $user } bado hawezi kuiwasha au kuizima: { $why }

# Red words in Apps when Syncthing could not be started for a person. { $user } is the login name; { $why } is the reason.
admin-source-syncthing = Trindle haikuweza kuianzisha kwa { $user }: { $why }

# Red words in Apps when the person could not be let use virtual machines, which Claude's Cowork needs. { $user } is the login name; { $why } is the reason.
admin-source-claude-kvm = Trindle haikuweza kumruhusu { $user } kutumia mashine pepe, ambazo Cowork inahitaji: { $why }

# Red words in Apps when the person could not be let use Docker without a password. { $user } is the login name; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-source-docker = Trindle haikuweza kumruhusu { $user } kuitumia bila nenosiri: { $why }

# Red words in Apps when a program was installed but its setting up did not finish. { $name } is the program; { $why } is the reason.
admin-source-set-up-failed = { $name } imewekwa, lakini Trindle haikuweza kumaliza kuiandaa: { $why }

# Line of the progress while a program is installed.
admin-step-installing-it = Inaweka

# Red words in Apps when the source asked for is not one of the ready-made ones.
admin-source-unknown = Hicho si mojawapo ya vyanzo vilivyotayarishwa.

# Red words in Apps when a program is not made for this kind of computer. { $name } is the program; { $arch } is the kind of processor.
admin-source-arch = { $name } haijatengenezwa kwa aina hiyo ya kompyuta ({ $arch }).

# Last line of the progress while a program is installed.
admin-step-setting-up = Inaiandaa

# Red words in Apps when the address of a custom source is not an https address.
admin-source-address = Kila anwani lazima iwe anwani ya kawaida ya wavuti inayoanza na https://.

# Red words in Apps when the suite or components of a custom source are not plain words.
admin-source-words = Suite na components lazima ziwe maneno ya kawaida.

# Red words in Apps when the package named for a custom source is not a package name.
admin-source-package = Hilo si jina la kifurushi.

# First line of the progress while a source and its program are taken away.
admin-step-removing = Inaondoa

# Last line of the progress after a source is added or taken away: the lists are read again.
admin-step-reading-lists = Inasoma orodha tena

# Red words in Apps when the source to remove was not added by Trindle.
# SAFETY: needs a human review before it ships
admin-source-not-ours = Ni vyanzo vilivyoongezwa na Trindle tu vinavyoweza kuondolewa hapa.

# Red words in Apps when a source could not be taken away. { $why } is the reason.
admin-source-still-there = Chanzo bado kipo: { $why }

# Red words in Settings when the snapshot to restore is not on the disk. { $n } is the snapshot's number.
# SAFETY: needs a human review before it ships
admin-snapshot-missing = Picha ya hali { $n } haipo kwenye diski.

# Red words in Settings when a restore did not begin because the snapshot could not be made ready. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-not-ready = Hakuna kilichobadilishwa, kwa sababu Trindle haikuweza kutayarisha picha ya hali. { $why }

# Red words in Settings when the present system could not be set aside during a restore. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-aside = Trindle haikuweza kuweka kando mfumo wa sasa: { $why }

# Red words in Settings when a restore failed and the present system could not be put back under its name. { $aside } is the name it now has; { $sub } is the name it needs; { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-stranded = Mfumo wa sasa sasa unaitwa { $aside } badala ya { $sub }, na kompyuta haitaanza hadi uitwe { $sub } tena: { $why }

# Red words in Settings when the earlier snapshots could not be moved into the restored system. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-snapshots-across = Trindle haikuweza kuhamisha picha za hali: { $why }

# Red words in Settings joining two reasons a restore could not be undone. { $first } and { $second } are the two reasons.
admin-both-failures = { $first }; { $second }

# Red words in Settings when the restored system could not be put in place. { $why } is the reason.
# SAFETY: needs a human review before it ships
admin-restore-in-place = Trindle haikuweza kuweka picha ya hali mahali pake: { $why }

# Red words in Settings when the list of systems set aside could not be brought up to date. { $why } is the reason.
admin-restore-list = Trindle haikuweza kusasisha orodha ya mifumo iliyowekwa kando: { $why }

# Red words in Settings when systems set aside could not be removed. { $names } lists them.
# SAFETY: needs a human review before it ships
admin-restore-not-removed = Trindle haikuweza kuondoa { $names }.

# Last line of an update's tidying when it took programs away: which, and that nothing needed them. Help address updates-removed.
admin-tidied-away = Vimeondolewa, havihitajiki tena: { $list }.

# Red words in Settings and Apps when an update ended with packages still kept back. { $list } names them. Help address updates-kept-back.
admin-update-kept-back = Si masasisho yote yaliyosakinishwa. Yaliyozuiliwa: { $list }.

# Red words after an update when a driver (DKMS) would not build for the new kernel. The kernel and the rest of the update went in. { $driver } is the driver, { $feature } what is off. Help address updates-driver-off. Keep "DKMS) will not build": Help finds its page by those words.
admin-driver-off-known = { $feature } imezimwa kwa sababu kiendeshi chake ({ $driver }, DKMS) bado hakiwezi kujengwa kwa kernel mpya ya Linux.

admin-driver-off = Kiendeshi ({ $driver }, DKMS) bado hakiwezi kujengwa kwa kernel mpya ya Linux. Vipengele vinavyokihitaji vimezimwa.

# Said once after the drivers that are off.
admin-driver-off-rest = Kernel na masasisho mengine yamewekwa.

# The feature that the v4l2loopback driver gives.
admin-driver-virtual-camera = kamera pepe

admin-language-in-use = { $code } ni lugha ambayo kompyuta huanzia nayo, kwa hiyo haiwezi kuondolewa.

# The kernel or chip has no split-lock slowing to turn off.
admin-split-lock-none = Hakuna upunguzaji wa kasi wa split-lock wa kuzima.

# The drive chosen for games is not there, or is the computer's own.
admin-games-drive-not-found = Trindle haikuweza kupata diski hiyo, au ni diski ya mfumo.

# The drive could not be closed where it was open.
admin-games-drive-busy = Diski inatumika. Funga faili au programu zozote zilizo juu yake, kisha jaribu tena: { $why }

# Another software change has the read-only system open.
admin-system-busy = Mabadiliko mengine ya programu yanaendelea. Jaribu tena yatakapokwisha.

# The read-only system could not be opened for a software change; nothing was changed.
admin-system-not-opened = Hakuna kilichobadilishwa, kwa sababu Trindle haikuweza kufungua mfumo: { $why }

# The read-only system could not be locked again after a change.
admin-system-left-open = Trindle haikuweza kufunga mfumo tena. Hufungwa wakati wa kuwasha unaofuata: { $why }

# The system was locked, but /usr/local could not be kept writable on top of it.
admin-system-local-locked = Trindle haikuweza kuiweka /usr/local ikiweza kuandikwa: { $why }

# A command that opens the system outside a software change, run other than by root itself.
admin-system-root-only = Ni root pekee anayeweza kuliendesha, na si kupitia pkexec.

# Switching the read-only system on where the system's disk is not Btrfs.
admin-system-needs-btrfs = Inahitaji Btrfs.

# Red words in Settings when a restore swapped the systems but could not finish tidying up. { $why } is the reason.
admin-restore-finish-later = Picha ya hali iko mahali pake, na kompyuta huanza kutoka humo. Trindle haikuweza kumaliza kusafisha mfumo wa zamani na itajaribu tena kompyuta itakapowashwa tena: { $why }

# Red words in Settings when too many ports are open already. { $most } is a number.
admin-ports-too-many = Milango isiyozidi { $most } inaweza kufunguliwa.

# Red words in Settings when the list of open ports could not be kept. { $why } is the system's reason.
admin-ports-not-kept = Trindle haikuweza kuhifadhi orodha ya milango iliyofunguliwa: { $why }.

# Red words in Settings when the firewall could not be switched off. { $why } is the system's reason.
admin-firewall-still-on = Ngome ya moto bado imewashwa: { $why }

# Red line when a plugin now asks for other network ports than the ones the administrator's password was typed for.
admin-plugin-ports-changed = Programu jalizi sasa inaomba milango ya mtandao tofauti na ile iliyoruhusiwa. Iruhusu tena ili kuifungua.

# Red words when a program is asked to be set up for someone other than the person asking.
admin-source-not-you = Programu inaweza kuongezwa kwa ajili ya mtu anayeiomba pekee.

# Red words when a snapshot is put back and the name for the system set aside is already used. 
admin-restore-name-taken = Urejeshaji mwingine ulitumia jina hilohilo muda mfupi uliopita. Subiri sekunde chache, kisha jaribu tena.

# Said when a shared folder can't be disconnected. { $path } is the folder, { $error } the system's reason.
admin-share-not-closed = Trindle haikuweza kukata { $path }: { $error }

# Said when shared folders don't answer while they are being disconnected. { $n } is how many.
admin-shares-left =
    { $n ->
        [one] Folda 1 iliyoshirikiwa haikujibu, kwa hiyo bado imeunganishwa. Hutenganishwa kompyuta inapozimwa.
       *[other] Folda { $n } zilizoshirikiwa hazikujibu, kwa hiyo bado zimeunganishwa. Hutenganishwa kompyuta inapozimwa.
    }

# Red words in Drives when a swap file could not be switched off before making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-off = Trindle haikuweza kuzima faili ya swap { $path }: { $why }

# Red words in Drives when a swap file could not be switched back on after making room. { $path } is the file, { $why } the system's reason.
admin-swap-not-on = Trindle haikuweza kuwasha tena faili ya swap { $path }: { $why }

# Red words when Drives asks about a swap file that the system's own settings don't name.
admin-swap-not-listed = { $path } si faili ya swap ya mfumo.

# Red words when a swap file, or a folder above it, could be changed or read by someone other than the administrator. { $why } is that file or folder.
admin-swap-not-safe = Trindle haitatumia faili ya swap { $path }, kwa sababu wengine wanaweza kubadilisha au kusoma { $why }.

# Red words in Drives when, after making room, Trindle couldn't find where the swap file now starts, which waking from hibernation needs.
admin-swap-resume-unread = Trindle haikuweza kupata faili ya swap ilipo sasa. Kuamka kutoka hibernation huenda kusifanye kazi.

# Said when the swap file moved and the running system couldn't be told: hibernation is refused until the computer restarts.
admin-swap-resume-restart = Hibernation hufanya kazi tena baada ya kuwasha upya.

# Red words in Settings, Hardware, when Use the chip again is pressed while it is already running.
admin-chip-busy = Chipu inawekwa tayari. Subiri ikamilike.

# Red words in Settings, Hardware, when the disk password typed for Use the chip again is wrong.
admin-chip-wrong-password = Nenosiri la diski si sahihi.

# Red words in Settings, Hardware, after several wrong disk passwords in a row.
admin-chip-wait = Manenosiri mengi mabaya. Subiri dakika moja, kisha ujaribu tena.

# Red words in Settings, Hardware, when the chip unlocked the disk at the last start after all.
admin-chip-not-needed = Chipu ilifungua diski mara ya mwisho, kwa hiyo hakuna cha kufanya.

# Red words in Settings, Hardware, when the disk is not the one the start-up screen noted.
admin-chip-changed = Diski imebadilika. Anzisha upya, kisha ujaribu tena.

# Red words in Settings, Hardware, when the computer's TPM security chip can't be found.
admin-chip-none = Chipu ya usalama haipo. Iwashe kwenye BIOS, kisha ujaribu tena.

# Red words in Settings, Hardware, when clevis, the tool that sets up the chip, is missing.
admin-chip-no-clevis = Zana ya kuweka chipu, clevis, haijasakinishwa.

# Red words in Settings, Hardware, when the disk has no room left for another key.
admin-chip-no-slot = Diski haina nafasi ya ufunguo mwingine.

# Red words in Settings, Hardware, when the chip couldn't be set up. The disk still opens with its password.
admin-chip-not-sealed = Chipu haikuweza kuwekwa. Diski bado inafunguka kwa nenosiri.
# Red words in Settings, Hardware, when this start is not the recorded one, so it was not approved by the disk password.
admin-chip-start-changed = Faili za kuanzisha zilibadilika nje ya sasisho, kwa hivyo chipu haikuwekwa.
# Red words in Settings, Hardware: the start-up files were recorded after this start read its own (an update, a repair), so it was not kept for the chip.
admin-chip-restart = Mwanzo huu haukutumia faili za kuanzisha za sasa. Anzisha upya, kisha jaribu tena.
# Red words in Settings, Hardware: the firmware loaded a driver or program from a disk before Trindle, so this start was not kept for the chip.
admin-chip-firmware-loads = BIOS hupakia kiendeshi au programu kutoka diski kabla ya Trindle, kwa hiyo chipu haikuwekwa. Zima hilo kwenye BIOS, kisha anzisha upya.
# Red words in Settings, Hardware, beside Repair start-up files: this start is not the one the recorded start-up files make, for a reason a restart does not change.
admin-chip-unusual-start = Huu si mwanzo wa kawaida wa Trindle, kwa hiyo chipu haikuwekwa. Diski bado hufunguka kwa nenosiri lake.
# Red words in Settings, Hardware: this start has Secure Boot off, where it was on when the chip was set up or where nothing about its Secure Boot state was kept, so the chip was not set up.
admin-chip-secure-boot-off = Secure Boot imezimwa, kwa hiyo chipu haikuwekwa. Iwashe kwenye BIOS, kisha anzisha upya.
# Red words in Settings, Hardware: Secure Boot's keys changed since the chip was set up, so nothing was sealed; the card then asks for a second press to approve the change.
admin-chip-secure-boot = Funguo za Secure Boot zimebadilika, kwa hiyo chipu haikuwekwa.
# Red words in Settings, Hardware: a forgotten password is replaced with the older chip key, which no longer opens the disk.
admin-chip-dead-password = Chipu haifungui tena diski, kwa hiyo nenosiri lililosahaulika haliwezi kubadilishwa.


# Red words in Settings when the boot menu is changed on a computer that was started from a snapshot.
admin-boot-menu-snapshot = Menyu ya kuwasha haiwezi kubadilishwa kompyuta inapoendeshwa kutoka kwenye kijipicha. Iwashe upya kwa kawaida kwanza.

# Red words in Settings when the computer has no GRUB boot menu to change.
admin-boot-menu-no-grub = Hakuna menyu ya kuwasha ambayo Trindle inaweza kubadilisha.

# Red words in Settings when another change to the boot menu is still going on.
admin-boot-menu-busy = Menyu ya kuwasha inabadilishwa tayari. Jaribu tena baada ya muda mfupi.

# Red words in Settings when the boot menu choice could not be saved. { $why } is the system's reason.
admin-boot-menu-not-kept = Trindle haikuweza kuhifadhi chaguo la menyu ya kuwasha: { $why }

# Red words in Settings when making the boot menu took too long and was stopped. The old choice is back.
admin-boot-menu-slow = Kutengeneza menyu ya kuwasha kulichukua muda mrefu sana, kwa hiyo iliachwa kama ilivyokuwa.

# Red words in Settings when the boot menu could not be made. { $why } is the last thing the system said. The old choice is back.
admin-boot-menu-failed = Trindle haikuweza kutengeneza menyu ya kuwasha: { $why }

# Red words when installing an app from Debian would take other programs off the computer. { $list } names them.
admin-install-would-remove = Haikusakinishwa, kwa sababu ingeondoa { $list }.

# Red words when the extra asked for is not one Apps offers.
admin-extra-not-offered = Hiyo si mojawapo ya nyongeza.

# Red words when taking an extra off would take other programs with it. { $list } names them.
admin-extra-would-remove = Haikuondolewa, kwa sababu ingeondoa pia { $list }.

# Said when taking Flatpak off could not delete a folder of it; place is the folder, why the computer's own words.
admin-flatpak-not-removed = Imeshindwa kuondoa { $place }: { $why }

# Said when an account's home folder is not that account's own folder (or is a link), so nothing in it was touched; name is the account.
admin-flatpak-not-theirs = Folda ya nyumbani ya { $name } si yake yenyewe, kwa hiyo data ya Flatpak ndani yake iliachwa.

# Said when an account's home folder could not be opened, so nothing in it was touched; name is the account, why the computer's own words.
admin-flatpak-home-skipped = Folda ya nyumbani ya { $name } imeshindwa kufunguliwa, kwa hiyo data ya Flatpak ndani yake iliachwa: { $why }

# The feature that Broadcom's Wi-Fi driver (broadcom-sta) gives.
admin-driver-wifi = Wi-Fi

# Red words when the copy of the driver's packages isn't on this computer.
admin-wl-missing = Nakala ya kiendeshi cha Wi-Fi haipo kwenye kompyuta.

# Red words when a file in the copy could be changed by someone other than the administrator, or is a link. { $path } is the file.
admin-wl-not-trusted = Haikusakinishwa, kwa sababu { $path } inaweza kuwa imebadilishwa.

# Red words when the list of the copy's packages is not as the install image wrote it.
admin-wl-list-bad = Haikusakinishwa, kwa sababu nakala ya kiendeshi cha Wi-Fi imeharibika.

# Red words when installing would also bring in packages that aren't in the copy. { $list } names them.
admin-wl-unlisted = Haikusakinishwa, kwa sababu ingehitaji pia { $list } kutoka kwenye intaneti.

# Red words when the copy was made for another Linux kernel than the one running.
admin-wl-other-kernel = Nakala ya kiendeshi cha Wi-Fi ni ya kernel nyingine ya Linux. Unganisha kebo, au simu kwa USB, kisha fungua Zaidi.

# Red words when the driver didn't build. It was taken off again so updates still go in.
admin-wl-not-built = Kiendeshi cha Wi-Fi hakiwezi kujengwa kwa kernel ya sasa, kwa hiyo kiliondolewa tena.

# Red words on the install stick with Secure Boot on: the driver's key can't be kept there.
admin-wl-stick-secure-boot = Secure Boot ikiwa imewashwa, kiendeshi hufanya kazi tu baada ya Trindle kusakinishwa. Sakinisha Trindle, kisha sakinisha kiendeshi humo.

# Red words when the password for the blue screen has anything but letters and numbers, or is too long.
admin-wl-key-password = Tumia herufi na namba tu, hadi 64.

# Red words when the driver's key isn't there to approve.
admin-wl-key-missing = Ufunguo wa kiendeshi haupo kwenye kompyuta. Sakinisha kiendeshi kwanza.

# Red words in Settings, Power, when the computer has no compressed memory to switch.
admin-zram-none = Hakuna kumbukumbu iliyobanwa ambayo Trindle inaweza kubadilisha.

# Red words in Settings, Power, when compressed memory couldn't be switched on. { $why } is the system's reason.
admin-zram-not-started = Kumbukumbu iliyobanwa haikuweza kuwashwa: { $why }

# Red words in Settings, Power, when compressed memory couldn't be switched off. { $why } is the system's reason.
admin-zram-not-stopped = Kumbukumbu iliyobanwa haikuweza kuzimwa: { $why }
# Written to the system log at shut down, when a security update was still installing after the longest wait. { $seconds } is how long was waited, in seconds.
admin-security-update-still = Sasisho la usalama bado lilikuwa likisakinishwa baada ya sekunde { $seconds }, kwa hiyo kompyuta ilizimwa bila kusubiri zaidi.

# Red words when Flatpak is not switched off because Flatpak apps are running; { $list } names them.
admin-flatpak-apps-open = Programu za Flatpak zimefunguliwa: { $list }. Zifunge kwanza, kisha zima Flatpak.

# Said after Flatpak is taken off when packages are still on the computer that were not there before Flatpak was put on; { $list } names them. Not a failure.
admin-flatpak-left-behind = Vifurushi hivi havikuwa kwenye kompyuta kabla Flatpak haijawashwa, na bado viko: { $list }.

# Said after Flatpak is taken off when the kept list of what the computer had before could not be read; { $why } is the reason. Not a failure.
admin-flatpak-record-unread = Imeshindwa kusoma orodha ya vifurushi vilivyohifadhiwa kabla Flatpak haijawashwa, kwa hiyo kilichobaki hakikukaguliwa: { $why }

# Why a folder of Flatpak's was left when Flatpak was removed: it fills { $why } in "Couldn't remove { $place }: { $why }".
admin-flatpak-mounted = kuna diski au folda inayoshirikiwa iliyopachikwa ndani yake

# Red words in Settings and Apps when Auto update did not run because the list of where updates come from could not be read.
admin-update-sources-unknown = Hakuna kilichosasishwa. Vyanzo vya masasisho havikuweza kusomwa.

# Red words in Settings, Hardware: the new PIN for the security chip is not 6 to 12 digits.
admin-chip-pin = PIN lazima iwe na tarakimu 6 hadi 12.

# Red words in Settings when automatic login is asked for an account that cannot log in. { $name } is the login name.
admin-autologin-no-shell = { $name } hawezi kuingia, kwa hiyo Trindle haijabadilisha chochote.

# Red words in Settings when the login screen's settings file is missing, so automatic login cannot be set.
admin-autologin-no-config = Kuingia kiotomatiki hakukuweza kuwekwa. Mipangilio ya skrini ya kuingia haipo.

# Red words in Settings when the login screen's settings already start someone automatically by another route.
admin-autologin-other = Kuingia kiotomatiki tayari kumewekwa kwa njia nyingine, kwa hiyo Trindle haijabadilisha chochote.

admin-cache-changed = Faili za { $path } zilibadilika wakati wa kunakiliwa, kwa hiyo hakuna kilichohamishwa.
admin-cache-kept = { $path } imehifadhiwa: si kila kitu ndani yake kiko kwenye folda mpya.
admin-cache-refused = { $path } imeachwa kama ilivyo: ni kiungo, sehemu ya kupachika, au si folda ya mtu mwenyewe.
admin-cache-failed = Akiba ya { $name } haikufanywa kuwa subvolume: { $why }

# Red words in Settings, Hardware, when the PIN typed for the security chip is wrong.
admin-chip-wrong-pin = PIN si sahihi.

# Red words in Settings, Hardware, when a new disk password was set and works but the old password's key slot could not be told apart and removed.
admin-chip-old-password = Nenosiri jipya linafanya kazi. La zamani halikuweza kuondolewa.
# Red words in Settings, Hardware, when a file of the packages that make the start-up files is not as installed.
admin-chip-repair-unsafe = Faili za kuwasha hazilingani na vifurushi vilivyosakinishwa, kwa hiyo hakuna kilichorekebishwa.
# Red words in Settings, Hardware, when the EFI partition's fallback folder holds another system's loader.
admin-chip-repair-fallback = Folda ya akiba ya kuwasha ina kipakiaji cha mfumo mwingine, kwa hiyo hakuna kilichorekebishwa.
# Red words in Settings, Hardware, when the firmware's first boot entry is not Trindle's.
admin-chip-repair-other-first = BIOS huwasha kwanza kitu kingine kisicho Trindle, kwa hiyo hakuna kilichorekebishwa.
# Red words in Settings, Hardware, when the firmware is set to load a driver or program from a disk before any system starts.
admin-chip-repair-firmware-loads = BIOS hupakia kiendeshaji au programu kutoka kwenye diski kabla ya Trindle, kwa hiyo hakuna kilichorekebishwa.
# Red words in Settings, Hardware, when the computer was started from a snapshot.
admin-chip-repair-snapshot = Faili za kuwasha haziwezi kurekebishwa kutoka kwenye kijipicha. Washa upya kwa kawaida kwanza.
# Red words in Folders when a shared folder on a computer not used before was not opened, as no administrator's password was given.
admin-share-new = Nenosiri la msimamizi linahitajika kwa kompyuta ambayo haijawahi kutumika.

# Red words when a Bluetooth device's own name or kind changed between the password box and pairing.
admin-bt-not-as-shown = Kifaa kimebadilika tangu kilipoonyeshwa. Hakuna kilichooanishwa.

# Red words when pairing again would remove the only keyboard connected.
admin-bt-only-keyboard = Kibodi pekee iliyounganishwa. Unganisha kibodi nyingine kwanza.

# Red words when a device paired before is not in pairing mode, so it is not removed.
admin-bt-pairing-mode = Weka kifaa katika hali ya kuoanisha kwanza. Hakuna kilichoondolewa.

# Red words when a typing device would be paired again with no screen to show its code on, so it is not removed.
admin-bt-no-screen = Hakuna skrini ya kuonyesha msimbo wa kuoanisha. Hakuna kilichoondolewa.

# Red words when another file the system bus reads lets programs past Trindle's Bluetooth refusals, so nothing is paired.
admin-bt-bus-open = Bluetooth iko wazi kwa programu nyingine. Hakuna kilichooanishwa.
