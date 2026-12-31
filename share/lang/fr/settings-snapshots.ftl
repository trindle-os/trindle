# machine translated (French), not yet reviewed by a person.

# Name of the Snapshots page, in the page list, as its heading and on the card listing the snapshots.
settings-snap-title = Instantanés

# Words people may search for to find the Snapshots page, separated by spaces.
settings-snap-keywords = instantanés instantané snapshot snapshots restaurer annuler retour en arrière sauvegarde mise à jour cassé btrfs snapper menu de démarrage grub versions antérieures ancienne version précédente fichier supprimé remettre récupérer dossier personnel copies quotidien fichiers cachés avec un point

# Red words under the daily snapshot switch when a snapshot was skipped because the disk is nearly full.
settings-snap-nearly-full = Trindle n'a pas pris d'instantané, car le disque est presque plein.

# Time of a snapshot taken today: { $time } is the hour and minute.
settings-snap-today = aujourd'hui à { $time }

# Time of a snapshot taken yesterday: { $time } is the hour and minute.
settings-snap-yesterday = hier à { $time }

# Time of an older snapshot: { $date } is the day and month.
settings-snap-on = le { $date }

# Red words when the computer would not restart on its own after a restore.
settings-snap-not-restart = Impossible de redémarrer l'ordinateur. Le redémarrer plutôt depuis l'anneau.
# Red words when the computer would not restart on its own after a restore.
# Shown instead of settings-snap-not-restart when the desktop has the bar.
settings-snap-not-restart-bar = Impossible de redémarrer l'ordinateur. Le redémarrer plutôt depuis la barre.

# Said beside the Take a snapshot line while it works.
settings-snap-taking = Prise d'un instantané

# Said beside the set aside line while the space is freed.
settings-snap-freeing = Libération…

# Said beside the set aside line once the space is freed.
settings-snap-freed = Libéré

# Said beside a snapshot while it is restored.
# SAFETY: needs a human review before it ships
settings-snap-restoring = Restauration

# Said beside a snapshot once it is restored: { $n } is the snapshot's number.
settings-snap-restored = Au prochain redémarrage, le système revient à l'instantané { $n }. Les changements depuis sont mis de côté, pas perdus.

# Said beside a snapshot while it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleting = Suppression

# Said beside a snapshot once it is deleted.
# SAFETY: needs a human review before it ships
settings-snap-deleted = Supprimé

# Said beside a setting while the administrator's password is awaited.
settings-snap-waiting = En attente du mot de passe…

# Said beside the daily snapshot switch once it is turned on.
settings-snap-copy-daily = Un instantané est pris chaque jour

# Said beside the daily snapshot switch once it is turned off.
settings-snap-no-more = Plus aucun instantané

# Said beside the list of how long snapshots are kept once the choice is saved.
settings-snap-kept = Conservées

# Said beside the home folder snapshots while they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-clearing = Suppression

# Said beside the home folder snapshots once they are cleared.
# SAFETY: needs a human review before it ships
settings-snap-cleared = Supprimées

# Heading of the line about the home folder snapshots: how many there are.
settings-snap-copies =
    { $n ->
        [0] Aucun instantané pour le moment
        [one] Un instantané
        [many] { $n } d'instantanés
       *[other] { $n } instantanés
    }

# Under the number of home folder snapshots when there are none.
settings-snap-first-soon = La première est faite dans un délai d'un jour.

# Under the number of home folder snapshots: { $size } is the room they take and { $when } when it was measured.
settings-snap-they-take = Elles prennent { $size }, mesuré { $when }.

# Tip of the button that clears all home folder snapshots, and its label while working.
settings-snap-clear-all = Tout supprimer

# Heading of the card about the daily snapshot of the home folder.
settings-snap-earlier = Instantanés du dossier personnel

# Help text of the Home folder snapshots card (the information button).
settings-snap-earlier-about = Prend chaque jour un instantané de tout le dossier personnel de chaque utilisateur de l'ordinateur, y compris les dossiers cachés comme .config. Chaque instantané est gardé le nombre de jours choisi, puis supprimé. Folders peut retrouver une ancienne version de n'importe quel fichier, ou un fichier supprimé par erreur : clic droit dessus, puis choisir Versions antérieures. Chaque personne ne voit que ce qu'elle pouvait voir ce jour-là, les dossiers personnels privés restent donc privés. Un fichier que d'autres pouvaient ouvrir leur reste ouvert dans cet instantané jusqu'à sa suppression. Un dossier personnel placé sur son propre disque n'est pas inclus. Ces instantanés sont à part de ceux du système. Ils occupent de l'espace disque : un fichier supprimé ou modifié prend de la place jusqu'à la suppression du dernier instantané qui le contient. Les supprimer libère l'espace tout de suite pour tout le monde, sans retour possible. Aucun instantané n'est pris quand le disque est presque plein. Le mot de passe d'un administrateur est nécessaire pour modifier quoi que ce soit ici.

# Label of the switch for the daily snapshot of the home folder, and heading of its line.
settings-snap-keep-earlier = Instantané quotidien du dossier personnel

# Under the daily snapshot switch: { $time } is how long each snapshot is kept, such as a week.
settings-snap-deleted-stay = Chaque dossier personnel en entier, dossiers cachés compris, une fois par jour. Gardé { $time }.

# Heading of the line with the list of how long each daily snapshot is kept.
settings-snap-keep-each = Garder les instantanés pendant

# Name of the list of how long each daily snapshot is kept.
settings-snap-how-long = Durée de conservation

# Headline of the Snapshots page while the snapshots are read.
settings-snap-looking = Vérification des instantanés…

# Headline of the Snapshots page when the snapshots could not be read.
settings-snap-not-read = Impossible de lire les instantanés.

# Headline of the Snapshots page when the computer started from a snapshot: { $n } is its number.
settings-snap-started-from = Démarré depuis l'instantané { $n }, rien de ce qui est fait maintenant n'est donc conservé.

# Headline of the Snapshots page: how many snapshots there are and { $when } the time of the newest.
settings-snap-go-back =
    { $n ->
        [one] { $n } instantané, créé { $when }.
       *[other] { $n } instantanés. Le plus récent a été créé { $when }.
    }

# Headline of the Snapshots page when there are none yet.
settings-snap-none-yet = Aucun instantané pour le moment. Un est pris avant chaque changement de logiciel.

# Under a snapshot's number and date when it is kept until deleted: { $what } is what it was taken for.
settings-snap-kept-until-deleted = { $what }, conservé jusqu'à sa suppression

# Tip of the button that restores the system to a snapshot, and its label while working.
settings-snap-restore-this = Restaurer l'instantané

# Tip of the button that deletes a snapshot.
settings-snap-delete-this = Supprimer l'instantané

# Tip of the button that restarts the computer after a restore.
# SAFETY: needs a human review before it ships
settings-snap-restart-now = Redémarrer maintenant

# Under the heading when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-sub = Ils ne sont pas encore configurés.

# Help text of the No snapshots card when snapshots are not set up on a Btrfs computer.
settings-snap-not-set-up-about = Les instantanés ne sont pas configurés. Réinstaller le paquet trindle les configure : sudo apt install --reinstall trindle.

# Name used for the kind of disk format when it is not known.
settings-snap-another-kind = un autre type

# Under the heading when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs = Les instantanés demandent Btrfs. Le système utilise { $fs }.

# Help text of the No snapshots card when the computer does not use Btrfs: { $fs } is the kind it uses.
settings-snap-need-btrfs-about = Les instantanés demandent Btrfs. Le système utilise { $fs }. Choisir Btrfs pour le système lors de l'installation de Debian.

# Headline of the Snapshots page when the computer has none.
settings-snap-no-snapshots = Aucun instantané

# Heading of the card shown when the computer has no snapshots.
settings-snap-no-snapshots-title = Aucun instantané

# Heading of the line shown when the computer has no snapshots.
settings-snap-no-snapshots-line = Aucun instantané

# Shown in place of the list while the snapshots are read.
settings-snap-looking-short = Chargement…

# Heading of the line shown when the snapshots could not be read; the reason is under it.
settings-snap-not-read-line = Impossible de lire les instantanés

# Heading of the line shown when there are no snapshots yet.
settings-snap-none-line = Aucun pour le moment

# Tip of the button that takes a snapshot now, and heading of its line.
settings-snap-take-now = Prendre un instantané

# Under the Take a snapshot now heading when the computer started from a snapshot.
settings-snap-not-while = Redémarrer d'abord normalement.

# Heading of the line about systems set aside by restoring: how many there are.
settings-snap-set-aside =
    { $n ->
        [one] Un ancien système gardé de côté après une restauration
       *[other] { $n } anciens systèmes gardés de côté après des restaurations
    }

# Tip of the button that frees the space the set aside systems use.
settings-snap-free-them = Supprimer

# Heading of the card for taking a snapshot.
settings-snap-take-one = Nouvel instantané

# Heading of a line on the Before restoring card: { $n } is the number of the snapshot started from.
settings-snap-started-line = Démarré depuis l'instantané { $n }

# Under the Started from snapshot heading.
settings-snap-nothing-kept = Les changements ne seront pas conservés.

# Heading of a line on the Before restoring card.
settings-snap-files-too = Fichiers personnels dans les instantanés

# Heading of the card about what to know before restoring.
settings-snap-before = Avant de restaurer

# Help text of the Before restoring card (the information button).
settings-snap-before-about = Démarré depuis un instantané, rien de ce qui est fait maintenant n'est donc conservé. Pour garder le système tel quel, cliquer sur Restaurer l'instantané à côté de lui dans la liste, puis redémarrer. Le dossier personnel peut faire partie du système. Dans ce cas, la restauration remet aussi les fichiers personnels comme avant, il faut donc d'abord copier tout ce qui est nouveau en lieu sûr.
# The title of a snapshot's row; { $n } is its number and { $when } its date.
settings-snapshots-row = { $n }  { $when }

# Name of the switch that keeps the system's own files read-only.
settings-snap-locked = Fichiers système verrouillés

# Said beside the System files locked switch once it is turned on.
settings-snap-locked-now = Verrouillés

# Said beside the System files locked switch once it is turned off.
settings-snap-unlocked-now = Déverrouillés
