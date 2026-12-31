store-driver-head = { $name } contient un pilote ou un service en arrière-plan, il ne peut donc pas fonctionner dans un bac à sable.
store-driver-install = Installer
store-driver-ask = Installer { $name } pour tout l'ordinateur ?
store-driver-warning-driver = Il contient un pilote, il ne peut donc pas fonctionner dans un bac à sable. Il devient une partie du système et peut lire, modifier et supprimer tout ce qui se trouve sur cet ordinateur. Un pilote défectueux peut empêcher l'ordinateur de démarrer.
store-driver-warning-service = Il contient un service en arrière-plan, il ne peut donc pas fonctionner dans un bac à sable. Il devient une partie du système et peut lire, modifier et supprimer tout ce qui se trouve sur cet ordinateur.
store-driver-warning-both = Il contient un pilote et un service en arrière-plan, il ne peut donc pas fonctionner dans un bac à sable. Il devient une partie du système et peut lire, modifier et supprimer tout ce qui se trouve sur cet ordinateur. Un pilote défectueux peut empêcher l'ordinateur de démarrer.
store-driver-row-file = Fichier
store-driver-row-holds = Contient
store-driver-row-also = Installe aussi
store-driver-row-removes = Supprime
store-driver-row-snapshot = Instantané
store-driver-row-updates = Mises à jour
store-driver-updates-none = Aucune
store-driver-updates-source = De sa propre source
store-driver-also =
    { $count ->
        [0] Rien
        [one] { $count } paquet de Debian
       *[other] { $count } paquets de Debian
    }
store-driver-nothing = Rien
store-driver-snapshot-made = Créé avant
store-driver-snapshot-none = Non disponible
store-driver-holds-driver = Pilote
store-driver-holds-service = Service en arrière-plan
store-driver-holds-startup = Scripts de démarrage
store-driver-holds-kernel = Élément du noyau
store-driver-holds-source = Source de logiciels
store-driver-holds-key = Clé de signature
store-driver-holds-setuid = Programme avec droits d'administrateur : { $file }
store-driver-holds-sudo = Règle sudo : { $file }
store-driver-holds-polkit = Règle d'autorisation : { $file }
store-driver-holds-cron = Tâche planifiée : { $file }
store-driver-holds-more = { $count } de plus
store-driver-cancel = Annuler
store-driver-go = Installer
store-driver-reading = Lecture du paquet…
store-driver-installing = Installation
store-driver-installed = { $name } est installé pour tout l'ordinateur.
store-driver-restart = Redémarrer pour terminer.
store-driver-secure-key = Avec Secure Boot activé, ce pilote ne sera pas chargé tant que la clé de pilotes de cet ordinateur n'est pas approuvée.
store-driver-secure-module = Avec Secure Boot activé, ce pilote risque de ne pas être chargé.
store-driver-no-snapshot = L'instantané a échoué. Installer sans ?
store-driver-changed = L'installation a changé. Vérifier à nouveau.
store-driver-row-driver = Pilote, pour tout l'ordinateur
store-driver-row-service = Service, pour tout l'ordinateur
store-driver-row-both = Pilote et service, pour tout l'ordinateur
store-driver-row-half = Non terminé
store-driver-uninstall = Désinstaller
store-driver-stays = Reste : { $what }
store-driver-stays-headers = En-têtes Linux
store-driver-removed = Supprimé : { $what }
store-driver-un-ask = Désinstaller { $name } ?
store-driver-un-driver =
    { $count ->
        [0] Le pilote est supprimé. L'ordinateur devra ensuite redémarrer.
        [one] Le pilote et { $count } paquet installé avec lui sont supprimés. L'ordinateur devra ensuite redémarrer.
       *[other] Le pilote et { $count } paquets installés avec lui sont supprimés. L'ordinateur devra ensuite redémarrer.
    }
store-driver-un-both =
    { $count ->
        [0] Le pilote et son service en arrière-plan sont supprimés. L'ordinateur devra ensuite redémarrer.
        [one] Le pilote, son service en arrière-plan et { $count } paquet installé avec lui sont supprimés. L'ordinateur devra ensuite redémarrer.
       *[other] Le pilote, son service en arrière-plan et { $count } paquets installés avec lui sont supprimés. L'ordinateur devra ensuite redémarrer.
    }
store-driver-un-service =
    { $count ->
        [0] Le service en arrière-plan est supprimé.
        [one] Le service en arrière-plan et { $count } paquet installé avec lui sont supprimés.
       *[other] Le service en arrière-plan et { $count } paquets installés avec lui sont supprimés.
    }
store-driver-not-offered = Le fichier ne contient aucun pilote ni service en arrière-plan.
store-driver-unreadable = Le paquet n'a pas pu être lu.
store-driver-bad-path = Le paquet contient un chemin de fichier qui mène hors de son emplacement.
store-driver-arch = Le paquet est destiné aux ordinateurs { $arch }.
store-driver-trindle = Le paquet fait partie de Trindle.
store-driver-essential = Le paquet se déclare essentiel.
store-driver-debian-name = Debian a un paquet appelé { $name }.
store-driver-no-lists = La liste des paquets de Debian est absente. Rechercher d'abord les mises à jour.
store-driver-removes-needed = Cela supprimerait { $name }, dont l'ordinateur a besoin.
store-driver-changes-needed = Il a besoin d'une version plus récente de { $name }. Mettre d'abord l'ordinateur à jour.
store-driver-replaces = Il prend la place de { $name }.
store-driver-downgrade = Cela installerait des versions plus anciennes de paquets.
store-driver-elsewhere = Il a besoin de { $name }, qui ne vient pas de Debian.
store-driver-overwrites = Cela écraserait { $file }.
store-driver-diverts = Il met de côté des fichiers d'un autre paquet.
store-driver-apt = Installation impossible : { $why }
store-driver-not-regular = Le fichier n'a pas pu être transmis.
store-driver-too-big = Le paquet est trop volumineux.
store-driver-not-same = Le fichier n'est pas celui qui a été montré.
store-driver-snapshot-failed = L'instantané a échoué.
store-driver-failed = { $name } n'a pas été installé et a été retiré.
store-driver-build = Le pilote n'a pas pu être compilé pour cet ordinateur, il a donc été retiré.
store-driver-stuck = { $name } n'est installé qu'en partie. Le désinstaller depuis Installées.
store-driver-diverted = { $name } a mis de côté des fichiers système, il a donc été retiré.
store-driver-not-listed = Cela n'a pas été installé depuis un fichier.
store-driver-other-version = La version installée a changé, elle n'a donc pas été supprimée.
store-driver-takes-more = Le supprimer supprimerait aussi { $name }.
store-driver-left = Ses propres étapes de désinstallation ont échoué et ont été ignorées. Certains de ses fichiers peuvent rester.
polkit-step-driver-take = Lire un paquet de pilote
polkit-step-driver-install = Installer { $name } pour tout l'ordinateur depuis { $file } ({ $code })
polkit-step-driver-remove = Désinstaller { $name } de tout l'ordinateur
store-driver-snapshot-name = Avant l'installation de { $name }
