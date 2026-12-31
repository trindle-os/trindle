
# machine translated (French), not yet reviewed by a person.

# Name of the About page in the Settings side bar and its title.
settings-about-title = À propos de l'ordinateur

# Words the Settings search matches the About page by, in lower case.
settings-about-keywords = hostname computer name network name about system version debian trindle memory ram processor cpu disk graphics screen model kernel rolling release activity running programs busy task manager system monitor disks drives usb space nom ordinateur réseau système mémoire processeur disque écran noyau activité programmes moniteur disques espace

# What is shown when a fact about the computer cannot be found.
settings-about-unknown = Inconnu

# The processor line; model is its name and cores how many threads it runs at once.
settings-about-processor =
    { $cores ->
        [one] { $model }, { $cores } thread
        [many] { $model }, { $cores } threads
       *[other] { $model }, { $cores } threads
    }

# The graphics line for an Intel graphics chip.
settings-about-gpu-intel = Graphisme Intel

# The graphics line for an AMD graphics chip.
settings-about-gpu-amd = Graphisme AMD

# The graphics line for an NVIDIA graphics chip.
settings-about-gpu-nvidia = Graphisme NVIDIA

# The graphics line inside a virtual machine.
settings-about-gpu-virtual = Graphisme de machine virtuelle

# The graphics line for a graphics chip of a kind Trindle does not name.
settings-about-gpu-other = Autre carte graphique

# One screen in use: its size in pixels and how many times a second it redraws.
settings-about-screen = { $width } × { $height } à { $hz } Hz

# Figure on the memory tile: how much memory is in use now; amount is like 5.0 GB.
settings-about-in-use = { $amount } utilisés

# Figure on the disk tile: how much disk is free; amount is like 290 GB.
settings-about-free = { $amount } libres

# Words under the figure on the memory and disk tiles: the whole size; amount is like 16 GB.
settings-about-of = sur { $amount }

# The sentence at the top of About; version is Trindle's version and on is how long the computer has been on, like "3 hours".
settings-about-said = Trindle { $version }. Allumé depuis { $on }.

# The same sentence at the top of About when the disk is nearly full.
settings-about-said-full = Trindle { $version }. Allumé depuis { $on }. Le disque est presque plein.

# How long a start took, under a minute, in the list of starts; n is like 9.8.
settings-about-boot-seconds = { $n } secondes

# How long a start took, a minute or more, in the list of starts; n is like 1:05.2.
settings-about-boot-minutes = { $n } minutes

# How long the computer has been switched on, under an hour.
settings-about-up-minutes =
    { $n ->
        [one] { $n } minute
        [many] { $n } minutes
       *[other] { $n } minutes
    }

# How long the computer has been switched on, under two days.
settings-about-up-hours =
    { $n ->
        [one] { $n } heure
        [many] { $n } heures
       *[other] { $n } heures
    }

# How long the computer has been switched on, two days or more.
settings-about-up-days =
    { $n ->
        [one] { $n } jour
        [many] { $n } jours
       *[other] { $n } jours
    }

# Red words under the computer name box when the name is not allowed.
settings-about-name-bad = Utilisez uniquement des lettres, des chiffres et des traits d'union. Ne commencez ni ne finissez par un trait d'union.

# Words under the computer name box while the password window is open.
settings-about-name-waiting = En attente du mot de passe…

# Red words under the computer name box when renaming failed.
settings-about-name-failed = Impossible de renommer l'ordinateur.

# Words under the computer name box after renaming worked.
settings-about-name-done = Les programmes ouverts utilisent le nouveau nom après la prochaine ouverture de session.

# Placeholder and spoken name of the typing box for the computer's name.
settings-about-name-entry = Nom de l'ordinateur

# Tip of the save button beside the computer name box.
settings-about-rename = Renommer l'ordinateur

# Bold line of the computer name setting.
settings-about-name = Nom de l'ordinateur

# Heading of the card with the computer's name.
settings-about-name-group = Nom

# Heading of the card about the computer's hardware.
settings-about-hardware = Ordinateur

# Heading of the card about the software.
settings-about-software = Logiciel

# Bold line naming Trindle's compositor.
settings-about-sw-compositor = Le compositeur propre à Trindle

# Bold line saying how many apps are installed; n is the count.
settings-about-sw-apps =
    { $n ->
        [one] { $n } application
        [many] { $n } applications
       *[other] { $n } applications
    }

# Heading of the card with the ways to Activity and Drives.
settings-about-more = Plus de détails

# Bold line of the setting that opens Activity.
settings-about-activity = Programmes en cours

# Tip of the arrow that opens the Activity program.
settings-about-activity-name = Activité

# Bold line of the setting that opens Drives.
settings-about-drives = Disques et espace

# Tip of the arrow that opens the Drives program.
settings-about-drives-name = Disques

# Red words under the start-up times line when the file could not be saved.
settings-about-times-failed = Trindle n'a pas pu enregistrer les temps de démarrage dans Downloads.

# First line of the saved start-up times file: the two columns, separated by a comma.
settings-about-times-heading = Date et heure,Secondes

# File name of the saved start-up times, in Downloads.
settings-about-times-file = Temps de démarrage de Trindle.csv

# Words under the start-up times line after the file was saved; file is the file's name.
settings-about-times-saved = Dans Downloads, sous le nom { $file }

# Label of the word button that saves every start-up time.
settings-about-times-save = Enregistrer

# Spoken name of the Save button for the start-up times.
settings-about-times-save-spoken = Enregistrer tous les temps de démarrage dans Downloads

# Bold line of the setting that saves the start-up times.
settings-about-times-keep = Enregistrer chaque temps de démarrage

# Heading of the card with the last ten start-up times.
settings-about-times = Les dix derniers démarrages

# Heading of the memory tile.
settings-about-memory = Mémoire

# Heading of the disk tile.
settings-about-disk = Disque

# Heading of the card on About that holds the switch and the optional names for problem reports.
settings-about-reports = Rapports de problème

# Switch: whether Trindle asks about problems and about sharing reports. Name of the switch for the screen reader too.
settings-about-reports-offer = Proposer d'envoyer des rapports

# Box for the optional Buildmorphic username, also its name for the screen reader. Buildmorphic is a name.
settings-about-reports-name = Nom d'utilisateur Buildmorphic

# Box for the optional GitHub name, also its name for the screen reader. GitHub is a name.
settings-about-reports-github = Nom GitHub

# Name of the round button that opens the Buildmorphic community website, and of its line.
settings-about-reports-community = Communauté

# Said under the switch when it is turned off and reports that were waiting to be sent were deleted; n is how many.
settings-about-reports-deleted =
    { $n ->
        [one] Désactivé. { $n } rapport en attente a été supprimé.
       *[other] Désactivé. { $n } rapports en attente ont été supprimés.
    }

# Said in red under the switch when it is turned off but some waiting reports could not be deleted; n is how many.
settings-about-reports-kept =
    { $n ->
        [one] Désactivé, mais { $n } rapport en attente n'a pas pu être supprimé.
       *[other] Désactivé, mais { $n } rapports en attente n'ont pas pu être supprimés.
    }

# Heading of the card with the switch for looking for updates.
settings-about-updates = Mises à jour

# Bold line of the switch for looking for updates by itself; also the switch's name for a screen reader.
settings-about-updates-by-itself = Rechercher les mises à jour

# Words under the Check for updates switch while the password window is open.
settings-about-updates-waiting = En attente du mot de passe…

# Bold line of the switch for Debian's security fixes; also the switch's name for a screen reader.
settings-about-security = Mises à jour de sécurité

# Warning line under the Security updates switch when it is off.
settings-about-security-off = Les correctifs de sécurité ne s'installent plus tout seuls.

# Said in red under the switch when it is turned off but the Reporting add-on could not delete the reports it keeps; the reason follows.
settings-about-reports-addon-kept = Désactivé, mais les rapports en attente du module Reporting n'ont pas été supprimés.
