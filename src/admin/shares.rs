//! Mounting and unmounting Windows and Samba shares for the person who asked, with mount.cifs from Debian's cifs-utils.

use std::ffi::CString;
use std::io::{Read, Write};
use std::net::IpAddr;
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::common::smb::{self, Login};
use crate::toolkit::t;

type Outcome = Result<(), String>;

const PRIVATE: &str = "/run/trindle-admin";
const MAX_INPUT: u64 = 2048;
const MOST_IN_LOCK_NAME: usize = 100;

pub(super) struct Person {
    pub(super) name: String,
    pub(super) uid: u32,
    pub(super) gid: u32,
}

fn person_by_uid(uid: u32) -> Result<Person, String> {
    let name = super::accounts::name_of(uid).ok_or(t!("admin-caller-unknown"))?;
    super::accounts::valid_name(&name)?;
    super::accounts::regular_user(&name)?;
    // SAFETY: getpwuid's entry is read at once, before anything else
    // touches the passwd database, and only after it is known not to be null.
    let gid = unsafe {
        let p = libc::getpwuid(uid);
        if p.is_null() {
            return Err(t!("admin-caller-unknown").into());
        }
        (*p).pw_gid
    };
    Ok(Person { name, uid, gid })
}

pub(super) fn caller() -> Result<Person, String> {
    let uid = std::env::var("PKEXEC_UID").ok().and_then(|u| u.parse().ok()).ok_or(t!("admin-pkexec-only"))?;
    person_by_uid(uid)
}

fn mount_args(args: &[String]) -> Result<(String, String, Option<std::net::IpAddr>), String> {
    let (server, share, address) = match args {
        [_, share] if share.rsplit(' ').next().is_some_and(|w| w.parse::<std::net::IpAddr>().is_ok()) => {
            return Err(t!("admin-share-name-invalid").into());
        }
        [server, share] => (server, share, None),
        [server, share, address] => (server, share, Some(address)),
        _ => return Err("usage: trindle-admin smb-mount SERVER SHARE [ADDRESS]".into()),
    };
    if !smb::valid_server(server) {
        return Err(t!("admin-share-computer-invalid").into());
    }
    if !smb::valid_share(share) {
        return Err(t!("admin-share-name-invalid").into());
    }
    let ip = match address {
        Some(a) => Some(smb::valid_address(a).ok_or(t!("admin-share-address-invalid"))?),
        None => None,
    };
    Ok((server.clone(), share.clone(), ip))
}

fn nfs_args(args: &[String]) -> Result<(String, String), String> {
    let [server, export] = args else { return Err("usage: trindle-admin nfs-mount SERVER EXPORT".into()) };
    if !smb::valid_server(server) {
        return Err(t!("admin-share-computer-invalid").into());
    }
    if !smb::valid_export(export) {
        return Err(t!("admin-share-path-invalid").into());
    }
    Ok((server.clone(), export.clone()))
}

fn unmount_target(args: &[String], user: &str, mounts: &str) -> Result<PathBuf, String> {
    let [at] = args else { return Err("usage: trindle-admin smb-unmount FOLDER".into()) };
    let at = PathBuf::from(at);
    if !smb::in_user_folder(&at, user) {
        return Err(t!("admin-share-not-yours").into());
    }
    if !smb::mounted(mounts, &smb::user_folder(user)).iter().any(|m| m.at == at) {
        return Err(t!("admin-share-not-open").into());
    }
    Ok(at)
}

fn user_folder(p: &Person) -> Result<PathBuf, String> {
    let media = Path::new(smb::MEDIA);
    let mine = smb::user_folder(&p.name);
    for (at, mode, gid) in [(media, 0o755, 0), (mine.as_path(), 0o750, p.gid)] {
        if !real_folder(at, 0o755, 0)? {
            return Err(t!("admin-share-folder-changed", path = at.display().to_string()));
        }
        chown(at, 0, gid)?;
        std::fs::set_permissions(at, std::fs::Permissions::from_mode(mode)).map_err(|e| e.to_string())?;
    }
    Ok(mine)
}

fn chown(at: &Path, uid: u32, gid: u32) -> Outcome {
    let c = CString::new(at.as_os_str().as_encoded_bytes()).map_err(|e| e.to_string())?;
    // SAFETY: lchown reads the NUL-terminated path and changes nothing else;
    // lchown rather than chown so a link is never followed.
    if unsafe { libc::lchown(c.as_ptr(), uid, gid) } != 0 {
        return Err(format!("{}: {}", at.display(), std::io::Error::last_os_error()));
    }
    Ok(())
}

fn real_folder(at: &Path, mode: u32, owner: u32) -> Result<bool, String> {
    match std::fs::DirBuilder::new().mode(mode).create(at) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(t!("admin-path-error", path = at.display().to_string(), why = e.to_string())),
    }
    let m = std::fs::symlink_metadata(at).map_err(|e| t!("admin-path-error", path = at.display().to_string(), why = e.to_string()))?;
    Ok(m.is_dir() && !m.file_type().is_symlink() && m.uid() == owner)
}

fn private() -> Result<&'static Path, String> {
    let private = Path::new(PRIVATE);
    if !real_folder(private, 0o700, 0)? {
        return Err(t!("admin-share-private-changed", path = PRIVATE));
    }
    std::fs::set_permissions(private, std::fs::Permissions::from_mode(0o700)).map_err(|e| e.to_string())?;
    Ok(private)
}

fn lock_name(uid: u32, server: &str, share: &str) -> String {
    let plain = |s: &str| -> String {
        s.chars().take(MOST_IN_LOCK_NAME).map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c.to_ascii_lowercase() } else { '_' }).collect()
    };
    format!("share-{uid}-{}-{}.lock", plain(server), plain(share))
}

struct Credentials(PathBuf);

impl Credentials {
    fn write(login: &Login) -> Result<Credentials, String> {
        let path = private()?.join(format!("cifs-{}", std::process::id()));
        // Were one still there, making it new fails next, and that is said.
        let _ = std::fs::remove_file(&path);
        let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).custom_flags(libc::O_NOFOLLOW)
            .open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let kept = Credentials(path);
        f.write_all(login.credentials().as_bytes()).map_err(|e| e.to_string())?;
        Ok(kept)
    }
}

impl Drop for Credentials {
    fn drop(&mut self) {
        // in /run, which is emptied when the computer is switched off.
        let _ = std::fs::remove_file(&self.0);
    }
}

fn fresh_folder(mine: &Path, server: &str, share: &str) -> Result<PathBuf, String> {
    fresh_named(mine, smb::folder_name(server, share))
}

fn fresh_named(mine: &Path, base: String) -> Result<PathBuf, String> {
    let mut dir = std::fs::DirBuilder::new();
    dir.mode(0o700);
    for n in 1..100 {
        let name = if n == 1 { base.clone() } else { format!("{base} ({n})") };
        let at = mine.join(name);
        match dir.create(&at) {
            Ok(()) => return Ok(at),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(t!("admin-path-error", path = at.display().to_string(), why = e.to_string())),
        }
    }
    Err(t!("admin-share-too-many").into())
}

fn quiet(argv: &[String]) -> Result<(), String> {
    let out = Command::new(&argv[0]).args(&argv[1..]).env_clear().env("PATH", "/usr/sbin:/usr/bin:/sbin:/bin").env("LC_ALL", "C")
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).output()
        .map_err(|e| if e.kind() == std::io::ErrorKind::NotFound {
            let package = if argv[0] == "mount.nfs" { "nfs-common" } else { "cifs-utils" };
            t!("admin-tool-missing", tool = &argv[0], package = package)
        } else {
            t!("admin-tool-error", tool = &argv[0], why = e.to_string())
        })?;
    if out.status.success() {
        return Ok(());
    }
    let said = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Err(if said.trim().is_empty() { t!("admin-tool-failed", tool = &argv[0]) } else { said.trim().to_string() })
}

fn read_login() -> Result<Option<Login>, String> {
    let mut text = zeroize::Zeroizing::new(String::new());
    std::io::stdin().take(MAX_INPUT).read_to_string(&mut text).map_err(|_| t!("admin-login-unreadable"))?;
    Login::read(&text)
}

const MOUNTS: &str = "/proc/self/mounts";

fn mounts_in(list: &Path) -> Result<String, String> {
    std::fs::read_to_string(list).map_err(|e| t!("admin-mounts-unreadable", why = e.to_string()))
}

pub fn mount(args: &[String]) -> Outcome {
    let (server, share, given) = mount_args(args)?;
    let p = caller()?;
    let login = read_login()?;
    let reach = match given {
        Some(ip) => vec![ip.to_string()],
        None => addresses(&server)?,
    };
    let cards = this_computer();
    let inside = reach.iter().all(|a| on_own_network(a, &cards, source_for));
    let keys = agreed_keys(&reach, |a| network_of(a, &cards, source_for, read_list, saved_connection));
    if let Some(action) = asks(inside, &keys, &known(p.uid)) {
        allowed(&p, action)?;
        // Not kept, it is only asked for again next time.
        let _ = keep_known(p.uid, &keys);
    }
    let mine = user_folder(&p)?;
    let unsealed = std::cell::Cell::new(false);
    let at = once(&private()?.join(lock_name(p.uid, &server, &share)), || mounts_in(Path::new(MOUNTS)),
        |mounts| smb::mounted(mounts, &mine).into_iter()
            .find(|m| m.server.eq_ignore_ascii_case(&server) && m.share.eq_ignore_ascii_case(&share)).map(|m| m.at),
        || {
            let (at, dropped) = smb_mount(&p, &mine, (&server, &share), &reach, !inside, login.as_ref())?;
            unsealed.set(dropped);
            Ok(at)
        })?;
    if unsealed.get() {
        println!("{}", smb::UNENCRYPTED);
    }
    println!("{}", at.display());
    Ok(())
}

fn once(lock: &Path, mounts: impl FnOnce() -> Result<String, String>, found: impl FnOnce(&str) -> Option<PathBuf>,
        mount: impl FnOnce() -> Result<PathBuf, String>) -> Result<PathBuf, String> {
    let _held = Passing::take(lock)?;
    match found(&mounts()?) {
        Some(at) => Ok(at),
        None => mount(),
    }
}

struct Passing {
    path: PathBuf,
    _file: std::fs::File,
}

impl Passing {
    const TRIES: usize = 64;

    fn take(path: &Path) -> Result<Passing, String> {
        for _ in 1..Self::TRIES {
            let file = super::held(path).map_err(|e| e.to_string())?;
            let here = file.metadata().map_err(|e| e.to_string())?;
            if std::fs::symlink_metadata(path).is_ok_and(|now| now.ino() == here.ino() && now.dev() == here.dev()) {
                return Ok(Passing { path: path.to_path_buf(), _file: file });
            }
        }
        Ok(Passing { path: path.to_path_buf(), _file: super::held(path).map_err(|e| e.to_string())? })
    }
}

impl Drop for Passing {
    fn drop(&mut self) {
        // Taken away while still held, so whoever opens it next makes a new one; one that stays is taken again next time.
        let _ = std::fs::remove_file(&self.path);
    }
}

const UNRESOLVED: &str = "mount error: could not resolve address for";
const MOST_ADDRESSES: usize = 8;
const UNREACHED: [&str; 6] = ["mount error(101)", "mount error(110)", "mount error(111)", "mount error(112)", "mount error(113)",
                              "mount error(115)"];

fn addresses(server: &str) -> Result<Vec<String>, String> {
    use std::net::{SocketAddr, ToSocketAddrs};
    let unknown = || format!("{UNRESOLVED} {server}");
    let mut all: Vec<String> = Vec::new();
    for a in (server, 445).to_socket_addrs().map_err(|_| unknown())? {
        let text = match a {
            SocketAddr::V6(v6) if v6.scope_id() != 0 => format!("{}%{}", v6.ip(), v6.scope_id()),
            a => a.ip().to_string(),
        };
        if !all.contains(&text) && all.len() < MOST_ADDRESSES {
            all.push(text);
        }
    }
    if all.is_empty() { Err(unknown()) } else { Ok(all) }
}

fn on_own_network(address: &str, cards: &[(String, IpAddr)], from: impl Fn(IpAddr) -> Option<IpAddr>) -> bool {
    let Ok(ip) = address.split('%').next().unwrap_or_default().parse::<IpAddr>() else { return false };
    if cards.iter().any(|(_, own)| *own == ip) {
        return false;
    }
    smb::own_network(ip)
        || smb::tailnet(ip) && from(ip).is_some_and(|src| cards.iter().any(|(card, own)| *own == src && card == smb::TAILSCALE_CARD))
}

fn source_for(ip: IpAddr) -> Option<IpAddr> {
    let any: std::net::SocketAddr = if ip.is_ipv4() { ([0, 0, 0, 0], 0).into() } else { (std::net::Ipv6Addr::UNSPECIFIED, 0).into() };
    let socket = std::net::UdpSocket::bind(any).ok()?;
    socket.connect((ip, 445)).ok()?;
    socket.local_addr().ok().map(|a| a.ip())
}

fn this_computer() -> Vec<(String, IpAddr)> {
    let mut list: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: getifaddrs fills the pointer with a list it allocates, freed below.
    if unsafe { libc::getifaddrs(&mut list) } != 0 {
        return Vec::new();
    }
    let mut all = Vec::new();
    let mut at = list;
    while !at.is_null() {
        // SAFETY: each entry of the list getifaddrs made, read before it is freed; ifa_addr is read by its family and
        // ifa_name is a C string the list holds.
        unsafe {
            let a = (*at).ifa_addr;
            let card = || std::ffi::CStr::from_ptr((*at).ifa_name).to_string_lossy().into_owned();
            if !a.is_null() && i32::from((*a).sa_family) == libc::AF_INET {
                let v4 = &*(a as *const libc::sockaddr_in);
                all.push((card(), IpAddr::V4(std::net::Ipv4Addr::from(u32::from_be(v4.sin_addr.s_addr)))));
            } else if !a.is_null() && i32::from((*a).sa_family) == libc::AF_INET6 {
                let v6 = &*(a as *const libc::sockaddr_in6);
                all.push((card(), IpAddr::V6(std::net::Ipv6Addr::from(v6.sin6_addr.s6_addr))));
            }
            at = (*at).ifa_next;
        }
    }
    // SAFETY: the list getifaddrs made, freed once.
    unsafe { libc::freeifaddrs(list) };
    all
}

fn asking_argv(action: &str, pid: u32, start: u64, uid: u32) -> Vec<String> {
    [crate::common::system_programs::PKCHECK, "--action-id", action, "--process", &format!("{pid},{start},{uid}"), "--allow-user-interaction"]
        .map(String::from).to_vec()
}

const OUTSIDE_ACTION: &str = "org.trindle.admin.smb-outside";
const NEW_ACTION: &str = "org.trindle.admin.smb-new";
const KNOWN: &str = "/var/lib/trindle/shares-known";
const MOST_KNOWN: usize = 256;

fn asks(inside: bool, keys: &[Option<String>], known: &[String]) -> Option<&'static str> {
    if !inside {
        return Some(OUTSIDE_ACTION);
    }
    (!keys.iter().all(|k| k.as_ref().is_some_and(|k| known.contains(k)))).then_some(NEW_ACTION)
}

fn agreed_key(address: &str, network: &str) -> String {
    format!("{address} {network}")
}

fn agreed_keys(reach: &[String], network_of: impl Fn(&str) -> Option<String>) -> Vec<Option<String>> {
    reach.iter().map(|a| network_of(a).map(|n| agreed_key(a, &n))).collect()
}

fn valid_mac(s: &str) -> bool {
    let pairs: Vec<&str> = s.split(':').collect();
    pairs.len() == 6 && pairs.iter().all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)))
        && s != "00:00:00:00:00:00"
}

fn gateway_mac(route: &str, arp: &str, card: &str) -> Option<String> {
    let gateway = route.lines().skip(1).find_map(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        let flags = u32::from_str_radix(f.get(3)?, 16).ok()?;
        if f[0] != card || f[1] != "00000000" || flags & 2 == 0 {
            return None;
        }
        Some(std::net::Ipv4Addr::from(u32::from_str_radix(f[2], 16).ok()?.to_ne_bytes()).to_string())
    })?;
    arp.lines().skip(1).find_map(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        let complete = u32::from_str_radix(f.get(2)?.trim_start_matches("0x"), 16).ok()? & 2 != 0;
        (complete && f.first() == Some(&gateway.as_str()) && f.get(5) == Some(&card) && valid_mac(&f.get(3)?.to_lowercase()))
            .then(|| f[3].to_lowercase())
    })
}

fn valid_uuid(s: &str) -> bool {
    s.len() == 36 && s.bytes().enumerate().all(|(i, b)| if [8, 13, 18, 23].contains(&i) { b == b'-' } else { b.is_ascii_digit() || (b'a'..=b'f').contains(&b) })
}

fn valid_network(s: &str) -> bool {
    s.split_once(' ').is_some_and(|(mac, uuid)| valid_mac(mac) && valid_uuid(uuid))
}

fn connection_uuid(device: &str) -> Option<String> {
    let uuid = device.lines().find_map(|l| l.strip_prefix("connection-uuid="))?;
    valid_uuid(uuid).then(|| uuid.to_string())
}

fn network_of(address: &str, cards: &[(String, IpAddr)], from: impl Fn(IpAddr) -> Option<IpAddr>, read: impl Fn(&str) -> Option<String>,
              saved: impl Fn(&str) -> bool) -> Option<String> {
    let ip = address.split('%').next()?.parse::<IpAddr>().ok()?;
    let src = from(ip)?;
    let card = &cards.iter().find(|(_, own)| *own == src)?.0;
    if card.is_empty() || card.contains('/') {
        return None;
    }
    let mac = gateway_mac(&read("/proc/net/route")?, &read("/proc/net/arp")?, card)?;
    let index: u32 = read(&format!("/sys/class/net/{card}/ifindex"))?.trim().parse().ok()?;
    let uuid = connection_uuid(&read(&format!("/run/NetworkManager/devices/{index}"))?)?;
    saved(&uuid).then(|| format!("{mac} {uuid}"))
}

const SAVED_CONNECTIONS: &str = "/etc/NetworkManager/system-connections";
const MOST_SAVED: usize = 256;

const SIGNED_WIFI: [&str; 2] = ["wpa-eap", "wpa-eap-suite-b-192"];

fn keyfile_uuid(text: &str) -> Option<&str> {
    let (mut section, mut uuid, mut kind, mut key_mgmt) = ("", None, "", "");
    let (mut eap, mut authority, mut name) = (false, false, false);
    for l in text.lines().map(str::trim) {
        if l.starts_with('[') {
            section = l;
            continue;
        }
        let Some((key, value)) = l.split_once('=') else { continue };
        match (section, key) {
            ("[connection]", "uuid") => uuid = Some(value),
            ("[connection]", "type") => kind = value,
            ("[wifi-security]" | "[802-11-wireless-security]", "key-mgmt") => key_mgmt = value,
            ("[802-1x]", "eap") => eap = !value.trim_matches(';').is_empty(),
            ("[802-1x]", "ca-cert") => authority |= !value.is_empty(),
            ("[802-1x]", "system-ca-certs") => authority |= matches!(value, "true" | "1"),
            ("[802-1x]", "domain-match" | "domain-suffix-match") => name |= !value.trim_matches(';').is_empty(),
            _ => {}
        }
    }
    let checked = eap && authority && name;
    let bound = match kind {
        "wifi" | "802-11-wireless" => SIGNED_WIFI.contains(&key_mgmt) && checked,
        "ethernet" | "802-3-ethernet" => checked,
        _ => false,
    };
    uuid.filter(|_| bound)
}

fn saved_connection(uuid: &str) -> bool {
    let Ok(dir) = std::fs::read_dir(super::at(SAVED_CONNECTIONS)) else { return false };
    dir.flatten().take(MOST_SAVED).any(|e| {
        let path = e.path();
        let mine = std::fs::symlink_metadata(&path)
            .is_ok_and(|m| m.is_file() && m.uid() == 0 && m.mode() & 0o022 == 0 && path.extension().is_some_and(|x| x == "nmconnection"));
        mine && read_list(&path.to_string_lossy()).is_some_and(|t| keyfile_uuid(&t) == Some(uuid))
    })
}

fn read_list(f: &str) -> Option<String> {
    crate::common::files::read_within(Path::new(f), 1 << 16).ok()
}

fn known(uid: u32) -> Vec<String> {
    let file = super::at(Path::new(KNOWN).join(uid.to_string()));
    crate::common::files::read_within(&file, (MOST_KNOWN * 96) as u64)
        .map(|t| t.lines().filter(|l| l.split_once(' ').is_some_and(|(a, n)| smb::valid_address(a).is_some() && valid_network(n)))
            .take(MOST_KNOWN).map(String::from).collect())
        .unwrap_or_default()
}

fn keep_known(uid: u32, keys: &[Option<String>]) -> Outcome {
    let keys: Vec<&String> = keys.iter().flatten().collect();
    let mut all = known(uid);
    all.retain(|a| !keys.contains(&a));
    all.extend(keys.into_iter().cloned());
    let keep = &all[all.len().saturating_sub(MOST_KNOWN)..];
    let folder = super::at(KNOWN);
    if let Some(above) = folder.parent() {
        std::fs::create_dir_all(above).map_err(|e| t!("admin-path-error", path = above.display().to_string(), why = e.to_string()))?;
    }
    // SAFETY: geteuid only reads this process's own user number.
    if !real_folder(&folder, 0o700, unsafe { libc::geteuid() })? {
        return Err(t!("admin-share-private-changed", path = KNOWN));
    }
    crate::common::files::write_whole_private(&folder.join(uid.to_string()), (keep.join("\n") + "\n").as_bytes()).map_err(|e| e.to_string())
}

fn allowed(p: &Person, action: &str) -> Outcome {
    let refused = || if action == NEW_ACTION { t!("admin-share-new") } else { t!("admin-share-outside") }.to_string();
    // SAFETY: getppid only reads this process's own parent's number.
    let parent = unsafe { libc::getppid() } as u32;
    let stat = std::fs::read_to_string(format!("/proc/{parent}/stat")).map_err(|_| refused())?;
    let start = stat.rsplit(')').next().and_then(|rest| rest.split_whitespace().nth(19)).and_then(|s| s.parse::<u64>().ok()).ok_or_else(refused)?;
    let theirs = std::fs::metadata(format!("/proc/{parent}")).is_ok_and(|m| m.uid() == p.uid);
    if !theirs {
        return Err(refused());
    }
    let argv = asking_argv(action, parent, start, p.uid);
    let ok = Command::new(&argv[0]).args(&argv[1..]).env_clear().env("LC_ALL", "C").stdin(Stdio::null()).stdout(Stdio::null())
        .stderr(Stdio::null()).status().is_ok_and(|s| s.success());
    if ok { Ok(()) } else { Err(refused()) }
}

fn sealed_first(login: bool, mut mount: impl FnMut(bool) -> Result<(), String>) -> Result<bool, String> {
    match mount(login) {
        Err(e) if login && e.contains(smb::NO_SEAL) => mount(false).map(|()| true),
        other => other.map(|()| false),
    }
}

fn smb_mount(p: &Person, mine: &Path, (server, share): (&str, &str), reach: &[String], dfs: bool, login: Option<&Login>) -> Result<(PathBuf, bool), String> {
    let at = fresh_folder(mine, server, share)?;
    let outcome = {
        let creds = match login {
            Some(l) => Some(Credentials::write(l)?),
            None => None,
        };
        let mut tried: Result<bool, String> = Err(format!("{UNRESOLVED} {server}"));
        for ip in reach {
            let file = creds.as_ref().map(|c| c.0.as_path());
            tried = sealed_first(file.is_some(), |seal| quiet(&smb::mount_argv(server, share, &at, &smb::options(p.uid, p.gid, Some(ip), file, dfs, seal))));
            if !tried.as_ref().is_err_and(|e| UNREACHED.iter().any(|u| e.contains(u))) {
                break;
            }
        }
        tried
    };
    let dropped = match outcome {
        Ok(dropped) => dropped,
        Err(e) => {
            // An empty folder of root's, which shows as no place anywhere.
            let _ = std::fs::remove_dir(&at);
            return Err(e);
        }
    };
    // is open as asked whether or not this one could be set.
    let _ = quiet(&["systemctl".into(), "start".into(), smb::tidy_unit(p.uid)]);
    Ok((at, dropped))
}

pub fn nfs_mount(args: &[String]) -> Outcome {
    let (server, export) = nfs_args(args)?;
    let p = caller()?;
    let mine = user_folder(&p)?;
    let at = once(&private()?.join(lock_name(p.uid, &server, &export)), || mounts_in(Path::new(MOUNTS)),
        |mounts| smb::mounted(mounts, &mine).into_iter().find(|m| m.is_nfs() && m.server.eq_ignore_ascii_case(&server) && m.share == export).map(|m| m.at),
        || {
            let at = fresh_named(&mine, smb::nfs_folder_name(&server, &export))?;
            if let Err(e) = quiet(&smb::nfs_mount_argv(&server, &export, &at)) {
                // An empty folder of root's, which shows as no place anywhere.
                let _ = std::fs::remove_dir(&at);
                return Err(e);
            }
            // As for a Windows share: closed by itself when the person logs out.
            let _ = quiet(&["systemctl".into(), "start".into(), smb::tidy_unit(p.uid)]);
            Ok(at)
        })?;
    println!("{}", at.display());
    Ok(())
}

pub fn unmount(args: &[String]) -> Outcome {
    let p = caller()?;
    let mounts = mounts_in(Path::new(MOUNTS))?;
    let at = unmount_target(args, &p.name, &mounts)?;
    let (tx, rx) = std::sync::mpsc::channel();
    let target = at.clone();
    std::thread::spawn(move || {
        // Nobody listening any more means the wait ended, and the answer is not wanted.
        let _ = tx.send(quiet(&["umount".into(), "-i".into(), target.to_string_lossy().into_owned()]));
    });
    match rx.recv_timeout(std::time::Duration::from_secs(8)) {
        Ok(r) => r.map_err(|e| {
            if e.contains("busy") { t!("admin-share-busy").to_string() } else { e }
        })?,
        Err(_) => detach_all(vec![at.clone()], STOP_LIMIT, detach).map_err(|_| t!("admin-share-not-answering").to_string())?,
    }
    // The share is closed, as asked; its empty folder shows nowhere.
    let _ = std::fs::remove_dir(&at);
    Ok(())
}

pub fn unmount_all(args: &[String]) -> Outcome {
    let p = match (std::env::var("PKEXEC_UID").is_ok(), args) {
        (true, []) => caller()?,
        (false, [uid]) => person_by_uid(uid.parse().map_err(|_| t!("admin-user-id-invalid"))?)?,
        _ => return Err("usage: trindle-admin smb-unmount-all".into()),
    };
    let mine = smb::user_folder(&p.name);
    let mounts = mounts_in(Path::new(MOUNTS))?;
    let at: Vec<PathBuf> = smb::mounted(&mounts, &mine).into_iter().map(|m| m.at).collect();
    detach_all(at, STOP_LIMIT, detach)
}

pub const STOP_LIMIT: std::time::Duration = std::time::Duration::from_secs(6);

fn detach(at: &Path) -> std::io::Result<()> {
    let c = CString::new(at.as_os_str().as_encoded_bytes()).map_err(|_| std::io::ErrorKind::InvalidInput)?;
    // SAFETY: umount2 only reads the NUL-ended path, which lives for the call.
    if unsafe { libc::umount2(c.as_ptr(), libc::MNT_DETACH | libc::UMOUNT_NOFOLLOW) } == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error())
    }
}

fn detach_all(at: Vec<PathBuf>, limit: std::time::Duration, close: fn(&Path) -> std::io::Result<()>) -> Outcome {
    let (tx, rx) = std::sync::mpsc::channel();
    let n = at.len();
    for path in at {
        let tx = tx.clone();
        std::thread::spawn(move || {
            let r = close(&path).map(|()| {
                // The empty folder of a share that has closed, as in `unmount`.
                let _ = std::fs::remove_dir(&path);
            });
            // Nobody listening any more means the wait ended, and the answer is not wanted.
            let _ = tx.send((path, r));
        });
    }
    drop(tx);
    let end = std::time::Instant::now() + limit;
    let mut last = Ok(());
    let mut done = 0;
    while done < n {
        let Some(wait) = end.checked_duration_since(std::time::Instant::now()) else { break };
        match rx.recv_timeout(wait) {
            Ok((path, r)) => {
                done += 1;
                if let Err(e) = r {
                    last = Err(t!("admin-share-not-closed", path = path.display().to_string(), error = e.to_string()).to_string());
                }
            }
            Err(_) => break,
        }
    }
    if done < n {
        last = Err(t!("admin-shares-left", n = n - done).to_string());
    }
    last
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strings(a: &[&str]) -> Vec<String> {
        a.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn only_a_share_is_mounted() {
        let (server, share, ip) = mount_args(&strings(&["NAS", "My Photos"])).unwrap();
        assert_eq!((server.as_str(), share.as_str(), ip), ("NAS", "My Photos", None));
        let (_, _, ip) = mount_args(&strings(&["NAS", "Photos", "192.168.1.20"])).unwrap();
        assert_eq!(ip, Some("192.168.1.20".parse().unwrap()));
        for bad in [&["NAS"][..], &["NAS", "a", "1.2.3.4", "x"], &["-o", "x"], &["NAS", "../../etc"], &["NAS", "a/b"],
                    &["//NAS", "x"], &["NAS", "x", "nas"], &["NAS", "x", "fe80::1"], &["NAS,ip=1.2.3.4", "x"], &["NAS", "a\nb"], &["NAS", "x,uid=0"]] {
            assert!(mount_args(&strings(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn only_the_persons_own_share_is_unmounted() {
        let mounts = "//NAS/Photos /run/media/jo/Photos\\040on\\040NAS cifs rw 0 0\n\
                      /dev/sdb1 /run/media/jo/STICK vfat rw 0 0\n\
                      //NAS/Work /run/media/ann/Work\\040on\\040NAS cifs rw 0 0\n\
                      /dev/sda1 / ext4 rw 0 0\n";
        let ok = unmount_target(&strings(&["/run/media/jo/Photos on NAS"]), "jo", mounts).unwrap();
        assert_eq!(ok, Path::new("/run/media/jo/Photos on NAS"));
        for bad in ["/run/media/jo/STICK", "/run/media/ann/Work on NAS", "/", "/run/media/jo", "/run/media/jo/../ann/Work on NAS",
                    "/run/media/jo/Nothing on NAS", "run/media/jo/Photos on NAS", "/run/media/jo//Photos on NAS"] {
            assert!(unmount_target(&strings(&[bad]), "jo", mounts).is_err(), "{bad}");
        }
        assert!(unmount_target(&strings(&[]), "jo", mounts).is_err());
        assert!(unmount_target(&strings(&["/run/media/jo/Photos on NAS", "x"]), "jo", mounts).is_err());
    }

    #[test]
    fn a_folder_of_its_own_is_found() {
        let dir = std::env::temp_dir().join(format!("trindle-admin-shares-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let one = fresh_folder(&dir, "NAS", "Photos").unwrap();
        let two = fresh_folder(&dir, "NAS", "Photos").unwrap();
        assert_eq!(one, dir.join("Photos on NAS"));
        assert_eq!(two, dir.join("Photos on NAS (2)"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_share_is_looked_for_and_mounted_under_one_lock() {
        use std::os::fd::AsRawFd;
        let dir = std::env::temp_dir().join(format!("trindle-admin-shares-lock-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let lock = dir.join("shares.lock");
        let taken = || {
            let f = std::fs::File::open(&lock).unwrap();
            // SAFETY: flock on a file this test has just opened and owns.
            (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) }) != 0
        };
        let mounted = std::cell::RefCell::new(String::new());
        let times = std::cell::Cell::new(0);
        let ask = || once(&lock, || { assert!(taken(), "what is mounted was read without the lock"); Ok(mounted.borrow().clone()) },
            |m| m.lines().next().map(PathBuf::from),
            || {
                assert!(taken(), "the share was mounted without the lock");
                times.set(times.get() + 1);
                let at = if times.get() == 1 { "/x/Media on nas".to_string() } else { format!("/x/Media on nas ({})", times.get()) };
                *mounted.borrow_mut() = at.clone();
                Ok(at.into())
            });
        assert_eq!(ask(), Ok(PathBuf::from("/x/Media on nas")));
        assert!(!lock.exists(), "the lock's file was left behind");
        for _ in 0..11 {
            assert_eq!(ask(), Ok(PathBuf::from("/x/Media on nas")), "a later asking did not find the first's folder");
        }
        assert_eq!(times.get(), 1, "the share was mounted more than once");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_share_without_a_password_is_one_on_the_persons_own_network() {
        let ip = |a: &str| a.parse::<IpAddr>().unwrap();
        let own = [("wlan0".to_string(), ip("192.168.1.5")), ("tailscale0".to_string(), ip("100.100.1.1"))];
        let wifi = |_| Some(ip("192.168.1.5"));
        let tailscale = |_| Some(ip("100.100.1.1"));
        assert!(on_own_network("192.168.1.20", &own, wifi) && on_own_network("fe80::1%3", &own, wifi));
        for outside in ["8.8.8.8", "192.168.1.5", "127.0.0.1", "::1", "2001:db8::1", "not an address", "100.100.1.1"] {
            assert!(!on_own_network(outside, &own, tailscale), "{outside}");
        }
        assert!(on_own_network("100.101.102.103", &own, tailscale));
        assert!(!on_own_network("100.101.102.103", &own, wifi));
        assert!(!on_own_network("100.101.102.103", &own, |_| None));
        assert!(!on_own_network("100.101.102.103", &[("eth0".to_string(), ip("100.100.1.1"))], tailscale));
        assert_eq!(addresses("192.168.1.20").unwrap(), ["192.168.1.20"], "an address is the one tried");
        assert!(addresses("no-such-name.invalid").unwrap_err().contains("could not resolve address"), "Folders reads this");
        assert_eq!(asking_argv(OUTSIDE_ACTION, 4242, 99, 1000), ["/usr/bin/pkcheck", "--action-id", "org.trindle.admin.smb-outside", "--process",
                   "4242,99,1000", "--allow-user-interaction"]);
    }

    #[test]
    fn a_share_with_a_login_is_encrypted_where_the_server_can() {
        for (login, refusal, want, dropped) in [(true, None, vec![true], false), (true, Some("mount error(95): Operation not supported"), vec![true, false], true),
                                       (true, Some("mount error(13): Permission denied"), vec![true], false), (false, None, vec![false], false)] {
            let mut tried = Vec::new();
            let got = sealed_first(login, |seal| {
                tried.push(seal);
                match refusal { Some(r) if seal => Err(r.to_string()), _ => Ok(()) }
            });
            assert_eq!(tried, want, "{login} {refusal:?}");
            assert_eq!(got.is_ok(), refusal.is_none_or(|r| r.contains(smb::NO_SEAL)), "{login} {refusal:?}");
            if let Ok(d) = got {
                assert_eq!(d, dropped, "{login} {refusal:?}");
            }
        }
    }

    #[test]
    fn a_network_is_named_by_the_gateway_of_the_card_it_is_reached_over() {
        let route = "Iface\tDestination\tGateway\tFlags\tRefCnt\tUse\tMetric\tMask\tMTU\tWindow\tIRTT\n\
                     wlan0\t00000000\t0101A8C0\t0003\t0\t0\t600\t00000000\t0\t0\t0\n\
                     wlan0\t0001A8C0\t00000000\t0001\t0\t0\t600\t00FFFFFF\t0\t0\t0\n";
        let arp = "IP address       HW type     Flags       HW address            Mask     Device\n\
                   192.168.1.1      0x1         0x2         AA:BB:CC:DD:EE:01     *        wlan0\n\
                   192.168.1.1      0x1         0x2         AA:BB:CC:DD:EE:09     *        eth0\n";
        assert_eq!(gateway_mac(route, arp, "wlan0").as_deref(), Some("aa:bb:cc:dd:ee:01"));
        assert_eq!(gateway_mac(route, arp, "eth0"), None, "no default route over that card");
        assert_eq!(gateway_mac(route, &arp.replace("0x2         AA", "0x0         AA"), "wlan0"), None, "an incomplete entry");
        assert_eq!(gateway_mac(route, &arp.replace("AA:BB:CC:DD:EE:01", "00:00:00:00:00:00"), "wlan0"), None);
        assert_eq!(gateway_mac(route, "IP address HW type Flags HW address Mask Device\n", "wlan0"), None, "a gateway not seen yet");
        let ip = |a: &str| a.parse::<IpAddr>().unwrap();
        let cards = [("wlan0".to_string(), ip("192.168.1.5"))];
        let (route, arp) = (route.to_string(), arp.to_string());
        let files = |nm: &'static str| {
            let (route, arp) = (route.clone(), arp.clone());
            move |f: &str| match f {
                "/proc/net/route" => Some(route.clone()),
                "/proc/net/arp" => Some(arp.clone()),
                "/sys/class/net/wlan0/ifindex" => Some("2\n".to_string()),
                "/run/NetworkManager/devices/2" => Some(nm.to_string()),
                _ => None,
            }
        };
        let nm = "[device]\nmanaged=true\nconnection-uuid=8e4d3ace-a982-4c7b-8e42-a94374fec5d8\n";
        let from = |_: IpAddr| Some(ip("192.168.1.5"));
        let saved = |_: &str| true;
        assert_eq!(network_of("192.168.1.20", &cards, from, files(nm), |u| u != "8e4d3ace-a982-4c7b-8e42-a94374fec5d8"), None, "a connection NetworkManager made by itself names no network");
        assert_eq!(network_of("192.168.1.20", &cards, from, files(nm), saved).as_deref(), Some("aa:bb:cc:dd:ee:01 8e4d3ace-a982-4c7b-8e42-a94374fec5d8"));
        assert_eq!(network_of("192.168.1.20", &cards, from, files("[device]\nmanaged=true\n"), saved), None, "no connection number, so no network");
        assert_eq!(network_of("192.168.1.20", &cards, from, files("connection-uuid=../../etc\n"), saved), None, "not a connection number");
        assert_eq!(network_of("192.168.1.20", &cards, from, |f: &str| if f.starts_with("/run/") { None } else { files(nm)(f) }, saved), None, "no NetworkManager");
        assert!(valid_uuid("8e4d3ace-a982-4c7b-8e42-a94374fec5d8") && !valid_uuid("8E4D3ACE-a982-4c7b-8e42-a94374fec5d8") && !valid_uuid("8e4d3ace-a982-4c7b-8e42"));
        assert_eq!(network_of("192.168.1.20", &cards, |_| None, files(nm), saved), None);
        assert_eq!(network_of("nonsense", &cards, from, files(nm), saved), None);
        assert!(valid_mac("aa:bb:cc:dd:ee:01") && !valid_mac("AA:BB:CC:DD:EE:01") && !valid_mac("aa:bb:cc:dd:ee") && !valid_mac("zz:bb:cc:dd:ee:01"));
    }

    #[test]
    fn only_a_saved_connection_bound_to_one_network_names_it() {
        const U: &str = "8e4d3ace-a982-4c7b-8e42-a94374fec5d8";
        let file = |kind: &str, rest: &str| format!("[connection]\nid=Home\nuuid={U}\ntype={kind}\n{rest}[ipv4]\nmethod=auto\n");
        for (kind, rest) in [("wifi", "[wifi-security]\nkey-mgmt=wpa-eap\n[802-1x]\nca-cert=/etc/ssl/certs/home-ca.pem\ndomain-suffix-match=radius.example.com\neap=peap;\n"),
                             ("802-11-wireless", "[802-11-wireless-security]\nkey-mgmt=wpa-eap-suite-b-192\n[802-1x]\neap=tls;\nsystem-ca-certs=true\ndomain-match=radius.example.com\n"),
                             ("ethernet", "[802-1x]\neap=tls;\nca-cert=file:///etc/ssl/certs/home-ca.pem\ndomain-suffix-match=example.com\n"),
                             ("802-3-ethernet", "[802-1x]\neap=peap;\nsystem-ca-certs=1\ndomain-suffix-match=example.com\n")] {
            assert_eq!(keyfile_uuid(&file(kind, rest)), Some(U), "{kind} {rest}");
        }
        for (kind, rest, why) in [("ethernet", "", "a wired one plugs into any socket"),
                                  ("ethernet", "[ethernet]\nmac-address=AA:BB:CC:DD:EE:02\n", "this computer's own card is no network"),
                                  ("wifi", "[wifi]\nssid=Cafe\n", "open Wi-Fi's name can be copied"),
                                  ("wifi", "[wifi]\nssid=Cafe\nbssid=AA:BB:CC:DD:EE:01\n", "so can its hardware address"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=owe\n", "enhanced open has no password"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=none\nwep-key0=abcde\n", "WEP is open to anyone nearby"),
                                  ("ethernet", "[802-1x]\n", "802.1X with no sign-in method"),
                                  ("ethernet", "[wifi-security]\nkey-mgmt=wpa-psk\n", "a wired one is not made Wi-Fi by a section"),
                                  ("vpn", "[vpn]\nservice-type=org.freedesktop.NetworkManager.openvpn\n", "not a network a gateway is on"),
                                  ("", "[wifi-security]\nkey-mgmt=wpa-psk\n", "no kind")] {
            assert_eq!(keyfile_uuid(&file(kind, rest)), None, "{why}");
        }
        let proof = "[802-1x]\neap=tls;\nca-cert=/etc/ssl/certs/home-ca.pem\ndomain-suffix-match=example.com\n";
        let secured = format!("[wifi-security]\nkey-mgmt=wpa-eap\n{proof}");
        assert_eq!(keyfile_uuid(&format!("[wifi]\nuuid={U}\n[connection]\nid=x\ntype=wifi\n{secured}")), None, "only the connection section names it");
        assert_eq!(keyfile_uuid(&format!("[connection]\ntype=wifi\n{secured}")), None, "no number");
        assert_eq!(keyfile_uuid(&format!("[connection]\nuuid={U}\ntype=wifi\n[wifi-security]\n[connection]\nkey-mgmt=wpa-eap\n{proof}")), None, "a key outside its section");
    }

    #[test]
    fn a_shared_password_or_an_unchecked_server_names_no_network() {
        const U: &str = "8e4d3ace-a982-4c7b-8e42-a94374fec5d8";
        let file = |kind: &str, rest: &str| format!("[connection]\nid=Home\nuuid={U}\ntype={kind}\n{rest}[ipv4]\nmethod=auto\n");
        for (kind, rest, why) in [("wifi", "[wifi]\nssid=Home\n[wifi-security]\nkey-mgmt=wpa-psk\npsk=hotel-guest\n", "a password can be shared"),
                                  ("802-11-wireless", "[802-11-wireless-security]\nkey-mgmt=sae\n", "so can a WPA3 one"),
                                  ("wifi", "[wifi]\nbssid=AA:BB:CC:DD:EE:01\n[wifi-security]\nkey-mgmt=wpa-psk\n", "a base station's address is in every beacon"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=wpa-eap\n[802-1x]\neap=peap;\n", "no certificate authority"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=wpa-eap\n[802-1x]\neap=peap;\nca-cert=/etc/ssl/certs/home-ca.pem\n", "no server name"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=wpa-eap\n[802-1x]\neap=peap;\nsystem-ca-certs=true\n", "any public certificate"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=wpa-eap\n[802-1x]\neap=peap;\nsystem-ca-certs=false\ndomain-suffix-match=example.com\n", "system certificates off"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=wpa-eap\n[802-1x]\neap=peap;\nca-cert=\ndomain-match=example.com\n", "an empty certificate"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=wpa-eap\n[802-1x]\neap=peap;\nphase2-ca-cert=/etc/ssl/certs/home-ca.pem\ndomain-suffix-match=example.com\n", "an inner certificate checks no server"),
                                  ("wifi", "[wifi-security]\nkey-mgmt=wpa-psk\n[802-1x]\neap=peap;\nca-cert=/etc/ssl/certs/home-ca.pem\ndomain-suffix-match=example.com\n", "a password network with a stray sign-in section"),
                                  ("ethernet", "[802-1x]\neap=peap;\nca-cert=/etc/ssl/certs/home-ca.pem\n", "a wired one with no server name"),
                                  ("ethernet", "[ethernet]\nca-cert=/etc/ssl/certs/home-ca.pem\ndomain-suffix-match=example.com\n[802-1x]\neap=tls;\n", "a key outside its section")] {
            assert_eq!(keyfile_uuid(&file(kind, rest)), None, "{why}");
        }
    }

    #[test]
    fn a_share_at_an_address_not_agreed_before_asks_the_administrator() {
        use super::super::stand_in::StandIn;
        let s = StandIn::all_well("shares-known");
        const HOME: &str = "aa:bb:cc:dd:ee:01 8e4d3ace-a982-4c7b-8e42-a94374fec5d8";
        const CAFE: &str = "aa:bb:cc:dd:ee:02 8e4d3ace-a982-4c7b-8e42-a94374fec5d8";
        const COPIED: &str = "aa:bb:cc:dd:ee:01 11111111-2222-3333-4444-555555555555";
        let keys = |a: &[&str], net: &str| a.iter().map(|x| Some(agreed_key(x, net))).collect::<Vec<_>>();
        assert_eq!(asks(true, &keys(&["192.168.1.20"], HOME), &known(1000)), Some(NEW_ACTION), "a computer never agreed to went unasked");
        assert_eq!(asks(false, &keys(&["8.8.8.8"], HOME), &[agreed_key("8.8.8.8", HOME)]), Some(OUTSIDE_ACTION), "outside always asks");
        keep_known(1000, &keys(&["192.168.1.20", "fd12::5"], HOME)).unwrap();
        assert_eq!(asks(true, &keys(&["192.168.1.20"], HOME), &known(1000)), None);
        assert_eq!(asks(true, &keys(&["192.168.1.20"], CAFE), &known(1000)), Some(NEW_ACTION), "the same address on another network");
        assert_eq!(asks(true, &keys(&["192.168.1.20"], COPIED), &known(1000)), Some(NEW_ACTION), "the same gateway address on a new connection");
        assert_eq!(asks(true, &[None], &known(1000)), Some(NEW_ACTION), "an address whose network is not known");
        assert_eq!(asks(true, &keys(&["192.168.1.20", "192.168.1.21"], HOME), &known(1000)), Some(NEW_ACTION), "one new address among them");
        assert_eq!(asks(true, &keys(&["192.168.1.20"], HOME), &known(1001)), Some(NEW_ACTION), "agreed for another person");
        keep_known(1000, &[None]).unwrap();
        assert_eq!(known(1000).len(), 2, "an address with no network is not kept");
        let file = s.path(&format!("{KNOWN}/1000"));
        assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        assert_eq!(std::fs::metadata(file.parent().unwrap()).unwrap().permissions().mode() & 0o777, 0o700);
        let many: Vec<String> = (0..MOST_KNOWN + 3).map(|n| agreed_key(&format!("10.0.{}.{}", n / 256, n % 256), HOME)).collect();
        keep_known(1000, &many.iter().cloned().map(Some).collect::<Vec<_>>()).unwrap();
        let kept = known(1000);
        assert_eq!(kept.len(), MOST_KNOWN);
        assert_eq!((kept.first(), kept.last()), (Some(&many[3]), many.last()));
        s.write(&format!("{KNOWN}/1002"), format!("192.168.1.20\n192.168.1.21 {HOME}\nnot an address {HOME}\n../etc {HOME}\n192.168.1.22 nonsense\n192.168.1.23 aa:bb:cc:dd:ee:01\n").as_bytes());
        assert_eq!(known(1002), [format!("192.168.1.21 {HOME}")], "an older line with no network is not agreed to");
        let policy = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/system/polkit/org.trindle.admin.policy")).unwrap();
        for id in [OUTSIDE_ACTION, NEW_ACTION] {
            let action = policy.split(&format!("<action id=\"{id}\">")).nth(1).and_then(|a| a.split("</action>").next()).unwrap_or_default();
            assert!(action.contains("<allow_active>auth_admin</allow_active>") && action.contains("<allow_any>no</allow_any>"), "{id}: {action}");
        }
    }

    #[test]
    fn a_share_lock_waited_for_is_taken_after_the_first_and_leaves_nothing() {
        let dir = std::env::temp_dir().join(format!("trindle-admin-shares-pass-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let lock = dir.join("share.lock");
        let first = Passing::take(&lock).unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        let path = lock.clone();
        let waiter = std::thread::spawn(move || {
            let second = Passing::take(&path);
            tx.send(()).unwrap();
            second.is_ok()
        });
        assert!(rx.try_recv().is_err(), "taken while held");
        drop(first);
        assert!(waiter.join().unwrap(), "the one waiting never got the lock");
        assert!(!lock.exists(), "the lock's file was left behind");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn each_share_has_a_lock_of_its_own() {
        assert_eq!(lock_name(1000, "NAS", "Media"), lock_name(1000, "nas", "media"), "the same share, spelt another way");
        assert_ne!(lock_name(1000, "nas", "Media"), lock_name(1000, "nas", "Photos"));
        assert_ne!(lock_name(1000, "nas", "Media"), lock_name(1000, "other", "Media"));
        assert_ne!(lock_name(1000, "nas", "Media"), lock_name(1001, "nas", "Media"));
        for name in [lock_name(1000, "nas", "../../x"), lock_name(1000, &"x".repeat(400), &"y/".repeat(400)), lock_name(0, "", "/exports/photos")] {
            assert!(name.len() < 255 && !name.contains('/') && name.starts_with("share-"), "{name}");
        }
    }

    #[test]
    fn a_folder_made_by_another_caller_is_taken_and_a_link_is_refused() {
        let dir = std::env::temp_dir().join(format!("trindle-admin-shares-real-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let me = std::fs::metadata(&dir).unwrap().uid();
        let at = dir.join("made");
        assert_eq!(real_folder(&at, 0o700, me), Ok(true), "a missing folder is made");
        assert_eq!(real_folder(&at, 0o700, me), Ok(true), "one already made by another caller is taken");
        let callers: Vec<_> = (0..8).map(|i| { let at = dir.join("both"); std::thread::spawn(move || (i, real_folder(&at, 0o700, me))) }).collect();
        for c in callers {
            let (i, got) = c.join().unwrap();
            assert_eq!(got, Ok(true), "caller {i} of eight at once");
        }
        assert_eq!(real_folder(&at, 0o700, me + 1), Ok(false), "someone else's folder");
        std::os::unix::fs::symlink(&at, dir.join("link")).unwrap();
        assert_eq!(real_folder(&dir.join("link"), 0o700, me), Ok(false), "a link to a folder");
        std::fs::write(dir.join("file"), "").unwrap();
        assert_eq!(real_folder(&dir.join("file"), 0o700, me), Ok(false), "a file");
        assert!(real_folder(&dir.join("no/such/place"), 0o700, me).is_err(), "a place that cannot be made");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_list_of_mounts_that_cannot_be_read_is_not_taken_for_empty() {
        let said = mounts_in(Path::new("/no/such/folder/mounts")).unwrap_err();
        assert!(said.starts_with("Trindle couldn't read what is mounted"), "{said}");
        assert!(mounts_in(Path::new(MOUNTS)).is_ok());
    }

    #[test]
    fn only_an_export_is_nfs_mounted() {
        let (server, export) = nfs_args(&strings(&["nas", "/srv/media"])).unwrap();
        assert_eq!((server.as_str(), export.as_str()), ("nas", "/srv/media"));
        for bad in [&["nas"][..], &["nas", "/a", "x"], &["-o", "/a"], &["nas", "a"], &["nas", "/a,vers=3"], &["nas", "/a/../b"], &["nas:/x", "/a"],
                    &["nas,x", "/a"], &["fe80::1", "/a"], &["nas", "/a b\nc"], &["nas", "/a:/b"], &["", "/a"], &["nas", ""]] {
            assert!(nfs_args(&strings(bad)).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn an_nfs_mount_is_closed_like_a_share_and_only_the_persons_own() {
        let mounts = "nas:/srv/media /run/media/jo/media\\040on\\040nas nfs4 rw 0 0\n\
                      nas:/srv/work /run/media/ann/work\\040on\\040nas nfs4 rw 0 0\n";
        let ok = unmount_target(&strings(&["/run/media/jo/media on nas"]), "jo", mounts).unwrap();
        assert_eq!(ok, Path::new("/run/media/jo/media on nas"));
        assert!(unmount_target(&strings(&["/run/media/ann/work on nas"]), "jo", mounts).is_err());
        assert!(unmount_target(&strings(&["/run/media/jo/work on nas"]), "jo", mounts).is_err());
    }

    #[test]
    fn a_share_without_an_address_cannot_end_in_one() {
        assert!(mount_args(&strings(&["nas", "Photos 10.0.0.5"])).is_err());
        assert!(mount_args(&strings(&["nas", "Photos 2001:db8::1"])).is_err());
        assert!(mount_args(&strings(&["nas", "Photos 10.0.0.5", "10.0.0.5"])).is_ok());
        assert!(mount_args(&strings(&["nas", "My Photos"])).is_ok());
    }

    #[test]
    fn nfs_is_never_let_through_without_a_password() {
        let rules = include_str!("../../system/polkit/60-trindle.rules");
        assert!(rules.contains("smb-mount "));
        assert!(!rules.contains("nfs-mount"));
    }

    #[test]
    fn an_nfs_folder_is_found_with_a_number_when_taken() {
        let dir = std::env::temp_dir().join(format!("trindle-admin-nfs-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let one = fresh_named(&dir, smb::nfs_folder_name("nas", "/srv/media")).unwrap();
        let two = fresh_named(&dir, smb::nfs_folder_name("nas", "/srv/media")).unwrap();
        assert_eq!((one, two), (dir.join("media on nas"), dir.join("media on nas (2)")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn closing_never_waits_on_a_share_that_does_not_answer() {
        static STOPPED: std::sync::OnceLock<crate::common::test_clock::Gate> = std::sync::OnceLock::new();
        fn stuck(_: &Path) -> std::io::Result<()> {
            STOPPED.get_or_init(Default::default).wait();
            Ok(())
        }
        fn fine(_: &Path) -> std::io::Result<()> { Ok(()) }
        let r = crate::common::test_clock::prompt(30_000, || detach_all(vec!["/nonexistent/a".into(), "/nonexistent/b".into()], std::time::Duration::from_millis(300), stuck))
            .expect("closing waited on a share that did not answer");
        assert!(r.unwrap_err().contains("2 shared folders didn't respond"));
        assert!(detach_all(vec!["/nonexistent/a".into()], std::time::Duration::from_secs(5), fine).is_ok());
        assert!(detach_all(vec![], std::time::Duration::from_millis(10), stuck).is_ok());
        assert!(STOP_LIMIT < std::time::Duration::from_secs(10));
    }

    #[test]
    fn a_share_that_will_not_close_keeps_its_folder() {
        fn refuses(_: &Path) -> std::io::Result<()> { Err(std::io::ErrorKind::TimedOut.into()) }
        let dir = std::env::temp_dir().join(format!("439-keep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("file"), "x").unwrap();
        let r = detach_all(vec![dir.clone()], std::time::Duration::from_secs(2), refuses);
        assert!(r.is_err());
        assert!(dir.join("file").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_shares_unit_is_given_a_short_stop() {
        let unit = include_str!("../../system/systemd/trindle-shares@.service");
        assert!(unit.contains("TimeoutStopSec=10"));
    }
}
