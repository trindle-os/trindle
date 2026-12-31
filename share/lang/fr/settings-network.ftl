# machine translated (French), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } est coupé par un interrupteur ou une touche de l'ordinateur lui-même. Activez-le, puis réessayez.

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = Le système bloque { $radio }, et Trindle n'a pas pu lever le blocage.


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = Le mot de passe enregistré n'a pas été accepté. Retirer le réseau, puis le rejoindre à nouveau.

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle n'a pas trouvé le réseau. Vérifier son nom et qu'il est à portée.

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = Réseau rejoint, mais aucune adresse reçue. Réessayer, ou redémarrer le routeur.

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = Impossible de rejoindre le réseau. Se rapprocher du routeur, puis réessayer.

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = Ce mot de passe n'est pas utilisable pour le Wi-Fi. Le vérifier, puis réessayer.

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = Impossible de rejoindre le réseau. Réessayer.

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = ouvrir avec un mot de passe

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = ouvrir et modifier avec un mot de passe

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = tout le monde à proximité peut ouvrir

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = tout le monde à proximité peut modifier

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place } : { $access }

# Tip of the round button that stops sharing a folder; the folder's name follows.
# SAFETY: needs a human review before it ships
settings-network-stop-sharing = Arrêter de partager { $name }

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = Non géré

# State of a network device that cannot be used.
settings-network-state-unavailable = Indisponible

# State of a network device that is not connected.
settings-network-state-disconnected = Déconnecté

# State of a network device that is getting ready to connect.
settings-network-state-preparing = Préparation

# State of a network device that is being set up.
settings-network-state-configuring = Configuration

# State of a network device that needs a password.
settings-network-state-needs-password = Demande un mot de passe

# State of a network device that is getting an address.
settings-network-state-address = Obtention d'une adresse

# State of a network device whose connection is being checked.
settings-network-state-checking = Vérification

# State of a network device that is waiting.
settings-network-state-waiting = En attente

# State of a network device that is connected.
settings-network-state-connected = Connecté

# State of a network device that is disconnecting.
settings-network-state-disconnecting = Déconnexion

# State of a network device that failed.
settings-network-state-failed = Échec

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = Connecté par câble, et à { $name } par Wi-Fi.

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] Connecté à { $name }. Le signal est fort.
        [good] Connecté à { $name }. Le signal est bon.
        [fair] Connecté à { $name }. Le signal est moyen.
       *[other] Connecté à { $name }. Le signal est faible.
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = Connecté par câble.

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Le Wi-Fi est désactivé.

# Headline of the page when not connected.
settings-network-top-none = Non connecté. Choisissez un réseau ci-dessous.

# Headline of the page while the networks are looked for.
settings-network-top-looking = Recherche de réseaux…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = Trindle ne peut pas afficher les réseaux car NetworkManager ne tourne pas.

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = Le bus du système

# Name of the page in the list of settings pages and its heading.
settings-network-title = Réseau

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi sans fil internet ethernet câble mot de passe connecter pare-feu partage partager imprimante dossier vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] Signal fort de { $name }.
        [good] Bon signal de { $name }.
        [fair] Signal moyen de { $name }.
       *[other] Signal faible de { $name }.
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Pas encore de pilote pour la puce Wi-Fi.

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = Aucun Wi-Fi fonctionnel.

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = Désactivé. Activez-le pour rejoindre un réseau.

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = Aucun réseau

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Utiliser le Wi-Fi

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi et câble

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = Connexions d'autres ordinateurs

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = Recherche des dossiers partagés…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = Impossible de lire les dossiers partagés

# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = Pas encore accessibles

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = Aucun dossier partagé

# Heading of the Sharing card.
settings-network-sharing = Partage

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = Arrêt…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = En attente du mot de passe…

# Shown beside the sharing switch after other computers were allowed in.
settings-network-sharing-allowed = Le partage est activé

# Shown beside the sharing switch after other computers were kept out.
settings-network-kept-out = Bloqués

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Impossible d'activer le Wi-Fi. Réessayer.

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Impossible de désactiver le Wi-Fi. Réessayer.

# Name of a wired network device that has no name of its own.
settings-network-ethernet = Ethernet

# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = Déconnecter

# Tip of the button that connects a network or a cable.
settings-network-connect = Connecter

# Shown under a network or cable while it is being connected.
settings-network-connecting = Connexion…

# Line in the Networks in range card when there are none.
settings-network-none-in-range = Aucun réseau à portée

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = Réseaux à portée

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = Activez le Wi-Fi pour voir les réseaux à portée.

# Part of a network's small line: it is saved on this computer.
settings-network-saved = Enregistré

# Part of a network's small line: it needs a password.
settings-network-secured = Sécurisé

# Part of a network's small line: it has no password and is not encrypted.
# SAFETY: needs a human review before it ships
settings-network-open = Ouvert, non chiffré

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s

# Tip of the bin button that forgets a saved network.
settings-network-forget = Retirer le réseau

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = Impossible de retirer le réseau. Réessayer.

# Placeholder of the box where a network's password is typed.
settings-network-password = Mot de passe

# Tip of the button that joins the network.
settings-network-join = Rejoindre

# Tip of the button that closes the box without joining.
# SAFETY: needs a human review before it ships
settings-network-cancel = Annuler

# Shown under a network while it is being joined.
settings-network-joining = Connexion…

# Said in red when a Wi-Fi password is too short.
settings-network-password-short = Les mots de passe Wi-Fi font au moins 8 caractères.

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = Rejoindre un réseau masqué

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = Nom du réseau

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = Mot de passe (facultatif)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = Écrivez le nom du réseau.

# Shown under a network after it was joined.
settings-network-joined = Connecté

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } Le réseau a quand même été enregistré. Retirez-le avant de le rejoindre à nouveau.

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = Impossible de se déconnecter. Réessayer.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = Ports ouverts

# Help text (i button) of the Open ports card.
settings-network-ports-about = Tous les ports sont fermés, sauf si l'ordinateur a contacté l'autre en premier. Un programme qui attend des connexions, comme un serveur de jeu ou un outil de synchronisation, reste injoignable tant que son port n'est pas ouvert. Un port ouvert laisse entrer tout ordinateur du même réseau local, jamais l'internet au sens large. Sur un réseau de café, d'hôtel ou de bureau, cela inclut tous ceux qui s'y trouvent. Ouvrir ou fermer un port demande le mot de passe administrateur.

# Line in the Open ports card when no port is open.
settings-network-ports-none = Aucun port ouvert

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = Retirer { $port }

# Heading of the line that opens a port.
settings-network-port-add = Ouvrir un port

# Placeholder in the box where the port number is typed.
settings-network-port-number = Numéro de port

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = Protocole

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = Les deux

# Button that opens the typed port.
settings-network-port-open = Ouvrir

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = Saisissez un nombre de 1 à 65535.

# Red words when the port is already open.
settings-network-port-already = Port déjà ouvert

# Said under the line once the port is open.
settings-network-port-opened = Ouvert

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = Demande un nom d'utilisateur

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = Le réseau demande un nom d'utilisateur en plus d'un mot de passe. Trindle ne peut pas encore rejoindre ces réseaux.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = La sécurité du réseau n'est pas encore prise en charge.

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = Importer un fichier
# Line in the VPN card when none is imported.
settings-network-vpn-none = Aucun VPN
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = Choisir un fichier VPN
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = Fichiers VPN
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = Importation…
# Part of a VPN's small line: the kind is WireGuard. Keep the name as it is.
settings-network-vpn-wireguard = WireGuard
# Part of a VPN's small line: the kind is OpenVPN. Keep the name as it is.
settings-network-vpn-openvpn = OpenVPN
# Part of a VPN's small line: the kind is L2TP. Keep the name as it is.
settings-network-vpn-l2tp = L2TP
# Part of a VPN's small line: the kind is OpenConnect. Keep the name as it is.
settings-network-vpn-openconnect = OpenConnect
# Part of a VPN's small line: the kind is PPTP. Keep the name as it is.
settings-network-vpn-pptp = PPTP
# Part of a VPN's small line: the kind is strongSwan. Keep the name as it is.
settings-network-vpn-strongswan = strongSwan
# Part of a VPN's small line: the kind is SSTP. Keep the name as it is.
settings-network-vpn-sstp = SSTP
# Tip of the minus button that removes an imported VPN, pressed twice.
settings-network-vpn-remove = Supprimer le VPN
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = Choisir un fichier .conf ou .ovpn.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = Choisir le fichier lui-même, pas un lien ni un dossier.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = Le fichier est trop volumineux.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = Impossible de lire le fichier.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = Ce fichier n'est pas un fichier VPN.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = Impossible d'importer le fichier. Vérifier qu'il s'agit d'un fichier WireGuard ou OpenVPN.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = OpenVPN n'est pas installé sur cet ordinateur.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = Le fichier renvoie à des fichiers hors de son dossier.
settings-network-vpn-unsupported = Nécessite des fichiers qui ne peuvent pas être copiés.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = Connexion impossible. Réessayer.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = Le VPN demande un nom d'utilisateur et un mot de passe. Trindle ne peut pas encore les demander.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = Impossible de supprimer le VPN. Réessayer.
