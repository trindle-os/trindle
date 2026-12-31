
# machine translated (French), not yet reviewed by a person.

# Red words under the box that names a program for the fence when the name cannot be used.
store-fence-bad-name = Trindle ne peut pas utiliser ce nom de programme.

# Red words when a fence setting could not be written to its file.
store-fence-not-saved = Cela n'a pas été enregistré.

# Red words when the folder chosen to share does not exist.
store-fence-no-folder = Choisissez un dossier qui existe.

# SAFETY: needs a human review before it ships
# Red words when the whole home folder is chosen to share.
store-fence-whole-home = Tout le dossier personnel reste privé.

# Red words when a folder that holds the home folder is chosen to share.
store-fence-holds-home = Le dossier contient le dossier personnel, il reste donc privé.

# Red words when a folder outside the home folder is chosen to share.
store-fence-outside-home = Seuls les dossiers à l'intérieur du dossier personnel peuvent être partagés.

# SAFETY: needs a human review before it ships
# Red words when a hidden folder is chosen to share.
store-fence-hidden = Les dossiers cachés restent toujours privés.

# Red words when a folder that keeps passwords or mail is chosen to share.
store-fence-passwords = Le dossier contient des mots de passe ou du courrier, il reste donc privé.

# Red words when a program has no folder of settings of its own to use.
store-fence-no-settings = Ce programme n'a pas de dossier de réglages à utiliser.

# Red words under the box that names a site AI programs may reach, when the name is not one.
store-fence-bad-site = Tapez le nom d'un site, comme api.example.com, ou *.example.com pour tous les sites sous ce nom.

# Red words under the box that names a computer AI programs may reach by ssh, when the name is not one.
store-fence-bad-computer = Tapez le nom d'un ordinateur, comme nas.local.

# Red words under the box of settings for AI programs, when a line is not NAME=value.
store-fence-bad-env = Écrivez chacun sous la forme NOM=valeur.

# Red words under the box of settings for AI programs, when a name has no capitals.
store-fence-bad-env-capitals = Écrivez chacun sous la forme NOM=valeur, avec des majuscules.

# Words above the question when an AI program asks to use a folder.
store-fence-ask-share = Un programme d'IA demande à utiliser le dossier. Il ne peut pas le voir pour l'instant.

# Words above the question when an AI program asks to run something as the administrator.
store-fence-ask-admin = Un programme d'IA demande à exécuter la commande en tant qu'administrateur. Elle s'exécuterait en dehors de l'enclos et pourrait voir tout ce que le compte peut voir.

# Small heading of the window that asks about an AI program.
store-fence-ai-program = Programme d'IA

# Words beside the switch that lets an AI program only read a folder, and the switch's spoken name.
store-fence-read-only = Lecture seule

# Note under the question about a folder.
store-fence-sees-next = Le programme voit le dossier dès son prochain démarrage.

# SAFETY: needs a human review before it ships
# Tip of the round button that refuses a folder.
store-fence-no = Annuler

# Tip of the round button that shares a folder until the session ends.
store-fence-share-session = Partager pour la session

# SAFETY: needs a human review before it ships
# Main button that shares a folder for good.
store-fence-share-always = Toujours partager

# SAFETY: needs a human review before it ships
# Tip of the round button that refuses to run something as the administrator.
store-fence-dont-allow = Ne pas autoriser

# SAFETY: needs a human review before it ships
# Main button that lets something run as the administrator.
store-fence-allow = Autoriser

# Said to an AI program: the command it asked to run as administrator is too long to show in full.
store-fence-ask-too-long = Cette commande est trop longue pour être affichée en entier, Trindle ne l'a donc pas exécutée.

# Said to an AI program: another request is waiting for the person to answer.
store-fence-ask-busy = Une autre demande attend une réponse.

# Said to an AI program: the person did not allow its command.
store-fence-ask-refused = La demande n'a pas été autorisée.

# Said to an AI program that asked for a program the fence does not offer. { $name } is its name.
store-fence-not-here = { $name } n'est pas disponible à l'intérieur de la clôture.

# Said to an AI program: the command it asked for could not be started outside the fence.
store-fence-not-started = Trindle n'a pas pu la démarrer en dehors de l'enclos.

# Said to an AI program that asked to share a folder without giving its full path.
store-fence-share-path = Donnez le chemin complet du dossier.

# Said to an AI program: the person did not share the folder it asked for.
store-fence-share-refused = Le dossier n'a pas été partagé.

# Said to an AI program: the folder it asked for is shared.
store-fence-shared = Partagé. Le dossier est là dès le prochain démarrage du programme.

# Said to an AI program that asked for ssh without naming a computer.
store-fence-ssh-name = Nommez l'ordinateur à joindre.

# Said to an AI program that asked for ssh to a name that is not a computer ssh may reach from the fence.
store-fence-ssh-bad = Les programmes d'IA dans l'enclos ne peuvent pas joindre cet ordinateur avec ssh.

# Said to an AI program: the ssh key for AI programs could not be made. { $why } is the reason.
store-fence-key-failed = Trindle n'a pas pu créer la clé pour les programmes d'IA : { $why }

# Said to an AI program that asked to run something as administrator without naming a command.
store-fence-sudo-name = Nommez une commande à exécuter.

# Printed by a stand-in command inside the fence when the fence cannot reach the outside. { $name } is the command.
store-fence-stand-in-gone = { $name } n'est pas disponible.

# Printed by a stand-in command inside the fence for a command it does not offer. { $name } is the command.
store-fence-stand-in-outside = { $name } n'est pas disponible à l'intérieur de la clôture. Demandez qu'il soit exécuté à l'extérieur.

# Printed by a stand-in command inside the fence when its line to the outside is missing. { $name } is the command.
store-fence-stand-in-line = { $name } : Trindle n'a pas pu joindre l'enclos pour envoyer la demande.

# Printed by a stand-in command inside the fence when its request could not be sent. { $name } is the command.
store-fence-stand-in-unsent = { $name } : la demande n'a pas été envoyée.

# Printed when the kernel refused the fence's file limits. { $why } is the kernel's reason.
store-fence-landlock = L'enclos n'a pas pu verrouiller ses dossiers : { $why }

# Printed when the fence could not start. { $why } is the reason.
store-fence-start-sockets = La clôture n'a pas démarré : { $why }.

# Printed when the fence could not make a private home. { $path } is the folder, { $why } the reason.
store-fence-start-home = La clôture n'a pas démarré : { $path } : { $why }

# Printed when an AI program starts in a folder it cannot see.
store-fence-private = Les dossiers sont privés pour les programmes d'IA. Pour en laisser un travailler dans un dossier, partager le dossier dans Réglages, sous Programmes d'IA.

# Printed when the fence could not start because its system call filter could not be made.
store-fence-start-filter = L'enclos n'a pas démarré, car Trindle n'a pas pu mettre en place son filtre de sécurité.

# Printed when the fence could not start because its network limit could not be set up.
store-fence-start-net = La clôture n'a pas démarré : la limite réseau n'a pas pu être mise en place.

# Printed when the fence could not start because bubblewrap would not run. { $why } is the reason.
store-fence-start-bwrap = L'enclos n'a pas démarré, car bubblewrap n'a pas pu s'exécuter : { $why }

# Printed when the program asked for is not found outside the fence. { $name } is its name.
store-fence-not-found = { $name } n'est pas sur l'ordinateur en dehors de l'enclos.
# Printed when the fence could not start because the kernel is too old.
store-fence-kernel-old = le noyau est plus ancien que Linux 6.12
# Reply to an AI program whose request header is too long.
store-fence-head-long = L'en-tête de la demande est trop long.
# Reply to an AI program that asks for anything but a secure connection.
store-fence-https-only = L'enclos n'autorise que les connexions sécurisées (https) vers les hôtes de la liste.
# Reply to an AI program whose host and port cannot be read.
store-fence-bad-target = L'hôte et le port ne sont pas valides.
# Reply to an AI program asking for a host that is not on the list. { $host } is the host.
store-fence-host-refused = { $host } n'est pas dans la liste des hôtes autorisés. L'ajouter dans Réglages, Programmes d'IA.
# Reply to an AI program when a listed host cannot be reached. { $host } is the host.
store-fence-host-unreachable = Trindle n'a pas pu joindre { $host }.
# Reply to an AI program using an ssh option the fence does not allow. { $name } is the option.
store-fence-ssh-option = L'option ssh { $name } n'est pas autorisée dans l'enclos.
# Reply to an AI program using an ssh flag with no value. { $flag } is the letter.
store-fence-ssh-needs-value = L'option ssh -{ $flag } nécessite une valeur.
# Reply to an AI program using an ssh flag with a value that is not allowed.
store-fence-ssh-flag-value = L'option ssh -{ $flag } { $value } n'est pas autorisée dans l'enclos.
# Reply to an AI program using an ssh flag that is not allowed. { $flag } is the letter.
store-fence-ssh-flag = L'option ssh -{ $flag } n'est pas autorisée dans l'enclos.
# Reply to an AI program asking ssh to reach a computer that is not on the list.
store-fence-ssh-host-refused = { $host } n'est pas dans la liste des ordinateurs autorisés. L'ajouter dans Réglages, Programmes d'IA.
# Reply to an AI program using a sudo option the fence does not allow. { $kind } is the command, { $option } the option.
store-fence-sudo-option = { $kind } { $option } n'est pas disponible dans l'enclos.

# Printed once for each shared folder that is gone, or has a link on the way, when an AI program starts.
store-fence-share-left-out = Un dossier partagé n'a pas pu être ouvert en toute sécurité, il est donc laissé de côté.
