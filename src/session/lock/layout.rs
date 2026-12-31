//! Where everything sits on the lock screen, and how big it is.

use super::Mode;

pub(super) fn pad() -> f64 {
    f64::from(crate::toolkit::theme::sheet().card_padding)
}

pub(super) fn gap() -> f64 {
    f64::from(crate::toolkit::theme::sheet().gap)
}

fn eye_r() -> f64 {
    f64::from(crate::toolkit::theme::sheet().entry_eye) / 2.0
}

pub(super) fn middle((w, h): (f64, f64)) -> (f64, f64) {
    let bottom = card_bottom(Mode::Pin, 0.0, 0.0, true, true);
    let cy = h / 2.0 - (TIME_TOP + bottom) / 2.0;
    (w / 2.0, cy.max(pad() - TIME_TOP))
}

pub(super) const TIME_BASE: f64 = -250.0;
pub(super) const DATE_BASE: f64 = -212.0;
const TIME_TOP: f64 = TIME_BASE - 52.0;

pub(super) fn card_top(cy: f64) -> f64 {
    cy - CARD_ABOVE
}

pub(super) fn head_row(cy: f64) -> f64 {
    card_top(cy) + pad() + BUTTON_H / 2.0
}

pub(super) fn pin_row(cy: f64) -> f64 {
    head_row(cy) + BUTTON_H / 2.0 + gap() + eye_r()
}

pub(super) fn note_row(mode: Mode, cy: f64) -> f64 {
    match mode {
        Mode::Pin => pin_row(cy) + eye_r() + gap() / 2.0 + NOTE_H / 2.0,
        Mode::Password => {
            let (_, y, _, h) = password_box(0.0, cy);
            y + h + gap() / 2.0 + NOTE_H / 2.0
        }
    }
}

fn key_top(cy: f64) -> f64 {
    note_row(Mode::Pin, cy) + NOTE_H / 2.0 + gap() + KEY_R
}

pub(super) fn keypad(cx: f64, cy: f64) -> Vec<(char, f64, f64)> {
    let keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '<', '0'];
    let top = key_top(cy);
    keys.iter().enumerate().map(|(i, k)| {
        let (col, row) = ((i % 3) as f64 - 1.0, (i / 3) as f64);
        (*k, cx + col * KEY_GAP, top + row * KEY_GAP)
    }).collect()
}

pub(super) fn switch_button(mode: Mode, cx: f64, cy: f64, phone: bool) -> (f64, f64, f64, f64) {
    let (w, h) = (SWITCH_W, BUTTON_H);
    let below_phone = if phone { NAME_ROOM } else { 0.0 };
    match mode {
        Mode::Pin => (cx - w / 2.0, key_top(cy) + 3.0 * KEY_GAP + KEY_R + gap() + below_phone, w, h),
        Mode::Password if phone => (cx - (w + gap() + 2.0 * PHONE_R) / 2.0, note_row(mode, cy) + NOTE_H / 2.0 + gap() / 2.0, w, h),
        Mode::Password => (cx - w / 2.0, note_row(mode, cy) + NOTE_H / 2.0 + gap() / 2.0, w, h),
    }
}

pub(super) fn phone_button(mode: Mode, cx: f64, cy: f64, pin_possible: bool) -> (f64, f64, f64) {
    match mode {
        Mode::Pin => (cx + KEY_GAP, key_top(cy) + 3.0 * KEY_GAP, KEY_R),
        Mode::Password => {
            let (x, y, w, h) = switch_button(Mode::Password, cx, cy, true);
            if pin_possible { (x + w + gap() + PHONE_R, y + h / 2.0, PHONE_R) } else { (cx, y + h / 2.0, PHONE_R) }
        }
    }
}

pub(super) fn card_bottom(mode: Mode, cx: f64, cy: f64, phone: bool, pin_possible: bool) -> f64 {
    let last = match mode {
        Mode::Pin => {
            let (_, y, _, h) = switch_button(mode, cx, cy, phone);
            y + h
        }
        Mode::Password if phone => {
            let (_, y, r) = phone_button(mode, cx, cy, pin_possible);
            y + r + NAME_ROOM
        }
        Mode::Password if pin_possible => {
            let (_, y, _, h) = switch_button(mode, cx, cy, false);
            y + h
        }
        Mode::Password => {
            let (_, y, _, h) = password_box(cx, cy);
            y + h + gap() / 2.0 + NOTE_H
        }
    };
    last + pad()
}

pub(super) fn password_box(cx: f64, cy: f64) -> (f64, f64, f64, f64) {
    let (w, h) = (CARD_W - 2.0 * pad(), 44.0);
    (cx - w / 2.0, head_row(cy) + BUTTON_H / 2.0 + gap(), w, h)
}

pub(super) fn eye_button(mode: Mode, cx: f64, cy: f64) -> (f64, f64, f64) {
    let r = eye_r();
    match mode {
        Mode::Pin => (cx + KEY_GAP, pin_row(cy), r),
        Mode::Password => {
            let (x, y, w, h) = password_box(cx, cy);
            (x + w - h / 2.0, y + h / 2.0, r)
        }
    }
}

pub(super) fn pin_dot(cx: f64, i: usize) -> f64 {
    cx + (i as f64 - (crate::common::pin::LENGTH as f64 - 1.0) / 2.0) * PIN_DOT_GAP
}

pub(super) const EYE_REACH: f64 = 22.0;
pub(super) const PIN_DOT_GAP: f64 = 18.0;
pub(super) const PIN_DOT_R: f64 = 6.0;
pub(super) const DOT_GAP: f64 = 13.0;
pub(super) const NOTE_H: f64 = 20.0;
const NAME_ROOM: f64 = 30.0;

pub(super) fn typing_room(cx: f64, cy: f64) -> (f64, f64) {
    let (ex, _, er) = eye_button(Mode::Password, cx, cy);
    (cx, 2.0 * (ex - er - 8.0 - cx))
}

const PHONE_R: f64 = KEY_R;
const SWITCH_W: f64 = 176.0;

const CARD_ABOVE: f64 = 182.0;
pub(super) const CARD_W: f64 = 392.0;
pub(super) const BUTTON_H: f64 = 34.0;

pub(super) const KEY_R: f64 = 22.0;

pub(super) const KEY_GAP: f64 = 56.0;
