
# machine translated (Spanish), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } está apagado por un interruptor o una tecla del propio equipo. Enciéndelo e inténtalo de nuevo.

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = El sistema está bloqueando { $radio }, y Trindle no pudo quitar el bloqueo.


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = No se aceptó la contraseña guardada. Quita la red y vuelve a unirte.

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle no encontró la red. Comprueba su nombre y que esté al alcance.

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = Conectado a la red, pero sin dirección. Inténtalo de nuevo o reinicia el router.

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = No se pudo unir a la red. Acércate al router e inténtalo de nuevo.

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = La contraseña no sirve para Wi-Fi. Compruébala e inténtalo de nuevo.

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = No se pudo unir a la red. Inténtalo de nuevo.

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = abrir con contraseña

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = abrir y cambiar con contraseña

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = cualquiera cerca puede abrir

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = cualquiera cerca puede cambiar

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }

# SAFETY: needs a human review before it ships
# Tip of the round button that stops sharing a folder; the folder's name follows.
settings-network-stop-sharing = Dejar de compartir { $name }

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = Sin gestionar

# State of a network device that cannot be used.
settings-network-state-unavailable = No disponible

# State of a network device that is not connected.
settings-network-state-disconnected = Desconectado

# State of a network device that is getting ready to connect.
settings-network-state-preparing = Preparando

# State of a network device that is being set up.
settings-network-state-configuring = Preparando

# State of a network device that needs a password.
settings-network-state-needs-password = Necesita contraseña

# State of a network device that is getting an address.
settings-network-state-address = Obteniendo dirección

# State of a network device whose connection is being checked.
settings-network-state-checking = Comprobando

# State of a network device that is waiting.
settings-network-state-waiting = Esperando

# State of a network device that is connected.
settings-network-state-connected = Conectado

# State of a network device that is disconnecting.
settings-network-state-disconnecting = Desconectando

# State of a network device that failed.
settings-network-state-failed = Falló

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = Conectado por cable, y a { $name } por Wi-Fi.

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] Conectado a { $name }. La señal es fuerte.
        [good] Conectado a { $name }. La señal es buena.
        [fair] Conectado a { $name }. La señal es regular.
       *[other] Conectado a { $name }. La señal es débil.
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = Conectado por cable.

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = El Wi-Fi está desactivado.

# Headline of the page when not connected.
settings-network-top-none = Sin conexión. Elige una red de abajo.

# Headline of the page while the networks are looked for.
settings-network-top-looking = Buscando redes…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = Trindle no puede mostrar las redes porque NetworkManager no se está ejecutando.

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = El bus del sistema

# Name of the page in the list of settings pages and its heading.
settings-network-title = Red

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi inalámbrico internet ethernet cable contraseña conectar cortafuegos compartir impresora carpeta red vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] Señal fuerte de { $name }.
        [good] Buena señal de { $name }.
        [fair] Señal regular de { $name }.
       *[other] Señal débil de { $name }.
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Aún no hay controlador para el chip Wi-Fi.

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = No hay Wi-Fi que funcione.

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = Desactivado. Actívalo para unirte a una red.

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = Sin red

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Usar Wi-Fi

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi y cable

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = Conexiones de otros equipos

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = Buscando carpetas compartidas…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = No se pudieron leer las carpetas compartidas

# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = Aún no se puede llegar a ellas

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = No hay carpetas compartidas

# Heading of the Sharing card.
settings-network-sharing = Compartir

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = Deteniendo…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = Esperando la contraseña…

# Shown beside the sharing switch after other computers were allowed in.
settings-network-sharing-allowed = Compartir está activado

# Shown beside the sharing switch after other computers were kept out.
settings-network-kept-out = Bloqueado

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = No se pudo activar el Wi-Fi. Inténtalo de nuevo.

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = No se pudo desactivar el Wi-Fi. Inténtalo de nuevo.

# Name of a wired network device that has no name of its own.
settings-network-ethernet = Ethernet

# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = Desconectar

# Tip of the button that connects a network or a cable.
settings-network-connect = Conectar

# Shown under a network or cable while it is being connected.
settings-network-connecting = Conectando…

# Line in the Networks in range card when there are none.
settings-network-none-in-range = No hay redes al alcance

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = Redes al alcance

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = Activa el Wi-Fi para ver las redes al alcance.

# Part of a network's small line: it is saved on this computer.
settings-network-saved = Guardada

# Part of a network's small line: it needs a password.
settings-network-secured = Protegida

# Part of a network's small line: it has no password and is not encrypted.
settings-network-open = Abierta, sin cifrar

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s

# Tip of the bin button that forgets a saved network.
settings-network-forget = Quitar red

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = No se pudo quitar la red. Inténtalo de nuevo.

# Placeholder of the box where a network's password is typed.
settings-network-password = Contraseña

# Tip of the button that joins the network.
settings-network-join = Unirse

# SAFETY: needs a human review before it ships
# Tip of the button that closes the box without joining.
settings-network-cancel = Cancelar

# Shown under a network while it is being joined.
settings-network-joining = Uniéndose…

# Said in red when a Wi-Fi password is too short.
settings-network-password-short = Las contraseñas Wi-Fi tienen al menos 8 caracteres.

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = Unirse a red oculta

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = Nombre de la red

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = Contraseña (opcional)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = Escribe el nombre de la red.

# Shown under a network after it was joined.
settings-network-joined = Unido

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } La red se guardó de todos modos. Quítala antes de volver a unirte.

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = No se pudo desconectar. Inténtalo de nuevo.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = Puertos abiertos

# Help text (i button) of the Open ports card.
settings-network-ports-about = Todos los puertos están cerrados salvo que el equipo haya contactado primero con el otro. Un programa que espera conexiones, como un servidor de juegos o una herramienta de sincronización, no es accesible hasta que se abre su puerto. Un puerto abierto deja entrar a cualquier equipo de la misma red local, nunca de internet en general. En una red de cafetería, hotel u oficina, eso incluye a todos los que estén allí. Abrir o cerrar un puerto requiere la contraseña de administrador.

# Line in the Open ports card when no port is open.
settings-network-ports-none = Ningún puerto abierto

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = Quitar { $port }

# Heading of the line that opens a port.
settings-network-port-add = Abrir puerto

# Placeholder in the box where the port number is typed.
settings-network-port-number = Número de puerto

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = Protocolo

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = Ambos

# Button that opens the typed port.
settings-network-port-open = Abrir

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = Escribe un número del 1 al 65535.

# Red words when the port is already open.
settings-network-port-already = El puerto ya está abierto

# Said under the line once the port is open.
settings-network-port-opened = Abierto

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = Necesita un nombre de usuario

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = La red necesita un nombre de usuario además de una contraseña. Trindle aún no puede unirse a esas redes.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = La seguridad de la red aún no es compatible.

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = Importar archivo
# Line in the VPN card when none is imported.
settings-network-vpn-none = Aún no hay VPN
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = Elegir archivo VPN
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = Archivos VPN
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = Importando…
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
settings-network-vpn-remove = Quitar VPN
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = Elegir un archivo .conf o .ovpn.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = Elegir el archivo en sí, no un enlace ni una carpeta.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = El archivo es demasiado grande.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = No se pudo leer el archivo.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = El archivo no es un archivo VPN.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = No se pudo importar el archivo. Comprobar que es un archivo WireGuard o OpenVPN.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = OpenVPN no está instalado en este equipo.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = El archivo hace referencia a archivos fuera de su carpeta.
settings-network-vpn-unsupported = Requiere archivos que no se pueden copiar.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = No se pudo conectar. Inténtalo de nuevo.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = La VPN necesita nombre de usuario y contraseña. Trindle aún no puede pedirlos.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = No se pudo quitar la VPN. Inténtalo de nuevo.
