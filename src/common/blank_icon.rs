//! An old letter badge counts as no icon.

use std::path::Path;

pub const OLD_LETTER: &str = "text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"20\"";

pub fn is_old_letter_badge(file: &Path) -> bool {
    let Ok(f) = std::fs::File::open(file) else { return false };
    let mut head = Vec::new();
    if std::io::Read::read_to_end(&mut std::io::Read::take(f, 4096), &mut head).is_err() {
        return false;
    }
    let text = String::from_utf8_lossy(&head);
    text.contains(crate::icons::MARK) && text.contains(OLD_LETTER)
}
