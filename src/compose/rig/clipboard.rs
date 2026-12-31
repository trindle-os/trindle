//! Copying and pasting by a program of the rig.

use super::*;
use super::program::LendSide;

use std::io::Read;
use std::os::fd::{AsFd, BorrowedFd, FromRawFd, OwnedFd};

use wayland_client::protocol::wl_data_device::WlDataDevice;

fn pipe() -> (std::fs::File, OwnedFd) {
    let mut ends = [0; 2];
    // SAFETY: ends is two ints pipe2 fills, checked before they are owned.
    assert_eq!(unsafe { libc::pipe2(ends.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) }, 0);
    // SAFETY: both ends are fresh and owned here alone.
    unsafe { (std::fs::File::from(OwnedFd::from_raw_fd(ends[0])), OwnedFd::from_raw_fd(ends[1])) }
}

impl Rig {
    fn clip_device(&mut self, who: usize) -> (WlDataDevice, QueueHandle<Program>) {
        let p = &mut self.programs[who];
        let qh = p.queue.handle();
        let manager = p.program.data.clone().expect("the drag and drop global");
        let seat = p.program.seat.clone().expect("the seat");
        let device = p.program.clip_device.get_or_insert_with(|| manager.get_data_device(&seat, &qh, ())).clone();
        (device, qh)
    }

    pub fn window_copy(&mut self, who: usize, kind: &str, words: &[u8]) {
        self.window_copy_kinds(who, &[kind], words);
    }

    pub fn window_copy_kinds(&mut self, who: usize, kinds: &[&str], words: &[u8]) {
        let (device, qh) = self.clip_device(who);
        self.pump();
        let p = &mut self.programs[who];
        let serial = *p.program.numbered.last().expect("a key or click the program was sent");
        let source = p.program.data.as_ref().expect("the drag and drop global").create_data_source(&qh, ());
        for kind in kinds {
            source.offer((*kind).into());
        }
        p.program.drag_words = words.to_vec();
        device.set_selection(Some(&source), serial);
        p.program.copy_source = Some(source);
        self.pump();
    }

    pub fn window_copy_again(&mut self, who: usize) {
        let (device, _) = self.clip_device(who);
        let p = &mut self.programs[who];
        let serial = *p.program.numbered.last().expect("a key or click the program was sent");
        device.set_selection(p.program.copy_source.as_ref(), serial);
        self.pump();
    }

    pub fn copies_cancelled(&self, who: usize) -> usize {
        self.programs[who].program.dragged.iter().filter(|said| **said == "cancelled").count()
    }

    pub fn window_select(&mut self, who: usize, kind: &str) {
        let p = &mut self.programs[who];
        let qh = p.queue.handle();
        let manager = p.program.primary.clone().expect("the primary selection global");
        let seat = p.program.seat.clone().expect("the seat");
        let serial = *p.program.numbered.last().expect("a key or click the program was sent");
        let device = p.program.primary_device.get_or_insert_with(|| manager.get_device(&seat, &qh, ())).clone();
        let source = manager.create_source(&qh, ());
        source.offer(kind.into());
        device.set_selection(Some(&source), serial);
        self.pump();
    }

    pub fn control_copy(&mut self, who: usize, kind: &str, words: &[u8]) {
        self.control_listen(who);
        let p = &mut self.programs[who];
        let qh = p.queue.handle();
        let source = p.program.control.as_ref().expect("the data control global").create_data_source(&qh, ());
        source.offer(kind.into());
        p.program.copied = words.to_vec();
        p.program.control_device.as_ref().expect("a data control device").set_selection(Some(&source));
        p.program.control_source = Some(source);
        self.pump();
    }

    pub fn control_select(&mut self, who: usize, kind: &str, words: &[u8]) {
        self.control_listen(who);
        let p = &mut self.programs[who];
        let qh = p.queue.handle();
        let source = p.program.control.as_ref().expect("the data control global").create_data_source(&qh, ());
        source.offer(kind.into());
        p.program.primary_copied = words.to_vec();
        p.program.control_device.as_ref().expect("a data control device").set_primary_selection(Some(&source));
        p.program.primary_source = Some(source);
        self.pump();
    }

    pub fn lend(&mut self, who: usize) {
        assert!(self.try_lend(who), "the mouse and keyboard were never lent");
    }

    pub fn arm_right(&mut self, who: usize) {
        let p = &mut self.programs[who];
        let qh = p.queue.handle();
        let lender = p.program.lender.clone().expect("the input capture global");
        p.program.lent.get_or_insert_with(|| lender.get_capture(LendSide::Right, &qh, ()));
        self.pump();
    }

    pub fn try_lend(&mut self, who: usize) -> bool {
        self.arm_right(who);
        self.programs[who].program.lent.as_ref().expect("a capture").take(LendSide::Right.into());
        self.until(Duration::from_millis(500), |r| r.programs[who].program.lending)
    }

    pub fn offers(&self, who: usize, name: &str) -> bool {
        self.programs[who].program.globals.iter().any(|g| g == name)
    }

    pub fn give_back(&mut self, who: usize) {
        self.programs[who].program.lent.as_ref().expect("a lend").release(0.5);
        assert!(self.until(Duration::from_secs(2), |r| !r.programs[who].program.lending), "the mouse and keyboard never came back");
    }

    pub fn control_listen(&mut self, who: usize) {
        let p = &mut self.programs[who];
        let qh = p.queue.handle();
        let manager = p.program.control.clone().expect("the data control global");
        let seat = p.program.seat.clone().expect("the seat");
        p.program.control_device.get_or_insert_with(|| manager.get_data_device(&seat, &qh, ()));
        self.pump();
    }

    pub fn window_listen(&mut self, who: usize) {
        self.clip_device(who);
        self.pump();
    }

    pub fn window_paste(&mut self, who: usize, kind: &str, serve: &mut dyn FnMut(&mut Rig)) -> Option<Vec<u8>> {
        let offer = self.programs[who].program.selected.clone()?;
        self.read_offer(kind, serve, |kind, fd| offer.receive(kind, fd))
    }

    pub fn control_paste(&mut self, who: usize, kind: &str, serve: &mut dyn FnMut(&mut Rig)) -> Option<Vec<u8>> {
        let offer = self.programs[who].program.control_offer.clone()?;
        self.read_offer(kind, serve, |kind, fd| offer.receive(kind, fd))
    }

    fn read_offer(&mut self, kind: &str, serve: &mut dyn FnMut(&mut Rig), ask: impl FnOnce(String, BorrowedFd<'_>)) -> Option<Vec<u8>> {
        let (mut read, write) = pipe();
        ask(kind.into(), write.as_fd());
        drop(write);
        self.pump();
        let mut got = Vec::new();
        let mut closed = false;
        self.until(Duration::from_secs(2), |rig| {
            serve(rig);
            let mut buf = [0u8; 256];
            loop {
                match read.read(&mut buf) {
                    Ok(0) => {
                        closed = true;
                        break;
                    }
                    Ok(n) => got.extend_from_slice(&buf[..n]),
                    Err(_) => break,
                }
            }
            closed
        });
        closed.then_some(got)
    }
}
