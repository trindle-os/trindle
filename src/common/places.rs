//! A limit on the threads that others can start.

use std::ops::Deref;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub fn started(job: impl FnOnce() + Send + 'static) -> bool {
    thread::Builder::new().spawn(job).map_err(|e| eprintln!("trindle: no thread: {e}")).is_ok()
}

struct Place<C: Deref<Target = AtomicUsize>>(C);

impl<C: Deref<Target = AtomicUsize>> Drop for Place<C> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

pub fn spawn_within(count: impl Deref<Target = AtomicUsize> + Send + 'static, most: usize, job: impl FnOnce() + Send + 'static) -> bool {
    if count.fetch_add(1, Ordering::AcqRel) >= most {
        count.fetch_sub(1, Ordering::AcqRel);
        return false;
    }
    let place = Place(count);
    started(move || {
        let _place = place;
        job();
    })
}
