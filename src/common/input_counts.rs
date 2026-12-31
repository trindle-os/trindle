//! The compositor's line of input counts, as it writes it and the report reads it back.

pub const MARK: &str = "input counts:";
pub const NAMES: [&str; 13] = [
    "touch_down", "touch_lift", "touch_cancel", "stale_slot_again", "stale_quiet", "stale_screen_gone",
    "press_touchpad", "press_mouse", "press_stick", "press_other", "pad_together", "pad_near", "pad_apart",
];
