//! The names a box's own Wayland socket carries (wp_security_context_v1's sandbox engine), shared by trindle-plugin, which makes the socket, and the compositor, which reads them.

pub const BOXED: &str = "org.trindle.boxed";

pub const CONTROL: &str = "org.trindle.boxed.control";

pub const CAPTURE: &str = "org.trindle.boxed.capture";

pub const CONTROL_CAPTURE: &str = "org.trindle.boxed.control.capture";

pub const CONTROL_KEPT: &str = "org.trindle.boxed.control.kept";
pub const CAPTURE_KEPT: &str = "org.trindle.boxed.capture.kept";
pub const CONTROL_CAPTURE_KEPT: &str = "org.trindle.boxed.control.capture.kept";

pub const KEPT_PART: &str = "kept part";

pub fn engine(control: bool, capture: bool, kept: bool) -> &'static str {
    match (control, capture, kept) {
        (false, false, _) => BOXED,
        (true, false, false) => CONTROL,
        (false, true, false) => CAPTURE,
        (true, true, false) => CONTROL_CAPTURE,
        (true, false, true) => CONTROL_KEPT,
        (false, true, true) => CAPTURE_KEPT,
        (true, true, true) => CONTROL_CAPTURE_KEPT,
    }
}

pub fn abilities(engine: &str) -> (bool, bool) {
    match engine {
        CONTROL | CONTROL_KEPT => (true, false),
        CAPTURE | CAPTURE_KEPT => (false, true),
        CONTROL_CAPTURE | CONTROL_CAPTURE_KEPT => (true, true),
        _ => (false, false),
    }
}

pub fn kept(engine: &str) -> bool {
    matches!(engine, CONTROL_KEPT | CAPTURE_KEPT | CONTROL_CAPTURE_KEPT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_name_says_exactly_what_it_was_allowed() {
        for control in [false, true] {
            for capture in [false, true] {
                for keep in [false, true] {
                    let name = engine(control, capture, keep);
                    assert_eq!(abilities(name), (control, capture));
                    assert_eq!(kept(name), keep && (control || capture), "{name}");
                }
            }
        }
        for odd in ["org.trindle.boxed.capture.control", "org.trindle.boxed.controlx", "org.trindle", "", "capture", "org.trindle.boxed.kept",
                    "org.trindle.boxed.control.kept.kept", "org.trindle.boxed.kept.control"] {
            assert_eq!(abilities(odd), (false, false), "{odd}");
            assert!(!kept(odd), "{odd}");
        }
    }
}
