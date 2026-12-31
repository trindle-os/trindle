//! Everything that opens, closes or changes size moves over the style sheet's one motion time (`--trindle-motion-time`) with its one easing (`--trindle-motion-ease`), through the toolkit's `motion::slide` and `motion::fade`, never a time or curve of its own.

#[cfg(test)]
mod tests {
    fn banned() -> Vec<String> {
        vec![
            ["motion", "tween("].join("::"),
            ["tween", "(&"].join(""),
            ["Ease", "Out,"].join("::"),
            ["note", "slide"].join("_"),
            ["const FADE", ": Duration"].join(""),
            ["const FADE", "_MS"].join(""),
            ["const OPEN", ": Duration"].join(""),
            ["const AWAY", ": Duration"].join(""),
            ["const CLOSE", ": Duration"].join(""),
            ["_EASE_MS", ""].join(""),
            ["bar_menu", "rise"].join("_"),
            ["bar_menu", "fall"].join("_"),
            ["bar_fade", ""].join(""),
            ["bar_height_glide", ""].join(""),
            ["bar_glide", "()"].join(""),
        ]
    }

    #[test]
    fn no_open_close_or_change_of_size_has_a_time_or_curve_of_its_own() {
        let found: Vec<_> = super::super::save_is_a_word::all_lines().into_iter()
            .filter(|(file, line)| file != "common/one_motion.rs" && !file.starts_with("toolkit/")
                && banned().iter().any(|b| line.contains(b.as_str())))
            .collect();
        assert!(found.is_empty(), "a motion with its own time or curve: {found:#?}");
    }

    #[test]
    fn drawn_the_light_way_every_motion_ends_at_once() {
        let main = crate::common::source::code(include_str!("../main.rs"));
        let run = &main[main.find("fn run_as(").unwrap()..];
        let run = &run[..run.find("\n}\n").unwrap()];
        let asked = run.find("if !common::graphics::moving() {").expect("the light way is asked about");
        assert!(run[asked..].contains("toolkit::motion::reduce(true);"), "and reduces motion for every part");
        assert!(run.find("toolkit::motion::reduce(true);").unwrap() < run.find("run_part(").unwrap(), "before any part starts");
    }

    fn body(code: &'static str) -> String {
        crate::common::source::code(code).split("\n#[cfg(test)]\nmod tests {").next().unwrap_or_default().to_string()
    }

    #[test]
    fn the_installers_tour_the_magnifier_and_new_search_results_fade_in() {
        let installer = body(include_str!("../installer/mod.rs"));
        let next = &installer[installer.find("Msg::NextSlide => {").expect("a new slide is a change, not a swap")..];
        assert!(next[..next.find("Msg::SlideSeen").unwrap()].contains("self.slide_seen = 0.0;") && next.contains("motion::fade("), "the new slide fades in");
        assert!(body(include_str!("../installer/pages.rs")).contains(".opacity(self.slide_seen)"));
        let magnify = body(include_str!("../ring/magnify.rs"));
        assert_eq!(magnify.matches("motion::fade(").count(), 2, "the glass fades in as it comes and out as it goes");
        let nav = body(include_str!("../store/nav.rs"));
        assert!(nav.contains("View::Search(words)) => format!(\"search:{words}\")"), "each new search is a new page that fades in");
    }
}
