# machine translated (Russian), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } выключен переключателем или клавишей на самом компьютере. Включите его и повторите попытку.

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = Система блокирует { $radio }, и Trindle не смог снять блокировку.


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = Сохранённый пароль не принят. Удалите сеть, затем подключитесь снова.

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle не нашёл сеть. Проверьте её имя и что она в зоне досягаемости.

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = Подключение к сети есть, но адрес не получен. Повторите попытку или перезапустите маршрутизатор.

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = Не удалось подключиться к сети. Подойдите ближе к маршрутизатору и повторите попытку.

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = Такой пароль не подходит для Wi-Fi. Проверьте его и повторите попытку.

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = Не удалось подключиться к сети. Повторите попытку.

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = открытие по паролю

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = открытие и изменение по паролю

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = любой рядом может открыть

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = любой рядом может изменять

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }

# Tip of the round button that stops sharing a folder; the folder's name follows.
# SAFETY: needs a human review before it ships
settings-network-stop-sharing = Закрыть общий доступ к «{ $name }»

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = Не управляется

# State of a network device that cannot be used.
settings-network-state-unavailable = Недоступно

# State of a network device that is not connected.
settings-network-state-disconnected = Отключено

# State of a network device that is getting ready to connect.
settings-network-state-preparing = Подготовка

# State of a network device that is being set up.
settings-network-state-configuring = Настройка

# State of a network device that needs a password.
settings-network-state-needs-password = Нужен пароль

# State of a network device that is getting an address.
settings-network-state-address = Получение адреса

# State of a network device whose connection is being checked.
settings-network-state-checking = Проверка

# State of a network device that is waiting.
settings-network-state-waiting = Ожидание

# State of a network device that is connected.
settings-network-state-connected = Подключено

# State of a network device that is disconnecting.
settings-network-state-disconnecting = Отключение

# State of a network device that failed.
settings-network-state-failed = Сбой

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = Подключено по кабелю и к сети { $name } по Wi-Fi.

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] Подключено к сети { $name }. Сигнал сильный.
        [good] Подключено к сети { $name }. Сигнал хороший.
        [fair] Подключено к сети { $name }. Сигнал средний.
       *[other] Подключено к сети { $name }. Сигнал слабый.
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = Подключено по кабелю.

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi выключен.

# Headline of the page when not connected.
settings-network-top-none = Нет подключения. Выберите сеть ниже.

# Headline of the page while the networks are looked for.
settings-network-top-looking = Поиск сетей…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = Trindle не может показать сети, потому что NetworkManager не запущен.

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = Системная шина

# Name of the page in the list of settings pages and its heading.
settings-network-title = Сеть

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi беспроводная интернет ethernet проводная пароль подключение брандмауэр файрвол общий доступ принтер папка vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] Сильный сигнал от сети { $name }.
        [good] Хороший сигнал от сети { $name }.
        [fair] Средний сигнал от сети { $name }.
       *[other] Слабый сигнал от сети { $name }.
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Для чипа Wi-Fi пока нет драйвера.

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = Нет работающего Wi-Fi.

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = Выключено. Включите, чтобы подключиться к сети.

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = Нет подключения к сети

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Использовать Wi-Fi

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi и кабель

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = Подключения с других компьютеров

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = Поиск общих папок…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = Не удалось прочитать общие папки

# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = Пока недоступно

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = Нет общих папок

# Heading of the Sharing card.
settings-network-sharing = Общий доступ

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = Остановка…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = Ожидание пароля…

# Shown beside the sharing switch after other computers were allowed in.
# SAFETY: needs a human review before it ships
settings-network-sharing-allowed = Общий доступ включён

# Shown beside the sharing switch after other computers were kept out.
# SAFETY: needs a human review before it ships
settings-network-kept-out = Заблокировано

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Не удалось включить Wi-Fi. Повторите попытку.

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Не удалось выключить Wi-Fi. Повторите попытку.

# Name of a wired network device that has no name of its own.
settings-network-ethernet = Ethernet

# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = Отключить

# Tip of the button that connects a network or a cable.
settings-network-connect = Подключить

# Shown under a network or cable while it is being connected.
settings-network-connecting = Подключение…

# Line in the Networks in range card when there are none.
settings-network-none-in-range = Нет сетей в зоне досягаемости

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = Сети в зоне досягаемости

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = Включите Wi-Fi, чтобы увидеть сети в зоне досягаемости.

# Part of a network's small line: it is saved on this computer.
settings-network-saved = Сохранена

# Part of a network's small line: it needs a password.
settings-network-secured = Защищена

# Part of a network's small line: it has no password and is not encrypted.
# SAFETY: needs a human review before it ships
settings-network-open = Открытая, не зашифрована

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Мбит/с

# Tip of the bin button that forgets a saved network.
settings-network-forget = Убрать сеть

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = Не удалось удалить сеть. Повторите попытку.

# Placeholder of the box where a network's password is typed.
# SAFETY: needs a human review before it ships
settings-network-password = Пароль

# Tip of the button that joins the network.
settings-network-join = Подключиться

# Tip of the button that closes the box without joining.
# SAFETY: needs a human review before it ships
settings-network-cancel = Отмена

# Shown under a network while it is being joined.
settings-network-joining = Подключение…

# Said in red when a Wi-Fi password is too short.
# SAFETY: needs a human review before it ships
settings-network-password-short = Пароль Wi-Fi должен содержать не менее 8 символов.

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = Подключиться к скрытой сети

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = Имя сети

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = Пароль (необязательно)

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = Введите имя сети.

# Shown under a network after it was joined.
settings-network-joined = Подключено

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } Сеть всё равно сохранена. Удалите её, прежде чем подключаться снова.

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = Не удалось отключиться. Повторите попытку.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = Открытые порты

# Help text (i button) of the Open ports card.
settings-network-ports-about = Все порты закрыты, если компьютер не обратился к другому первым. Программа, которая ждёт подключений, например игровой сервер или средство синхронизации, недоступна, пока её порт не открыт. Открытый порт пускает любой компьютер той же локальной сети, но не весь интернет. В сети кафе, отеля или офиса сюда входят все, кто там есть. Чтобы открыть или закрыть порт, нужен пароль администратора.

# Line in the Open ports card when no port is open.
settings-network-ports-none = Нет открытых портов

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = Убрать { $port }

# Heading of the line that opens a port.
settings-network-port-add = Открыть порт

# Placeholder in the box where the port number is typed.
settings-network-port-number = Номер порта

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = Протокол

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = Оба

# Button that opens the typed port.
settings-network-port-open = Открыть

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = Введите число от 1 до 65535.

# Red words when the port is already open.
settings-network-port-already = Порт уже открыт

# Said under the line once the port is open.
settings-network-port-opened = Открыт

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = Нужно имя пользователя

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = Сети нужны имя пользователя и пароль. Trindle пока не подключается к таким сетям.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = Защита сети пока не поддерживается.

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = Импортировать файл
# Line in the VPN card when none is imported.
settings-network-vpn-none = VPN пока нет
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = Выбрать файл VPN
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = Файлы VPN
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = Импорт…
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
settings-network-vpn-remove = Удалить VPN
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = Выберите файл .conf или .ovpn.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = Выберите сам файл, а не ссылку или папку.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = Файл слишком большой.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = Не удалось прочитать файл.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = Это не файл VPN.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = Не удалось импортировать файл. Проверьте, что это файл WireGuard или OpenVPN.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = OpenVPN не установлен на этом компьютере.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = Файл ссылается на файлы вне своей папки.
settings-network-vpn-unsupported = Требуются файлы, которые нельзя скопировать.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = Не удалось подключиться. Повторите попытку.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = VPN требует имя пользователя и пароль. Trindle пока не может их запросить.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = Не удалось удалить VPN. Повторите попытку.
