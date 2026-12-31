//! Which the desktop has, the ring or the bar, and the words for the one it has.

pub const STYLE: &str = "ring_style";
pub const BAR: &str = "bar";
pub const RING: &str = "ring";

pub fn is_bar(value: &str) -> bool {
    value == BAR
}

pub fn bar_chosen() -> bool {
    FORCED.with(|f| f.get()).unwrap_or_else(|| is_bar(&crate::files::setting(STYLE)))
}

thread_local! {
    static FORCED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

pub fn with_bar<T>(bar: bool, f: impl FnOnce() -> T) -> T {
    struct Back(Option<bool>);
    impl Drop for Back {
        fn drop(&mut self) {
            FORCED.with(|f| f.set(self.0));
        }
    }
    let _back = Back(FORCED.with(|f| f.replace(Some(bar))));
    f()
}

#[macro_export]
macro_rules! t_ring_or_bar {
    ($ring:expr, $bar:expr $(,)?) => {
        if $crate::ring_or_bar::bar_chosen() { $bar } else { $ring }
    };
}
