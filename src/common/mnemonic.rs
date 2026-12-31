//! Words a program hands over with GTK's and D-Bus menus' shortcut marks.

pub fn plain(words: &str) -> String {
    words.replace("__", "\0").replace('_', "").replace('\0', "_")
}

#[cfg(test)]
mod tests {
    #[test]
    fn shortcut_marks_are_taken_out_and_a_doubled_one_is_an_underscore() {
        assert_eq!(super::plain("_Open"), "Open");
        assert_eq!(super::plain("Save _As"), "Save As");
        assert_eq!(super::plain("a__b"), "a_b");
        assert_eq!(super::plain("plain"), "plain");
    }
}
