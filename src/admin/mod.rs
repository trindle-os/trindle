//! trindle-admin.

mod accounts;
mod bluetooth;
pub(crate) mod auto_login;
mod auto_pins;
mod boot_menu;
mod chip;
mod dns;
pub mod driver;
mod firewall;
pub(crate) mod flatpak;
mod flatpak_kept;
mod games;
mod hands;
pub mod home_cache;
mod home_room;
mod home_snapshots;
mod install_gap;
mod machine;
pub(crate) mod packages;
#[cfg(test)]
mod packaging;
pub(crate) mod protected;
mod read_only;
mod said;
#[cfg(test)]
mod kept;
mod shares;
mod sharing;
mod snapshots;
mod sources;
mod swap;
#[cfg(test)]
mod stand_in;
mod tailscale;
mod update_end;
mod updates;
pub(crate) mod wifi_driver;
mod zram;

pub use accounts::valid_name_ok;
pub(crate) use accounts::MAX_FACE;
pub use machine::valid_hostname;
pub use packages::{valid_device_id, EXTRAS, FIRMWARE_SAID};

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::toolkit::t;

type Outcome = Result<(), String>;

fn run(argv: &[&str], stdin: Option<&str>) -> Outcome {
    let _open = if read_only::writes_system(argv) { Some(read_only::open()?) } else { None };
    #[cfg(test)]
    if let Some(answer) = stand_in::run(argv) {
        return answer;
    }
    tool(argv, stdin, &[]).map_err(|fault| match fault {
        Fault::NoStart(why) => t!("admin-tool-error", tool = argv[0], why = why),
        Fault::Stopped(why) => t!("admin-tool-stopped", tool = argv[0], why = why),
        Fault::Failed(err) if err.is_empty() => t!("admin-tool-failed", tool = argv[0]),
        Fault::Failed(err) => err,
    })
}

pub enum Fault {
    NoStart(String),
    Stopped(String),
    Failed(String),
}

pub fn tool(argv: &[&str], stdin: Option<&str>, ok: &[i32]) -> Result<(), Fault> {
    let mut child = Command::new(argv[0]).args(&argv[1..])
        .stdin(if stdin.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::null()).stderr(Stdio::piped())
        .spawn().map_err(|e| Fault::NoStart(e.to_string()))?;
    let mut given = Ok(());
    if let (Some(text), Some(mut pipe)) = (stdin, child.stdin.take()) {
        given = pipe.write_all(text.as_bytes());
    }
    let out = child.wait_with_output().map_err(|e| Fault::NoStart(e.to_string()))?;
    if out.status.success() || out.status.code().is_some_and(|c| ok.contains(&c)) {
        return given.map_err(|e| Fault::Stopped(e.to_string()));
    }
    Err(Fault::Failed(String::from_utf8_lossy(&out.stderr).trim().to_string()))
}

const LOCK_WAIT: &str = "DPkg::Lock::Timeout=30";

fn gentle() {
    // SAFETY: both calls change only this process's own priorities, by plain integers.
    unsafe {
        libc::setpriority(libc::PRIO_PROCESS, 0, 10);
        libc::syscall(libc::SYS_ioprio_set, 1, 0, (2 << 13) | 7);
    }
}

fn apt_run(args: &[&str]) -> Outcome {
    install_gap::wait_for_dpkg();
    let _open = if read_only::writes_system(&[&["apt-get"][..], args].concat()) { Some(read_only::open()?) } else { None };
    #[cfg(test)]
    if let Some(answer) = stand_in::run(&[&["apt-get"][..], args].concat()) {
        return answer;
    }
    gentle();
    let mut apt = Command::new("apt-get");
    apt.args(["-o", "APT::Status-Fd=1", "-o", LOCK_WAIT]).args(args).env("LC_ALL", "C");
    said::heard(apt, "apt-get")
}

fn apt_share(line: &str) -> Option<f64> {
    let mut parts = line.split(':');
    let kind = parts.next()?;
    parts.next()?;
    let percent: f64 = parts.find_map(|p| p.trim().parse().ok())?;
    let share = (percent / 100.0).clamp(0.0, 1.0);
    match kind {
        "dlstatus" => Some(share / 2.0),
        "pmstatus" => Some(0.5 + share / 2.0),
        _ => None,
    }
}

fn held(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    let file = std::fs::OpenOptions::new().write(true).create(true).truncate(false).mode(0o600)
        .custom_flags(libc::O_NOFOLLOW).open(path)?;
    loop {
        // SAFETY: flock on a file this function has just opened and owns.
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == 0 {
            return Ok(file);
        }
        let e = std::io::Error::last_os_error();
        if e.kind() != std::io::ErrorKind::Interrupted {
            return Err(e);
        }
    }
}

fn at(path: impl AsRef<Path>) -> PathBuf {
    #[cfg(test)]
    return stand_in::at(path.as_ref());
    #[cfg(not(test))]
    path.as_ref().to_path_buf()
}

const LIMITS: [libc::__rlimit_resource_t; 5] = [libc::RLIMIT_FSIZE, libc::RLIMIT_CPU, libc::RLIMIT_AS, libc::RLIMIT_DATA, libc::RLIMIT_NOFILE];

fn limits_reset() {
    for resource in LIMITS {
        let mut now = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: reads and sets this process's own limits through structs of our own.
        unsafe {
            if libc::getrlimit(resource, &mut now) != 0 {
                continue;
            }
            let none = libc::rlimit { rlim_cur: libc::RLIM_INFINITY, rlim_max: libc::RLIM_INFINITY };
            if libc::setrlimit(resource, &none) != 0 {
                let hard = libc::rlimit { rlim_cur: now.rlim_max, rlim_max: now.rlim_max };
                libc::setrlimit(resource, &hard);
            }
        }
    }
}

fn gone(path: &Path) -> Outcome {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(t!("admin-file-not-removed", path = path.display().to_string(), why = e.to_string())),
    }
}

const KEPT_MOST: u64 = 4 << 20;

fn kept(path: &Path) -> Result<String, String> {
    crate::common::files::read_within(path, KEPT_MOST)
        .map_err(|e| t!("admin-file-not-read", why = e.to_string(), path = path.display().to_string()))
}

fn and_undone(why: String, undone: Outcome) -> String {
    match undone {
        Ok(()) => why,
        Err(e) => t!("admin-undone-failed", why = &why, problem = e),
    }
}

pub(crate) fn replace(path: &Path, data: &[u8], mode: u32) -> Outcome {
    replace_as(path, data, mode, None)
}

pub(crate) fn replace_as(path: &Path, data: &[u8], mode: u32, access: Option<&[u8]>) -> Outcome {
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    let tmp = path.with_extension("trindle-new");
    gone(&tmp)?;
    let mut f = std::fs::OpenOptions::new().write(true).create_new(true).mode(mode)
        .custom_flags(libc::O_NOFOLLOW).open(&tmp).map_err(|e| e.to_string())?;
    if let Some(list) = access {
        let name = trindle_shared::hands_record::ACCESS_LIST;
        // SAFETY: a file held open, a NUL-terminated name and a list of the length given, all live for the call.
        if unsafe { libc::fsetxattr(f.as_raw_fd(), name.as_ptr(), list.as_ptr().cast(), list.len(), 0) } != 0 {
            return Err(std::io::Error::last_os_error().to_string());
        }
    }
    std::io::Write::write_all(&mut f, data).map_err(|e| e.to_string())?;
    f.sync_all().map_err(|e| e.to_string())?;
    drop(f);
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())?;
    folder_kept(path)
}

fn folder_kept(path: &Path) -> Outcome {
    let Some(folder) = path.parent() else { return Ok(()) };
    #[cfg(test)]
    stand_in::folder_synced(folder);
    crate::common::files::folder_out(folder).map_err(|e| e.to_string())
}

fn reading(argv: &[&str]) -> String {
    #[cfg(test)]
    if let Some(answer) = stand_in::said(argv) {
        return answer.unwrap_or_default();
    }
    Command::new(argv[0]).args(&argv[1..]).env("LC_ALL", "C").stderr(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

pub fn main(args: Vec<String>) -> i32 {
    std::env::set_var("PATH", "/usr/sbin:/usr/bin:/sbin:/bin");
    // SAFETY: asks the kernel for this process's own effective user id. It
    // reads nothing and cannot fail.
    if unsafe { libc::geteuid() } != 0 {
        eprintln!("trindle-admin must be run through pkexec.");
        return 1;
    }
    limits_reset();
    let Some(verb) = args.get(1) else {
        eprintln!("usage: trindle-admin VERB [ARGUMENTS...]");
        return 1;
    };
    let shown = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        shown(info);
        read_only::after_panic();
    }));
    let (rest, _) = crate::common::admin_words::split_names(&args[2..]);
    if let Some((_, steps)) = install_gap::UPDATES.iter().find(|(v, _)| v == verb) {
        install_gap::wait(*steps);
    }
    let pkexec = std::env::var_os("PKEXEC_UID").is_some();
    let outcome = if read_only::CHANGES.contains(&verb.as_str()) { read_only::around(|| command(verb, rest, pkexec)) } else { command(verb, rest, pkexec) };
    match outcome {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("{e}");
            1
        }
    }
}

pub(crate) const HANDLERS: &[(&str, fn(&[String]) -> Outcome)] = &[
    ("add", accounts::add),
    (crate::common::password_ask::STEP, hands::asked),
    ("chip-reseal", chip::reseal),
    ("chip-move", chip::move_to),
    ("chip-new-password", chip::new_password),
    ("chip-code", chip::code_show),
    ("chip-repair", chip::repair),
    ("password", accounts::password),
    ("admin", accounts::admin),
    ("delete", accounts::delete),
    ("face", accounts::face),
    ("hands-keep", |args| hands::keep(args, true)),
    ("hands-drop", |args| hands::keep(args, false)),
    ("hands-carry", |_| hands::carry()),
    ("auto-login", auto_login::auto_login),
    ("auto-login-on", auto_login::auto_login_on),
    ("locale", machine::locale),
    ("locale-remove", machine::locale_remove),
    ("hostname", machine::hostname),
    ("apt-refresh", |_| packages::apt_refresh()),
    ("apt-upgrade", updates::apt_upgrade_and),
    ("apt-upgrade-debian", |_| updates::apt_upgrade_debian()),
    ("apt-upgrade-trindle", |_| updates::apt_upgrade_trindle()),
    ("source-add", sources::add),
    ("source-custom", sources::custom),
    ("source-remove", sources::remove),
    ("charge-limit", machine::charge_limit),
    ("boot-menu", boot_menu::switch),
    ("update-checks", machine::update_checks),
    ("security-updates", machine::security_updates),
    ("security-update-end", |_| update_end::end()),
    ("auto-update", machine::auto_update),
    ("auto-update-run", |_| updates::auto_update_run()),
    ("auto-update-end", |_| updates::auto_update_end()),
    ("charge-apply", |_| machine::charge_apply()),
    ("radio-unblock", machine::radio_unblock),
    ("bt-power", bluetooth::power),
    ("bt-hide", bluetooth::hide),
    ("bt-bonds", bluetooth::bonds),
    ("firewall-sharing", firewall::firewall_sharing),
    ("firewall-apply", |_| firewall::firewall_apply()),
    ("firewall-adopt", |_| firewall::firewall_adopt()),
    ("firewall-plugin", firewall::firewall_plugin),
    ("firewall-port", firewall::firewall_port),
    ("firewall", firewall::firewall_switch),
    ("firewall-plugin-close", firewall::firewall_plugin_close),
    ("firmware-update", packages::firmware_update),
    ("tailscale-on", |_| tailscale::tailscale_on()),
    ("tailscale-off", |_| tailscale::tailscale_off()),
    ("app-remove", packages::app_remove),
    ("extra-install", packages::extra_install),
    ("extra-remove", packages::extra_remove),
    ("flatpak-on", flatpak::on),
    ("flatpak-off", flatpak::off),
    ("flatpak-keep", flatpak_kept::keep),
    ("flatpak-register", flatpak::register),
    ("wifi-driver-install", wifi_driver::install),
    ("driver-take", driver::take),
    ("driver-install", driver::install),
    ("driver-remove", driver::remove),
    ("install-wait", |_| Ok(())),
    ("dns-on", |_| dns::dns_on()),
    ("dns-off", |_| dns::dns_off()),
    ("dns-allow", dns::dns_allow),
    ("dns-provider", dns::dns_provider),
    ("plugin-catalogue-restart", |_| firewall::plugin_catalogue_restart()),
    ("snapshot-create", snapshots::create),
    ("snapshot-limits", snapshots::limits),
    ("snapshot-create-drives", snapshots::create),
    ("swap-off", swap::off),
    ("zram", zram::switch),
    ("swap-on", swap::on),
    ("snapshot-delete", snapshots::delete),
    ("snapshot-restore", snapshots::restore),
    ("snapshot-forget-set-aside", snapshots::forget_set_aside),
    ("snapshot-finish-restore", snapshots::finish_restore),
    ("home-snapshots-on", home_snapshots::on),
    ("home-snapshots-off", home_snapshots::off),
    ("home-snapshots-keep", home_snapshots::keep),
    ("home-snapshots-clear", home_snapshots::clear),
    ("home-snapshots-daily", home_snapshots::daily),
    ("split-lock-slowing", games::split_lock),
    ("games-drive", games::drive),
    ("games-drive-forget", games::forget),
    ("voice-install", |_| crate::voice::setup::install()),
    ("voice-remove", |_| crate::voice::setup::remove()),
    ("voice-tools-remove", |_| crate::voice::setup::remove_tools()),
    ("smb-mount", shares::mount),
    ("nfs-mount", shares::nfs_mount),
    ("smb-unmount", shares::unmount),
    ("smb-unmount-all", shares::unmount_all),
    ("sharing-setup", sharing::setup),
    ("sharing-apply", sharing::apply),
    ("smb-password", sharing::password),
    ("system-lock", read_only::lock),
    ("system-read-only", read_only::switch),
    ("system-run", read_only::system_run),
    ("dpkg-pre-invoke", read_only::dpkg_pre_invoke),
    ("dpkg-post-invoke", read_only::dpkg_post_invoke),
];

const PACKAGES_OWN: [&str; 1] = ["hands-carry"];

fn command(verb: &str, rest: &[String], pkexec: bool) -> Outcome {
    if pkexec && PACKAGES_OWN.contains(&verb) {
        return Err(format!("trindle-admin: {verb} is run by the package alone"));
    }
    match HANDLERS.iter().find(|h| h.0 == verb) {
        Some((_, run)) => run(rest),
        None => Err(format!("trindle-admin: unknown command {verb}")),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_caller_s_lowered_limits_are_set_back_first() {
        const MODE: &str = "TRINDLE_TEST_LIMITED";
        let size = || {
            let mut now = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
            // SAFETY: reads this process's own limit into a struct of our own.
            assert_eq!(unsafe { libc::getrlimit(libc::RLIMIT_FSIZE, &mut now) }, 0);
            now
        };
        if std::env::var_os(MODE).is_some() {
            assert_eq!(size().rlim_cur, 0, "the limit was not lowered");
            super::limits_reset();
            let now = size();
            assert!(now.rlim_cur == libc::RLIM_INFINITY || now.rlim_cur == now.rlim_max, "the caller's limit was not set back");
            return;
        }
        let exe = std::env::current_exe().unwrap();
        let status = std::process::Command::new("/bin/sh").arg("-c")
            .arg("ulimit -S -f 0 && exec \"$0\" --exact admin::tests::the_caller_s_lowered_limits_are_set_back_first --test-threads=1 -q")
            .arg(&exe).env(MODE, "1").stdout(std::process::Stdio::null()).status().unwrap();
        assert!(status.success(), "{status}");
        let main = crate::common::source::code(include_str!("mod.rs"));
        let main = main.split("pub fn main(").nth(1).unwrap_or_default();
        assert!(main.find("limits_reset();").is_some_and(|at| main.find("let Some(verb)").is_some_and(|verb| at < verb)), "the caller's limits are not set back before the verb");
    }

    #[test]
    fn a_link_left_where_the_new_file_is_made_is_not_written_through() {
        let dir = std::env::temp_dir().join(format!("trindle-replace-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let victim = dir.join("victim");
        std::fs::write(&victim, "keep").unwrap();
        std::os::unix::fs::symlink(&victim, dir.join("file.trindle-new")).unwrap();
        super::replace(&dir.join("file"), b"new", 0o644).unwrap();
        assert_eq!(std::fs::read_to_string(&victim).unwrap(), "keep");
        assert_eq!(std::fs::read_to_string(dir.join("file")).unwrap(), "new");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_tool_that_stops_before_it_has_its_input_is_not_called_done() {
        let much = "x".repeat(1 << 20);
        let said = super::run(&["true"], Some(&much)).unwrap_err();
        assert!(said.starts_with("true stopped before it had all it needed"), "{said}");
        assert!(super::run(&["sh", "-c", "cat >/dev/null"], Some(&much)).is_ok());
    }

    #[test]
    fn what_deletes_wipes_or_opens_an_account_asks_for_the_password_every_time() {
        use crate::common::shipped_policy::{actions, rule_ids, POLICY, RULES};
        let all = actions(POLICY);
        let shared = all.iter().find(|a| a.id == "org.trindle.admin").expect("the shared action");
        assert_eq!((shared.step.as_deref(), shared.allow_active.as_str()), (None, "auth_admin"), "no answer is kept: a program holding the keys after a password gets nothing from it");
        let who_gets_in = ["add", "password", "admin", "auto-login-on", "hands-keep", "smb-password", "chip-new-password", "chip-move", "chip-reseal", "chip-code", "sharing-setup"];
        for verb in ["delete", "snapshot-delete", "snapshot-restore", "snapshot-forget-set-aside", "home-snapshots-clear", "chip-repair"].into_iter().chain(who_gets_in) {
            let own = all.iter().find(|a| a.step.as_deref() == Some(verb)).unwrap_or_else(|| panic!("{verb} has no action of its own"));
            assert_eq!(own.allow_active, "auth_admin", "{verb} must ask every time");
            assert_eq!((own.allow_any.as_str(), own.allow_inactive.as_str()), ("no", "no"), "{verb} is for the person at the computer alone");
            assert!(own.id.starts_with("org.trindle.admin."), "{}", own.id);
            assert!(crate::common::admin_words::STEPS.contains(&verb), "{verb} is not a step of the helper");
            assert!(!rule_ids(RULES).contains(&own.id), "{} is answered by a rule", own.id);
        }
    }

    #[test]
    fn the_carry_over_is_refused_through_pkexec() {
        let said = super::command("hands-carry", &[], true).expect_err("the carry-over ran for a person's program");
        assert_eq!(said, "trindle-admin: hands-carry is run by the package alone");
    }

    #[test]
    fn auto_update_goes_off_only_with_a_password() {
        use crate::common::shipped_policy::{actions, POLICY, RULES};
        let own = actions(POLICY).into_iter().find(|a| a.step.as_deref() == Some("auto-update")).expect("its own action");
        assert_eq!((own.allow_any.as_str(), own.allow_inactive.as_str(), own.allow_active.as_str()), ("no", "no", "auth_admin"));
        let rule = RULES.split("polkit.addRule(").find(|r| r.contains(&own.id)).and_then(|r| r.split("});").next()).expect("a rule for switching it on");
        assert!(rule.contains("subject.local") && rule.contains("subject.active"), "{rule}");
        let ids: Vec<&str> = rule.split("action.id == \"").skip(1).filter_map(|r| r.split('"').next()).collect();
        assert_eq!(ids, [own.id.as_str(), crate::common::refused::ADMIN_ACTION], "{rule}");
        assert!(rule.contains(r#"line == helper + " auto-update on""#) && rule.matches("Result.YES").count() == 1, "{rule}");
        assert!(!rule.contains("indexOf") && !rule.contains("off"), "only the exact words switch it on: {rule}");
    }

    #[test]
    fn no_yes_is_kept_and_only_own_windows_start_the_helper() {
        use crate::common::shipped_policy::{actions, POLICY};
        let shared = actions(POLICY).into_iter().find(|a| a.id == "org.trindle.admin").expect("the shared action");
        assert_eq!((shared.step.as_deref(), shared.allow_active.as_str()), (None, "auth_admin"), "a second press asks again");
        fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(dir).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() { walk(&p, out) } else if p.extension().is_some_and(|x| x == "rs") { out.push(p) }
            }
        }
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        walk(&src, &mut files);
        let mut starts: Vec<String> = files.iter().filter_map(|f| {
            let text = std::fs::read_to_string(f).ok()?;
            let code: String = text.split("#[cfg(test)]\nmod tests").next()?.lines().filter(|l| !l.trim_start().starts_with("//")).collect();
            let name = f.strip_prefix(&src).ok()?.to_string_lossy().into_owned();
            let pkexec = code.contains("\"pkexec\"") || code.contains("PKEXEC");
            (pkexec && code.contains("admin_helper(") && !name.contains("test") && name != "common/run.rs").then_some(name)
        }).collect();
        starts.sort();
        assert_eq!(starts, ["common/compositor.rs", "common/own_helpers_set.rs", "common/password_ask.rs", "disks/udisks.rs", "mcp/mod.rs", "plugins/permissions.rs", "ring/view/menu.rs",
                            "settings/panels/users.rs", "settings/ui/admin.rs", "store/backup.rs", "store/driver.rs", "store/update_page/system_cards.rs", "store/updates.rs"],
                   "a new place starts the helper: it must start pkexec itself, never for a caller on the bus");
        let methods = |file: &str| -> Vec<String> {
            let text = std::fs::read_to_string(src.join(file)).unwrap();
            text.split("<method name=\"").skip(1).filter_map(|m| m.split('"').next()).map(String::from).collect()
        };
        for file in ["settings/mod.rs", "store/mod.rs", "disks/mod.rs"] {
            assert!(methods(file).iter().all(|m| m == "Show" || m == "Open"), "{file}: {:?}", methods(file));
        }
        assert_eq!(methods("ring/mod.rs"), ["CloseRing", "Start"]);
        assert!(!std::fs::read_to_string(src.join("ring/mod.rs")).unwrap().contains("admin_helper"), "the ring's bus words start no step");
    }

    #[test]
    fn a_share_nearby_asks_no_administrators_password_and_one_further_away_does() {
        let rules = crate::common::shipped_policy::RULES;
        let rule = rules.split("polkit.addRule(").nth(1).and_then(|r| r.split("});").next()).expect("the first rule");
        assert!(!rule.contains(r#"line.indexOf(helper + " smb-mount ") == 0"#), "any address at all goes without a password");
        assert!(rule.contains(r#"var words = line.substring(mount.length).split(" ");"#) && rule.contains("words.length >= 3 && near(words[words.length - 1])"), "{rule}");
        let near_fn = rules.split("function near(at) {").nth(1).and_then(|r| r.split("\n}\n").next()).expect("the nearby test");
        crate::common::needs::programs(&["nodejs"]);
        let tried = ["192.168.1.20", "10.0.0.5", "172.20.1.1", "169.254.3.4", "127.0.0.1", "100.101.102.103", "fd7a:115c:a1e0::5",
            "fd12:3456::1", "fcab::1", "8.8.8.8", "203.0.113.5", "172.32.0.1", "172.15.0.1", "100.128.0.1", "100.63.0.1", "2001:db8::1",
            "11.0.0.1", "010.1.1.1", "0xa.0.0.1", "1e1.0.0.1", "10..1.1", "10.0.0.256", "10.0.0.1.", " 10.0.0.1", "10.0.0.01", "fd:",
            "fcab:", "fd::1", "fc::", "fdab:::", "fdab::1::2", "fe80::1", "::ffff:10.0.0.1", "10.0.0.0x1", "+10.0.0.1", "", "fdab::g"];
        let script = format!("function near(at) {{{near_fn}\n}}\nconsole.log(JSON.stringify({}.map(near)));",
            serde_json::to_string(&tried[..]).unwrap());
        let out = std::process::Command::new("nodejs").args(["-e", &script]).output().unwrap();
        let said: Vec<bool> = serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).expect("the rule runs");
        for (at, near) in tried.iter().zip(said) {
            let rust = at.parse::<std::net::IpAddr>().is_ok_and(|ip| crate::common::smb::own_network(ip) || crate::common::smb::tailnet(ip));
            assert_eq!(near, rust && !at.contains("::ffff:") && !at.starts_with("fe80"), "{at}");
        }
    }

    #[test]
    fn apt_progress_is_half_fetching_and_half_putting_in() {
        let near = |got: Option<f64>, want: f64| got.is_some_and(|g| (g - want).abs() < 0.001);
        assert!(near(super::apt_share("dlstatus:3:50:Retrieving file 3 of 7"), 0.25));
        assert!(near(super::apt_share("pmstatus:libc6:amd64:20:Installing libc6 (amd64)"), 0.6));
        assert!(near(super::apt_share("pmstatus:dpkg-exec:60.0000:Running dpkg"), 0.8));
        assert!(near(super::apt_share("dlstatus:1:250:odd"), 0.5));
        assert_eq!(super::apt_share("Get:1 http://deb.debian.org trixie InRelease"), None);
        assert_eq!(super::apt_share("pmerror:foo:30:it broke"), None);
        assert_eq!(super::apt_share(""), None);
    }
}
