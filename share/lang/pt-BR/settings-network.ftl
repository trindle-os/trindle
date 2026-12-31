# machine translated (Brazilian Portuguese), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = O { $radio } está desligado por uma chave ou tecla no próprio computador. Ligue-o e tente de novo.

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = O sistema está bloqueando o { $radio }, e o Trindle não conseguiu remover o bloqueio.


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = A senha salva não foi aceita. Remova a rede e depois entre de novo.

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = O Trindle não encontrou a rede. Confira o nome dela e se ela está ao alcance.

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = Conectado à rede, mas sem endereço. Tente de novo ou reinicie o roteador.

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = Não foi possível entrar na rede. Chegue mais perto do roteador e tente de novo.

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = A senha não pode ser usada para Wi-Fi. Confira e tente de novo.

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = Não foi possível entrar na rede. Tente de novo.

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = abre com senha

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = abre e altera com senha

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = qualquer pessoa por perto pode abrir

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = qualquer pessoa por perto pode alterar

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }

# Tip of the round button that stops sharing a folder; the folder's name follows.
settings-network-stop-sharing = Parar de compartilhar { $name }

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = Não gerenciado

# State of a network device that cannot be used.
settings-network-state-unavailable = Indisponível

# State of a network device that is not connected.
settings-network-state-disconnected = Desconectado

# State of a network device that is getting ready to connect.
settings-network-state-preparing = Preparando

# State of a network device that is being set up.
settings-network-state-configuring = Configurando

# State of a network device that needs a password.
settings-network-state-needs-password = Precisa de senha

# State of a network device that is getting an address.
settings-network-state-address = Obtendo um endereço

# State of a network device whose connection is being checked.
settings-network-state-checking = Verificando

# State of a network device that is waiting.
settings-network-state-waiting = Aguardando

# State of a network device that is connected.
settings-network-state-connected = Conectado

# State of a network device that is disconnecting.
settings-network-state-disconnecting = Desconectando

# State of a network device that failed.
settings-network-state-failed = Falhou

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = Conectado por cabo e a { $name } por Wi-Fi.

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] Conectado a { $name }. O sinal é forte.
        [good] Conectado a { $name }. O sinal é bom.
        [fair] Conectado a { $name }. O sinal é razoável.
       *[other] Conectado a { $name }. O sinal é fraco.
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = Conectado por cabo.

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = O Wi-Fi está desligado.

# Headline of the page when not connected.
settings-network-top-none = Não conectado. Escolha uma rede abaixo.

# Headline of the page while the networks are looked for.
settings-network-top-looking = Procurando redes…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = O Trindle não consegue mostrar as redes porque o NetworkManager não está em execução.

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = O barramento do sistema

# Name of the page in the list of settings pages and its heading.
settings-network-title = Rede

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi sem fio internet ethernet cabo senha conectar firewall compartilhamento compartilhar impressora pasta vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] Sinal forte de { $name }.
        [good] Sinal bom de { $name }.
        [fair] Sinal razoável de { $name }.
       *[other] Sinal fraco de { $name }.
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Ainda não há driver para o chip Wi-Fi.

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = Nenhum Wi-Fi funcionando.

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = Desligado. Ligue-o para entrar em uma rede.

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = Fora de uma rede

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Usar Wi-Fi

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi e cabo

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = Conexões de outros computadores

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = Procurando pastas compartilhadas…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = Não foi possível ler as pastas compartilhadas

# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = Ainda não acessível

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = Nenhuma pasta compartilhada

# Heading of the Sharing card.
settings-network-sharing = Compartilhamento

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = Parando…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = Aguardando a senha…

# Shown beside the sharing switch after other computers were allowed in.
settings-network-sharing-allowed = O compartilhamento está ligado

# Shown beside the sharing switch after other computers were kept out.
settings-network-kept-out = Bloqueados

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Não foi possível ligar o Wi-Fi. Tente de novo.

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Não foi possível desligar o Wi-Fi. Tente de novo.

# Name of a wired network device that has no name of its own.
settings-network-ethernet = Ethernet

# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = Desconectar

# Tip of the button that connects a network or a cable.
settings-network-connect = Conectar

# Shown under a network or cable while it is being connected.
settings-network-connecting = Conectando…

# Line in the Networks in range card when there are none.
settings-network-none-in-range = Nenhuma rede ao alcance

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = Redes ao alcance

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = Ligue o Wi-Fi para ver as redes ao alcance.

# Part of a network's small line: it is saved on this computer.
settings-network-saved = Salva

# Part of a network's small line: it needs a password.
settings-network-secured = Protegida

# Part of a network's small line: it has no password and is not encrypted.
settings-network-open = Aberta, não criptografada

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s

# Tip of the bin button that forgets a saved network.
settings-network-forget = Remover rede

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = Não foi possível remover a rede. Tente de novo.

# Placeholder of the box where a network's password is typed.
# SAFETY: needs a human review before it ships
settings-network-password = Senha

# Tip of the button that joins the network.
settings-network-join = Entrar

# Tip of the button that closes the box without joining.
# SAFETY: needs a human review before it ships
settings-network-cancel = Cancelar

# Shown under a network while it is being joined.
settings-network-joining = Entrando…

# Said in red when a Wi-Fi password is too short.
# SAFETY: needs a human review before it ships
settings-network-password-short = As senhas de Wi-Fi têm pelo menos 8 caracteres.

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = Entrar em rede oculta

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = Nome da rede

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = Senha (opcional)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = Digite o nome da rede.

# Shown under a network after it was joined.
settings-network-joined = Conectado

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } A rede foi salva mesmo assim. Remova-a antes de entrar de novo.

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = Não foi possível desconectar. Tente de novo.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = Portas abertas

# Help text (i button) of the Open ports card.
settings-network-ports-about = Toda porta fica fechada, a menos que o computador tenha contatado o outro antes. Um programa que espera conexões, como um servidor de jogo ou uma ferramenta de sincronização, não pode ser alcançado até a porta dele ser aberta. Uma porta aberta deixa entrar qualquer computador da mesma rede local, nunca a internet toda. Em uma rede de café, hotel ou escritório, isso inclui todos que estão lá. Abrir ou fechar uma porta exige a senha do administrador.

# Line in the Open ports card when no port is open.
settings-network-ports-none = Nenhuma porta aberta

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = Remover { $port }

# Heading of the line that opens a port.
settings-network-port-add = Abrir porta

# Placeholder in the box where the port number is typed.
settings-network-port-number = Número da porta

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
settings-network-port-not-a-port = Digite um número de 1 a 65535.

# Red words when the port is already open.
settings-network-port-already = A porta já está aberta

# Said under the line once the port is open.
settings-network-port-opened = Aberta

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = Precisa de um nome de usuário

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = A rede precisa de um nome de usuário além da senha. O Trindle ainda não consegue entrar nessas redes.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = A segurança da rede ainda não é compatível.

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = Importar arquivo
# Line in the VPN card when none is imported.
settings-network-vpn-none = Nenhuma VPN ainda
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = Escolher arquivo VPN
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = Arquivos VPN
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
settings-network-vpn-remove = Remover VPN
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = Escolher um arquivo .conf ou .ovpn.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = Escolher o próprio arquivo, não um link nem uma pasta.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = O arquivo é grande demais.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = Não foi possível ler o arquivo.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = O arquivo não é um arquivo VPN.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = Não foi possível importar o arquivo. Verificar se é um arquivo WireGuard ou OpenVPN.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = O OpenVPN não está instalado neste computador.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = O arquivo faz referência a arquivos fora da sua pasta.
settings-network-vpn-unsupported = Requer arquivos que não podem ser copiados.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = Não foi possível conectar. Tentar novamente.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = A VPN precisa de nome de usuário e senha. O Trindle ainda não consegue pedi-los.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = Não foi possível remover a VPN. Tentar novamente.
