
# machine translated (French), not yet reviewed by a person.

# Heading of the permission window, naming the app.
store-ask-title = Autorisations de { $app }

# Under the list of switches in the permission window when all start off.
store-ask-above-off = Rien n'est encore autorisé

# SAFETY: needs a human review before it ships
# Tip of the button that turns every switch on.
store-ask-allow-all = Tout autoriser

# Main button of the permission window that keeps the choices and closes it.
store-ask-keep = Garder les choix
store-first-title = Autorisé pour { $app }
store-first-asks = Demande d'abord
store-first-may-record = Peut être utilisé
store-first-next = Dès la prochaine ouverture
store-first-close = Fermer
store-mic-asks = Autoriser { $app } à utiliser le microphone ?
store-mic-late = { $app } n’attend plus. Une fois l’accès autorisé, réessayer dans { $app }.
store-mic-never = Ne jamais autoriser
store-mic-allow = Autoriser
store-mic-always = Toujours autoriser
store-sandbox-did-not-open = { $app } ne s'est pas ouvert dans son bac à sable
store-sandbox-off-can = Avec le bac à sable désactivé, { $app } peut lire, modifier et supprimer tout ce qui se trouve dans ce compte, et changer ce qui est autorisé aux autres applications.
store-sandbox-on-may-not = S'il reste activé, { $app } risque de ne pas s'ouvrir.
store-sandbox-turn-off = Désactiver le bac à sable ?
store-sandbox-flathub-can = Avec tout ce que Flatpak peut autoriser, { $app } peut lire, modifier et supprimer tout ce qui se trouve dans ce compte, et changer ce qui est autorisé aux autres applications. Ce n'est pas la même chose qu'une absence de bac à sable, et cela peut ne pas suffire.
store-sandbox-flathub-may-not = Sans cela, { $app } risque de ne pas s'ouvrir.
store-sandbox-flathub-allow = Autoriser tout ce que Flatpak peut autoriser ?
store-sandbox-from-flathub = { $app }, de Flathub
store-sandbox-no = Non
store-sandbox-yes = Oui
store-sandbox-not-saved = Non enregistré
store-sandbox-from-debian = { $package } { $version }, de Debian
store-sandbox-from-github = { $package } { $version }, de github.com/{ $repo }
store-sandbox-from-file = { $package } { $version }, depuis un fichier
store-sandbox-from-image = { $file }, depuis un fichier
store-sandbox-where = Son bac à sable peut être désactivé dans Réglages, Autorisations.
store-sandbox-flathub-where = Il est possible d'autoriser davantage dans Réglages, Autorisations.
store-boxed-not-there = { $app } n'est pas sur cet ordinateur
store-boxed-not-there-package = L'application a été désinstallée, mais son lanceur est resté.
store-boxed-not-there-file = Son fichier a disparu : { $file }
store-boxed-did-not-open = { $app } ne s'est pas ouvert
store-boxed-part-missing = Il manque un élément nécessaire.
store-boxed-older-off = { $app } a peut-être besoin de ses anciennes fenêtres
store-boxed-older-off-where = Elles sont désactivées pour cette application dans Réglages, Autorisations.
store-boxed-files-refused = { $n ->
        [one] { $app } n'a pas reçu { $n } fichier
       *[other] { $app } n'a pas reçu { $n } fichiers
    }
store-boxed-files-refused-why = Les liens et les fichiers système ne lui sont jamais transmis.
store-boxed-no-bus = { $app } s'est ouvert avec des éléments manquants
store-boxed-no-bus-why = Sa fenêtre de fichiers, son icône dans la zone de notification et ses notifications ne fonctionneront pas.
store-boxed-launchers-left = Non ajoutés aux applications, car un autre programme porte le même nom ou l'exécution dans une boîte est impossible : { $names }

## Links of apps in a sandbox (src/store/boxed/links.rs, src/store/link_ask.rs)

store-link-failed = { $app } n'a pas pu ouvrir un lien
store-link-no-browser = Aucun navigateur n'est choisi. Le choix se fait dans Réglages, Applications par défaut.
store-link-no-mail = Aucune application de messagerie n'est choisie. Le choix se fait dans Réglages, Applications par défaut.
store-link-no-app = Aucune application n'ouvre les liens { $kind }.
store-link-not-started = { $opener } n'a pas démarré.
store-link-kind = Les liens de ce type ne s'ouvrent pas depuis un bac à sable.
store-link-many = Trop de liens à la fois.
store-link-asks = { $app } veut ouvrir { $opener }
store-link-open = Ouvrir
