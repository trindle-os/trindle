//! Reading what someone else sends, with one deadline for all of it.

use std::io::{ErrorKind, Read};
use std::net::TcpStream;
use std::os::unix::net::UnixStream;
use std::time::{Duration, Instant};

pub trait Line {
    fn wait(&self, most: Duration) -> std::io::Result<()>;
}

impl Line for TcpStream {
    fn wait(&self, most: Duration) -> std::io::Result<()> {
        self.set_read_timeout(Some(most))
    }
}

impl Line for UnixStream {
    fn wait(&self, most: Duration) -> std::io::Result<()> {
        self.set_read_timeout(Some(most))
    }
}

pub struct Until<'a, L> {
    line: &'a L,
    end: Instant,
    now: fn() -> Instant,
}

impl<'a, L> Until<'a, L> {
    pub fn new(line: &'a L, within: Duration) -> Self {
        Self::counted_by(line, within, Instant::now)
    }

    pub fn counted_by(line: &'a L, within: Duration, now: fn() -> Instant) -> Self {
        Until { line, end: now() + within, now }
    }
}

impl<L: Line> Read for Until<'_, L> where for<'l> &'l L: Read {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self.end.saturating_duration_since((self.now)());
        if left.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        self.line.wait(left)?;
        let mut line = self.line;
        line.read(buf)
    }
}
