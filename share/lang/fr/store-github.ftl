
# machine translated (French), not yet reviewed by a person.

# Over the projects GitHub found, while there are any: what is checked of a download and what is not.
store-gh-unchecked = Personne n'examine ces projets. Chaque téléchargement est comparé à la somme de contrôle de GitHub quand il y en a une ; les signatures ne sont pas vérifiées.

# What a project with nothing to install here is told as.
store-gh-no-files = Les versions du projet n'ont pas de fichier AppImage, Flatpak ou .deb pour l'ordinateur.

# What a project that has never made a release is told as.
store-gh-no-releases = GitHub n'a aucune version pour le projet.

# In the GitHub key's box: the keyring is being asked.
store-gh-keyis-looking = Recherche d'une clé dans le trousseau

# In the GitHub key's box: a key is stored.
store-gh-keyis-stored = Une clé est enregistrée

# In the GitHub key's box: no key is stored.
store-gh-keyis-none = Aucune clé n'est enregistrée

# In the GitHub key's box: there is no keyring.
store-gh-keyis-nokeyring = Aucun trousseau, donc impossible d'enregistrer une clé

# Red words: the key is still in a plain file; why it was not moved follows.
store-gh-keyis-plain = La clé GitHub est encore dans un ancien fichier simple, que Trindle ne lit plus. { $why }

# Red words: the keyring could not say; why is given first.
store-gh-keyis-hidden = { $why } Trindle utilise donc GitHub sans clé, même si une clé est enregistrée.

# Red words: a stored key has a space or line break in it.
store-gh-keyis-unsendable = Trindle ne peut pas envoyer la clé GitHub enregistrée, car elle contient une espace ou un saut de ligne. GitHub est donc utilisé sans clé. Supprimer la clé et la coller de nouveau.

# Reason the plain file holding the key could not be removed.
store-gh-keyis-file-stays = Le fichier n'a pas pu être supprimé.

# Reason the keyring did not take the key.
store-gh-keyis-not-taken = Le trousseau ne l'a pas enregistrée, Trindle utilise donc GitHub sans clé.

# Red words when a pasted key has a space or line break in it.
store-gh-key-spaces = Une clé tient sur une seule ligne, sans espaces. La clé collée contient un saut de ligne ou une espace. Coller uniquement la clé.

# GitHub's limit was reached: which limit, when it answers again.
store-gh-limit = GitHub a cessé de répondre pour le moment, car { $which }. { $when }

# The same, with where the key goes that raises the limit.
store-gh-limit-hint = GitHub a cessé de répondre pour le moment, car { $which }. { $when } { $hint }

# Part of the limit words: how long to wait is not known.
store-gh-wait-later = Réessayez plus tard.

# Part of the limit words: how long until GitHub answers again.
store-gh-wait-minutes =
    { $n ->
        [one] Il devrait répondre de nouveau dans environ une minute.
       *[other] Il devrait répondre de nouveau dans environ { $n } minutes.
    }

# Part of the limit words: the limit of searches with a key.
store-gh-limit-search-key = il autorise 30 recherches par minute

# Part of the limit words: the limit of searches without a key.
store-gh-limit-search = il autorise 10 recherches par minute

# Part of the limit words: the limit of questions with a key.
store-gh-limit-key = les 5 000 requêtes par heure autorisées par la clé ont été utilisées

# Part of the limit words: the limit of questions without a key.
store-gh-limit-plain = il autorise 60 requêtes par heure depuis une même adresse sans clé

# Part of the limit words: how the key raises the limit.
store-gh-limit-key-hint = Une clé GitHub porte cette limite à 5 000. Appuyez sur le bouton clé en haut à droite de Rechercher sur GitHub.

# Red words when GitHub does not accept the key.
store-gh-key-refused = GitHub n'a pas accepté la clé. En créer une nouvelle, ou supprimer l'ancienne, avec le bouton clé en haut à droite de Rechercher sur GitHub.

# Red words when GitHub answered with a code and no words.
store-gh-answered = GitHub a renvoyé { $code }.

# Red words when GitHub refused a question without saying why.
store-gh-refused-plain = GitHub a bloqué la demande, même si la limite n'a pas été atteinte.

# Red words when GitHub refused a question; its reason is given.
store-gh-refused = GitHub a bloqué la demande : { $why }.

# Red words: projects found could not be looked at.
store-gh-unread =
    { $n ->
        [one] Trindle n'a pas pu examiner 1 projet qu'il a trouvé, il n'est donc pas listé
       *[other] Trindle n'a pas pu examiner { $n } projets qu'il a trouvés, ils ne sont donc pas listés
    }

# Red words: the above made a sentence.
store-gh-unread-sentence = { $which }.

# Red words: the above and why the last could not be looked at.
store-gh-unread-why = { $which } : { $why }.

# Red words when GitHub could not be reached.
store-gh-unreached = GitHub n'a pas pu être joint.

# Red words over what a search found when only half of it was answered; why GitHub did not answer follows.
store-gh-half = Les projets qui mentionnent AppImage n'ont pas été cherchés, car GitHub n'a pas répondu. { $why }

# Word on a GitHub file's dial while it downloads.
store-gh-step-downloading = Téléchargement

# Word on a GitHub file's dial while it is put in.
store-gh-step-installing = Installation

# Red words when a download did not finish; what curl said follows.
store-gh-download-failed = Le téléchargement ne s'est pas terminé. { $why }
# Red words when a download does not match the SHA-256 GitHub gives for it: it is removed, not installed.
store-gh-sum-wrong = Le téléchargement ne correspond pas à la somme de contrôle de GitHub, il n'a donc pas été installé.
# Reason a GitHub download did not start: its address does not begin with https.
store-gh-not-https = L'adresse ne commence pas par https.

# The size of a download that is under a megabyte.
store-size-under = moins de 1 Mo
