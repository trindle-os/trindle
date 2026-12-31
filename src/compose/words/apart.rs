//! The program apart that draws the compositor's words.

use std::ffi::{CStr, OsStr};
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::os::fd::OwnedFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use trindle_toolkit::text::Fonts;

use super::{draw, Ask, Drawer, Line, MOST_TALL, MOST_WIDE};

const NAME: &CStr = c"trindle-words";

const LONGEST: u32 = 10;

const ANSWERED_WITHIN: Duration = Duration::from_secs(LONGEST as u64 + 2);

const MOST_TEXT: usize = 8 * 1024;

pub fn run_if_asked() {
    if std::env::args_os().next().is_none_or(|n| n.as_bytes() != NAME.to_bytes()) {
        return;
    }
    // SAFETY: copies the name, which ends with a zero, and touches nothing else.
    unsafe { libc::prctl(libc::PR_SET_NAME, NAME.as_ptr()) };
    crate::memory::few_heaps();
    let served = serve(&mut std::io::stdin().lock(), &mut std::io::stdout().lock());
    std::process::exit(i32::from(served.is_err()));
}

pub(super) fn serve(from: &mut dyn Read, to: &mut dyn Write) -> Result<()> {
    let mut held: Option<(Vec<String>, Fonts)> = None;
    while let Some((tags, ask)) = read_ask(from)? {
        end_after(LONGEST);
        if held.as_ref().is_none_or(|(had, _)| *had != tags) {
            let fonts = Fonts::for_language(&tags);
            held = Some((tags, fonts));
        }
        if let Some((_, fonts)) = &held {
            write_line(to, &draw(fonts, &ask))?;
        }
        end_after(0);
    }
    Ok(())
}

fn end_after(seconds: u32) {
    // SAFETY: sets this process's one timer; no memory is touched.
    unsafe { libc::alarm(seconds) };
}

fn number(from: &mut dyn Read) -> Result<[u8; 4]> {
    let mut four = [0; 4];
    from.read_exact(&mut four).map(|()| four)
}

fn count(from: &mut dyn Read, most: usize) -> Result<usize> {
    let n = u32::from_le_bytes(number(from)?) as usize;
    if n > most { Err(Error::from(ErrorKind::InvalidData)) } else { Ok(n) }
}

fn decimal(from: &mut dyn Read) -> Result<f32> {
    number(from).map(f32::from_le_bytes)
}

fn text(from: &mut dyn Read) -> Result<String> {
    let mut bytes = vec![0; count(from, MOST_TEXT)?];
    from.read_exact(&mut bytes)?;
    String::from_utf8(bytes).map_err(|_| Error::from(ErrorKind::InvalidData))
}

fn put_text(out: &mut Vec<u8>, text: &str) {
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(text.as_bytes());
}

pub(super) fn ask_bytes(tags: &[String], ask: &Ask) -> Vec<u8> {
    let mut out = Vec::new();
    put_text(&mut out, &tags.join("\n"));
    put_text(&mut out, &ask.text);
    out.extend(u32::from(ask.bold).to_le_bytes());
    for n in [ask.size, ask.room].into_iter().chain(ask.ink) {
        out.extend(n.to_le_bytes());
    }
    out
}

fn read_ask(from: &mut dyn Read) -> Result<Option<(Vec<String>, Ask)>> {
    let tags = match text(from) {
        Ok(tags) => tags.lines().map(String::from).collect(),
        Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    };
    let text = text(from)?;
    let bold = count(from, 1)? == 1;
    let (size, room) = (decimal(from)?, decimal(from)?);
    let mut ink = [0.0; 4];
    for part in &mut ink {
        *part = decimal(from)?;
    }
    Ok(Some((tags, Ask { text, bold, size, room, ink })))
}

fn write_line(to: &mut dyn Write, line: &Line) -> Result<()> {
    to.write_all(&line.width.to_le_bytes())?;
    for n in [usize::from(line.cut), line.across, line.down, line.left, line.baseline] {
        to.write_all(&(n as u32).to_le_bytes())?;
    }
    to.write_all(&line.pixels)?;
    to.flush()
}

pub(super) fn read_line(from: &mut dyn Read) -> Result<Line> {
    let width = decimal(from)?;
    if !width.is_finite() {
        return Err(Error::from(ErrorKind::InvalidData));
    }
    let cut = count(from, 1)? == 1;
    let (across, down) = (count(from, MOST_WIDE)?, count(from, MOST_TALL)?);
    let (left, baseline) = (count(from, MOST_WIDE)?, count(from, MOST_TALL)?);
    let mut pixels = vec![0; across * down * 4];
    from.read_exact(&mut pixels)?;
    Ok(Line { width, cut, across, down, left, baseline, pixels })
}

pub(super) struct Apart {
    program: &'static str,
    within: Duration,
    running: Option<(Child, UnixStream)>,
}

impl Apart {
    pub(super) fn own() -> Apart {
        Apart::of("/proc/self/exe", ANSWERED_WITHIN)
    }

    pub(super) fn of(program: &'static str, within: Duration) -> Apart {
        Apart { program, within, running: None }
    }

    #[cfg(test)]
    pub(super) fn id(&self) -> Option<u32> {
        self.running.as_ref().map(|(child, _)| child.id())
    }

    #[cfg(test)]
    pub(super) fn end(&mut self) {
        let (child, socket) = self.running.as_mut().unwrap();
        socket.shutdown(std::net::Shutdown::Both).unwrap();
        child.wait().unwrap();
    }

    fn start(&self) -> Result<(Child, UnixStream)> {
        let (ours, theirs) = UnixStream::pair()?;
        ours.set_read_timeout(Some(self.within))?;
        ours.set_write_timeout(Some(self.within))?;
        let answers = theirs.try_clone()?;
        let mut cmd = Command::new(self.program);
        cmd.arg0(OsStr::from_bytes(NAME.to_bytes())).stdin(OwnedFd::from(theirs)).stdout(OwnedFd::from(answers)).stderr(Stdio::null());
        crate::indicators::ends_with_us(&mut cmd);
        Ok((cmd.spawn()?, ours))
    }

    fn asked(&mut self, asking: &[u8]) -> Result<Line> {
        if self.running.is_none() {
            self.running = Some(self.start()?);
        }
        let Some((_, socket)) = &mut self.running else { return Err(Error::from(ErrorKind::NotConnected)) };
        socket.write_all(asking)?;
        read_line(socket)
    }
}

impl Drawer for Apart {
    fn draw(&mut self, ask: &Ask) -> Option<Line> {
        let asking = ask_bytes(&trindle_toolkit::lang::in_use(), ask);
        match self.asked(&asking) {
            Ok(line) => Some(line),
            Err(e) => {
                tracing::warn!("words could not be drawn: {e}");
                self.let_go();
                None
            }
        }
    }

    fn let_go(&mut self) {
        if let Some((mut child, socket)) = self.running.take() {
            drop(socket);
            let _ = child.wait();
        }
    }
}
