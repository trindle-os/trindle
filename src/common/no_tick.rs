//! Ticks only where something is confirmed, and no green state dot.

use std::time::Duration;

pub const CONFIRM_ICON: &str = crate::common::ui::TICK_ICON;
pub const MARK_ICON: &str = "media-record-symbolic";
pub fn confirm_look<M>(mut button: crate::toolkit::widget::Node<M>, armed: bool) -> crate::toolkit::widget::Node<M> {
    if !armed {
        return button;
    }
    let mut said = None;
    if let crate::toolkit::widget::What::Button { icon, words: Some(words), .. } = &mut button.what {
        if !icon.is_empty() {
            *icon = CONFIRM_ICON.into();
            said = Some(crate::common::ui::click_again(words));
        }
    }
    if let Some(said) = said {
        button = button.spoken(said);
    }
    button.filled()
}

pub const CONFIRM_PAUSE: Duration = Duration::from_millis(500);

pub fn confirm_stays() -> Duration {
    crate::toolkit::theme::sheet().armed.max(CONFIRM_PAUSE * 2)
}

#[derive(Default)]
pub struct Twice {
    number: u32,
    armed: Option<Option<u32>>,
    ripe: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Press {
    Armed(u32),
    TooSoon,
    Yes,
}

impl Twice {
    pub fn armed(&self) -> bool {
        self.armed.is_some()
    }

    pub fn press(&mut self, press: Option<u32>) -> Press {
        let Some(first) = self.armed else {
            self.number += 1;
            (self.armed, self.ripe) = (Some(press), false);
            return Press::Armed(self.number);
        };
        if !self.ripe || (press.is_some() && press == first) {
            return Press::TooSoon;
        }
        self.disarm();
        Press::Yes
    }

    pub fn ripen(&mut self, number: u32) {
        self.ripe |= self.armed() && number == self.number;
    }

    pub fn lapse(&mut self, number: u32) -> bool {
        let lapsed = self.armed() && number == self.number;
        if lapsed {
            self.disarm();
        }
        lapsed
    }

    pub fn disarm(&mut self) {
        (self.armed, self.ripe) = (None, false);
    }
}
pub const SHOWN_SECONDS: u32 = 2;

#[cfg(test)]
mod tests {
    fn banned() -> Vec<String> {
        vec![
            ["object", "select"].join("-"),
            ["TICK", "ICON"].join("_"),
            ["TICK", "SECONDS"].join("_"),
            ["Tone", "Good"].join("::"),
            ["theme", "good()"].join("::"),
        ]
    }

    const ALLOWED: [(&str, &str); 2] = [
        ("common/app_theme.rs", "solid(theme::good())"),
        ("settings/tests/colours.rs", "let status = [theme::good()"),
    ];

    #[test]
    fn every_button_that_asks_twice_is_filled_through_the_one_helper() {
        let own: Vec<_> = super::super::save_is_a_word::all_lines().into_iter()
            .filter(|(file, line)| file != "common/no_tick.rs" && !file.starts_with("toolkit/") && line.contains(".filled()"))
            .collect();
        assert!(own.is_empty(), "a button is filled on its own, not through no_tick::confirm_look: {own:#?}");
    }

    #[test]
    fn an_armed_worded_button_asks_to_be_pressed_again() {
        use crate::toolkit::widget::{main_action, Node, What};
        let name = |armed| {
            let button: Node<()> = super::confirm_look(main_action("list-add-symbolic", "Install"), armed);
            let What::Button { spoken, .. } = &button.what else { panic!("not a button") };
            spoken.clone()
        };
        assert_eq!(name(false), None);
        assert_eq!(name(true).as_deref(), Some("Click again to install"));
    }

    #[test]
    fn no_tick_glyph_or_green_state_dot_is_drawn() {
        let found: Vec<_> = super::super::save_is_a_word::all_lines().into_iter()
            .filter(|(file, line)| file != "common/no_tick.rs" && !file.starts_with("toolkit/") && banned().iter().any(|b| line.contains(b.as_str()))
                && !ALLOWED.iter().any(|(f, w)| file.ends_with(f) && line.contains(w)))
            .collect();
        assert!(found.is_empty(), "a tick or a green state dot is drawn: {found:#?}");
    }
}
