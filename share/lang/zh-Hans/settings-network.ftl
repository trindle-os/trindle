
# machine translated (Simplified Chinese), not yet reviewed by a person.

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio } 已被电脑上的开关或按键关闭。请先把它打开，然后再试一次。

# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = 系统正在屏蔽 { $radio }，Trindle 无法解除屏蔽。


# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = 已保存的密码未被接受。请移除该网络，然后重新加入。

# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle 找不到该网络。请检查网络名称，并确认它在范围内。

# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = 已加入网络，但未获得地址。请重试，或重启路由器。

# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = 无法加入网络。请靠近路由器，然后再试一次。

# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = 该密码不能用于 Wi-Fi。请检查后再试一次。

# Said in red when joining a network failed for no known reason.
settings-network-join-refused = 无法加入该网络。请再试一次。

# Small line of a shared folder: who may open it with a password.
settings-network-access-open = 凭密码可打开

# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = 凭密码可打开和更改

# Small line of a shared folder: anyone on the local network may open it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-open = 附近任何人都可打开

# Small line of a shared folder: anyone on the local network may change it.
# SAFETY: needs a human review before it ships
settings-network-access-guests-change = 附近任何人都可更改

# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }：{ $access }

# Tip of the round button that stops sharing a folder; the folder's name follows.
# SAFETY: needs a human review before it ships
settings-network-stop-sharing = 停止共享 { $name }

# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = 未托管

# State of a network device that cannot be used.
settings-network-state-unavailable = 不可用

# State of a network device that is not connected.
settings-network-state-disconnected = 未连接

# State of a network device that is getting ready to connect.
settings-network-state-preparing = 准备中

# State of a network device that is being set up.
settings-network-state-configuring = 正在设置

# State of a network device that needs a password.
# SAFETY: needs a human review before it ships
settings-network-state-needs-password = 需要密码

# State of a network device that is getting an address.
settings-network-state-address = 正在获取地址

# State of a network device whose connection is being checked.
settings-network-state-checking = 检查中

# State of a network device that is waiting.
settings-network-state-waiting = 等待中

# State of a network device that is connected.
settings-network-state-connected = 已连接

# State of a network device that is disconnecting.
settings-network-state-disconnecting = 正在断开

# State of a network device that failed.
settings-network-state-failed = 失败

# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = 已通过网线连接，并通过 Wi-Fi 连接到 { $name }。

# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] 已连接到 { $name }。信号很强。
        [good] 已连接到 { $name }。信号良好。
        [fair] 已连接到 { $name }。信号一般。
       *[other] 已连接到 { $name }。信号较弱。
    }

# Headline of the page when connected by cable only.
settings-network-top-cable = 已通过网线连接。

# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi 已关闭。

# Headline of the page when not connected.
settings-network-top-none = 未连接。请在下方选择一个网络。

# Headline of the page while the networks are looked for.
settings-network-top-looking = 正在查找网络…

# Headline of the page when NetworkManager is not running.
settings-network-top-gone = 因为 NetworkManager 没有运行，Trindle 无法显示网络。

# The word for the system bus in "The system bus is not available".
settings-network-the-bus = 系统总线

# Name of the page in the list of settings pages and its heading.
settings-network-title = 网络

# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi 无线 互联网 以太网 有线 密码 连接 防火墙 共享 打印机 文件夹 vpn

# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] 来自 { $name } 的信号很强。
        [good] 来自 { $name } 的信号良好。
        [fair] 来自 { $name } 的信号一般。
       *[other] 来自 { $name } 的信号较弱。
    }

# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = 暂无 Wi-Fi 芯片的驱动程序。

# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = 没有可用的 Wi-Fi。

# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = 已关闭。打开后才能加入网络。

# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = 未连接网络

# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = 使用 Wi-Fi

# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi

# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi 和网线

# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = 来自其他电脑的连接

# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = 正在查找共享文件夹…

# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = 无法读取共享文件夹

# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = 暂时无法访问

# Line in the Sharing card when no folder is shared.
settings-network-no-shared = 没有共享的文件夹

# Heading of the Sharing card.
settings-network-sharing = 共享

# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = 正在停止…

# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = 正在等待密码…

# Shown beside the sharing switch after other computers were allowed in.
# SAFETY: needs a human review before it ships
settings-network-sharing-allowed = 共享已开启

# Shown beside the sharing switch after other computers were kept out.
# SAFETY: needs a human review before it ships
settings-network-kept-out = 已阻止

# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = 无法打开 Wi-Fi。请再试一次。

# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = 无法关闭 Wi-Fi。请再试一次。

# Name of a wired network device that has no name of its own.
settings-network-ethernet = 以太网

# Tip of the button that disconnects a network or a cable.
# SAFETY: needs a human review before it ships
settings-network-disconnect = 断开连接

# Tip of the button that connects a network or a cable.
settings-network-connect = 连接

# Shown under a network or cable while it is being connected.
settings-network-connecting = 正在连接…

# Line in the Networks in range card when there are none.
settings-network-none-in-range = 范围内没有网络

# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = 范围内的网络

# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = 打开 Wi-Fi 即可查看范围内的网络。

# Part of a network's small line: it is saved on this computer.
settings-network-saved = 已保存

# Part of a network's small line: it needs a password.
# SAFETY: needs a human review before it ships
settings-network-secured = 已加密

# Part of a network's small line: it has no password and is not encrypted.
# SAFETY: needs a human review before it ships
settings-network-open = 开放，未加密

# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s

# Tip of the bin button that forgets a saved network.
settings-network-forget = 移除网络

# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = 无法移除该网络。请再试一次。

# Placeholder of the box where a network's password is typed.
# SAFETY: needs a human review before it ships
settings-network-password = 密码

# Tip of the button that joins the network.
settings-network-join = 加入

# Tip of the button that closes the box without joining.
# SAFETY: needs a human review before it ships
settings-network-cancel = 取消

# Shown under a network while it is being joined.
settings-network-joining = 正在加入…

# Said in red when a Wi-Fi password is too short.
# SAFETY: needs a human review before it ships
settings-network-password-short = Wi-Fi 密码至少需要 8 个字符。

# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = 加入隐藏网络

# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = 网络名称

# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = 密码（可选）

# Said in red when no name was typed for a hidden network.
settings-network-name-needed = 请输入网络名称。

# Shown under a network after it was joined.
settings-network-joined = 已加入

# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } 但该网络仍被保存了。重新加入之前，请先移除它。

# Said in red when a network would not disconnect.
settings-network-disconnect-failed = 无法断开连接。请再试一次。

# Heading of the card that lists the ports opened by hand.
settings-network-ports = 开放的端口

# Help text (i button) of the Open ports card.
settings-network-ports-about = 除非电脑先联系对方，否则每个端口都是关闭的。等待连接的程序（例如游戏服务器或同步工具）在其端口开放之前无法被连上。开放的端口允许同一本地网络中的任何电脑连入，但绝不对更广的互联网开放。在咖啡馆、酒店或办公室的网络上，那里的所有人都包括在内。开放或关闭端口需要管理员密码。

# Line in the Open ports card when no port is open.
settings-network-ports-none = 没有开放的端口

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = 移除 { $port }

# Heading of the line that opens a port.
settings-network-port-add = 开放端口

# Placeholder in the box where the port number is typed.
settings-network-port-number = 端口号

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = 协议

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = 两者

# Button that opens the typed port.
settings-network-port-open = 开放

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = 请输入 1 到 65535 之间的数字。

# Red words when the port is already open.
settings-network-port-already = 端口已开放

# Said under the line once the port is open.
settings-network-port-opened = 已开放

# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = 需要用户名

# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = 该网络除了密码还需要用户名。Trindle 暂时还无法加入需要用户名的网络。
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = 暂不支持该网络的安全类型。

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = 导入文件
# Line in the VPN card when none is imported.
settings-network-vpn-none = 暂无 VPN
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = 选择 VPN 文件
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = VPN 文件
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = 正在导入…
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
settings-network-vpn-remove = 移除 VPN
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = 请选择 .conf 或 .ovpn 文件。
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = 请选择文件本身，而不是链接或文件夹。
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = 文件过大。
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = 无法读取文件。
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = 这不是 VPN 文件。
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = 无法导入文件。请检查是否为 WireGuard 或 OpenVPN 文件。
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = 此计算机未安装 OpenVPN。
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = 该文件引用了其文件夹之外的文件。
settings-network-vpn-unsupported = 需要无法复制的文件。
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = 无法连接。请重试。
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = 此 VPN 需要用户名和密码，Trindle 暂时无法询问。
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = 无法移除 VPN。请重试。
