//! Making the report window fit a short screen.

use super::{Msg, Reporter, DETAILS_HIGH, DETAILS_LEAST, WRITING_LINES_DETAILS_LEAST, WRITING_LINES, WRITING_LINES_LEAST};
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::{App, Ui};
use crate::toolkit::widget::Node;

fn known(room: Option<f32>) -> Option<f32> {
    room.filter(|r| r.is_finite() && *r > 0.0)
}

pub(super) fn laid_width(window: u32, screens: &[[i32; 4]]) -> u32 {
    let widest = screens.iter().filter_map(|p| u32::try_from(p[2]).ok()).max().filter(|w| *w > 0);
    widest.map_or(window, |w| window.min(w))
}

pub(super) fn pick(room: Option<f32>, least: usize, mut height: impl FnMut(usize, bool) -> f32) -> (usize, bool) {
    let Some(room) = known(room) else { return (WRITING_LINES, false) };
    if height(least, true) > room {
        return (least, true);
    }
    for tight in [false, true] {
        if let Some(n) = (least..=WRITING_LINES).rev().find(|n| height(*n, tight) <= room) {
            return (n, tight);
        }
    }
    (least, true)
}

pub(super) fn details_for(over: f32) -> f32 {
    if !over.is_finite() || over <= 0.0 {
        return DETAILS_HIGH;
    }
    (DETAILS_HIGH - over).clamp(DETAILS_LEAST, DETAILS_HIGH)
}

impl Reporter {
    pub(super) fn natural(&self, node: Node<Msg>) -> f32 {
        Ui::new(node, Theme::chosen()).natural_height(self.wide)
    }

    pub(super) fn fit_to(&mut self, wide: f32, tall: Option<f32>) {
        self.wide = wide;
        self.scrolls = false;
        self.details_high = DETAILS_HIGH;
        let (lines, tight) = self.roomiest(tall, WRITING_LINES_LEAST);
        self.set_box(lines, tight);
        if let (true, Some(tall)) = (self.details || self.picture.is_some(), known(tall)) {
            if self.details {
                self.details_high = details_for(self.natural(self.view()) - tall);
            }
            let (lines, tight) = self.roomiest(Some(tall), WRITING_LINES_DETAILS_LEAST);
            self.set_box(lines, tight);
        }
        if known(tall).is_some_and(|tall| self.natural(self.view()) > tall) {
            self.scrolls = true;
            self.set_box(WRITING_LINES, false);
            self.details_high = DETAILS_HIGH;
        }
    }

    fn roomiest(&mut self, room: Option<f32>, least: usize) -> (usize, bool) {
        pick(room, least, |n, tight| {
            self.set_box(n, tight);
            self.natural(self.view())
        })
    }

    pub(super) fn set_box(&mut self, lines: usize, tight: bool) {
        self.lines = lines;
        self.tight = tight;
        self.box_high = Some(self.natural(self.writing_alone(lines)));
    }

    fn writing_alone(&self, lines: usize) -> crate::toolkit::widget::Node<Msg> {
        crate::toolkit::widget::entry(String::new(), "", Msg::Typed).lines(lines)
    }
}
