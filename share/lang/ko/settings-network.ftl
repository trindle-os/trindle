# machine translated (Korean), not yet reviewed by a person.

# Settings, Network page and the radio words shared with Bluetooth.

## Radio switches (src/common/rfkill.rs)

# Said in red when a radio is switched off at a switch or key on the computer; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-hard = { $radio }이(가) 컴퓨터의 스위치나 키로 꺼져 있어요. 켠 다음 다시 시도하세요.
# Said in red when the system blocks a radio and the block could not be taken off; the radio is Wi-Fi or Bluetooth.
settings-network-rfkill-refused = 시스템이 { $radio }을(를) 막고 있고, Trindle가 그 차단을 풀지 못했어요.

## Network page (src/settings/panels/network.rs)

# Said in red under a Wi-Fi network when the password kept for it was not accepted.
settings-network-join-password-kept = 저장된 비밀번호가 받아들여지지 않았어요. 네트워크를 제거한 다음 다시 연결하세요.
# Said in red under a Wi-Fi network that could not be found.
settings-network-join-not-found = Trindle이 네트워크를 찾지 못했어요. 이름과 범위 안에 있는지 확인하세요.
# Said in red under a Wi-Fi network that let the computer in but gave it no address.
settings-network-join-no-address = 네트워크에 연결됐지만 주소를 받지 못했어요. 다시 시도하거나 공유기를 다시 시작하세요.
# Said in red under a Wi-Fi network that did not let the computer join, for any other reason.
settings-network-join-failed = 네트워크에 연결하지 못했어요. 공유기에 더 가까이 간 다음 다시 시도하세요.
# Said in red when the password typed is one a Wi-Fi network cannot have.
settings-network-bad-password = Wi-Fi에 쓸 수 없는 비밀번호예요. 확인한 다음 다시 시도하세요.
# Said in red when joining a network failed for no known reason.
settings-network-join-refused = 네트워크에 연결하지 못했어요. 다시 시도하세요.
# Small line of a shared folder: who may open it with a password.
settings-network-access-open = 비밀번호로 열기
# Small line of a shared folder: who may open and change it with a password.
settings-network-access-change = 비밀번호로 열기와 바꾸기
# Small line of a shared folder: anyone on the local network may open it.
settings-network-access-guests-open = 가까이 있는 누구나 열 수 있어요
# Small line of a shared folder: anyone on the local network may change it.
settings-network-access-guests-change = 가까이 있는 누구나 바꿀 수 있어요
# Small line of a shared folder: where it is, then who may do what with it; both are already written.
settings-network-shared-sub = { $place }: { $access }
# Tip of the round button that stops sharing a folder; the folder's name follows.
settings-network-stop-sharing = { $name } 공유 끝내기
# State of a network device that NetworkManager does not manage.
settings-network-state-unmanaged = 관리되지 않음
# State of a network device that cannot be used.
settings-network-state-unavailable = 쓸 수 없음
# State of a network device that is not connected.
settings-network-state-disconnected = 연결 끊김
# State of a network device that is getting ready to connect.
settings-network-state-preparing = 준비 중
# State of a network device that is being set up.
settings-network-state-configuring = 설정하는 중
# State of a network device that needs a password.
settings-network-state-needs-password = 비밀번호 필요
# State of a network device that is getting an address.
settings-network-state-address = 주소 받는 중
# State of a network device whose connection is being checked.
settings-network-state-checking = 확인하는 중
# State of a network device that is waiting.
settings-network-state-waiting = 기다리는 중
# State of a network device that is connected.
settings-network-state-connected = 연결됨
# State of a network device that is disconnecting.
settings-network-state-disconnecting = 연결 끊는 중
# State of a network device that failed.
settings-network-state-failed = 실패
# Headline of the page when connected by cable and to a Wi-Fi network.
settings-network-top-both = 케이블로 연결됐고, Wi-Fi로 { $name }에도 연결됐어요.
# Headline of the page when connected to a Wi-Fi network; the level is strong, good, fair or weak.
settings-network-top-wifi =
    { $level ->
        [strong] { $name }에 연결됐어요. 신호가 강해요.
        [good] { $name }에 연결됐어요. 신호가 좋아요.
        [fair] { $name }에 연결됐어요. 신호가 보통이에요.
       *[other] { $name }에 연결됐어요. 신호가 약해요.
    }
# Headline of the page when connected by cable only.
settings-network-top-cable = 케이블로 연결됐어요.
# Headline of the page when Wi-Fi is off and there is no cable.
settings-network-top-wifi-off = Wi-Fi가 꺼져 있어요.
# Headline of the page when not connected.
settings-network-top-none = 연결되지 않았어요. 아래에서 네트워크를 고르세요.
# Headline of the page while the networks are looked for.
settings-network-top-looking = 네트워크를 찾는 중…
# Headline of the page when NetworkManager is not running.
settings-network-top-gone = NetworkManager가 실행되고 있지 않아서 Trindle가 네트워크를 보여 줄 수 없어요.
# The word for the system bus in "The system bus is not available".
settings-network-the-bus = 시스템 버스
# Name of the page in the list of settings pages and its heading.
settings-network-title = 네트워크
# Words the settings search looks for on this page (not shown).
settings-network-keywords = wifi wi-fi wireless internet ethernet wired password connect firewall sharing share printer folder 와이파이 무선 인터넷 이더넷 유선 비밀번호 연결 방화벽 공유 프린터 폴더 vpn
# Small line under the Use Wi-Fi switch when joined to a network; the level is strong, good, fair or weak.
settings-network-signal-from =
    { $level ->
        [strong] { $name }의 신호가 강해요.
        [good] { $name }의 신호가 좋아요.
        [fair] { $name }의 신호가 보통이에요.
       *[other] { $name }의 신호가 약해요.
    }
# Small line under the Use Wi-Fi switch when the running Linux has no driver for the Wi-Fi chip.
settings-network-chip = Wi-Fi 칩용 드라이버가 아직 없습니다.
# Small line under the Use Wi-Fi line when the computer has no working Wi-Fi.
settings-network-no-wifi = 작동하는 Wi-Fi가 없어요.
# Small line under the Use Wi-Fi switch when Wi-Fi is off.
settings-network-wifi-off = 꺼짐. 네트워크에 연결하려면 켜세요.
# Small line under the Use Wi-Fi switch when Wi-Fi is on and no network is joined.
settings-network-wifi-idle = 네트워크에 연결 안 됨
# Heading of the line with the Wi-Fi switch, and the name of the switch.
settings-network-use-wifi = Wi-Fi 사용
# Heading of the Wi-Fi card when the computer has no cable.
settings-network-wifi-card = Wi-Fi
# Heading of the Wi-Fi card when the computer also has a cable.
settings-network-wifi-cable-card = Wi-Fi와 케이블
# Heading of the line with the switch that lets other computers connect, and the name of the switch.
settings-network-share-switch = 다른 컴퓨터의 연결
# Line in the Sharing card while the shared folders are read.
settings-network-share-looking = 공유 폴더를 찾는 중…
# Line in the Sharing card when the shared folders could not be read; the reason follows beneath.
settings-network-share-unreadable = 공유 폴더를 읽을 수 없어요
# Line in the Sharing card when folders are shared but the switch is off.
settings-network-not-reachable = 아직 접근할 수 없어요
# Line in the Sharing card when no folder is shared.
settings-network-no-shared = 공유된 폴더 없음
# Heading of the Sharing card.
settings-network-sharing = 공유
# Shown under a shared folder while sharing it is stopped.
settings-network-stopping = 끝내는 중…
# Shown beside the sharing switch while the password is asked for.
settings-network-waiting = 비밀번호를 기다리는 중…
# Shown beside the sharing switch after other computers were allowed in.
settings-network-sharing-allowed = 공유가 켜졌어요
# Shown beside the sharing switch after other computers were kept out.
settings-network-kept-out = 차단됨
# Said in red when Wi-Fi could not be switched on.
settings-network-on-failed = Wi-Fi를 켜지 못했어요. 다시 시도하세요.
# Said in red when Wi-Fi could not be switched off.
settings-network-off-failed = Wi-Fi를 끄지 못했어요. 다시 시도하세요.
# Name of a wired network device that has no name of its own.
settings-network-ethernet = 이더넷
# Tip of the button that disconnects a network or a cable.
settings-network-disconnect = 연결 끊기
# Tip of the button that connects a network or a cable.
settings-network-connect = 연결
# Shown under a network or cable while it is being connected.
settings-network-connecting = 연결하는 중…
# Line in the Networks in range card when there are none.
settings-network-none-in-range = 범위 안에 네트워크가 없어요
# Heading of the card that lists Wi-Fi networks in range.
settings-network-in-range = 범위 안의 네트워크
# Shown on the Networks in range card while Wi-Fi is off.
settings-network-switch-on = 범위 안의 네트워크를 보려면 Wi-Fi를 켜세요.
# Part of a network's small line: it is saved on this computer.
settings-network-saved = 저장됨
# Part of a network's small line: it needs a password.
settings-network-secured = 보안
# Part of a network's small line: it signs in with a username as well as a password, as work and university networks do.
settings-network-username = 사용자 이름 필요
# Red words when someone tries to join a network that signs in with a username.
settings-network-username-unsupported = 네트워크에 비밀번호와 함께 사용자 이름도 필요해요. Trindle은 아직 이런 네트워크에 연결할 수 없어요.
# Red words when someone tries to join a network with a kind of security Trindle cannot join yet.
settings-network-security-unsupported = 이 네트워크의 보안 방식은 아직 지원되지 않습니다.
# Part of a network's small line: it has no password and is not encrypted.
settings-network-open = 열림, 암호화 안 됨
# Part of a joined network's small line: the speed of the link in megabits a second.
settings-network-speed = { $n } Mb/s
# Tip of the bin button that forgets a saved network.
settings-network-forget = 네트워크 빼기
# Said in red when a saved network could not be forgotten.
settings-network-forget-failed = 네트워크를 제거하지 못했어요. 다시 시도하세요.
# Placeholder of the box where a network's password is typed.
settings-network-password = 비밀번호
# Tip of the button that joins the network.
settings-network-join = 연결
# Tip of the button that closes the box without joining.
settings-network-cancel = 취소
# Shown under a network while it is being joined.
settings-network-joining = 연결하는 중…
# Said in red when a Wi-Fi password is too short.
settings-network-password-short = Wi-Fi 비밀번호는 8자 이상이에요.
# Heading of the line for joining a hidden network, and tip of its button.
settings-network-hidden = 숨겨진 네트워크에 연결
# Placeholder of the box where a hidden network's name is typed.
settings-network-hidden-name = 네트워크 이름
# Placeholder of the box where a hidden network's password is typed.
settings-network-hidden-password = 비밀번호(선택)
# Said in red when no name was typed for a hidden network.
settings-network-name-needed = 네트워크 이름을 입력하세요.
# Shown under a network after it was joined.
settings-network-joined = 연결됨
# Said in red when a join failed and the settings made for it could not be forgotten; the first sentence says why it failed.
settings-network-kept-anyway = { $words } 네트워크는 그래도 저장됐어요. 다시 연결하기 전에 제거하세요.
# Said in red when a network would not disconnect.
settings-network-disconnect-failed = 연결을 끊지 못했어요. 다시 시도하세요.

# Heading of the card that lists the ports opened by hand.
settings-network-ports = 열린 포트

# Help text (i button) of the Open ports card.
settings-network-ports-about = 컴퓨터가 먼저 연락한 상대가 아니면 모든 포트가 닫혀 있어요. 게임 서버나 동기화 도구처럼 연결을 기다리는 프로그램은 포트를 열기 전에는 접근할 수 없어요. 열린 포트로는 같은 로컬 네트워크의 모든 컴퓨터가 들어올 수 있지만, 넓은 인터넷에서는 들어올 수 없어요. 카페, 호텔, 사무실 네트워크에서는 거기 있는 모든 사람이 해당돼요. 포트를 열거나 닫으려면 관리자 비밀번호가 필요해요.

# Line in the Open ports card when no port is open.
settings-network-ports-none = 열린 포트가 없어요

# Tooltip of the button that closes an open port. { $port } is like TCP 37666.
settings-network-port-close = { $port } 빼기

# Heading of the line that opens a port.
settings-network-port-add = 포트 열기

# Placeholder in the box where the port number is typed.
settings-network-port-number = 포트 번호

# Tooltip of the choice of TCP, UDP or both.
settings-network-port-protocol = 프로토콜

# Choice: the TCP protocol only. Usually left as TCP.
settings-network-port-tcp = TCP

# Choice: the UDP protocol only. Usually left as UDP.
settings-network-port-udp = UDP

# Choice: both TCP and UDP.
settings-network-port-both = 둘 다

# Button that opens the typed port.
settings-network-port-open = 열기

# Red words when what was typed is not a port number.
settings-network-port-not-a-port = 1에서 65535 사이의 숫자를 입력하세요.

# Red words when the port is already open.
settings-network-port-already = 포트가 이미 열려 있음

# Said under the line once the port is open.
settings-network-port-opened = 열렸어요

## VPN card (src/settings/panels/network/vpn.rs)

# Name of the card that lists VPNs, and the page's word for them.
settings-network-vpn = VPN
# Heading of the line and tip of the button that imports a VPN file.
settings-network-vpn-import = 파일 가져오기
# Line in the VPN card when none is imported.
settings-network-vpn-none = VPN 없음
# Title of the window for choosing a VPN file.
settings-network-vpn-chooser-title = VPN 파일 선택
# Name of the file type shown in the window for choosing a VPN file.
settings-network-vpn-filter = VPN 파일
# Shown under the import line while a VPN file is imported.
settings-network-vpn-importing = 가져오는 중…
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
settings-network-vpn-remove = VPN 제거
# Said in red when the file chosen does not end in .conf or .ovpn.
settings-network-vpn-bad-name = .conf 또는 .ovpn 파일을 선택하세요.
# Said in red when the file chosen is a link, a folder or not an ordinary file.
settings-network-vpn-not-plain = 링크나 폴더가 아닌 파일 자체를 선택하세요.
# Said in red when the file chosen is too large to be a VPN file.
settings-network-vpn-too-big = 파일이 너무 큽니다.
# Said in red when the file chosen could not be read.
settings-network-vpn-unreadable = 파일을 읽을 수 없습니다.
# Said in red when the file chosen is not text.
settings-network-vpn-not-text = VPN 파일이 아닙니다.
# Said in red when NetworkManager would not import the file.
settings-network-vpn-import-failed = 파일을 가져올 수 없습니다. WireGuard 또는 OpenVPN 파일인지 확인하세요.
# Said in red when an OpenVPN file is chosen and OpenVPN support is missing.
settings-network-vpn-no-openvpn = 이 컴퓨터에 OpenVPN이 설치되어 있지 않습니다.
# Said in red when an OpenVPN file names a file outside its own folder.
settings-network-vpn-outside = 이 파일은 해당 폴더 밖의 파일을 참조합니다.
settings-network-vpn-unsupported = 복사할 수 없는 파일이 필요합니다.
# Said in red when a VPN would not connect.
settings-network-vpn-connect-failed = 연결할 수 없습니다. 다시 시도하세요.
# Said in red when a VPN needs a username and password to connect.
settings-network-vpn-needs-signin = VPN에 사용자 이름과 비밀번호가 필요합니다. Trindle은 아직 입력을 받을 수 없습니다.
# Said in red when an imported VPN could not be removed.
settings-network-vpn-remove-failed = VPN을 제거할 수 없습니다. 다시 시도하세요.
