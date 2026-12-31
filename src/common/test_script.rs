//! The one way a test runs a script Trindle ships, whole or a piece cut out of it.

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use crate::toolkit::common::needs;

const PROGRAMS: [&str; 6] = ["/usr", "/bin", "/sbin", "/lib", "/lib32", "/lib64"];
const MADE_UP: [&str; 7] = ["/etc", "/var", "/run", "/boot", "/home", "/root", "/tmp"];
const ALTERNATIVES: &str = "/etc/alternatives";
const PATH: &str = "/usr/bin:/bin";
const SH: &str = "/bin/sh";
const BASH: &str = "/bin/bash";
const BWRAP: &str = "/usr/bin/bwrap";

pub(crate) struct Script {
    scratch: PathBuf,
    words: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    dir: PathBuf,
    source: bool,
}

pub(crate) fn text(scratch: &Path, text: &str) -> Script {
    program(scratch, SH).args(["-c", text, "script"])
}

pub(crate) fn file(scratch: &Path, script: &Path) -> Script {
    let run = program(scratch, SH).arg(script);
    if script.starts_with(scratch) { run } else { run.source() }
}

pub(crate) fn program(scratch: &Path, name: &str) -> Script {
    Script { scratch: scratch.into(), words: vec![name.into()], env: vec![("PATH".into(), PATH.into())], dir: scratch.into(), source: false }
}

impl Script {
    pub(crate) fn bash(mut self) -> Script {
        self.words[0] = BASH.into();
        self
    }

    pub(crate) fn arg(mut self, word: impl AsRef<OsStr>) -> Script {
        self.words.push(word.as_ref().into());
        self
    }

    pub(crate) fn args(self, words: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Script {
        words.into_iter().fold(self, Script::arg)
    }

    pub(crate) fn env(mut self, name: &str, value: impl AsRef<OsStr>) -> Script {
        self.env.push((name.into(), value.as_ref().into()));
        self
    }

    pub(crate) fn stubs(self, bin: &Path) -> Script {
        let path = format!("{}:{PATH}", bin.display());
        self.env("PATH", path)
    }

    pub(crate) fn dir(mut self, dir: &Path) -> Script {
        self.dir = dir.into();
        self
    }

    pub(crate) fn source(mut self) -> Script {
        self.source = true;
        self
    }

    pub(crate) fn output(&self) -> Output {
        // SAFETY: geteuid cannot fail.
        let uid = unsafe { libc::geteuid() };
        ordinary_user(uid);
        own_folder(&self.scratch);
        let out = self.boxed(uid).stdin(Stdio::null()).output().unwrap();
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(!said.starts_with("bwrap: "), "the script was never started: {said}");
        out
    }

    fn boxed(&self, uid: u32) -> Command {
        let mut run = Command::new(needs::file_with(Path::new(BWRAP), "bwrap", "sudo apt install bubblewrap"));
        run.args(["--unshare-all", "--die-with-parent", "--new-session", "--clearenv", "--proc", "/proc", "--dev", "/dev"]);
        for at in PROGRAMS {
            match std::fs::read_link(at) {
                Ok(to) => run.arg("--symlink").arg(to).arg(at),
                Err(_) => run.args(["--ro-bind-try", at, at]),
            };
        }
        for at in MADE_UP {
            run.args(["--tmpfs", at]);
        }
        run.args(["--perms", "0700", "--dir"]).arg(format!("/run/user/{uid}"));
        run.args(["--dir", "/var/tmp", "--ro-bind-try", ALTERNATIVES, ALTERNATIVES]);
        if self.source {
            run.args(["--ro-bind", env!("CARGO_MANIFEST_DIR"), env!("CARGO_MANIFEST_DIR")]);
        }
        run.arg("--bind").args([&self.scratch, &self.scratch]).arg("--chdir").arg(&self.dir);
        for (name, value) in &self.env {
            run.arg("--setenv").args([name, value]);
        }
        run.arg("--").args(&self.words);
        run
    }
}

fn ordinary_user(uid: u32) {
    assert!(uid != 0, "run the tests as an ordinary user: nothing was started");
}

fn own_folder(scratch: &Path) {
    let real = scratch.canonicalize().unwrap_or_else(|e| panic!("{}: {e}", scratch.display()));
    let above = [std::env::temp_dir(), "/tmp".into(), "/var/tmp".into()];
    let above: Vec<PathBuf> = above.iter().filter_map(|a| a.canonicalize().ok()).collect();
    let own = real.is_dir() && !above.contains(&real) && above.iter().any(|a| real.starts_with(a));
    assert!(own, "{} is no test's own folder: nothing was started", scratch.display());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        crate::common::files::private_temp(&format!("box-{name}")).unwrap()
    }

    #[test]
    #[should_panic(expected = "run the tests as an ordinary user")]
    fn root_runs_no_shipped_script() {
        ordinary_user(0);
    }

    #[test]
    fn only_a_tests_own_folder_can_be_written_to() {
        let own = folder("own");
        own_folder(&own);
        let link = own.join("link");
        std::os::unix::fs::symlink("/usr", &link).unwrap();
        for wrong in [Path::new("/"), Path::new("/usr"), Path::new("/tmp"), Path::new(env!("CARGO_MANIFEST_DIR")), &link] {
            assert!(std::panic::catch_unwind(|| own_folder(wrong)).is_err(), "{}", wrong.display());
        }
        std::fs::remove_dir_all(own).unwrap();
    }

    #[test]
    fn a_script_in_the_box_changes_nothing_of_the_computer() {
        let dir = folder("walls");
        let name = format!("trindle-box-{}", std::process::id());
        let places = ["/usr/bin", "/usr/lib", "/etc", "/var", "/var/tmp", "/run", "/boot", "/home", "/tmp"];
        let script = "name=$1; shift\nfor at; do ( : > \"$at/$name\" ) 2>/dev/null && echo \"$at\"; done\n: > kept\n";
        let out = text(&dir, script).arg(&name).args(places).output();
        let written = String::from_utf8_lossy(&out.stdout).into_owned();
        let reached: Vec<&str> = places.into_iter().filter(|p| Path::new(p).join(&name).symlink_metadata().is_ok()).collect();
        for at in ["/tmp", "/var/tmp"] {
            let _ = std::fs::remove_file(Path::new(at).join(&name));
        }
        assert!(reached.is_empty(), "the script wrote to the computer's own {reached:?}");
        assert_eq!(written.lines().collect::<Vec<_>>(), places[2..], "all but the programs is made up, and theirs to write to");
        assert!(dir.join("kept").is_file(), "the test's own folder is kept");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_script_in_the_box_reaches_no_service_bus_package_or_network() {
        needs::programs(&["systemctl", "busctl"]);
        let dir = folder("reach");
        let script = "echo \"manager $(systemctl is-system-running 2>/dev/null)\"\nbusctl --system list >/dev/null 2>&1 && echo 'the bus'\n\
                      for f in /run/systemd /run/dbus /run/user/$(id -u)/bus /var/run/dbus /var/lib/dpkg/status /etc/passwd /sys/class; do [ -e $f ] && echo $f; done\n\
                      sed 1,2d /proc/net/dev | grep -v ' *lo:'\necho \"home ${HOME-none}, ${CARGO_MANIFEST_DIR-none}, $GIVEN\"\n\
                      set -- /proc/[0-9]*; [ $# -lt 9 ] || echo 'other programs'\n";
        let out = text(&dir, script).env("GIVEN", "given").output();
        let said = String::from_utf8_lossy(&out.stdout).into_owned();
        assert_eq!(said.lines().collect::<Vec<_>>(), ["manager offline", "home none, none, given"]);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn stand_ins_come_first_and_the_scripts_own_end_is_told() {
        let dir = folder("stubs");
        std::fs::create_dir(dir.join("bin")).unwrap();
        crate::common::test_tmp::write_program(dir.join("bin/systemctl"), "#!/bin/sh\necho \"stand-in $*\"\n");
        let out = text(&dir, "systemctl stop \"$1\"; exit 7").arg("x").stubs(&dir.join("bin")).output();
        assert_eq!((out.status.code(), &*String::from_utf8_lossy(&out.stdout)), (Some(7), "stand-in stop x\n"));
        assert!(std::panic::catch_unwind(|| program(&dir, "trindle-not-a-program").output()).is_err(), "what never started is no script's failure");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
