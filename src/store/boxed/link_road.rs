//! What a box is shown so that its programs' links go out by `links.rs`.

use std::io::{Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::link_opener::HANDLES;
use super::link_rules::is_local;
use super::links::{Answer, SOCKET};
use super::start::Host;
use super::walls::real_dir;

pub const PART: &str = "trindle-box-link";
pub const PART_AT: &str = "/run/trindle-box-link";
pub const ROAD_AT: &str = "/run/trindle-box-links";
const OWN_AT: &str = "/run/trindle-box-xdg-open";
const XDG_OPEN: &str = "usr/bin/xdg-open";

const NAMES: [&str; 5] = ["xdg-open", "x-www-browser", "www-browser", "gnome-www-browser", "sensible-browser"];
const FILES_FIRST: &str = "case \"$*\" in *:*) ;; *) [ -x /run/trindle-box-xdg-open ] && unset BROWSER && exec /run/trindle-box-xdg-open \"$@\";; esac\n";
const LAUNCHER: &str = "trindle-open-link.desktop";
const LIST: &str = "trindle-mimeapps.list";
const HANDED_BACK: &str = "TRINDLE_LINK_HANDED_BACK";
const FAILED: i32 = 4;
const NO_TOOL: i32 = 3;

pub fn make(to: &Path, host: &Host, kinds: &[String]) -> std::io::Result<()> {
    let (bin, apps) = (to.join("bin"), to.join("applications"));
    std::fs::create_dir_all(&bin)?;
    std::fs::create_dir_all(&apps)?;
    let part = host.run(PART_AT).join(" ");
    for name in NAMES {
        let text = format!("#!/bin/sh\n{}LD_PRELOAD= exec {part} {name} \"$@\"\n", if name == "xdg-open" { FILES_FIRST } else { "" });
        std::fs::OpenOptions::new().write(true).create_new(true).mode(0o755).open(bin.join(name))?.write_all(text.as_bytes())?;
    }
    let all: String = kinds.iter().fold(String::new(), |all, k| all + HANDLES + k + ";");
    std::fs::write(apps.join(LAUNCHER), format!("[Desktop Entry]\nType=Application\nName=Open link\nNoDisplay=true\nExec={ROAD_AT}/bin/xdg-open %u\nMimeType={all}\n"))?;
    std::fs::write(apps.join(LIST), list(kinds))
}

fn list(kinds: &[String]) -> String {
    kinds.iter().fold("[Default Applications]\n".to_string(), |all, k| all + &format!("{HANDLES}{k}={LAUNCHER}\n"))
}

pub fn put_list(box_home: &Path, kinds: &[String]) -> std::io::Result<()> {
    let settings = box_home.join(".config");
    match std::fs::create_dir(&settings) {
        Err(e) if e.kind() != std::io::ErrorKind::AlreadyExists => return Err(e),
        _ => {}
    }
    let place = Path::new(".config").join(LIST);
    let fd = super::opened::open_beneath(box_home, &place, libc::O_RDWR | libc::O_CREAT | libc::O_NONBLOCK).ok_or_else(std::io::Error::last_os_error)?;
    let mut file = std::fs::File::from(fd);
    let m = file.metadata()?;
    if !m.is_file() || m.nlink() != 1 {
        return Err(std::io::ErrorKind::InvalidInput.into());
    }
    file.set_len(0)?;
    file.write_all(list(kinds).as_bytes())
}

pub fn walls(road: &str, exe: &str, files: &Path) -> Vec<String> {
    let mut args: Vec<String> = Vec::new();
    let mut add = |more: &[&str]| args.extend(more.iter().map(|s| s.to_string()));
    add(&["--ro-bind", exe, PART_AT, "--ro-bind", road, ROAD_AT]);
    if let Some(own) = own_xdg_open(files) {
        add(&["--ro-bind", &own.to_string_lossy(), OWN_AT, "--ro-bind", &format!("{road}/bin/xdg-open"), &format!("/{XDG_OPEN}")]);
    }
    let of = |name: &str, usual: &str| std::env::var(name).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| usual.into());
    add(&["--setenv", "PATH", &format!("{ROAD_AT}/bin:{}", of("PATH", "/usr/local/bin:/usr/bin:/bin")),
          "--setenv", "XDG_DATA_DIRS", &format!("{ROAD_AT}:{}", of("XDG_DATA_DIRS", "/usr/local/share:/usr/share")),
          "--setenv", "BROWSER", &format!("{ROAD_AT}/bin/x-www-browser")]);
    args
}

fn own_xdg_open(files: &Path) -> Option<PathBuf> {
    let plain = |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_file());
    let nothing = |p: &Path| std::fs::symlink_metadata(p).is_err();
    let (usr, bin, own) = (files.join("usr"), files.join("usr/bin"), files.join(XDG_OPEN));
    if [&usr, &bin].iter().any(|d| !nothing(d) && !real_dir(d)) || !nothing(&own) && !plain(&own) {
        return None;
    }
    [own, Path::new("/").join(XDG_OPEN)].into_iter().find(|p| plain(p))
}

pub fn main(args: &[String]) -> i32 {
    let (Some(name), words) = (args.get(1), args.get(2..).unwrap_or_default()) else { return NO_TOOL };
    let links: Vec<&String> = words.iter().filter(|w| !is_local(w)).collect();
    if links.is_empty() {
        return own(name, words);
    }
    let back = std::env::var(HANDED_BACK).ok();
    let mut failed = false;
    for word in words.iter().filter(|w| !w.starts_with('-')) {
        let code = match is_local(word) {
            true => own_command(name).and_then(|mut c| c.arg(word).status().ok()).and_then(|s| s.code()).unwrap_or(FAILED),
            false if back.as_ref() == Some(word) => FAILED,
            false => match asked(Path::new(ROAD_AT), word) {
                Answer::Opened => 0,
                Answer::Inside => own_command("xdg-open").and_then(|mut c| c.arg(word).env(HANDED_BACK, word).status().ok()).and_then(|s| s.code()).unwrap_or(FAILED),
                Answer::Failed => FAILED,
            },
        };
        failed |= code != 0;
    }
    if failed { FAILED } else { 0 }
}

pub fn asked(road: &Path, link: &str) -> Answer {
    let pass = std::env::var("XDG_ACTIVATION_TOKEN").unwrap_or_default();
    let said = || -> std::io::Result<u8> {
        let mut out = UnixStream::connect(road.join(SOCKET))?;
        out.write_all(format!("{}\n{link}", pass.replace('\n', "")).as_bytes())?;
        out.shutdown(std::net::Shutdown::Write)?;
        let mut answer = [0u8];
        out.read_exact(&mut answer)?;
        Ok(answer[0])
    };
    match said() {
        Ok(b) if b == Answer::Opened as u8 => Answer::Opened,
        Ok(b) if b == Answer::Inside as u8 => Answer::Inside,
        _ => Answer::Failed,
    }
}

fn own_command(name: &str) -> Option<Command> {
    let kept = Path::new(OWN_AT);
    let found = || std::env::split_paths(&std::env::var_os("PATH")?).filter(|p| !p.starts_with(ROAD_AT)).map(|d| d.join(name)).find(|p| p.is_file());
    let program = if name == "xdg-open" && kept.is_file() { kept.to_path_buf() } else { found()? };
    let mut c = Command::new(program);
    c.env_remove("BROWSER");
    Some(c)
}

fn own(name: &str, words: &[String]) -> i32 {
    let Some(mut c) = own_command(name) else { return NO_TOOL };
    eprintln!("{name}: {}", c.args(words).exec());
    NO_TOOL
}
