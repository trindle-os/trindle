//! The step that sends one person straight to their desktop at start-up, through greetd's `initial_session`.

use super::{at, kept, replace, Outcome};
use super::accounts::{regular_user, valid_name};
use crate::toolkit::t;

const CONFIG: &str = "/etc/trindle/greetd.toml";
const BEGIN: &str = "# trindle-auto-login: begin";
const END: &str = "# trindle-auto-login: end";

pub(crate) fn block(name: &str) -> String {
    format!("{BEGIN}\n[initial_session]\ncommand = \"{}\"\nuser = \"{name}\"\n{END}\n", crate::common::SESSION_CMD)
}

fn without_block(text: &str) -> String {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let Some(b) = lines.iter().position(|l| l.trim_end() == BEGIN) else { return text.to_string() };
    let e = lines[b..].iter().position(|l| l.trim_end() == END).map_or(lines.len(), |i| b + i + 1);
    let start = if b > 0 && lines[b - 1].trim().is_empty() { b - 1 } else { b };
    [&lines[..start], &lines[e..]].concat().concat()
}

pub(crate) fn user_in(text: &str) -> Option<String> {
    let lines: Vec<&str> = text.lines().collect();
    let b = lines.iter().position(|l| l.trim_end() == BEGIN)?;
    lines[b..].iter().take_while(|l| l.trim_end() != END)
        .find_map(|l| l.strip_prefix("user = \"")?.strip_suffix('"')).map(str::to_string)
}

pub fn auto_login_user() -> Option<String> {
    user_in(&std::fs::read_to_string(at(CONFIG)).ok()?)
}

fn usable_shell(shell: &str) -> bool {
    !shell.is_empty() && !shell.ends_with("nologin") && !shell.ends_with("false")
}

fn shell_of(name: &str) -> String {
    let Ok(c) = std::ffi::CString::new(name) else { return String::new() };
    // SAFETY: getpwnam returns null or an entry whose shell is a NUL-terminated string, copied before anything else
    // reads the database.
    unsafe {
        let p = libc::getpwnam(c.as_ptr());
        if p.is_null() || (*p).pw_shell.is_null() { String::new() } else { std::ffi::CStr::from_ptr((*p).pw_shell).to_string_lossy().to_string() }
    }
}

fn login_account(name: &str) -> Outcome {
    regular_user(name)?;
    let uid = crate::common::files::uid_of(name).unwrap_or(0);
    if !crate::common::ORDINARY_UIDS.contains(&uid) {
        return Err(t!("admin-user-system", name = name));
    }
    if !usable_shell(&shell_of(name)) {
        return Err(t!("admin-autologin-no-shell", name = name));
    }
    Ok(())
}

pub(super) fn auto_login_on(args: &[String]) -> Outcome {
    let [name] = args else { return Err("usage: trindle-admin auto-login-on NAME".into()) };
    valid_name(name)?;
    login_account(name)?;
    turn_on(name)
}

pub(super) fn auto_login(args: &[String]) -> Outcome {
    let [name, no] = args else { return Err("usage: trindle-admin auto-login NAME no".into()) };
    if no != "no" {
        return Err("usage: trindle-admin auto-login NAME no".into());
    }
    valid_name(name)?;
    turn_off(name)
}

fn turn_on(name: &str) -> Outcome {
    let path = at(CONFIG);
    let text = without_block(&kept(&path)?);
    if !text.lines().any(|l| l.trim() == "[default_session]") {
        return Err(t!("admin-autologin-no-config").into());
    }
    if text.lines().any(|l| l.trim() == "[initial_session]") {
        return Err(t!("admin-autologin-other").into());
    }
    let gap = if text.ends_with('\n') { "\n" } else { "\n\n" };
    replace(&path, format!("{text}{gap}{}", block(name)).as_bytes(), 0o644)
}

pub(super) fn turn_off(name: &str) -> Outcome {
    let path = at(CONFIG);
    let text = kept(&path)?;
    if user_in(&text).as_deref() != Some(name) {
        return Ok(());
    }
    replace(&path, without_block(&text).as_bytes(), 0o644)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin::stand_in::StandIn;

    const SHIPPED: &str = include_str!("../../system/greetd/greetd.toml");

    fn said(a: &[&str]) -> Outcome {
        auto_login(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    fn said_on(a: &[&str]) -> Outcome {
        auto_login_on(&a.iter().map(|s| s.to_string()).collect::<Vec<_>>())
    }

    fn file(s: &StandIn) -> String {
        std::fs::read_to_string(s.path(CONFIG)).unwrap()
    }

    #[test]
    fn on_adds_one_block_and_off_gives_back_the_shipped_file_exactly() {
        let s = StandIn::all_well("autologin-restore");
        s.write(CONFIG, SHIPPED.as_bytes());
        turn_on("john").unwrap();
        let on = file(&s);
        assert!(on.starts_with(SHIPPED) && on.ends_with(&block("john")), "{on}");
        assert_eq!(user_in(&on).as_deref(), Some("john"));
        turn_off("john").unwrap();
        assert_eq!(file(&s), SHIPPED);
        assert!(!s.path("/etc/trindle/greetd.trindle-new").exists());
    }

    #[test]
    fn the_file_is_world_readable_and_the_block_starts_the_same_session_as_the_login_screen() {
        use std::os::unix::fs::PermissionsExt;
        let s = StandIn::all_well("autologin-mode");
        s.write(CONFIG, SHIPPED.as_bytes());
        turn_on("john").unwrap();
        assert_eq!(std::fs::metadata(s.path(CONFIG)).unwrap().permissions().mode() & 0o777, 0o644);
        assert!(block("john").contains(&format!("command = \"{}\"", crate::common::SESSION_CMD)));
    }

    #[test]
    fn only_one_person_is_on_and_off_for_someone_else_changes_nothing() {
        let s = StandIn::all_well("autologin-one");
        s.write(CONFIG, SHIPPED.as_bytes());
        turn_on("john").unwrap();
        turn_on("jane").unwrap();
        assert_eq!(user_in(&file(&s)).as_deref(), Some("jane"));
        assert_eq!(file(&s).matches("[initial_session]").count(), 1);
        turn_off("john").unwrap();
        assert_eq!(user_in(&file(&s)).as_deref(), Some("jane"));
        turn_off("jane").unwrap();
        assert_eq!(file(&s), SHIPPED);
    }

    #[test]
    fn a_file_with_its_own_initial_session_or_none_at_all_is_left_alone_and_said() {
        let s = StandIn::all_well("autologin-refuse");
        let stick = format!("{SHIPPED}\n[initial_session]\ncommand = \"x\"\nuser = \"trindle\"\n");
        s.write(CONFIG, stick.as_bytes());
        assert_eq!(turn_on("john").unwrap_err(), t!("admin-autologin-other").to_string());
        assert_eq!(file(&s), stick);
        std::fs::remove_file(s.path(CONFIG)).unwrap();
        assert_eq!(turn_on("john").unwrap_err(), t!("admin-autologin-no-config").to_string());
        assert!(!s.path(CONFIG).exists());
        assert!(turn_off("john").is_ok());
    }

    #[test]
    fn the_helper_checks_the_person_itself() {
        let s = StandIn::all_well("autologin-names");
        s.write(CONFIG, SHIPPED.as_bytes());
        for bad in ["root", "Root", "a\nroot", "", "nobody-here-at-all", "../x"] {
            assert!(said_on(&[bad]).is_err(), "{bad:?}");
        }
        assert!(said(&["john"]).is_err() && said(&["john", "maybe"]).is_err() && said(&["a", "b", "no"]).is_err());
        assert!(said_on(&[]).is_err() && said_on(&["john", "yes"]).is_err());
        assert_eq!(file(&s), SHIPPED);
        assert!(usable_shell("/bin/bash") && !usable_shell("/usr/sbin/nologin") && !usable_shell("/bin/false") && !usable_shell(""));
    }

    #[test]
    fn the_shared_action_cannot_turn_automatic_login_on() {
        let s = StandIn::all_well("autologin-yes");
        s.write(CONFIG, SHIPPED.as_bytes());
        assert!(said(&["john", "yes"]).is_err());
        assert_eq!(file(&s), SHIPPED);
    }

    #[test]
    fn deleting_the_person_takes_their_automatic_login_with_them() {
        let s = StandIn::all_well("autologin-delete");
        s.write(CONFIG, SHIPPED.as_bytes());
        turn_on("john").unwrap();
        crate::admin::accounts::delete_checked("john").unwrap();
        assert_eq!(file(&s), SHIPPED);
    }
}
