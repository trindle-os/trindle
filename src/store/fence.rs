//! The fence for AI programs.

use crate::toolkit::t;
use std::ffi::OsString;
use std::os::fd::{AsRawFd, OwnedFd, RawFd};
use std::path::{Path, PathBuf};

use zeroize::Zeroizing;

use super::boxed::opened::{bind_words, held};
use super::fence_guard::StandIns;

use crate::common::files::{data_home, home};
use crate::common::system_programs::BWRAP;

pub const DEFAULT_PROGRAMS: &[&str] = &["claude", "codex", "cursor-agent", "gemini", "aider", "opencode", "goose", "amp"];

pub const INSIDE: &str = "trindle-fence-inside";
pub const STAND_INS: &[&str] = &["ssh", "sudo", "pkexec", "doas", "su", SHARE_ASK];
pub const SHARE_ASK: &str = "trindle-share";
pub const TRINDLE_AT: &str = "/tmp/.trindle";
pub const BROKER_ENV: &str = "TRINDLE_FENCE_BROKER";
pub const PROXY_ENV: &str = "TRINDLE_FENCE_PROXY";

const ALWAYS_PRIVATE: &[&str] = &["snap", "Mail", "mail", "Thunderbird", "Passwords", "Keys"];

const HIDDEN_DIRS: &[&str] = &["/media", "/mnt", "/var/mail", "/var/spool/mail", "/var/lib/docker"];
const RUN_KEPT: &[&str] = &["/run/systemd/resolve/stub-resolv.conf", "/run/systemd/resolve/resolv.conf", "/run/NetworkManager/resolv.conf",
                            "/run/resolvconf/resolv.conf"];

pub fn root() -> PathBuf {
    data_home().join("trindle/ai")
}

pub fn private_home(root: &Path) -> PathBuf {
    root.join("home")
}

pub fn wrappers(root: &Path) -> PathBuf {
    root.join("bin")
}

fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path).unwrap_or_default().lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect()
}

fn not_saved(e: std::io::Error) -> &'static str {
    crate::common::damaged::said(&e).map_or_else(|| t!("store-fence-not-saved"), |said| Box::leak(said.into_boxed_str()))
}

fn write(path: &Path, lines: &[String]) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    crate::common::damaged::may_write(path, t!("common-unreadable-name-fence"))?;
    crate::common::files::write_text(path, &if lines.is_empty() { String::new() } else { lines.join("\n") + "\n" })
}

pub fn program_name_ok(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && !name.starts_with(['-', '.'])
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && !STAND_INS.contains(&name) && !matches!(name, "bash" | "sh" | "zsh" | "env" | "trindle-boxed")
}

pub fn programs(root: &Path) -> Vec<(String, bool)> {
    let file = root.join("programs");
    if file.exists() {
        lines(&file).into_iter().filter_map(|l| {
            let (n, off) = match l.strip_suffix(" off") {
                Some(n) => (n.trim(), true),
                None => (l.as_str(), false),
            };
            program_name_ok(n).then(|| (n.to_string(), !off))
        }).collect()
    } else {
        DEFAULT_PROGRAMS.iter().map(|s| (s.to_string(), true)).collect()
    }
}

pub fn set_programs(root: &Path, list: &[(String, bool)]) -> Result<(), &'static str> {
    let mut clean: Vec<(String, bool)> = Vec::new();
    for (n, on) in list {
        let n = n.trim();
        if !program_name_ok(n) {
            return Err(t!("store-fence-bad-name"));
        }
        if !clean.iter().any(|c| c.0 == n) {
            clean.push((n.to_string(), *on));
        }
    }
    let text: Vec<String> = clean.iter().map(|(n, on)| if *on { n.clone() } else { format!("{n} off") }).collect();
    write(&root.join("programs"), &text).map_err(not_saved)?;
    sync_wrappers(root);
    Ok(())
}

pub fn installed(root: &Path, name: &str) -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    installed_on(&path, &wrappers(root), name)
}

fn installed_on(path: &std::ffi::OsStr, skip: &Path, name: &str) -> bool {
    use std::os::unix::fs::PermissionsExt;
    program_name_ok(name) && std::env::split_paths(path).take(64)
        .filter(|d| d.is_absolute() && d != skip)
        .any(|d| std::fs::metadata(d.join(name)).is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0))
}

pub fn enabled(root: &Path) -> bool {
    !root.join("fence-off").exists()
}

pub fn set_enabled(root: &Path, on: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(root)?;
    if on {
        match std::fs::remove_file(root.join("fence-off")) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    } else {
        crate::common::files::write_whole(&root.join("fence-off"), b"")
    }
}

pub fn fenced(root: &Path, name: &str) -> bool {
    enabled(root) && programs(root).iter().any(|(n, on)| n == name && *on)
}

pub fn sync_wrappers(root: &Path) {
    let dir = wrappers(root);
    let want: Vec<String> = programs(root).into_iter().map(|(n, _)| n).collect();
    let _ = std::fs::create_dir_all(&dir);
    let Ok(exe) = std::env::current_exe() else { return };
    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if !want.contains(&name) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    for name in want {
        let link = dir.join(&name);
        if std::fs::read_link(&link).ok().as_deref() != Some(exe.as_path()) {
            let _ = std::fs::remove_file(&link);
            let _ = std::os::unix::fs::symlink(&exe, &link);
        }
    }
}

pub fn judge(canonical: &Path, home: &Path, is_dir: bool) -> Result<(), &'static str> {
    if !is_dir {
        return Err(t!("store-fence-no-folder"));
    }
    if canonical == home {
        return Err(t!("store-fence-whole-home"));
    }
    if home.starts_with(canonical) {
        return Err(t!("store-fence-holds-home"));
    }
    let Ok(under) = canonical.strip_prefix(home) else {
        return Err(t!("store-fence-outside-home"));
    };
    let parts: Vec<String> = under.components().map(|c| c.as_os_str().to_string_lossy().into_owned()).collect();
    if parts.iter().any(|p| p.starts_with('.')) {
        return Err(t!("store-fence-hidden"));
    }
    if parts.first().is_some_and(|f| ALWAYS_PRIVATE.iter().any(|a| a.eq_ignore_ascii_case(f))) {
        return Err(t!("store-fence-passwords"));
    }
    Ok(())
}

pub fn shareable(path: &Path, home: &Path) -> Result<PathBuf, &'static str> {
    let real = std::fs::canonicalize(path).map_err(|_| t!("store-fence-no-folder"))?;
    let home = std::fs::canonicalize(home).unwrap_or_else(|_| home.to_path_buf());
    judge(&real, &home, real.is_dir())?;
    Ok(real)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Share {
    pub path: PathBuf,
    pub read_only: bool,
}

fn share_line(s: &Share) -> String {
    format!("{}{}", if s.read_only { "ro:" } else { "" }, s.path.display())
}

fn read_shares(file: &Path, home: &Path) -> Vec<Share> {
    let mut out: Vec<Share> = Vec::new();
    for l in lines(file) {
        let (read_only, p) = match l.strip_prefix("ro:") {
            Some(p) => (true, p),
            None => (false, l.as_str()),
        };
        if let Ok(real) = shareable(Path::new(p), home) {
            if real == Path::new(p) && !out.iter().any(|s| s.path == real) {
                out.push(Share { path: real, read_only });
            }
        }
    }
    out
}

pub fn shared(root: &Path, home: &Path) -> Vec<Share> {
    read_shares(&root.join("shared"), home)
}

pub fn take_once(root: &Path, home: &Path) -> Vec<Share> {
    let file = root.join("shared-once");
    let out = read_shares(&file, home);
    let _ = std::fs::remove_file(&file);
    out
}

pub fn share(root: &Path, home: &Path, path: &Path, read_only: bool, always: bool) -> Result<PathBuf, &'static str> {
    let real = shareable(path, home)?;
    let file = root.join(if always { "shared" } else { "shared-once" });
    let mut now: Vec<String> = lines(&file).into_iter().filter(|l| l.strip_prefix("ro:").unwrap_or(l) != real.to_string_lossy()).collect();
    now.push(share_line(&Share { path: real.clone(), read_only }));
    write(&file, &now).map_err(not_saved)?;
    Ok(real)
}

pub fn unshare(root: &Path, path: &Path) -> std::io::Result<()> {
    let s = path.to_string_lossy().into_owned();
    let now: Vec<String> = lines(&root.join("shared")).into_iter().filter(|l| l.strip_prefix("ro:").unwrap_or(l) != s).collect();
    write(&root.join("shared"), &now)
}

pub fn own_settings_of(name: &str) -> &'static [&'static str] {
    match name {
        "claude" => &[".claude", ".claude.json"],
        "codex" => &[".codex"],
        "gemini" => &[".gemini"],
        "cursor-agent" => &[".cursor"],
        "opencode" => &[".config/opencode", ".local/share/opencode"],
        "goose" => &[".config/goose", ".local/share/goose"],
        "amp" => &[".config/amp", ".local/share/amp"],
        "aider" => &[".aider"],
        _ => &[],
    }
}

pub fn uses_own_settings(root: &Path) -> Vec<String> {
    lines(&root.join("own-settings"))
}

pub fn set_uses_own_settings(root: &Path, name: &str, on: bool) -> Result<(), &'static str> {
    if own_settings_of(name).is_empty() {
        return Err(t!("store-fence-no-settings"));
    }
    let mut now = uses_own_settings(root);
    now.retain(|n| n != name);
    if on {
        now.push(name.to_string());
    }
    write(&root.join("own-settings"), &now).map_err(not_saved)
}

pub fn own_settings_binds(root: &Path, home: &Path, name: &str) -> Vec<PathBuf> {
    if !uses_own_settings(root).iter().any(|n| n == name) {
        return Vec::new();
    }
    own_settings_of(name).iter().map(|r| home.join(r)).filter(|p| {
        std::fs::symlink_metadata(p).is_ok_and(|m| !m.file_type().is_symlink()) && !never_offered(home, p)
    }).collect()
}

fn never_offered(home: &Path, p: &Path) -> bool {
    const NEVER: &[&str] = &[".ssh", ".gnupg", ".local/share/keyrings", ".mozilla", ".thunderbird", ".config/google-chrome",
                             ".config/chromium", ".config/BraveSoftware", ".var", ".password-store", ".aws", ".kube"];
    NEVER.iter().any(|n| p.starts_with(home.join(n)) || home.join(n).starts_with(p))
}

pub fn net_limit(root: &Path) -> Option<Vec<String>> {
    root.join("net-limit").exists().then(|| net_hosts(root))
}

pub fn set_net_limit(root: &Path, on: bool) -> std::io::Result<()> {
    std::fs::create_dir_all(root)?;
    if on {
        crate::common::files::write_whole(&root.join("net-limit"), b"")
    } else {
        match std::fs::remove_file(root.join("net-limit")) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

pub fn net_hosts(root: &Path) -> Vec<String> {
    lines(&root.join("net-hosts")).into_iter().filter(|h| super::fence_net::host_pattern_ok(h)).map(|h| h.to_ascii_lowercase()).collect()
}

pub fn set_net_hosts(root: &Path, list: &[String]) -> Result<(), &'static str> {
    let mut clean: Vec<String> = Vec::new();
    for h in list {
        let h = h.trim().to_ascii_lowercase();
        if !super::fence_net::host_pattern_ok(&h) {
            return Err(t!("store-fence-bad-site"));
        }
        if !clean.contains(&h) {
            clean.push(h);
        }
    }
    write(&root.join("net-hosts"), &clean).map_err(not_saved)
}

pub fn host_ok(h: &str) -> bool {
    let h = h.to_ascii_lowercase();
    !h.is_empty() && h.len() <= crate::common::dns::NAME_MOST && !h.starts_with(['-', '.']) && !h.ends_with('.')
        && h.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '.' | '_'))
        && h.parse::<std::net::IpAddr>().is_err()
}

pub fn ssh_hosts(root: &Path) -> Vec<String> {
    lines(&root.join("ssh-hosts")).into_iter().filter(|h| host_ok(h)).map(|h| h.to_ascii_lowercase()).collect()
}

pub fn set_ssh_hosts(root: &Path, list: &[String]) -> Result<(), &'static str> {
    let mut clean: Vec<String> = Vec::new();
    for h in list {
        let h = h.trim().to_ascii_lowercase();
        if !host_ok(&h) {
            return Err(t!("store-fence-bad-computer"));
        }
        if !clean.contains(&h) {
            clean.push(h);
        }
    }
    write(&root.join("ssh-hosts"), &clean).map_err(not_saved)
}

const SAFE_NAMES: &[&str] = &[
    "PATH", "HOME", "USER", "LOGNAME", "SHELL", "LANG", "LANGUAGE", "TZ", "TERM", "COLORTERM", "TERMINFO", "TERM_PROGRAM",
    "XDG_SESSION_TYPE", "XDG_CURRENT_DESKTOP", "XDG_DATA_DIRS", "XDG_CONFIG_DIRS", "NO_COLOR", "EDITOR", "VISUAL", "PAGER",
    "COLUMNS", "LINES", "TMPDIR",
];

pub fn secret_name(name: &str) -> bool {
    let n = name.to_ascii_uppercase();
    ["KEY", "TOKEN", "SECRET", "PASSWORD", "PASSWD", "PASS", "CREDENTIAL", "AUTH", "COOKIE", "SESSION", "SOCK", "PRIVATE"]
        .iter().any(|w| n.contains(w))
}

pub fn clean_env(host: &[(String, String)]) -> Vec<(String, String)> {
    host.iter()
        .filter(|(k, v)| (SAFE_NAMES.contains(&k.as_str()) || (k.starts_with("LC_") && !secret_name(k))) && !v.contains('\0') && !k.contains('='))
        .cloned()
        .collect()
}

fn reserved(name: &str) -> bool {
    name.starts_with("LD_") || name.starts_with("TRINDLE_") || matches!(name, "PATH" | "HOME" | "BASH_ENV" | "ENV" | "IFS" | "PS4"
        | "PROMPT_COMMAND" | "SHELLOPTS" | "BASHOPTS" | "PYTHONSTARTUP" | "NODE_OPTIONS" | "XDG_RUNTIME_DIR" | "DISPLAY" | "WAYLAND_DISPLAY")
}

fn env_name_ok(k: &str) -> bool {
    !k.is_empty() && k.len() <= 64 && k.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        && !k.starts_with(|c: char| c.is_ascii_digit()) && !reserved(k)
}

pub type Typed = (String, Zeroizing<String>);

const MOST_TYPED: u64 = 64 * 1024;

pub fn typed_env(root: &Path) -> Vec<Typed> {
    use std::io::Read;
    let mut bytes = Zeroizing::new(Vec::with_capacity(MOST_TYPED as usize + 1));
    let read = std::fs::File::open(root.join("env")).and_then(|f| f.take(MOST_TYPED + 1).read_to_end(&mut bytes));
    if read.is_err() || bytes.len() as u64 > MOST_TYPED {
        return Vec::new();
    }
    let Ok(text) = std::str::from_utf8(&bytes) else { return Vec::new() };
    text.lines().map(str::trim).filter_map(|l| {
        let (k, v) = l.split_once('=')?;
        env_name_ok(k).then(|| (k.to_string(), Zeroizing::new(v.to_string())))
    }).collect()
}

pub fn parse_typed(text: &str) -> Result<Vec<Typed>, &'static str> {
    let mut all = Vec::new();
    for l in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let Some((k, v)) = l.split_once('=') else { return Err(t!("store-fence-bad-env")) };
        if !env_name_ok(k) {
            return Err(t!("store-fence-bad-env-capitals"));
        }
        all.push((k.to_string(), Zeroizing::new(v.to_string())));
    }
    Ok(all)
}

pub fn set_typed_env(root: &Path, typed: &[Typed]) -> Result<(), &'static str> {
    if typed.iter().any(|(k, v)| !env_name_ok(k) || v.contains('\n')) {
        return Err(t!("store-fence-bad-env-capitals"));
    }
    let mut text = Zeroizing::new(String::with_capacity(typed.iter().map(|(k, v)| k.len() + v.len() + 2).sum()));
    for (k, v) in typed {
        text.push_str(k);
        text.push('=');
        text.push_str(v);
        text.push('\n');
    }
    std::fs::create_dir_all(root).map_err(|_| t!("store-fence-not-saved"))?;
    crate::common::files::write_whole_private(&root.join("env"), text.as_bytes()).map_err(|_| t!("store-fence-not-saved"))?;
    Ok(())
}

pub struct Fence {
    pub home: PathBuf,
    pub private: PathBuf,
    pub shared: Vec<(Share, RawFd)>,
    pub guarded: Vec<(PathBuf, RawFd, bool)>,
    pub trindle: PathBuf,
    pub broker: Option<PathBuf>,
    pub program: Option<(PathBuf, RawFd)>,
    pub cwd: PathBuf,
    pub env: Vec<(String, String)>,
    pub seccomp: i32,
    pub secrets: Option<i32>,
    pub hide_dirs: Vec<PathBuf>,
    pub run_kept: Vec<PathBuf>,
    pub no_network: bool,
    pub proxy: Option<PathBuf>,
    pub extra: Vec<String>,
}

pub fn hidden_here(exists: impl Fn(&Path) -> bool) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let dirs = HIDDEN_DIRS.iter().map(PathBuf::from).filter(|p| exists(p)).collect();
    let kept = RUN_KEPT.iter().map(PathBuf::from).filter(|p| exists(p)).collect();
    (dirs, kept)
}

pub fn walls(f: &Fence, command: &[String]) -> Vec<String> {
    let mut a: Vec<String> = Vec::new();
    let mut add = |args: &[&str]| a.extend(args.iter().map(|s| s.to_string()));
    add(&["--unshare-user", "--unshare-pid", "--unshare-ipc", "--unshare-uts", "--unshare-cgroup-try", "--new-session", "--die-with-parent"]);
    if f.no_network {
        add(&["--unshare-net"]);
    }
    add(&["--disable-userns", "--seccomp", &f.seccomp.to_string()]);
    add(&["--ro-bind", "/", "/", "--dev", "/dev", "--proc", "/proc", "--tmpfs", "/tmp"]);
    add(&["--tmpfs", "/run"]);
    for p in &f.run_kept {
        add(&["--ro-bind", &p.to_string_lossy(), &p.to_string_lossy()]);
    }
    for d in &f.hide_dirs {
        add(&["--tmpfs", &d.to_string_lossy()]);
    }
    let home = f.home.to_string_lossy().into_owned();
    if f.home.starts_with("/home") {
        add(&["--tmpfs", "/home"]);
    }
    add(&["--bind", &f.private.to_string_lossy(), &home]);
    let shares = f.shared.iter().map(|(s, fd)| bind_words(*fd, &s.path, s.read_only));
    let guarded = f.guarded.iter().map(|(p, fd, read_only)| bind_words(*fd, p, *read_only));
    for w in shares.chain(guarded).chain(f.program.iter().map(|(p, fd)| bind_words(*fd, p, true))) {
        add(&[&w[0], &w[1], &w[2]]);
    }
    let t = TRINDLE_AT;
    add(&["--dir", t, "--dir", &format!("{t}/bin"), "--ro-bind", &f.trindle.to_string_lossy(), &format!("{t}/{INSIDE}")]);
    for name in STAND_INS {
        add(&["--ro-bind", &f.trindle.to_string_lossy(), &format!("{t}/bin/{name}")]);
    }
    if let Some(b) = &f.broker {
        add(&["--ro-bind", &b.to_string_lossy(), &format!("{t}/broker.sock")]);
    }
    if let Some(p) = &f.proxy {
        add(&["--ro-bind", &p.to_string_lossy(), &format!("{t}/proxy.sock")]);
    }
    let more: Vec<&str> = f.extra.iter().map(String::as_str).collect();
    add(&more);
    add(&["--clearenv"]);
    for (k, v) in &f.env {
        add(&["--setenv", k, v]);
    }
    if let Some(fd) = f.secrets {
        add(&["--args", &fd.to_string()]);
    }
    if f.proxy.is_some() {
        add(&["--setenv", PROXY_ENV, &format!("{t}/proxy.sock")]);
    }
    add(&["--setenv", BROKER_ENV, &format!("{t}/broker.sock"), "--chdir", &f.cwd.to_string_lossy(), "--"]);
    a.push(format!("{t}/{INSIDE}"));
    a.extend(command.iter().cloned());
    a
}

pub fn env_for(host: &[(String, String)], home: &Path, wrappers: &Path) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> = clean_env(host).into_iter().filter(|(k, _)| k != "PATH" && k != "HOME").collect();
    let path = host.iter().find(|(k, _)| k == "PATH").map(|(_, v)| v.as_str()).unwrap_or("/usr/local/bin:/usr/bin:/bin");
    let kept: Vec<&str> = path.split(':').filter(|p| !p.is_empty() && !Path::new(p).starts_with(home) && Path::new(p) != wrappers).collect();
    let p = format!("{TRINDLE_AT}/bin:{}/.local/bin:{}", home.display(), if kept.is_empty() { "/usr/local/bin:/usr/bin:/bin".to_string() } else { kept.join(":") });
    env.push(("PATH".into(), p));
    env.push(("HOME".into(), home.to_string_lossy().into_owned()));
    env.push(("npm_config_prefix".into(), format!("{}/.local", home.display())));
    env.push(("PYTHONUSERBASE".into(), format!("{}/.local", home.display())));
    env.push(("PIP_USER".into(), "1".into()));
    env.push(("CARGO_HOME".into(), format!("{}/.cargo", home.display())));
    env
}

fn landlock_version() -> i64 {
    // SAFETY: the call with a null attribute and the version flag only reads.
    unsafe { libc::syscall(444, std::ptr::null::<u8>(), 0usize, 1u32) }
}

pub fn scope_abstract_sockets() -> Result<(), String> {
    let v = landlock_version();
    if v < 6 {
        return Err(t!("store-fence-kernel-old").to_string());
    }
    let attr: [u64; 3] = [0, 0, 1];
    // SAFETY: attr is a valid landlock_ruleset_attr of 24 bytes.
    let fd = unsafe { libc::syscall(444, attr.as_ptr(), std::mem::size_of_val(&attr), 0u32) };
    if fd < 0 {
        return Err(t!("store-fence-landlock", why = std::io::Error::last_os_error().to_string()));
    }
    // SAFETY: plain prctl and landlock_restrict_self on the descriptor just made.
    unsafe {
        if libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0 {
            return Err("no_new_privs failed".into());
        }
        let r = libc::syscall(446, fd as i32, 0u32);
        libc::close(fd as i32);
        if r != 0 {
            return Err(t!("store-fence-landlock", why = std::io::Error::last_os_error().to_string()));
        }
    }
    Ok(())
}

pub fn start_bridge(socket: &Path) {
    // SAFETY: fork in a process with one thread; the child only runs the bridge and never returns.
    let pid = unsafe { libc::fork() };
    if pid == 0 {
        super::fence_net::bridge(socket);
    }
    for _ in 0..100 {
        if std::net::TcpStream::connect(("127.0.0.1", super::fence_net::PROXY_PORT)).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub fn inside(args: &[String]) -> i32 {
    use std::os::unix::process::CommandExt;
    if let Err(e) = scope_abstract_sockets() {
        eprintln!("{}", t!("store-fence-start-sockets", why = e.to_string()));
        return 1;
    }
    if let Some(sock) = std::env::var_os(PROXY_ENV) {
        start_bridge(Path::new(&sock));
    }
    let Some(first) = args.get(1) else { return 2 };
    let e = std::process::Command::new(first).args(&args[2..]).exec();
    eprintln!("{first}: {e}");
    127
}

pub fn find_program(name: &str, wrappers: &Path, path: &str) -> Option<PathBuf> {
    let direct = name.contains('/');
    let cands: Vec<PathBuf> = if direct {
        vec![PathBuf::from(name)]
    } else {
        path.split(':').filter(|d| !d.is_empty() && Path::new(d) != wrappers).map(|d| Path::new(d).join(name)).collect()
    };
    cands.into_iter().filter_map(|c| std::fs::canonicalize(c).ok()).find(|c| c.is_file())
}

pub fn start_dir(cwd: &Path, shared: &[Share], home: &Path) -> (PathBuf, bool) {
    let real = std::fs::canonicalize(cwd).unwrap_or_else(|_| cwd.to_path_buf());
    if shared.iter().any(|s| real.starts_with(&s.path)) {
        (real, true)
    } else {
        (home.to_path_buf(), false)
    }
}

fn memfd_of(bytes: &[u8]) -> Option<std::os::fd::OwnedFd> {
    use std::io::{Seek, Write};
    use std::os::fd::FromRawFd;
    // SAFETY: memfd_create takes a NUL-terminated name and flags.
    let fd = unsafe { libc::memfd_create(c"trindle-fence".as_ptr(), 0) };
    if fd < 0 {
        return None;
    }
    // SAFETY: fd is new and owned by nothing else.
    let mut f = unsafe { std::fs::File::from_raw_fd(fd) };
    f.write_all(bytes).ok()?;
    f.rewind().ok()?;
    Some(f.into())
}

fn keep_open(fd: &impl std::os::fd::AsFd) {
    let raw = fd.as_fd().as_raw_fd();
    // SAFETY: only the close-on-exec flag changes.
    unsafe {
        let flags = libc::fcntl(raw, libc::F_GETFD);
        if flags >= 0 {
            libc::fcntl(raw, libc::F_SETFD, flags & !libc::FD_CLOEXEC);
        }
    }
}

pub fn secret_args(typed: &[Typed]) -> Zeroizing<Vec<u8>> {
    let parts = typed.iter().flat_map(|(k, v)| ["--setenv", k.as_str(), v.as_str()]);
    let mut out = Zeroizing::new(Vec::with_capacity(parts.clone().map(|p| p.len() + 1).sum()));
    for part in parts {
        out.extend_from_slice(part.as_bytes());
        out.push(0);
    }
    out
}

pub struct Start<'a> {
    pub root: &'a Path,
    pub home: PathBuf,
    pub host_env: Vec<(String, String)>,
    pub cwd: PathBuf,
    pub trindle: PathBuf,
    pub command: Vec<String>,
    pub program: Option<PathBuf>,
    pub approver: Option<super::fence_broker::Approver>,
    pub extra_env: Vec<(String, String)>,
    pub name: Option<String>,
    #[cfg(test)]
    pub run_dir: Option<PathBuf>,
    #[cfg(test)]
    pub net_test: Option<(super::fence_net::Resolver, bool, u16)>,
}

impl Start<'_> {
    fn run_dir_given(&self) -> Option<PathBuf> {
        #[cfg(test)]
        return self.run_dir.clone();
        #[cfg(not(test))]
        None
    }

    fn net_given(&self) -> Option<(super::fence_net::Resolver, bool, u16)> {
        #[cfg(test)]
        return self.net_test.clone();
        #[cfg(not(test))]
        None
    }
}

pub fn run(s: &Start) -> i32 {
    let private = private_home(s.root);
    if let Err(e) = std::fs::create_dir_all(&private) {
        eprintln!("{}", t!("store-fence-start-home", path = private.display().to_string(), why = e.to_string()));
        return 1;
    }
    let mut shared = shared(s.root, &s.home);
    for once in take_once(s.root, &s.home) {
        if !shared.iter().any(|x| x.path == once.path) {
            shared.push(once);
        }
    }
    shared.sort_by(|a, b| a.path.cmp(&b.path));
    let mut kept = Kept::default();
    let (shared, left_out) = held_shares(shared, &mut kept);
    for _ in 0..left_out {
        eprintln!("{}", t!("store-fence-share-left-out"));
    }
    let folders: Vec<Share> = shared.iter().map(|(x, _)| x.clone()).collect();
    let (stand_ins, guarded) = match guards(s, &folders, &mut kept) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{}", t!("store-fence-start-home", path = s.root.display().to_string(), why = e.to_string()));
            return 1;
        }
    };
    let (cwd, in_shared) = start_dir(&s.cwd, &folders, &s.home);
    if !in_shared {
        eprintln!("{}", t!("store-fence-private"));
    }
    let Some(seccomp) = crate::common::seccomp::memfd() else {
        eprintln!("{}", t!("store-fence-start-filter"));
        return 1;
    };
    keep_open(&seccomp);
    let typed = typed_env(s.root);
    let secrets = if typed.is_empty() { None } else { memfd_of(&secret_args(&typed)) };
    if let Some(fd) = &secrets {
        keep_open(fd);
    }
    let run_dir = s.run_dir_given().unwrap_or_else(|| crate::store::pulse_guard::runtime_dir().join("trindle-fence")).join(std::process::id().to_string());
    let _ = std::fs::remove_dir_all(&run_dir);
    let _ = std::fs::create_dir_all(&run_dir);
    let broker = super::fence_broker::start(&run_dir, s.root, &s.home, s.approver.clone());
    let mut env = env_for(&s.host_env, &s.home, &wrappers(s.root));
    let limit = net_limit(s.root);
    let proxy = match &limit {
        Some(hosts) => match start_proxy(s, hosts, &run_dir, &mut env) {
            Some(socket) => Some(socket),
            None => return 1,
        },
        None => None,
    };
    env.extend(s.extra_env.iter().cloned());
    let (hide_dirs, run_kept) = hidden_here(|p| std::fs::symlink_metadata(p).is_ok_and(|m| !m.file_type().is_symlink()));
    let program = s.program.as_ref().filter(|p| p.starts_with(&s.home)).and_then(|p| kept.hold(p, std::fs::Metadata::is_file).map(|fd| (p.clone(), fd)));
    let extra = own_settings_args(s, &mut kept);
    let fence = Fence {
        home: s.home.clone(), private, shared, guarded, trindle: s.trindle.clone(), broker, program, cwd, env,
        seccomp: seccomp.as_raw_fd(), secrets: secrets.as_ref().map(AsRawFd::as_raw_fd),
        hide_dirs, run_kept, no_network: limit.is_some(), proxy, extra,
    };
    let args: Vec<OsString> = walls(&fence, &s.command).into_iter().map(OsString::from).collect();
    let status = std::process::Command::new(BWRAP).args(args).status();
    let _ = std::fs::remove_dir_all(&run_dir);
    drop((seccomp, secrets, kept, stand_ins));
    exit_code(status)
}

fn start_proxy(s: &Start, hosts: &[String], run_dir: &Path, env: &mut Vec<(String, String)>) -> Option<PathBuf> {
    let socket = run_dir.join("proxy.sock");
    let Ok(listener) = std::os::unix::net::UnixListener::bind(&socket) else {
        eprintln!("{}", t!("store-fence-start-net"));
        return None;
    };
    let (resolver, local, port) = match s.net_given() {
        Some((r, l, p)) => (Some(r), l, p),
        None => (None, false, 443),
    };
    #[cfg(not(test))]
    let _ = local;
    let policy = super::fence_net::Policy { hosts: hosts.to_vec(), ports: vec![port], #[cfg(test)] allow_local: local };
    std::thread::spawn(move || super::fence_net::serve(listener, policy, resolver));
    env.extend(super::fence_net::proxy_env());
    Some(socket)
}

#[derive(Default)]
struct Kept(Vec<OwnedFd>);

fn held_shares(shared: Vec<Share>, kept: &mut Kept) -> (Vec<(Share, RawFd)>, usize) {
    let asked = shared.len();
    let held: Vec<(Share, RawFd)> = shared.into_iter().filter_map(|x| kept.hold(&x.path, std::fs::Metadata::is_dir).map(|fd| (x, fd))).collect();
    let left_out = asked - held.len();
    (held, left_out)
}

fn guards(s: &Start, shares: &[Share], kept: &mut Kept) -> std::io::Result<(StandIns, Vec<(PathBuf, RawFd, bool)>)> {
    let found = super::fence_guard::find(shares, &s.home);
    let stand_ins = StandIns::make(s.root, &found)?;
    let held = found.bound.into_iter().filter_map(|(p, read_only)| kept.hold(&p, |m| m.is_file() || m.is_dir()).map(|fd| (p, fd, read_only))).collect();
    Ok((stand_ins, held))
}

impl Kept {
    fn hold(&mut self, p: &Path, kind: fn(&std::fs::Metadata) -> bool) -> Option<RawFd> {
        let fd = held(p, kind)?;
        keep_open(&fd);
        let raw = fd.as_raw_fd();
        self.0.push(fd);
        Some(raw)
    }
}

fn own_settings_args(s: &Start, kept: &mut Kept) -> Vec<String> {
    let name = s.program.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let mut extra: Vec<String> = Vec::new();
    for p in own_settings_binds(s.root, &s.home, s.name.as_deref().unwrap_or(&name)) {
        if let Some(fd) = kept.hold(&p, |m| m.is_file() || m.is_dir()) {
            extra.extend(bind_words(fd, &p, false));
        }
    }
    extra
}

fn exit_code(status: std::io::Result<std::process::ExitStatus>) -> i32 {
    match status {
        Ok(st) => {
            use std::os::unix::process::ExitStatusExt;
            st.code().unwrap_or_else(|| 128 + st.signal().unwrap_or(0))
        }
        Err(e) => {
            eprintln!("{}", t!("store-fence-start-bwrap", why = e.to_string()));
            1
        }
    }
}

pub fn share_main(path: &str) -> i32 {
    match share_asked(&root(), &home(), Path::new(path)) {
        Ok(()) => 0,
        Err(why) => {
            eprintln!("{why}");
            1
        }
    }
}

pub(crate) fn share_asked(root: &Path, home: &Path, path: &Path) -> Result<(), String> {
    let thing = crate::common::password_ask::shown_path(&path.to_string_lossy());
    crate::common::password_ask::ask(crate::common::password_ask::Guard::AiShare, &thing)?;
    share(root, home, path, false, true).map(|_| ()).map_err(String::from)
}

pub fn main_for(name: &str, args: &[String]) -> i32 {
    use std::os::unix::process::CommandExt;
    let root = root();
    let path = std::env::var("PATH").unwrap_or_default();
    let Some(program) = find_program(name, &wrappers(&root), &path) else {
        eprintln!("{}", t!("store-fence-not-found", name = name));
        return 127;
    };
    if !fenced(&root, name) {
        let e = std::process::Command::new(&program).args(args).exec();
        eprintln!("{name}: {e}");
        return 127;
    }
    let Ok(trindle) = std::env::current_exe() else { return 1 };
    let mut command = vec![program.to_string_lossy().into_owned()];
    command.extend(args.iter().cloned());
    run(&Start {
        root: &root, home: home(), host_env: std::env::vars().collect(),
        cwd: std::env::current_dir().unwrap_or_else(|_| home()), trindle, command, program: Some(program),
        approver: None, extra_env: Vec::new(), name: Some(name.to_string()),
        #[cfg(test)]
        run_dir: None,
        #[cfg(test)]
        net_test: None,
    })
}

#[cfg(test)]
mod tests;
