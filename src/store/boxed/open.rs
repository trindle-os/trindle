//! Running a program the person turned the sandbox off for.

use std::fs::File;
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::walls::laid;

const SESSION: [&str; 9] = ["DBUS_SESSION_BUS_ADDRESS", "WAYLAND_DISPLAY", "DISPLAY", "XAUTHORITY", "XDG_RUNTIME_DIR", "XDG_ACTIVATION_TOKEN",
    "DESKTOP_STARTUP_ID", "XDG_SESSION_ID", "XDG_DATA_HOME"];

pub fn environment(host: &[(String, String)]) -> Vec<(String, String)> {
    let mut env = crate::store::fence::clean_env(host);
    env.extend(host.iter().filter(|(k, _)| SESSION.contains(&k.as_str())).cloned());
    env
}

pub fn arguments(at: &Path, mounts: &[std::path::PathBuf], command: &[String]) -> Vec<String> {
    let files = at.join("files");
    let mut args: Vec<String> = ["--die-with-parent", "--dev-bind", "/", "/"].map(String::from).into();
    args.extend(laid(&files, mounts));
    args.push("--".to_string());
    args.extend(command.iter().cloned());
    args
}

pub fn package(at: &Path, command: &[String]) -> i32 {
    let (env, mounts) = (environment(&std::env::vars().collect::<Vec<_>>()), super::layers::mounted());
    let within = |command: &[String]| {
        let mut c = Command::new(crate::common::system_programs::BWRAP);
        c.args(arguments(at, &mounts, command)).env_clear().envs(env.iter().cloned());
        c
    };
    let Some(run) = super::run::RunFolder::make(&at.file_name().unwrap_or_default().to_string_lossy()) else { return 1 };
    let told = super::lists::made_in(&at.join("files"), &run.0, within);
    super::run::code_of(within(command).envs(told).spawn())
}

const COPIES: &str = "trindle/open-runs";

pub struct Still {
    _run: super::run::RunFolder,
    pub file: PathBuf,
}

impl Still {
    pub fn of(image: &File, data: &Path, id: &str) -> std::io::Result<Still> {
        let run = super::run::RunFolder::make_in(&data.join(COPIES), id).ok_or(std::io::ErrorKind::Other)?;
        let file = run.0.join("image");
        let from = File::open(format!("/proc/self/fd/{}", image.as_raw_fd()))?;
        crate::common::gentle::copy_file_whole(from, std::fs::OpenOptions::new().write(true).create_new(true).mode(0o700).open(&file)?)?;
        Ok(Still { _run: run, file })
    }
}

pub fn image(program: &Path, args: &[String]) -> i32 {
    let host: Vec<(String, String)> = std::env::vars().collect();
    let mut c = Command::new(program);
    c.args(args).env_clear().envs(environment(&host)).env("APPIMAGE_EXTRACT_AND_RUN", "1");
    super::run::code_of(c.spawn())
}

#[cfg(test)]
#[path = "open_tests.rs"]
mod tests;
