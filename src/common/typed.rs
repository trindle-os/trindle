//! A password as it is typed, one key at a time.

use zeroize::{Zeroize, Zeroizing};

pub const MOST: usize = 512;

pub struct Typed(Zeroizing<String>);

impl Default for Typed {
    fn default() -> Typed {
        Typed(Zeroizing::new(String::with_capacity(MOST)))
    }
}

impl Typed {
    pub fn push(&mut self, c: char) -> bool {
        if self.0.len() + c.len_utf8() > MOST {
            return false;
        }
        self.0.push(c);
        true
    }

    pub fn pop(&mut self) {
        if self.0.pop().is_some() {
            // SAFETY: only the room past the end, which holds no letters, is written, and only with zeros.
            unsafe { self.0.as_mut_vec() }.spare_capacity_mut().zeroize();
        }
    }

    pub fn zeroize(&mut self) {
        // SAFETY: zeros are valid UTF-8, and the length goes to nothing straight after.
        let bytes = unsafe { self.0.as_mut_vec() };
        bytes.as_mut_slice().zeroize();
        bytes.clear();
    }

    #[allow(dead_code)]
    pub fn into_bytes(mut self) -> Zeroizing<Vec<u8>> {
        Zeroizing::new(std::mem::take(&mut *self.0).into_bytes())
    }

    pub fn take(&mut self) -> Typed {
        std::mem::take(self)
    }
}

impl std::ops::Deref for Typed {
    type Target = str;

    fn deref(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_typed_password_never_moves_and_so_leaves_no_copies() {
        let mut plain = Zeroizing::new(String::new());
        plain.push('a');
        let first = plain.as_ptr();
        (0..100).for_each(|_| plain.push('a'));
        assert_ne!(plain.as_ptr(), first, "a plain string moves as it grows");
        let mut typed = Typed::default();
        typed.push('a');
        let first = typed.as_ptr();
        while typed.push('é') {}
        assert_eq!((typed.as_ptr(), typed.len()), (first, MOST - 1), "full, and still where it began");
        assert!(!typed.push('é'), "a two-byte letter does not fit the one byte left");
        assert!(typed.push('a'), "a one-byte letter does");
        assert_eq!((typed.as_ptr(), typed.len()), (first, MOST), "full to the last byte, and still where it began");
        assert!(!typed.push('a'), "nothing more fits");
    }

    #[test]
    fn what_is_taken_off_or_cleared_is_wiped() {
        let mut typed = Typed::default();
        "secret".chars().for_each(|c| assert!(typed.push(c)));
        typed.pop();
        assert_eq!(&*typed, "secre");
        // SAFETY: reads the room past the end, which `Typed` keeps allocated, as bytes.
        let gone = unsafe { std::slice::from_raw_parts(typed.as_ptr(), 6) };
        assert_eq!(gone[5], 0, "the letter taken off is wiped");
        let at = typed.as_ptr();
        typed.zeroize();
        assert!(typed.is_empty());
        // SAFETY: as above.
        assert!(unsafe { std::slice::from_raw_parts(at, 6) }.iter().all(|b| *b == 0));
        let mut typed = Typed::default();
        typed.push('x');
        let taken = typed.take();
        assert_eq!((&*taken, &*typed), ("x", ""));
    }
}
