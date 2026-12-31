//! A read that can wait on a busy disk, done on a thread of its own and handed back to the loop, one at a time.

use std::cell::Cell;
use std::rc::{Rc, Weak};
use std::sync::Arc;

use crate::toolkit::event::{Loop, Post};

pub struct Afresh<T> {
    busy: Cell<bool>,
    again: Cell<bool>,
    back: Post<Option<T>>,
    read: Arc<dyn Fn() -> T + Send + Sync>,
}

impl<T: Send + 'static> Afresh<T> {
    pub fn new(lp: &Loop, read: impl Fn() -> T + Send + Sync + 'static, got: impl Fn(T) + 'static) -> Rc<Afresh<T>> {
        Rc::new_cyclic(|me: &Weak<Afresh<T>>| {
            let me = me.clone();
            let back = lp.post(move |found: Option<T>| {
                if let Some(found) = found {
                    got(found);
                }
                if let Some(a) = me.upgrade() {
                    a.busy.set(false);
                    if a.again.replace(false) {
                        a.ask();
                    }
                }
            });
            Afresh { busy: Cell::new(false), again: Cell::new(false), back, read: Arc::new(read) }
        })
    }

    pub fn ask(&self) {
        if self.busy.replace(true) {
            self.again.set(true);
            return;
        }
        let (read, back) = (self.read.clone(), self.back.clone());
        let reading = std::thread::Builder::new().name("afresh".into()).spawn(move || {
            back.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read())).ok());
        });
        if reading.is_err() {
            self.busy.set(false);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::{channel, Sender};
    use std::sync::Mutex;

    use super::*;
    use crate::toolkit::bus::testing::until;

    fn gated() -> (Arc<AtomicUsize>, Sender<usize>, impl Fn() -> usize + Send + Sync + 'static) {
        let (open, gate) = channel::<usize>();
        let (count, gate) = (Arc::new(AtomicUsize::new(0)), Mutex::new(gate));
        let c = count.clone();
        (count, open, move || {
            c.fetch_add(1, Ordering::SeqCst);
            gate.lock().unwrap().recv().unwrap_or_default()
        })
    }

    #[test]
    fn a_burst_while_a_read_is_held_is_one_more_read_and_the_loop_keeps_answering() {
        let lp = Loop::new();
        let (count, open, read) = gated();
        let shown = Rc::new(RefCell::new(vec![0]));
        let s = shown.clone();
        let afresh = Afresh::new(&lp, read, move |n| s.borrow_mut().push(n));
        for _ in 0..50 {
            afresh.ask();
        }
        let answered = Rc::new(Cell::new(false));
        let a = answered.clone();
        lp.post(move |()| a.set(true)).send(());
        let a = answered.clone();
        assert!(until(&lp, move || a.get()), "the loop stopped answering while a read was held");
        assert_eq!(count.load(Ordering::SeqCst), 1, "a burst of asks made more than one read at once");
        assert_eq!(*shown.borrow(), [0], "the list read before was not kept while the new read was held");
        open.send(1).unwrap();
        let c = count.clone();
        assert!(until(&lp, move || c.load(Ordering::SeqCst) == 2), "the asks made while a read was held were not read once after it");
        open.send(2).unwrap();
        let s = shown.clone();
        assert!(until(&lp, move || s.borrow().len() == 3), "a read was not handed back");
        assert_eq!(*shown.borrow(), [0, 1, 2]);
        assert_eq!(count.load(Ordering::SeqCst), 2, "the burst was read more than once after the read it waited for");
    }

    #[test]
    fn a_read_that_panics_does_not_stop_the_next() {
        let lp = Loop::new();
        let tries = Arc::new(AtomicUsize::new(0));
        let t = tries.clone();
        let got = Rc::new(Cell::new(0));
        let g = got.clone();
        let afresh = Afresh::new(&lp, move || if t.fetch_add(1, Ordering::SeqCst) == 0 { panic!("a stand-in read that fails") } else { 7 }, move |n| g.set(n));
        afresh.ask();
        afresh.ask();
        let g = got.clone();
        assert!(until(&lp, move || g.get() == 7), "a read that panicked left no read possible after it");
        assert_eq!(tries.load(Ordering::SeqCst), 2);
    }
}
