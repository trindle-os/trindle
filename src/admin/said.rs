//! What apt and dpkg say while they work.

use std::io::{BufRead, Read, Seek, SeekFrom};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use super::{apt_share, Outcome};
use crate::toolkit::t;

const KEPT_BYTES: usize = 64 << 10;
const SHOWN_BYTES: usize = 2600;
const SHOWN_BUILD_BYTES: usize = 1000;
const REASON_MOST: usize = 300;
const LOG_NAME: &str = "trindle-admin";

const PIPES_WAIT: Duration = Duration::from_secs(5);
const WAITING_LINES: usize = 16;

#[derive(Default)]
struct Tail(Vec<u8>);

impl Tail {
    fn add(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
        if self.0.len() > 2 * KEPT_BYTES {
            self.0.drain(..self.0.len() - KEPT_BYTES);
        }
    }

    fn words(&self) -> String {
        cleaned(&String::from_utf8_lossy(&self.0[self.0.len().saturating_sub(KEPT_BYTES)..]))
    }
}

fn cleaned(text: &str) -> String {
    let refused = t!("admin-system-root-only");
    text.split(['\n', '\r']).map(|line| {
        let line: String = line.chars().map(|c| if crate::common::expand::hides_in_words(c) { ' ' } else { c }).collect();
        without_login(line.trim_end())
    }).filter(|l| !l.is_empty() && *l != *refused).collect::<Vec<_>>().join("\n")
}

fn without_login(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(at) = rest.find("://") {
        let (before, address) = rest.split_at(at + 3);
        out.push_str(before);
        let (address, after) = address.split_at(address.find(char::is_whitespace).unwrap_or(address.len()));
        let host_end = address.find(['/', '?', '#']).unwrap_or(address.len());
        let host = address[..host_end].rfind('@').map_or(0, |at| at + 1);
        out.push_str(&address[host..address.find('?').unwrap_or(address.len())]);
        rest = after;
    }
    out + rest
}

fn reason(words: &str) -> Option<String> {
    let lines: Vec<&str> = words.lines().map(str::trim).collect();
    let starting = |start: &str| lines.iter().position(|l| l.starts_with(start));
    let why = starting("Error!").map(|at| lines[at])
        .or_else(|| starting("dpkg: error processing").and_then(|at| lines.get(at + 1).copied()))
        .or_else(|| starting("dpkg: error:").map(|at| lines[at]))
        .or_else(|| lines.iter().find(|l| l.starts_with("E: ") && !l.contains("Sub-process")).copied())
        .or_else(|| lines.last().copied())?;
    Some(crate::common::driver::plain(why, REASON_MOST)).filter(|w| !w.is_empty())
}

fn shown(words: &str, most: usize) -> &str {
    let mut at = words.len().saturating_sub(most);
    while !words.is_char_boundary(at) {
        at += 1;
    }
    let end = &words[at..];
    if at == 0 { end } else { end.split_once('\n').map_or(end, |(_, whole)| whole) }
}

pub(super) fn heard(tool: Command, name: &str) -> Outcome {
    let (ended, words) = watched(tool, name, PIPES_WAIT, &mut |share| println!("{}", crate::common::filling::within_line(share)))?;
    if ended {
        return Ok(());
    }
    failed(name, &words)
}

fn failed(name: &str, words: &str) -> Outcome {
    logged(words, SHOWN_BYTES);
    Err(reason(words).unwrap_or_else(|| t!("admin-tool-failed", tool = name)))
}

fn logged(words: &str, most: usize) {
    if words.is_empty() {
        return;
    }
    if let Err(e) = super::run(&["systemd-cat", "-t", LOG_NAME, "-p", "warning"], Some(words)) {
        eprintln!("{e}");
    }
    eprintln!("{}", shown(words, most));
}

pub(super) fn build(log: &Path) {
    let end = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK).open(log).and_then(|mut file| {
        let from = file.metadata()?.len().saturating_sub(KEPT_BYTES as u64);
        file.seek(SeekFrom::Start(from))?;
        let mut tail = Tail::default();
        file.take(KEPT_BYTES as u64).read_to_end(&mut tail.0)?;
        Ok(tail.words())
    });
    match end {
        Ok(words) => logged(&words, SHOWN_BUILD_BYTES),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => eprintln!("{}: {e}", log.display()),
    }
}

enum Word {
    Out(Vec<u8>),
    Err(Vec<u8>),
    Closed,
    Ended(std::io::Result<std::process::ExitStatus>),
    Enough,
}

fn watched(mut tool: Command, name: &str, after: Duration, heard: &mut dyn FnMut(f64)) -> Result<(bool, String), String> {
    let mut child = tool.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| t!("admin-tool-error", tool = name, why = e.to_string()))?;
    let (say, words) = mpsc::sync_channel(WAITING_LINES);
    let mut open = 0;
    if let Some(out) = child.stdout.take() {
        open += 1;
        listen(out, Word::Out, say.clone());
    }
    if let Some(err) = child.stderr.take() {
        open += 1;
        listen(err, Word::Err, say.clone());
    }
    std::thread::spawn(move || {
        if say.send(Word::Ended(child.wait())).is_ok() {
            std::thread::sleep(after);
            // The pipes may have closed meanwhile, and then nobody waits for this.
            let _ = say.send(Word::Enough);
        }
    });
    let (mut tail, mut last, mut ended) = (Tail::default(), 0.0, None);
    while open > 0 || ended.is_none() {
        match words.recv().map_err(|e| e.to_string())? {
            Word::Err(line) => tail.add(&line),
            Word::Out(line) => {
                let text = String::from_utf8_lossy(&line);
                if !is_status(&text) {
                    tail.add(&line);
                } else if let Some(share) = apt_share(&text).filter(|s| *s >= last + 0.01) {
                    last = share;
                    heard(share);
                }
            }
            Word::Closed => open -= 1,
            Word::Ended(how) => ended = Some(how.map_err(|e| e.to_string())?),
            Word::Enough => break,
        }
    }
    Ok((ended.is_some_and(|status| status.success()), tail.words()))
}

fn listen(pipe: impl Read + Send + 'static, word: fn(Vec<u8>) -> Word, say: mpsc::SyncSender<Word>) {
    std::thread::spawn(move || {
        let mut pipe = std::io::BufReader::new(pipe);
        let mut line = Vec::new();
        while read_line(&mut pipe, &mut line) {
            // With nobody listening the line is only read.
            let _ = say.send(word(std::mem::take(&mut line)));
        }
        // The same.
        let _ = say.send(Word::Closed);
    });
}

fn read_line(out: &mut impl BufRead, line: &mut Vec<u8>) -> bool {
    line.clear();
    out.take(KEPT_BYTES as u64).read_until(b'\n', line).is_ok_and(|n| n > 0)
}

fn is_status(line: &str) -> bool {
    ["dlstatus:", "pmstatus:", "pmerror:", "pmconffile:", "media-change:"].iter().any(|k| line.starts_with(k))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::admin::stand_in::StandIn;

    fn sh(script: &str) -> Command {
        let mut tool = Command::new("sh");
        tool.args(["-c", script]);
        tool
    }

    #[test]
    fn a_line_that_is_not_text_does_not_end_the_listening() {
        let mut heard = Vec::new();
        assert!(watched(sh(r"printf '\377\n'; printf 'pmstatus:x:50:y\n'"), "sh", PIPES_WAIT, &mut |share| heard.push(share)).unwrap().0);
        assert_eq!(heard, [0.75], "what came after the line that is not text was still read");
    }

    #[test]
    fn what_was_said_on_either_pipe_is_kept_and_progress_is_not() {
        let (well, words) = watched(sh("echo out; echo dlstatus:1:5:x; echo err >&2; exit 3"), "sh", PIPES_WAIT, &mut |_| {}).unwrap();
        assert!(!well && words.contains("out") && words.contains("err") && !words.contains("dlstatus"), "{words}");
    }

    #[test]
    fn a_program_a_script_leaves_running_does_not_hold_the_window() {
        let dir = std::env::temp_dir().join(format!("trindle-said-left-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let over = dir.join("over");
        let left = format!("(sleep 20; echo > '{}') & echo out; echo err >&2; exit 3", over.display());
        let (well, words) = watched(sh(&left), "sh", Duration::from_millis(300), &mut |_| {}).unwrap();
        assert!(!over.exists(), "it was waited for");
        assert!(!well && words.contains("out") && words.contains("err"), "{words}");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_tool_that_talks_without_end_or_line_ends_is_kept_within_the_limit() {
        let (_, words) = watched(sh("head -c 3000000 /dev/zero | tr '\\0' x; echo; echo last"), "sh", PIPES_WAIT, &mut |_| {}).unwrap();
        assert!(words.len() <= KEPT_BYTES && words.ends_with("last"), "{}", words.len());
        assert!(shown(&words, SHOWN_BYTES).len() <= SHOWN_BYTES);
        const { assert!(SHOWN_BYTES + SHOWN_BUILD_BYTES < crate::common::more::ERROR_LIMIT) };
    }

    #[test]
    fn the_reason_is_the_builders_line_then_dpkgs_then_apts() {
        let dpkg = "dpkg: error processing package printer-x (--configure):\n installed printer-x package post-installation script subprocess returned error exit status 10\nErrors were encountered while processing:\n printer-x\nE: Sub-process /usr/bin/dpkg returned an error code (1)";
        let build = format!("Building\nError! Bad return status for module build on kernel: 6.12.0 (x86_64)\n{dpkg}");
        let locked = "dpkg: error: dpkg frontend lock was locked by another process with pid 7\nNote: removing the lock file is always wrong";
        for (words, why) in [(build.as_str(), "Error! Bad return status for module build on kernel: 6.12.0 (x86_64)"),
                             (dpkg, "installed printer-x package post-installation script subprocess returned error exit status 10"),
                             (locked, "dpkg: error: dpkg frontend lock was locked by another process with pid 7"),
                             ("W: old\nE: Unable to locate package x\nE: Sub-process y", "E: Unable to locate package x"),
                             ("a\nb", "b")] {
            assert_eq!(reason(words).as_deref(), Some(why));
        }
        assert_eq!(reason(""), None);
        assert!(reason(&"x".repeat(5000)).unwrap().chars().count() <= REASON_MOST);
    }

    #[test]
    fn nothing_disguised_and_no_login_of_an_address_is_kept() {
        let said = cleaned("a\u{1b}[31mb\u{202e}c\r\nGet:1 https://john:secret@example.com/d/x.deb?token=abc now http://example.com/a@b\n\n");
        assert_eq!(said, "a [31mb c\nGet:1 https://example.com/d/x.deb now http://example.com/a@b");
    }

    #[test]
    fn the_end_of_a_builds_own_file_is_kept_and_a_link_there_is_not_followed() {
        let s = StandIn::all_well("said-build");
        s.write("/make.log", b"driver.c:1:2: error: no such thing\n");
        build(&s.path("/none.log"));
        std::os::unix::fs::symlink(s.path("/make.log"), s.path("/link.log")).unwrap();
        build(&s.path("/link.log"));
        assert!(s.ran().is_empty(), "{:?}", s.ran());
        build(&s.path("/make.log"));
        assert_eq!(s.ran().len(), 1);
    }

    #[test]
    fn a_failure_is_put_in_roots_log_and_its_reason_said() {
        let s = StandIn::all_well("said-log");
        assert_eq!(failed("apt-get", "E: No space left"), Err("E: No space left".into()));
        assert_eq!(s.ran(), ["systemd-cat -t trindle-admin -p warning"]);
        assert_eq!(failed("apt-get", ""), Err(t!("admin-tool-failed", tool = "apt-get")));
    }
}
