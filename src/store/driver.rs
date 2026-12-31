//! A driver or a background service from a .deb file, in Apps.

use std::io::Read;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::admin::driver::{AGAIN, LEFT, NO_SNAPSHOT};
use crate::common::driver::look::{leaving_now, look, secure_boot, Computer, Plan, SecureBoot};
use crate::common::driver::{plain, plan, record, NAME_MOST};
use crate::common::{key_enrolment, run, system_programs::PKEXEC};
use crate::ring::bar::{in_reading_order, right_to_left};
use crate::toolkit::t;
use crate::toolkit::theme;
use crate::toolkit::widget::{card, column, label, main_word, note, page_title, row, Length, Node, Tone};

const ANSWER_MOST: u64 = 32 << 20;
const ANSWER_SECONDS: &str = "300";
const DPKG: &str = "/var/lib/dpkg";
const LAST_LINES: usize = 12;
const ROW_LINES: usize = 4;
const LINE_MOST: usize = 200;
static LEFT_BEHIND: AtomicBool = AtomicBool::new(false);

#[derive(Clone, Debug)]
pub struct Seen {
    pub plan: Plan,
    pub sha: String,
    pub place: String,
    pub snapshot: bool,
    pub secure: Option<SecureBoot>,
    pub changed: bool,
}

#[derive(Debug, PartialEq)]
pub enum Stopped {
    Again,
    NoSnapshot,
    Failed(Failure),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Failure {
    pub why: String,
    pub words: String,
}

impl From<String> for Failure {
    fn from(why: String) -> Failure {
        Failure { why, words: String::new() }
    }
}

fn failure(code: Option<i32>, err: &str) -> Failure {
    if matches!(code, Some(126 | 127)) {
        return run::admin_error(err).into();
    }
    let (words, why) = err.trim_end().rsplit_once('\n').unwrap_or(("", err));
    Failure { why: run::admin_error(why), words: crate::common::more::clean_error(words) }
}

fn answer(argv: &[&str]) -> Result<String, String> {
    let mut child = Command::new("timeout").arg(ANSWER_SECONDS).args(argv).env("LC_ALL", "C")
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    if let Some(pipe) = child.stdout.take() {
        pipe.take(ANSWER_MOST).read_to_end(&mut out).map_err(|e| e.to_string())?;
    }
    let ended = child.wait_with_output().map_err(|e| e.to_string())?;
    if ended.status.success() {
        Ok(String::from_utf8_lossy(&out).into_owned())
    } else {
        Err(String::from_utf8_lossy(&ended.stderr).trim().to_string())
    }
}

fn helper(args: &[&str], input: Stdio) -> Result<(bool, String, Failure), String> {
    let out = Command::new(PKEXEC).arg(run::admin_helper()).args(args).stdin(input).output().map_err(|e| e.to_string())?;
    let said = failure(out.status.code(), &String::from_utf8_lossy(&out.stderr));
    if !out.status.success() && !said.words.is_empty() {
        eprintln!("{}\n{}", said.words, said.why);
    }
    Ok((out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned(), said))
}

pub fn read(file: &Path) -> Result<Seen, String> {
    let handed = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(file)
        .map_err(|_| t!("store-driver-not-regular").to_string())?;
    let (ok, out, said) = helper(&["driver-take"], handed.into())?;
    if !ok {
        return Err(said.why);
    }
    let sha = out.trim().to_string();
    // SAFETY: asks the kernel for this process's own user id; it cannot fail.
    let (deb, from) = record::held(unsafe { libc::getuid() });
    let status = plan::status_in(Path::new(DPKG)).map_err(|e| e.to_string())?;
    let computer = Computer { status: &status, info: Path::new("/var/lib/dpkg/info") };
    let plan = look(&mut |argv| answer(argv), &deb, &computer).map_err(|no| no.words())?;
    let place = std::fs::read_to_string(from).map_err(|e| e.to_string())?;
    let secure = secure_boot(key_enrolment::secure_boot(), &plan.holds, key_approved());
    Ok(Seen { plan, sha, place, snapshot: Path::new("/etc/snapper/configs/root").exists(), secure, changed: false })
}

fn key_approved() -> bool {
    let argv = key_enrolment::test_command(key_enrolment::DKMS_KEY);
    Command::new("timeout").arg(ANSWER_SECONDS).args(argv).env("LC_ALL", "C").output()
        .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("is already enrolled"))
}

pub fn install(seen: &Seen, without_snapshot: bool) -> Result<(), Stopped> {
    let print = seen.plan.fingerprint(&seen.sha);
    let mut args = vec!["driver-install", seen.plan.package.as_str(), seen.place.as_str(), seen.sha.as_str(), print.as_str()];
    if without_snapshot {
        args.push("no-snapshot");
    }
    let (ok, out, said) = helper(&args, Stdio::null()).map_err(|e| Stopped::Failed(e.into()))?;
    outcome(ok, &out, said)
}

fn outcome(ok: bool, out: &str, said: Failure) -> Result<(), Stopped> {
    if ok {
        Ok(())
    } else if out.lines().any(|l| l == AGAIN) {
        Err(Stopped::Again)
    } else if out.lines().any(|l| l == NO_SNAPSHOT) {
        Err(Stopped::NoSnapshot)
    } else {
        Err(Stopped::Failed(said))
    }
}

pub fn uninstall(package: &str) -> Result<(), String> {
    let (ok, out, said) = helper(&["driver-remove", package], Stdio::null())?;
    LEFT_BEHIND.store(out.lines().any(|l| l == LEFT), Ordering::Relaxed);
    if ok { Ok(()) } else { Err([said.why, last_lines(&said.words, ROW_LINES)].join("\n").trim_end().to_string()) }
}

fn last_lines(words: &str, most: usize) -> String {
    let all: Vec<&str> = words.lines().collect();
    all[all.len().saturating_sub(most)..].iter().map(|l| plain(l, LINE_MOST)).collect::<Vec<_>>().join("\n")
}

pub fn after_removal(entry: &record::Installed) -> Option<String> {
    let mut said = Vec::new();
    if LEFT_BEHIND.swap(false, Ordering::Relaxed) {
        said.push(t!("store-driver-left").to_string());
    }
    if entry.holds.driver || entry.holds.kernel {
        said.push(t!("store-driver-restart").to_string());
    }
    (!said.is_empty()).then(|| said.join(" "))
}

pub fn listed() -> Vec<record::Installed> {
    let status = plan::status_in(Path::new(DPKG)).unwrap_or_default();
    still_there(record::read(Path::new(record::LIST)).unwrap_or_default(), &status)
}

fn still_there(mut all: Vec<record::Installed>, status: &str) -> Vec<record::Installed> {
    let have = plan::installed(status);
    all.retain(|i| !i.done || have.contains_key(&i.package));
    all
}

pub fn leaving(entry: &record::Installed) -> plan::Leaving {
    let status = plan::status_in(Path::new(DPKG)).unwrap_or_default();
    leaving_now(&mut |argv| answer(argv), entry, &status, Path::new("/usr/src"))
}

fn staying(stays: &[String]) -> Option<String> {
    let headers = |n: &str| n.starts_with("linux-headers") || n.starts_with("linux-kbuild");
    let mut what: Vec<String> = stays.iter().filter(|n| !headers(n)).map(|n| plain(n, NAME_MOST)).collect();
    if stays.iter().any(|n| headers(n)) {
        what.insert(0, t!("store-driver-stays-headers").to_string());
    }
    (!what.is_empty()).then(|| t!("store-driver-stays", what = what.join(", ")))
}

pub fn uninstall_card<M: Clone + 'static>(entry: &record::Installed, leaving: &plan::Leaving, turn: u32, cancel: M, go: M) -> Node<M> {
    let count = leaving.go.len();
    let what = match (entry.holds.driver, entry.holds.service) {
        (true, true) => t!("store-driver-un-both", count = count),
        (false, true) => t!("store-driver-un-service", count = count),
        _ => t!("store-driver-un-driver", count = count),
    };
    let buttons = row(vec![
        main_word(t!("store-driver-cancel")).on_press(cancel.clone()).key("driver-keep"),
        crate::store::look::brought_into_view(main_word(t!("store-driver-uninstall")).on_press(go).key("driver-uninstall"), turn),
    ]).gap(theme::sheet().gap).wraps();
    let mut lines = vec![crate::toolkit::widget::form_label(t!("store-driver-un-ask", name = &entry.name)), note(what)];
    lines.extend(staying(&leaving.stays).map(note));
    lines.push(buttons);
    card(column(lines)
        .gap(theme::sheet().gap).width(Length::Fill)).on_escape(cancel)
}

#[derive(Clone, Debug)]
pub enum Ask {
    Reading,
    Warning(Box<Seen>),
    Installing(Box<Seen>),
    NoSnapshot(Box<Seen>),
    Done(Box<Seen>),
    Failed(Failure),
}

fn line<M: Clone + 'static>(what: &str, is: String, mirrored: bool) -> Node<M> {
    let is = if mirrored { ['\u{200F}', '\u{2068}'].into_iter().chain(is.chars()).chain(['\u{2069}']).collect() } else { is };
    row(in_reading_order(vec![label(what.to_string()), note(is).width(Length::Fill)], mirrored)).gap(theme::sheet().gap)
}

fn rows<M: Clone + 'static>(seen: &Seen, file: &str, mirrored: bool) -> Node<M> {
    let p = &seen.plan;
    let removes = if p.removes.is_empty() {
        t!("store-driver-nothing").to_string()
    } else {
        p.removes.iter().map(|(n, v)| plain(&format!("{n} {v}"), NAME_MOST)).collect::<Vec<_>>().join(", ")
    };
    let snapshot = if seen.snapshot { t!("store-driver-snapshot-made") } else { t!("store-driver-snapshot-none") };
    let updates = if p.holds.source { t!("store-driver-updates-source") } else { t!("store-driver-updates-none") };
    card(column(vec![
        line(t!("store-driver-row-file"), plain(file, NAME_MOST), mirrored),
        line(t!("store-driver-row-holds"), p.holds.words().join(", "), mirrored),
        line(t!("store-driver-row-also"), t!("store-driver-also", count = p.also.len()), mirrored),
        line(t!("store-driver-row-removes"), removes, mirrored),
        line(t!("store-driver-row-snapshot"), snapshot.to_string(), mirrored),
        line(t!("store-driver-row-updates"), updates.to_string(), mirrored),
    ]).gap(theme::sheet().gap))
}

fn buttons<M: Clone + 'static>(cancel: M, go: Option<M>) -> Node<M> {
    let mut all = vec![main_word(t!("store-driver-cancel")).on_press(cancel).key("driver-cancel")];
    all.extend(go.map(|go| main_word(t!("store-driver-go")).on_press(go).key("driver-go")));
    row(all).gap(theme::sheet().gap).wraps()
}

pub fn view<M: Clone + 'static>(ask: &Ask, file: &str, cancel: M, go: M, done: (M, M), more: &dyn Fn(String) -> M) -> Node<M> {
    let k = theme::sheet();
    let items = match ask {
        Ask::Reading => vec![note(t!("store-driver-reading")), buttons(cancel, None)],
        Ask::Installing(seen) => vec![page_title(seen.plan.name.clone()).cut(), note(t!("store-driver-installing"))],
        Ask::Failed(failed) => failed_items(failed, cancel, more),
        Ask::Done(seen) => finished(&seen.plan, done),
        Ask::NoSnapshot(_) => vec![note(t!("store-driver-no-snapshot")).tone(Tone::Problem), buttons(cancel, Some(go))],
        Ask::Warning(seen) => warning(seen, file, cancel, go),
    };
    let page = column(items).gap(k.gap).padding(k.page_padding);
    crate::toolkit::widget::scroll("driver", page)
}

fn failed_items<M: Clone + 'static>(failed: &Failure, cancel: M, more: &dyn Fn(String) -> M) -> Vec<Node<M>> {
    let whole = [failed.words.as_str(), failed.why.as_str()].join("\n");
    let mut items = vec![crate::store::help::red(failed.why.clone(), more(whole.trim().to_string())), buttons(cancel, None)];
    let last = last_lines(&failed.words, LAST_LINES);
    items.extend((!last.is_empty()).then(|| note(last)));
    items
}

fn finished<M: Clone + 'static>(plan: &Plan, (close, restart): (M, M)) -> Vec<Node<M>> {
    let wanted = plan.holds.driver || plan.holds.kernel;
    let mut items = vec![note(t!("store-driver-installed", name = &plan.name))];
    items.extend(wanted.then(|| note(t!("store-driver-restart"))));
    let mut all = vec![main_word(t!("ring-close")).on_press(close).key("driver-close").first().grab(1)];
    all.extend(wanted.then(|| main_word(t!("store-upd-restart-now")).on_press(restart).key("driver-restart")));
    items.push(row(all).gap(theme::sheet().gap).wraps());
    items
}

fn warning<M: Clone + 'static>(seen: &Seen, file: &str, cancel: M, go: M) -> Vec<Node<M>> {
    let h = &seen.plan.holds;
    let words = match (h.driver, h.service) {
        (true, true) => t!("store-driver-warning-both"),
        (false, true) => t!("store-driver-warning-service"),
        _ => t!("store-driver-warning-driver"),
    };
    let mut items = vec![page_title(t!("store-driver-ask", name = &seen.plan.name)), note(words), rows(seen, file, right_to_left(&crate::toolkit::lang::in_use()))];
    items.extend(seen.secure.map(|s| {
        let why = match s {
            SecureBoot::KeyNotApproved => t!("store-driver-secure-key"),
            SecureBoot::MayNotLoad => t!("store-driver-secure-module"),
        };
        note(why).tone(Tone::Problem)
    }));
    items.extend(seen.changed.then(|| note(t!("store-driver-changed")).tone(Tone::Warn)));
    items.push(buttons(cancel, Some(go)));
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::driver::Holds;

    fn seen() -> Seen {
        let holds = Holds { driver: true, service: true, kernel: true, ..Holds::default() };
        let plan = Plan { package: "printer-x".into(), version: "2.1".into(), name: "Example Printer".into(), holds,
                          also: vec![("dkms".into(), "3".into()), ("make".into(), "4".into())], removes: vec![("old-x".into(), "1.0".into())], headers: None };
        Seen { plan, sha: "abc".into(), place: "printer-x.deb".into(), snapshot: false, secure: Some(SecureBoot::KeyNotApproved), changed: false }
    }

    fn words(ask: &Ask) -> String {
        view(ask, "printer-x.deb", 1, 2, (3, 4), &|_| 5).said().join(" | ")
    }

    #[test]
    fn the_warning_names_what_goes_and_says_nothing_updates_it() {
        let said = words(&Ask::Warning(Box::new(seen())));
        for want in ["Example Printer", "Driver, Background service", "2 packages from Debian", "old-x 1.0", "Not available", "None", "Secure Boot"] {
            assert!(said.contains(want), "{want}: {said}");
        }
    }

    #[test]
    fn a_package_with_its_own_source_says_updates_come_from_it() {
        let mut with = seen();
        with.plan.holds.source = true;
        let said = words(&Ask::Warning(Box::new(with)));
        assert!(said.contains("From its own source") && !said.contains("None"), "{said}");
    }

    #[test]
    fn uninstall_says_what_goes_and_how_many_came_with_it() {
        let entry = record::Installed { name: "Example Printer".into(), came: vec!["a".into(), "b".into()], holds: seen().plan.holds, ..Default::default() };
        let leaving = plan::Leaving { go: vec!["a".into(), "b".into()], stays: vec!["linux-headers-1-amd64".into(), "linux-kbuild-1".into(), "make".into()] };
        let said = uninstall_card(&entry, &leaving, 1, 1, 2).said().join(" | ");
        assert!(said.contains("Example Printer") && said.contains("its background service and 2 packages"), "{said}");
        assert!(said.contains("Stays: Linux headers, make"), "{said}");
    }

    #[test]
    fn what_the_helper_printed_says_how_it_stopped() {
        assert_eq!(outcome(true, "", Failure::default()), Ok(()));
        assert_eq!(outcome(false, AGAIN, "x".to_string().into()), Err(Stopped::Again));
        assert_eq!(outcome(false, NO_SNAPSHOT, "x".to_string().into()), Err(Stopped::NoSnapshot));
        assert_eq!(outcome(false, "progress 1", "x".to_string().into()), Err(Stopped::Failed("x".to_string().into())));
    }

    #[test]
    fn a_failure_shows_the_reason_and_the_last_lines_before_it() {
        let err = "one\ntwo\ndpkg: error processing package printer-x (--configure):\nprinter-x was not installed. It said no.\n";
        let failed = failure(Some(1), err);
        assert_eq!(failed.why, "printer-x was not installed. It said no.");
        let said = words(&Ask::Failed(failed));
        for want in ["It said no.", "one\ntwo\ndpkg: error processing"] {
            assert!(said.contains(want), "{want}: {said}");
        }
        let closed = "Error executing command as another user: Request dismissed";
        assert_eq!(failure(Some(126), closed).why, run::admin_error(closed));
        assert_eq!(failure(Some(1), "the offer was dismissed\nIt said no.").why, "It said no.");
    }

    #[test]
    fn a_row_stays_while_the_package_is_there_or_was_never_finished() {
        let entry = |package: &str, done| record::Installed { package: package.into(), done, ..Default::default() };
        let status = "Package: a\nStatus: install ok installed\n";
        let kept = still_there(vec![entry("a", true), entry("gone", true), entry("half", false)], status);
        assert_eq!(kept.iter().map(|i| i.package.as_str()).collect::<Vec<_>>(), ["a", "half"]);
    }

    #[test]
    fn a_package_with_a_driver_and_a_service_is_called_both() {
        let said = words(&Ask::Warning(Box::new(seen())));
        assert!(said.contains("It holds a driver and a background service"), "{said}");
    }

    #[test]
    fn the_finished_page_offers_close_and_restart_only_when_it_says_restart() {
        let buttons = |holds: Holds| {
            let mut s = seen();
            s.plan.holds = holds;
            words(&Ask::Done(Box::new(s)))
        };
        let driver = buttons(Holds { driver: true, ..Holds::default() });
        assert!(driver.contains("button: Close") && driver.contains("button: Restart now"), "{driver}");
        let service = buttons(Holds { service: true, ..Holds::default() });
        assert!(service.contains("button: Close") && !service.contains("Restart"), "{service}");
    }

    #[test]
    fn on_the_finished_page_the_keyboard_starts_on_close() {
        use crate::toolkit::input::{Input, Keysym, Mods};
        let ask = Ask::Done(Box::new(seen()));
        let theme = crate::toolkit::theme::Theme::new(false, crate::common::style::DEFAULT_ACCENT);
        let mut ui = crate::toolkit::ui::Ui::new(view(&Ask::Installing(Box::new(seen())), "x.deb", 1, 2, (3, 4), &|_| 5), theme);
        ui.lay_at(720, 600);
        ui.set_view(view(&ask, "x.deb", 1, 2, (3, 4), &|_| 5));
        ui.lay_at(720, 600);
        let enter = Input::Key { sym: Keysym::Return, text: None, mods: Mods::default(), repeat: false };
        assert_eq!(ui.input(&enter, crate::common::test_clock::origin()).messages, [3]);
    }

    #[test]
    fn right_to_left_each_value_stands_before_its_name() {
        crate::common::shipped_languages::in_language("ar", || {
            let said = rows::<u32>(&seen(), "printer-x.deb", true).said();
            let (name, value) = (t!("store-driver-row-file"), said.iter().position(|w| w.contains("printer-x.deb")));
            let name = said.iter().position(|w| w == name);
            assert!(value.zip(name).is_some_and(|(v, n)| v + 1 == n), "{said:?}");
        });
    }
}
