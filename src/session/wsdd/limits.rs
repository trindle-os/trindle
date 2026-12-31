//! How many threads a stranger on the network can start.

use std::sync::atomic::AtomicUsize;

pub(super) static DESCRIBING: AtomicUsize = AtomicUsize::new(0);
pub(super) const MOST_DESCRIBING: usize = 16;
pub(super) static ANSWERING: AtomicUsize = AtomicUsize::new(0);
pub(super) const MOST_ANSWERING: usize = 16;
pub(super) static REPLYING: AtomicUsize = AtomicUsize::new(0);
pub(super) const MOST_REPLYING: usize = 32;
pub(super) static SHOUTING: AtomicUsize = AtomicUsize::new(0);
pub(super) const MOST_SHOUTING: usize = 32;

pub(super) const MOST_DEVICES: usize = 300;
pub(super) const MOST_TEXT: usize = 256;
pub(super) const MOST_TYPES: usize = 16;

pub(super) fn cut(s: &str, most: usize) -> String {
    s.chars().take(most).collect()
}
