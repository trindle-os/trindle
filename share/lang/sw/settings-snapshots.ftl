# machine translated (Swahili), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Vijipicha vya mfumo

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = kijipicha vijipicha snapshots snapshot rejesha tendua rollback backup nakala sasisho update btrfs snapper boot menu grub matoleo ya awali toleo la zamani faili iliyofutwa rudisha nyumbani home copies folda cha kila siku zilizofichwa hidden dot files daily folder

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Trindle haikupiga kijipicha kwa sababu diski imekaribia kujaa.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = leo saa { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = jana saa { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = tarehe { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Haikuweza kuanzisha upya kompyuta. Ianzishe upya kutoka kwenye pete badala yake.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Haikuweza kuanzisha upya kompyuta. Ianzishe upya kutoka kwenye upau badala yake.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Inachukua kijipicha

# Said beside the set aside line while the space is freed.
settings-snap-freeing = Inaachilia…

# Said beside the set aside line once the space is freed.
settings-snap-freed = Imeachiliwa

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = Inarejesha

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = Baada ya kuanzisha upya mara ijayo, mfumo unarudi kwenye kijipicha { $n }. Mabadiliko tangu hapo yanawekwa kando, hayapotei.

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = Inafuta

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = Imefutwa

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = Inasubiri nenosiri…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Kijipicha hupigwa kila siku

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = Hakuna vijipicha zaidi

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Imehifadhiwa

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Inafuta

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Zimefutwa

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Bado hakuna vijipicha
        [one] Kijipicha kimoja
       *[other] Vijipicha { $n }
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = Ya kwanza itachukuliwa ndani ya siku moja.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = Zinachukua { $size }, zilipimwa { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Futa zote

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Vijipicha vya folda ya nyumbani

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Hupiga kijipicha kimoja kwa siku cha folda nzima ya nyumbani ya kila mtu kwenye kompyuta, pamoja na folda zilizofichwa kama .config. Kila kijipicha hubaki kwa siku zilizochaguliwa, kisha huondolewa. Folders inaweza kurudisha toleo la zamani la faili yoyote, au iliyofutwa kimakosa: ibofye kulia kisha uchague Matoleo ya awali. Kila mtu huona tu alichoweza kuona siku hiyo, kwa hiyo folda binafsi za nyumbani hubaki za faragha. Faili ambayo wengine waliweza kuifungua hubaki wazi kwao katika kijipicha hicho hadi kiondolewe. Folda ya nyumbani iliyo kwenye diski yake yenyewe haijumuishwi. Vijipicha hivi ni tofauti na vya mfumo. Hutumia nafasi ya diski: faili iliyofutwa au kubadilishwa huchukua nafasi hadi kijipicha cha mwisho kinachoishikilia kiondolewe. Kuvifuta hufungua nafasi mara moja kwa kila mtu na hakuwezi kutenduliwa. Hakuna kijipicha kinachopigwa wakati diski imekaribia kujaa. Nenosiri la msimamizi linahitajika kubadilisha chochote hapa.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Kijipicha cha kila siku cha folda ya nyumbani

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Kila folda ya nyumbani nzima, folda zilizofichwa pia, mara moja kwa siku. Hubaki kwa { $time }.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Hifadhi vijipicha kwa

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Muda wa kuhifadhi

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Inakagua vijipicha…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Vijipicha havikuweza kusomwa.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Imeanza kutoka kijipicha { $n }, kwa hiyo hakuna kinachofanywa sasa kinachohifadhiwa.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] Kijipicha { $n }, kilichotengenezwa { $when }.
       *[other] Vijipicha { $n }. Cha karibuni zaidi kilitengenezwa { $when }.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Bado hakuna vijipicha. Kimoja huchukuliwa kabla ya kila mabadiliko ya programu.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, kimehifadhiwa hadi kifutwe

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Rejesha kijipicha

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Futa kijipicha

# Tip of the button that restarts the computer after a restore.
settings-snap-restart-now = Anzisha upya sasa

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Bado havijaandaliwa.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Vijipicha havijaandaliwa. Kusakinisha upya kifurushi cha trindle kunaviandaa: sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = aina nyingine

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Vijipicha vinahitaji Btrfs. Mfumo unatumia { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Vijipicha vinahitaji Btrfs. Mfumo unatumia { $fs }. Chagua Btrfs kwa mfumo wakati wa kusakinisha Debian.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = Hakuna vijipicha

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Hakuna vijipicha

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Hakuna vijipicha

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Inapakia…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Vijipicha havikuweza kusomwa

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Bado hakuna

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Chukua kijipicha sasa

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Anzisha upya kawaida kwanza.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] Mfumo mmoja wa zamani umewekwa kando baada ya urejeshaji
       *[other] Mifumo { $n } ya zamani imewekwa kando baada ya urejeshaji
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Futa

# Heading of the card for taking a snapshot.
settings-snap-take-one = Kijipicha kipya

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Imeanza kutoka kijipicha { $n }

# Under the Started from snapshot heading.
settings-snap-nothing-kept = Mabadiliko hayatahifadhiwa.

# Heading of a line on the Before restoring card.
settings-snap-files-too = Faili binafsi kwenye vijipicha

# Heading of the card about what to know before restoring.
settings-snap-before = Kabla ya kurejesha

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Imeanza kutoka kijipicha, kwa hiyo hakuna kinachofanywa sasa kinachohifadhiwa. Ili kuweka mfumo ulivyo, bofya Rejesha kijipicha kando yake kwenye orodha, kisha anzisha upya. Folda ya nyumbani inaweza kuwa sehemu ya mfumo. Ikiwa ndivyo, kurejesha pia kunarudisha faili binafsi kama zilivyokuwa, kwa hiyo nakili chochote kipya mahali salama kwanza.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = Faili za mfumo zimefungwa

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Zimefungwa

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Zimefunguliwa
