//! The rules tried with real packets.

use super::*;
use crate::common::system_programs::{NFT, UNSHARE};
use crate::common::test_clock::{let_pass, until};
use std::fs::File;
use std::net::{Ipv6Addr, SocketAddr, SocketAddrV6, UdpSocket};
use std::os::fd::AsRawFd;
use std::process::{Command, Stdio};

const INSIDE: &str = "TRINDLE_TEST_FIREWALL_HOUSE";
const ME: &str = "192.168.77.2";
const DEVICE: &str = "192.168.77.50";
const STRANGER: &str = "203.0.113.9";
const DEVICE_6: &str = "fd00:77::50";
const ME_ON_TAILNET: &str = "100.64.0.1";
const FRIEND: &str = "100.64.0.2";
const ME_ON_BRIDGE: &str = "172.17.0.1";
const CONTAINER: &str = "172.17.0.2";
const OPENED: u16 = 37666;

fn inside() -> bool {
    if std::env::var_os(INSIDE).is_some() {
        return true;
    }
    for (at, what) in [(UNSHARE, "util-linux's unshare"), (NFT, "nftables")] {
        crate::common::needs::file(Path::new(at), what);
    }
    crate::common::needs::programs(&["ip"]);
    let name = std::thread::current().name().expect("a test has a name").to_string();
    let out = Command::new(UNSHARE).args(["-Urnm", "--"]).arg(std::env::current_exe().unwrap())
        .args(["--exact", &name, "--nocapture", "--test-threads=1"]).env(INSIDE, "1").output().expect("unshare could not be started");
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert!(out.status.success() && said.contains("1 passed"), "{said}");
    false
}

fn ip(words: &str) {
    let out = Command::new("ip").args(words.split(' ')).output().unwrap();
    assert!(out.status.success(), "ip {words}: {}", String::from_utf8_lossy(&out.stderr));
}

struct Other(File);

impl Other {
    fn new(here: &str, there: &str) -> Other {
        let other = Other(std::thread::spawn(|| {
            // SAFETY: moves only this short-lived thread into a new network of its own.
            assert_eq!(unsafe { libc::unshare(libc::CLONE_NEWNET) }, 0, "{}", std::io::Error::last_os_error());
            File::open("/proc/thread-self/ns/net").unwrap()
        }).join().unwrap());
        let net = format!("/proc/{}/fd/{}", std::process::id(), other.0.as_raw_fd());
        ip(&format!("link add {here} type veth peer name {there} netns {net}"));
        other
    }

    fn run<T: Send>(&self, f: impl FnOnce() -> T + Send) -> T {
        std::thread::scope(|s| s.spawn(|| {
            // SAFETY: moves only this short-lived thread into the network the descriptor holds.
            assert_eq!(unsafe { libc::setns(self.0.as_raw_fd(), libc::CLONE_NEWNET) }, 0, "{}", std::io::Error::last_os_error());
            f()
        }).join().unwrap())
    }

    fn sends(&self, from: &str, to: SocketAddr, words: &str) {
        self.run(|| bound(from).send_to(words.as_bytes(), to).unwrap());
    }
}

fn bound(at: &str) -> UdpSocket {
    let s = UdpSocket::bind(at).unwrap_or_else(|e| panic!("{at}: {e}"));
    s.set_nonblocking(true).unwrap();
    s
}

fn heard(s: &UdpSocket, marker: &UdpSocket) -> Vec<String> {
    assert!(until(5000, || take(marker).is_some()), "the packet to the opened port never came");
    let_pass(50);
    std::iter::from_fn(|| take(s)).collect()
}

fn take(s: &UdpSocket) -> Option<String> {
    let mut buf = [0u8; 200];
    s.recv_from(&mut buf).ok().map(|(n, _)| String::from_utf8_lossy(&buf[..n]).into_owned())
}

fn load(rules: &str) {
    use std::io::Write;
    let mut nft = Command::new(NFT).args(["-f", "-"]).stdin(Stdio::piped()).spawn().unwrap();
    nft.stdin.take().unwrap().write_all(rules.as_bytes()).unwrap();
    assert!(nft.wait().unwrap().success(), "{rules}");
}

fn house() -> Other {
    ip("link set lo up");
    let house = Other::new("h0", "l0");
    for step in [format!("addr add {ME}/24 dev h0"), "addr add fd00:77::2/64 dev h0 nodad".into(), "link set h0 up".into(),
                 format!("route add default via {DEVICE}")] {
        ip(&step);
    }
    house.run(|| {
        for step in [format!("addr add {DEVICE}/24 dev l0"), format!("addr add {STRANGER}/32 dev l0"),
                     format!("addr add {DEVICE_6}/64 dev l0 nodad"), "link set l0 up".into()] {
            ip(&step);
        }
    });
    house
}

fn joined(here: &str, me: &str, them: &str) -> Other {
    let other = Other::new(here, "peer0");
    ip(&format!("addr add {me}/24 dev {here}"));
    ip(&format!("link set {here} up"));
    other.run(|| {
        ip(&format!("addr add {them}/24 dev peer0"));
        ip("link set peer0 up");
        ip(&format!("route add default via {me}"));
    });
    other
}

fn own() -> Vec<Door> {
    vec![Door { proto: Proto::Udp, port: OPENED }]
}

fn at(host: &str, port: u16) -> SocketAddr {
    SocketAddr::new(host.parse().unwrap(), port)
}

#[test]
fn answers_to_a_search_arrive_and_packets_nobody_asked_for_do_not() {
    if !inside() {
        return;
    }
    let house = house();
    load(&rules_with(false, false, false, &[], &own()));
    let marker = bound(&format!("0.0.0.0:{OPENED}"));
    let quiet = bound("0.0.0.0:40000");
    for (group, port) in [("239.255.255.250", 1900), ("239.255.255.250", 3702), ("224.0.0.251", 5353)] {
        let asking = bound(&format!("{ME}:0"));
        let me = asking.local_addr().unwrap();
        house.sends(&format!("{DEVICE}:{port}"), me, "early");
        asking.send_to(b"who is there?", at(group, port)).unwrap();
        house.sends(&format!("{STRANGER}:{port}"), me, "stranger");
        house.sends(&format!("{DEVICE}:9999"), me, "other port");
        house.sends(&format!("{DEVICE}:{port}"), at(ME, 40000), "not the one asking");
        house.sends(&format!("{DEVICE}:{port}"), me, "here I am");
        house.sends(&format!("{DEVICE}:0"), at(ME, OPENED), "marker");
        assert_eq!(heard(&asking, &marker), ["here I am"], "port {port}");
        assert_eq!(take(&quiet), None, "a program that asked nothing is sent nothing from port {port}");
    }
}

#[test]
fn answers_to_a_search_over_ipv6_arrive_too() {
    if !inside() {
        return;
    }
    let house = house();
    load(&rules_with(false, false, false, &[], &own()));
    let marker = bound(&format!("[::]:{OPENED}"));
    let quiet = bound("[::]:40000");
    // SAFETY: the name is nul-ended and lives for the call.
    let card = unsafe { libc::if_nametoindex(c"h0".as_ptr()) };
    let groups: [(Ipv6Addr, u16); 3] = [("ff02::c".parse().unwrap(), 1900), ("ff02::c".parse().unwrap(), 3702), ("ff02::fb".parse().unwrap(), 5353)];
    for (group, port) in groups {
        let asking = bound("[fd00:77::2]:0");
        asking.send_to(b"who is there?", SocketAddrV6::new(group, port, 0, card)).unwrap();
        house.sends(&format!("[{DEVICE_6}]:{port}"), at("fd00:77::2", 40000), "not the one asking");
        house.sends(&format!("[{DEVICE_6}]:{port}"), asking.local_addr().unwrap(), "here I am");
        house.sends(&format!("[{DEVICE_6}]:0"), at("fd00:77::2", OPENED), "marker");
        assert_eq!(heard(&asking, &marker), ["here I am"], "port {port}");
        assert_eq!(take(&quiet), None, "port {port}");
    }
}

#[test]
fn an_answer_to_a_search_comes_only_on_the_card_it_went_out_on() {
    if !inside() {
        return;
    }
    let house = house();
    let other = Other::new("v0", "peer0");
    for step in ["addr add 10.9.0.1/24 dev v0", "addr add fd00:99::1/64 dev v0 nodad", "link set v0 up"] {
        ip(step);
    }
    other.run(|| {
        for step in ["addr add 10.9.0.2/24 dev peer0", "addr add fd00:99::2/64 dev peer0 nodad", "link set peer0 up",
                     "route add default via 10.9.0.1", "-6 route add default via fd00:99::1"] {
            ip(step);
        }
    });
    load(&rules_with(false, false, false, &[], &own()));
    // SAFETY: the name is nul-ended and lives for the call.
    let card = unsafe { libc::if_nametoindex(c"h0".as_ptr()) };
    let marker = bound(&format!("0.0.0.0:{OPENED}"));
    let asking = bound(&format!("{ME}:0"));
    asking.send_to(b"who is there?", at("239.255.255.250", 1900)).unwrap();
    other.sends("10.9.0.2:1900", asking.local_addr().unwrap(), "from another network");
    house.sends(&format!("{DEVICE}:1900"), asking.local_addr().unwrap(), "here I am");
    other.sends("10.9.0.2:0", at("10.9.0.1", OPENED), "marker");
    assert_eq!(heard(&asking, &marker), ["here I am"]);
    drop(marker);
    let marker = bound(&format!("[::]:{OPENED}"));
    let asking = bound("[fd00:77::2]:0");
    asking.send_to(b"who is there?", SocketAddrV6::new("ff02::c".parse().unwrap(), 1900, 0, card)).unwrap();
    other.sends("[fd00:99::2]:1900", asking.local_addr().unwrap(), "from another network");
    house.sends(&format!("[{DEVICE_6}]:1900"), asking.local_addr().unwrap(), "here I am");
    other.sends("[fd00:99::2]:0", at("fd00:99::1", OPENED), "marker");
    assert_eq!(heard(&asking, &marker), ["here I am"]);
}

#[test]
fn tailscale_and_containers_reach_what_the_local_network_does() {
    if !inside() {
        return;
    }
    let tailnet = joined("tailscale0", ME_ON_TAILNET, FRIEND);
    let bridge = joined("docker0", ME_ON_BRIDGE, CONTAINER);
    let marker = bound(&format!("0.0.0.0:{OPENED}"));
    let (shut, printing) = (bound("0.0.0.0:40000"), bound("0.0.0.0:631"));
    let (names, addresses) = (bound("0.0.0.0:53"), bound("0.0.0.0:67"));
    for sharing in [false, true] {
        load(&rules_with(sharing, false, false, &[], &own()));
        for (other, them, me, container) in [(&tailnet, FRIEND, ME_ON_TAILNET, false), (&bridge, CONTAINER, ME_ON_BRIDGE, true)] {
            let from = format!("{them}:0");
            for port in [40000, 631, 53, 67] {
                other.sends(&from, at(me, port), "hello");
            }
            other.sends(&from, at(me, OPENED), "marker");
            assert!(heard(&shut, &marker).is_empty(), "{them} reaches a port nobody opened");
            assert_eq!(take(&printing).is_some(), sharing, "{them}: printing follows the sharing switch");
            for s in [&names, &addresses] {
                assert_eq!(take(s).is_some(), container, "{them}: only a container asks this computer for names and addresses");
            }
        }
    }
}

#[test]
fn virtual_machines_and_containers_get_an_address_names_and_the_internet() {
    crate::common::needs::programs(&["busybox"]);
    if !inside() {
        return;
    }
    let house = house();
    std::fs::write("/proc/sys/net/ipv4/ip_forward", "1").unwrap();
    load(&rules_with(false, false, false, &[], &own()));
    let site = house.run(|| bound(&format!("{STRANGER}:7000")));
    for (card, me, guest) in [("virbr0", "192.168.122.1", "192.168.122.50"), ("docker0", ME_ON_BRIDGE, CONTAINER)] {
        let other = Other::new(card, "peer0");
        ip(&format!("addr add {me}/24 dev {card}"));
        ip(&format!("link set {card} up"));
        house.run(|| ip(&format!("route add {guest} via {ME}")));
        other.run(|| ip("link set peer0 up"));
        let conf = std::env::temp_dir().join(format!("trindle-dhcp-{card}-{}", std::process::id()));
        std::fs::write(&conf, format!("interface {card}\nstart {guest}\nend {guest}\nlease_file {0}.leases\npidfile {0}.pid\n", conf.display())).unwrap();
        std::fs::write(format!("{}.leases", conf.display()), "").unwrap();
        let mut server = Command::new("busybox").args(["udhcpd", "-f"]).arg(&conf).stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
        let got = other.run(|| Command::new("busybox").args(["udhcpc", "-f", "-q", "-n", "-t", "5", "-T", "1", "-s", "/bin/true", "-i", "peer0"]).output().unwrap());
        let _ = server.kill();
        let _ = server.wait();
        for end in ["", ".leases", ".pid"] {
            let _ = std::fs::remove_file(format!("{}{end}", conf.display()));
        }
        let said = String::from_utf8_lossy(&got.stderr).into_owned() + &String::from_utf8_lossy(&got.stdout);
        assert!(got.status.success() && said.contains(&format!("lease of {guest} obtained")), "{card}: no address: {said}");
        other.run(|| {
            ip(&format!("addr add {guest}/24 dev peer0"));
            ip(&format!("route add default via {me}"));
        });
        let names = bound(&format!("{me}:53"));
        let program = other.run(|| bound(&format!("{guest}:0")));
        program.send_to(b"a name?", at(me, 53)).unwrap();
        assert!(until(5000, || take(&names).is_some()), "{card}: names");
        names.send_to(b"its number", program.local_addr().unwrap()).unwrap();
        assert!(until(5000, || take(&program).is_some()), "{card}: the answer to a name");
        let long_names = std::net::TcpListener::bind(at(me, 53)).unwrap();
        assert!(other.run(|| std::net::TcpStream::connect(long_names.local_addr().unwrap())).is_ok(), "{card}: names by TCP");
        program.send_to(b"hello", at(STRANGER, 7000)).unwrap();
        assert!(until(5000, || take(&site).is_some()), "{card}: the internet");
        site.send_to(b"answer", program.local_addr().unwrap()).unwrap();
        assert!(until(5000, || take(&program).is_some()), "{card}: the internet's answer");
    }
}

#[test]
fn the_rules_before_the_rules_keep_others_out_and_let_answers_in() {
    if !inside() {
        return;
    }
    let house = house();
    let closed = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("system/nftables/trindle-closed.nft")).unwrap();
    load(&closed);
    load(&closed);
    let (site, asking) = (house.run(|| bound(&format!("{STRANGER}:7000"))), bound(&format!("{ME}:0")));
    let (quiet, address) = (bound("0.0.0.0:40000"), bound("0.0.0.0:68"));
    asking.send_to(b"hello", at(STRANGER, 7000)).unwrap();
    assert!(until(5000, || take(&site).is_some()), "what this computer asks goes out");
    for from in [DEVICE, STRANGER] {
        house.sends(&format!("{from}:1900"), at(ME, 40000), "not asked for");
    }
    house.sends(&format!("{DEVICE}:67"), at(ME, 68), "an address from the router");
    site.send_to(b"answer", asking.local_addr().unwrap()).unwrap();
    assert_eq!(heard(&quiet, &asking), [""; 0], "others are kept out");
    assert!(take(&address).is_some(), "the router still hands out an address");
    let from_itself = bound("127.0.0.1:0");
    from_itself.send_to(b"hello", at("127.0.0.1", 40000)).unwrap();
    assert!(until(5000, || take(&quiet).is_some()), "this computer reaches itself");
    load(&rules_with(false, false, false, &[], &own()));
    let marker = bound(&format!("0.0.0.0:{OPENED}"));
    house.sends(&format!("{DEVICE}:0"), at(ME, OPENED), "marker");
    assert!(heard(&quiet, &marker).is_empty());
}

#[test]
fn rules_that_fail_at_the_start_never_cut_the_computer_off() {
    if !inside() {
        return;
    }
    let unit = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("system/systemd/trindle-firewall.service")).unwrap();
    let first = unit.lines().find_map(|l| l.strip_prefix("ExecStartPre=-/usr/sbin/nft -f /usr/lib/trindle/nftables/")).unwrap();
    let house = house();
    load(&std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("system/nftables").join(first)).unwrap());
    let mut nft = Command::new(NFT).args(["-f", "-"]).stdin(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
    std::io::Write::write_all(&mut nft.stdin.take().unwrap(), format!("{}broken\n", rules_with(true, true, true, &[], &[])).as_bytes()).unwrap();
    assert!(!nft.wait().unwrap().success());
    let (web, names) = house.run(|| (std::net::TcpListener::bind(at(STRANGER, 443)).unwrap(), bound(&format!("{DEVICE}:53"))));
    assert!(std::net::TcpStream::connect(web.local_addr().unwrap()).is_ok(), "a website opens");
    let asking = bound(&format!("{ME}:0"));
    asking.send_to(b"a name?", at(DEVICE, 53)).unwrap();
    assert!(until(5000, || take(&names).is_some()));
    names.send_to(b"its number", asking.local_addr().unwrap()).unwrap();
    assert!(until(5000, || take(&asking).is_some()), "names are looked up");
    let quiet = bound("0.0.0.0:40000");
    house.sends(&format!("{DEVICE}:0"), at(ME, 40000), "not asked for");
    house.run(|| assert!(names.send_to(b"marker", asking.local_addr().unwrap()).is_ok()));
    assert!(heard(&quiet, &asking).is_empty());
    load(OFF);
    house.sends(&format!("{DEVICE}:0"), at(ME, 40000), "hello");
    assert!(until(5000, || take(&quiet).is_some()), "switched off, nothing is kept out");
}

#[test]
fn a_persons_own_computers_share_at_home_and_over_tailscale() {
    if !inside() {
        return;
    }
    let house = house();
    let tailnet = joined("tailscale0", ME_ON_TAILNET, FRIEND);
    let flow = [Held { doors: vec![Door { proto: Proto::Tcp, port: 24810 }, Door { proto: Proto::Udp, port: 24811 }] }];
    load(&rules_with(true, true, true, &flow, &[]));
    for (other, me, mine) in [(&house, ME, DEVICE), (&tailnet, ME_ON_TAILNET, FRIEND)] {
        for port in [22, 445, 5357, 631, 24810] {
            let service = std::net::TcpListener::bind(at(me, port)).unwrap();
            let there = other.run(|| std::net::TcpStream::connect(service.local_addr().unwrap()));
            assert!(there.is_ok(), "{mine} cannot reach port {port}: {there:?}");
        }
        for port in [3702, 24811] {
            let service = bound(&format!("{me}:{port}"));
            other.sends(&format!("{mine}:0"), at(me, port), "hello");
            assert!(until(5000, || take(&service).is_some()), "{mine} cannot reach UDP {port}");
        }
    }
    for served in ["127.0.0.1:3000".to_string(), format!("{ME_ON_TAILNET}:443")] {
        let program = std::net::TcpListener::bind(&served).unwrap();
        assert!(std::net::TcpStream::connect(program.local_addr().unwrap()).is_ok(), "tailscaled reaches {served}");
    }
}
