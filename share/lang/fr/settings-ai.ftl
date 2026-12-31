
# machine translated (French), not yet reviewed by a person.

# Name of the AI programs page, in the page list, as its heading and on the card listing the programs.
settings-ai-title = Programmes d'IA

# Words people may search for to find the AI programs page, separated by spaces.
settings-ai-keywords = ai programs claude codex cursor gemini aider agent fence sandbox private folders share ssh keys token sudo ia programmes d'ia enclos bac à sable dossiers privés partager clés jeton

# Headline of the AI programs page.
settings-ai-note = L'enclos tient les programmes d'IA à l'écart des fichiers personnels. Par exemple, il empêche un programme piégé de collecter des relevés bancaires et de les envoyer. La protection a des limites et n'est pas une garantie. Quelque chose pourrait quand même passer si un programme est déterminé, si les logiciels de l'ordinateur ont une faille, ou si une demande est approuvée ou un dossier partagé.

# Red words when a change to the fence could not be made.
settings-ai-not-changed = Modification du réglage impossible. Réessayer.

# Said beside a setting on the AI programs page once it is saved.
settings-ai-saved = Enregistré

# Title of the window for choosing a folder to share with AI programs.
settings-ai-choose-folder = Choisir un dossier à partager

# Red words when the key for AI programs to reach computers by ssh could not be made.
settings-ai-key-not-made = Création de la clé impossible. Réessayer.

# Label of the switch that limits the network of AI programs, and heading of its line.
settings-ai-limit-net = Sites listés uniquement

# Tip of the button that removes a site from the list AI programs may reach.
settings-ai-stop-site = Retirer le site

# Example in the box for typing a site AI programs may reach.
settings-ai-eg-site = api.anthropic.com

# Tip of the button that adds a site AI programs may reach.
settings-ai-let-site = Ajouter un site

# Heading of the line for adding a site.
settings-ai-add-site = Ajouter un site

# Heading of the card that limits the network of AI programs.
settings-ai-network = Réseau

# Help text of the Network card (the information button).
settings-ai-network-about = Désactivé, les programmes d'IA utilisent le réseau normalement. Activé, ils n'accèdent qu'aux sites ci-dessous, en https, et l'enclos n'a pas de réseau propre. Les outils d'un programme doivent utiliser les réglages de proxy qui leur sont donnés. Ajouter le site du service d'IA, et toute source de paquets nécessaire à une installation.

# Label of the switch that keeps AI programs inside the fence, and heading of its line.
settings-ai-keep-inside = Garder dans l'enclos

# Under the fence switch when it is off.
settings-ai-fence-off = L'enclos est désactivé. Les programmes d'IA voient maintenant tout ce que l'utilisateur voit.

# Heading of the card with the fence switch.
settings-ai-the-fence = L'enclos

# Help text of The fence card (the information button).
settings-ai-fence-about = Les programmes d'IA peuvent toujours utiliser le système. À la place du dossier personnel, ils reçoivent un dossier privé vide, conservé d'une fois à l'autre. Seuls les dossiers partagés y apparaissent. Ils ne voient ni les autres programmes, ni la session, ni les clés, ni les mots de passe. Un programme lancé autrement, sans passer par un nom de la liste, n'est pas dans l'enclos.

# SAFETY: needs a human review before it ships
# Label of the switch that fences one AI program: its name is { $name }.
settings-ai-fence-name = Placer { $name } dans l'enclos

# Tip of the button that takes one program off the list: its name is { $name }.
settings-ai-take-off = Retirer { $name }

# Label of the switch for using a program's existing settings folder: its name is { $name }.
settings-ai-own-for = Utiliser le dossier existant pour { $name }

# Heading of the line with the switch for using a program's existing settings folder.
settings-ai-own = Utiliser le dossier existant

# Example in the box for typing the name of an AI program.
settings-ai-eg-program = claude

# Tip of the button that adds an AI program, and heading of its line.
settings-ai-add-program = Ajouter un programme

# Help text of the AI programs card (the information button).
settings-ai-programs-about = Les programmes démarrent dans l'enclos. Si Utiliser le dossier existant est désactivé, un programme démarre avec un nouveau dossier privé. Chaque programme se connecte par lui-même, à l'intérieur de l'enclos.

# Heading of the line shown when no folder is shared with AI programs.
settings-ai-nothing-shared = Rien n'est partagé

# Label of the switch that lets AI programs only read a shared folder.
settings-ai-only-read = Lecture seule

# Tip of the button that stops sharing a folder with AI programs.
settings-ai-make-private = Retirer le dossier

# Under a shared folder's path, beside the switch that makes it read only.
settings-ai-only-read-short = Lecture seule

# SAFETY: needs a human review before it ships
# Tip of the button that shares a folder, and heading of its line.
settings-ai-share-folder = Ajouter un dossier

# Heading of the card listing folders shared with AI programs.
settings-ai-shared = Dossiers partagés

# Help text of the shared folders card (the information button).
settings-ai-shared-about = Les autres dossiers du dossier personnel restent privés. Les dossiers cachés et ceux qui contiennent des clés, des mots de passe ou du courrier ne peuvent jamais être partagés. Un dossier partagé est disponible au prochain démarrage du programme.

# Tip of the button that removes a computer from the list AI programs may reach by ssh.
settings-ai-stop-computer = Retirer l'ordinateur

# Example in the box for typing a computer AI programs may reach by ssh.
settings-ai-eg-computer = nas.local

# Tip of the button that adds a computer AI programs may reach by ssh.
settings-ai-let-computer = Ajouter un ordinateur

# Heading of the line for adding a computer.
settings-ai-add-computer = Ajouter un ordinateur

# Note showing the public key to put on each computer: the key is { $key }.
settings-ai-put-key = Placer la clé sur chaque ordinateur : { $key }

# SAFETY: needs a human review before it ships
# Tip of the button that makes a key for AI programs.
settings-ai-make-key = Créer la clé

# Heading of the line for making a key for AI programs.
settings-ai-make-key-for = Créer une clé

# Heading of the card listing computers AI programs may reach by ssh.
settings-ai-ssh = Ordinateurs (ssh)

# Help text of the ssh card (the information button).
settings-ai-ssh-about = À l'intérieur de l'enclos, ssh passe par Trindle, avec une clé propre et seulement pour les ordinateurs listés. Les programmes d'IA ne voient jamais les clés personnelles.

# Tip of the button that stops giving AI programs a key.
settings-ai-stop-key = Retirer la clé

# Example in the box for typing a key to give AI programs: a name, an equals sign and the value.
settings-ai-eg-key = NOM=valeur

# Tip of the button that gives AI programs a key.
settings-ai-give-key = Ajouter une clé

# Heading of the line for adding a key.
settings-ai-add-key = Ajouter une clé

# Heading of the card listing keys given to AI programs.
settings-ai-keys = Clés

# Help text of the keys card (the information button).
settings-ai-keys-about = Les programmes d'IA ne reçoivent jamais les clés et jetons de la session, seulement les clés ajoutées à la liste.
# Under the AI programs card, greyed, when none of the listed AI programs is on this computer.
settings-ai-none-installed = Aucun programme d'IA installé
# Under the box, when the program typed in to add is not on this computer.
settings-ai-not-installed = Programme non installé. Vérifier le nom.

# Heading of the card that saves and puts back Claude's files.
settings-ai-copy-title = Copie de Claude

# Help text of the Copy of Claude card (the information button).
settings-ai-copy-about = Enregistre les dossiers et réglages de Claude, ainsi que les dossiers de projet ajoutés, dans un seul fichier daté du dossier des sauvegardes de Claude. Les identifiants de connexion sont exclus. Claude ne doit pas être en cours d'exécution. Les fichiers qui seraient remplacés sont conservés à côté des nouveaux.

# Tip of the button that saves a copy of Claude, and heading of its line.
settings-ai-copy-save = Enregistrer une copie

# Tip of the button that puts the newest copy of Claude back, and heading of its line.
settings-ai-copy-back = Restaurer la copie la plus récente

# Tip of the button that adds a project folder to the copy, and heading of its line.
settings-ai-copy-add = Ajouter un dossier de projet

# Tip of the button that takes a project folder out of the copy.
settings-ai-copy-forget = Retirer

# Title of the window for choosing a project folder for the copy.
settings-ai-copy-choose = Choisir un dossier de projet

# Said beside the button while the copy is saved or put back.
settings-ai-copy-working = En cours

# Red words when the copy could not be saved or put back and no cause is known.
settings-ai-copy-not-done = Impossible de terminer. Réessayer.

# Under the button when some files were left out: { $count } is how many.
settings-ai-copy-left-out = Terminé. { $count } fichiers n'ont pas été inclus.

# Red words when Claude is running.
settings-ai-backup-running = Claude est en cours d'exécution. Fermez-le et réessayez.

# Red words when another copy of Trindle is saving or putting back.
settings-ai-backup-busy = Une autre copie est en cours d'enregistrement ou de restauration. Réessayer plus tard.

# Red words when there is nothing to save, or no saved copy to put back.
settings-ai-backup-nothing = Rien à enregistrer ni à restaurer

# Red words when a saved copy can't be trusted and nothing was put back.
settings-ai-backup-bad = Cette copie est inutilisable. Rien n'a été modifié.

# Red words when there is too much to save.
settings-ai-backup-too-much = Trop de choses à enregistrer. Retirer des dossiers de projet, puis réessayer.

# Red words when the folder chosen can't be used as a project folder.
settings-ai-backup-folder = Ajout du dossier impossible. En choisir un autre.
