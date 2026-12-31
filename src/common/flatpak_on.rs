//! Whether Flatpak is on this computer, which is what decides whether Trindle writes GTK's look files and GNOME's settings.

#[cfg(not(test))]
const PROGRAM: &str = "/usr/bin/flatpak";

thread_local! {
    static FORCED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

pub fn installed() -> bool {
    FORCED.with(|f| f.get()).unwrap_or_else(on_this_computer)
}

#[cfg(not(test))]
fn on_this_computer() -> bool {
    std::path::Path::new(PROGRAM).is_file() || super::run::have("flatpak")
}

#[cfg(test)]
fn on_this_computer() -> bool {
    true
}

#[cfg(test)]
pub fn with<T>(on: bool, f: impl FnOnce() -> T) -> T {
    struct Back(Option<bool>);
    impl Drop for Back {
        fn drop(&mut self) {
            FORCED.with(|f| f.set(self.0));
        }
    }
    let _back = Back(FORCED.with(|f| f.replace(Some(on))));
    f()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_test_can_force_it_either_way_and_it_goes_back() {
        assert!(installed(), "there, in a test, until a test says otherwise");
        assert!(with(true, installed));
        assert!(!with(false, installed));
        assert!(with(false, || with(true, installed)));
        assert!(installed());
        assert!(std::thread::spawn(installed).join().unwrap(), "another thread is not forced");
    }
}
