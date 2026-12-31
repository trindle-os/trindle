
# machine translated (French), not yet reviewed by a person.

# Window title when the keyring is started for the first time, with no keyring yet.
keyring-title-start = Démarrer le trousseau

# Window title when the keyring is there and needs its password to open.
keyring-title-unlock = Déverrouiller le trousseau

# Heading over the password box, and the tip shown in the box while it is empty.
keyring-password = Mot de passe

# SAFETY: needs a human review before it ships
# Main button at the bottom of the password window that checks the password.
keyring-unlock = Déverrouiller

# SAFETY: needs a human review before it ships
# Button at the bottom of the password window that closes it without unlocking.
keyring-cancel = Annuler


# Shown under the password box while the password is being checked.
keyring-checking = Vérification…

# Under the title when no keyring exists yet and a program wants to keep a password.
keyring-why-none = Un programme souhaite conserver un mot de passe en lieu sûr. Saisir le mot de passe de session pour démarrer le trousseau. Il s'ouvre ensuite tout seul à l'ouverture de session.

# Under the title when the keyring was made with a different password from the login one.
keyring-why-old = Le mot de passe de session n'est pas celui avec lequel le trousseau a été créé. Saisir l'ancien une seule fois. Le trousseau s'ouvre ensuite tout seul à l'ouverture de session.

# Under the title when no password was typed at log in, for example with a fingerprint or automatic log in.
keyring-why-no-login = Aucun mot de passe saisi à l'ouverture de session (empreinte digitale ou connexion automatique), donc le trousseau n'a pas pu s'ouvrir tout seul. Saisir le mot de passe de session.

# Under the title when a program asks for a saved password and the keyring is shut.
keyring-why-wanted = Un programme demande un mot de passe enregistré. Saisir le mot de passe de session pour déverrouiller le trousseau.

# Shown under the box when the keyring has stopped before it could check the password.
keyring-stopped = Le trousseau s'est arrêté

# Shown under the box when the password does not open the keyring.
keyring-not-the-keyring-password = Mot de passe du trousseau incorrect

# Shown under the box when the keyring file is damaged and has been left as it is.
keyring-damaged-left = Le fichier du trousseau est endommagé, donc Trindle ne l'a pas modifié

# Shown under the box when the password is not the person's login password.
keyring-not-login-password = Mot de passe de session incorrect

# Shown in Settings when the password typed there is not the person's password.
keyring-not-your-password = Mot de passe incorrect.

# Shown in Settings when the old keyring is still running after its time to stop has run out.
keyring-would-not-stop = L'ancien trousseau ne s'est pas arrêté.

# Said when the keyring is locked and cannot be used.
keyring-error-locked = Le trousseau est verrouillé

# Said when the password given does not open the keyring.
keyring-error-wrong-password = Mot de passe du trousseau incorrect

# Said when the collection or item asked for is not there.
keyring-error-no-such = Cet élément n'existe pas

# Said when the keyring file cannot be read as a keyring.
keyring-error-damaged = Le fichier du trousseau est endommagé


# Under the reason, naming the program that asked, when the keyring can find its name.
keyring-asked-by = Demandé par { $program }

# Told to a program that asked while the keyring was taking over from the one before and many calls already waited.
keyring-starting = Le trousseau démarre. Réessayez.

# The program in "Asked for by", for a program on the bus: $name is the name it gives itself, which anything can claim.
keyring-named-itself = un programme qui se fait appeler { $name }

# Said to a program that gave a password with letters the keyring can't read, so no keyring is made with it.
keyring-password-unreadable = Le trousseau ne peut pas utiliser certains caractères de ce mot de passe.

# Said when the keyring file was made by a newer Trindle, which this one leaves as it is.
keyring-error-newer = Un Trindle plus récent a créé le trousseau, donc il n'a pas été modifié

# Said when the keyring could not be written because the disk is full.
keyring-error-full = Le disque est plein, le trousseau n'a donc pas été modifié

# Said when the keyring could not be written because the home folder is read-only.
keyring-error-read-only = Le dossier personnel n'est pas accessible en écriture, donc le trousseau n'a pas été modifié

# Said when the keyring written did not read back whole, so the old one was kept.
keyring-error-not-written = Le trousseau n'a pas pu être écrit, il est donc resté tel quel
# Said when the keyring's place has no folder to keep it in, so it wasn't written.
keyring-error-no-folder = Le trousseau n'a pas de dossier où être conservé
# Said when the keyring could not be locked up for writing, so it wasn't changed.
keyring-error-not-sealed = Le trousseau n'a pas pu être verrouillé, il est donc resté tel quel

# Said when another program was writing the keyring for too long.
keyring-error-busy = Autre chose écrit dans le trousseau. Réessayez.
