
# machine translated (French), not yet reviewed by a person.

# Name of the Users page, in the page list and as its heading.
settings-users-title = Utilisateurs

# Words people may search for to find the Users page, separated by spaces.
settings-users-keywords = comptes personnes mot de passe image photo administrateur empreinte doigt lecteur

# Beside a change that is waiting for the administrator's password to be typed.
settings-users-waiting = En attente du mot de passe…

# Headline of the Users page when nobody on the computer is an administrator.
settings-users-sum-nobody-admin = Personne n'est administrateur, donc personne ne peut installer ni modifier des choses pour tout le monde.

# Headline of the Users page when you are the only person and an administrator.
settings-users-sum-only-you = Une personne utilise l'ordinateur, en tant qu'administrateur.

# Headline of the Users page when one person who is not you uses the computer.
settings-users-sum-only-one = Une personne utilise l'ordinateur.

# Headline of the Users page: how many people use the computer, and you are the one administrator.
settings-users-sum-you-admin =
    { $n ->
        [one] { $n } personne utilise l'ordinateur, en tant qu'administrateur.
       *[other] { $n } personnes utilisent l'ordinateur. La personne connectée est administrateur.
    }

# Headline of the Users page: how many people use the computer, and one of them is the administrator.
settings-users-sum-one-admin =
    { $n ->
        [one] { $n } personne utilise l'ordinateur, en tant qu'administrateur.
       *[other] { $n } personnes utilisent l'ordinateur. L'une d'elles est administrateur.
    }

# Headline of the Users page: how many people use the computer and how many are administrators.
settings-users-sum-admins =
    { $n ->
        [one] { $n } personne utilise l'ordinateur. { $a } sont administrateurs.
       *[other] { $n } personnes utilisent l'ordinateur. { $a } sont administrateurs.
    }

# Under a person's name on their card when the card is yours.
settings-users-this-is-you = Connecté maintenant

# Under a person's name on their card when the card is someone else's: the name shown is their login name.
settings-users-login-name = Nom de connexion

# Tip of the round button on a person's card that picks their picture, and title of the window that opens.
settings-users-choose-picture = Choisir une image

# Name of the picture type filter in the window for choosing a person's picture.
settings-users-pictures-filter = Images

# Tip of the round button on a person's card that changes their password.
settings-users-change-password = Changer le mot de passe

# SAFETY: needs a human review before it ships
# Tip of the round button on a person's card that deletes them and their files.
settings-users-delete = Supprimer le compte et les fichiers

# SAFETY: needs a human review before it ships
# Said beside a person once they are deleted.
settings-users-deleted = Supprimé

# SAFETY: needs a human review before it ships
# Label of the administrator switch and of the line it sits on, on a person's card and in the Add someone form.
settings-users-administrator = Administrateur

# Tip of the administrator switch on your own card, and said when you press it: you cannot remove your own administrator rights.
settings-users-cannot-take-away = Impossible de retirer les droits d'administrateur du compte utilisé.

# Said beside a person after they are made an administrator.
settings-users-admin-now = Maintenant administrateur

# SAFETY: needs a human review before it ships
# Said beside a person after they stop being an administrator.
settings-users-admin-no-longer = N'est plus administrateur

# SAFETY: needs a human review before it ships
# Typing box in the change password form, for your own current password.
settings-users-current-password = Mot de passe actuel

# SAFETY: needs a human review before it ships
# Typing box in the change password form for the new password.
settings-users-new-password = Nouveau mot de passe

# Typing box in the change password form where the new password is typed again.
settings-users-again = Répéter le mot de passe

# Button in the change password form that saves the new password.
settings-users-save = Enregistrer

# Spoken name of the Save button in the change password form.
settings-users-save-new = Enregistrer le mot de passe

# SAFETY: needs a human review before it ships
# Tip of the button that closes a form on the Users page without saving.
settings-users-cancel = Annuler

# Red words in the change password form when your current password was left empty.
settings-users-need-current = Saisir aussi le mot de passe actuel, pour que les identifiants enregistrés continuent de fonctionner.

# SAFETY: needs a human review before it ships
# Red words in the change password form when the new password is too short.
settings-users-at-least-8 = Utilisez au moins 8 caractères.

# Red words in the change password form when the two new passwords differ.
settings-users-no-match = Les mots de passe ne correspondent pas.

# SAFETY: needs a human review before it ships
# Said beside a person once their password is changed.
settings-users-password-changed = Mot de passe changé

# Red words after a password change when the saved logins could not take the new password.
settings-users-not-rekeyed = Mot de passe changé, mais les identifiants enregistrés utilisent encore l'ancien.

# Red words when the chosen file is not a picture the page can use.
settings-users-png-please = Choisir une image PNG, JPG ou WebP.

# Red words when a person's picture could not be changed.
settings-users-picture-not-changed = Impossible de changer l'image. Réessayer.

# Red words when your new picture works at login but could not be copied to your home folder.
settings-users-picture-not-shared = L'image s'affiche sur l'écran de connexion, mais Trindle n'a pas pu la partager avec les autres programmes.

# Heading of the form for adding a person.
settings-users-add-someone = Ajouter quelqu'un

# Heading of the line in the Add someone form that holds the button.
settings-users-new-account = Nouveau compte

# Typing box in the Add someone form for the person's full name.
settings-users-full-name = Nom complet

# Typing box in the Add someone form for the login name.
settings-users-login-name-lower = Nom de connexion, en minuscules

# SAFETY: needs a human review before it ships
# Typing box in the Add someone form for the first password.
settings-users-password = Mot de passe

# Tip of the button that adds the new person.
settings-users-add-this = Ajouter une personne

# Red words when the login name typed is not allowed.
settings-users-login-rules = Les noms de connexion sont des lettres minuscules et des chiffres, et commencent par une lettre.

# SAFETY: needs a human review before it ships
# Red words when the new person's password is too short.
settings-users-password-8 = Le mot de passe doit avoir au moins 8 caractères.

# Red words when the login name typed is already taken: the name is { $name }.
settings-users-exists = { $name } existe déjà.

# Heading of the Saved logins card.
settings-users-saved-logins = Identifiants enregistrés

# Heading of the line on the Saved logins card when the logins are kept by Trindle's keyring.
settings-users-kept-trindle = Dans le trousseau de Trindle

# Heading of the line on the Saved logins card when the logins are kept by GNOME's keyring.
settings-users-kept-gnome = Dans le trousseau de GNOME

# Under the heading when the logins are still kept by GNOME's keyring.
settings-users-could-not-move = Trindle n'a pas pu les déplacer à la connexion.

# Tip of the button that moves saved logins to Trindle's keyring.
settings-users-move-keyring = Déplacer vers le trousseau de Trindle

# Typing box for your password in the form for moving saved logins.
settings-users-your-password = Mot de passe de connexion

# Tip of the button that starts moving the saved logins.
settings-users-go-ahead = Déplacer maintenant

# SAFETY: needs a human review before it ships
# Typing box for the password of one GNOME keyring that stayed shut: the keyring's name is { $name }.
settings-users-password-for = Mot de passe pour { $name }

# Red words when the move of saved logins was started without a password.
settings-users-your-password-please = Saisir le mot de passe de connexion.

# Said beside the Saved logins line while they are copied.
settings-users-copying = Copie des identifiants enregistrés…

# Said beside the Saved logins line when the copy is done: how many logins were copied.
settings-users-copied = { $n } copiés

# Red words when keyrings stayed shut: the keyrings' names are { $names } and there are { $n } of them.
settings-users-nothing-moved =
    { $n ->
        [one] Rien n'a encore été déplacé. Saisissez le mot de passe de { $names }.
       *[other] Rien n'a encore été déplacé. Saisissez les mots de passe de { $names }.
    }

# Red words when the move of saved logins stopped unexpectedly.
settings-users-stopped = Impossible de terminer. Réessayer.

# Words in place of the people while the accounts are still being read.
settings-users-looking-accounts = Vérification des comptes…

# Heading of the placeholder card shown while the accounts are being read.
settings-users-people = Personnes

# Under the Administrator line of the placeholder card.
settings-users-looking = Chargement…

# Title of the card for the fingerprints that unlock the screen; shown only with a fingerprint reader.
settings-users-fingers-title = Empreintes digitales

# Heading of the line for adding a fingerprint.
settings-users-fingers-add = Ajouter une empreinte

# Name of the list for choosing which finger to add.
settings-users-fingers-which = Doigt

# Name of the button that starts adding the chosen finger.
settings-users-fingers-start = Ajouter le doigt

# Name of the button that stops adding a finger.
settings-users-fingers-stop = Arrêter

# Name of the bin button that removes a fingerprint.
settings-users-fingers-remove = Supprimer l'empreinte

# The fingerprint ring's name for a screen reader while adding: { $done } touches done of { $all } the reader wants.
settings-users-fingers-touches = { $done } touchers sur { $all }

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipes = { $done } glissements sur { $all }

# While adding, once the reader waits for a touch; the ring shows how many are done.
settings-users-fingers-touch-on = Touchez, levez, recommencez

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-on = Glisser un doigt sur le lecteur

# While adding, when the reader could not read the last touch.
settings-users-fingers-touch-again = Le lecteur n'a pas pu lire. Touchez-le de nouveau.

# The same, on a reader the finger is swiped across.
settings-users-fingers-swipe-again = Le lecteur n'a pas pu lire. Faites glisser de nouveau.

# Under Add fingerprint until the password is given: nothing is read yet.
settings-users-fingers-wait-password = En attente du mot de passe. Ne pas encore toucher le lecteur.

# The same, when a paired phone is asked first and the password box follows.
settings-users-fingers-wait-phone = En attente du téléphone, puis du mot de passe. Ne pas encore toucher le lecteur.

# While adding: the reader says the touch was too light, too quick or unclear.
settings-users-fingers-retry-scan = Lecture impossible. Touchez de nouveau, en appuyant un peu plus fort et sans bouger.

# While adding: a swipe was too short.
settings-users-fingers-retry-short = Glissement trop court. Glissez de nouveau, d'un bord à l'autre.

# While adding: the finger was not on the middle of the reader.
settings-users-fingers-retry-centre = Doigt mal centré. Touchez de nouveau avec le doigt au milieu.

# While adding: the finger has to be lifted off the reader first.
settings-users-fingers-retry-remove = Levez le doigt, puis touchez de nouveau.

# Red words when the reader says the finger is already stored on it (match-on-chip readers keep prints inside, so the list cannot show it).
settings-users-fingers-same = Ce doigt est déjà enregistré dans le lecteur, peut-être par un autre système, et ne peut pas être affiché ici. Essayez un autre doigt.

# Red words when the reader has no room for another fingerprint.
settings-users-fingers-full = Nombre maximal d'empreintes atteint.

# Red words when the reader was unplugged while adding.
settings-users-fingers-unplugged = Le lecteur a été débranché.

# Red words when another program is using the reader.
settings-users-fingers-busy = Un autre programme utilise le lecteur. Réessayez dans un instant.

# Red words when the password was not given, so nothing was added.
settings-users-fingers-refused = Rien n'a été ajouté. Le mot de passe n'a pas été donné.

# Red words when the reader felt no finger for half a minute.
settings-users-fingers-too-long = Aucun contact détecté depuis un moment, l'ajout s'est donc arrêté. Réessayer.

# Red words when adding failed for any other reason.
settings-users-fingers-failed = Impossible d'ajouter l'empreinte. Réessayer.

# Red words when the fingerprints kept could not be read.
settings-users-fingers-not-read = Impossible de lire les empreintes enregistrées. Réessayer.

# Red words under a fingerprint that could not be removed.
settings-users-fingers-not-removed = Impossible de supprimer l'empreinte, elle déverrouille donc toujours l'écran. Réessayer.

# Red words when the password was not given for removing a fingerprint.
settings-users-fingers-remove-refused = L'empreinte est toujours enregistrée. Le mot de passe n'a pas été donné.

# The names of the fingers.
settings-users-finger-right-index = Index droit

settings-users-finger-left-index = Index gauche

settings-users-finger-right-thumb = Pouce droit

settings-users-finger-left-thumb = Pouce gauche

settings-users-finger-right-middle = Majeur droit

settings-users-finger-left-middle = Majeur gauche

settings-users-finger-right-ring = Annulaire droit

settings-users-finger-left-ring = Annulaire gauche

settings-users-finger-right-little = Auriculaire droit

settings-users-finger-left-little = Auriculaire gauche

# Label of the switch on a person's card that takes them straight to their desktop at start-up.
settings-users-auto-login = Connexion automatique

# Under that switch: an automatic login does not open the saved logins keyring, so it stays locked.
settings-users-keyring-locked = Le trousseau reste verrouillé

# Said beside a person after automatic login is turned on.
settings-users-auto-now = Se connecte automatiquement

# Said beside a person after automatic login is turned off.
settings-users-auto-no-longer = Demande le mot de passe
