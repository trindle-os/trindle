//! A browser on a box's socket that stays up is offered what was copied while something else had the keyboard.

#[cfg(test)]
use crate::rig::*;

use super::clipboards::{click_window, copied_by_a_box, wayland_gets, Clips, KIND};

fn browser_after(rig: &mut Rig, browser: usize, manager: usize, words: &str, what: &str) {
    let mut none = Clips(Vec::new());
    assert!(wayland_gets(rig, &mut none, browser, false, words.as_bytes()), "after {what}: the program that stayed up was never offered the copy made meanwhile");
    let later = format!("{words}, again");
    rig.control_copy(manager, KIND, later.as_bytes());
    assert!(wayland_gets(rig, &mut none, browser, false, later.as_bytes()), "after {what}: a copy made after it was not offered either");
}

#[test]
fn a_program_that_stays_up_is_offered_what_was_copied_while_something_else_had_the_keyboard() {
    alone("rig::tests::clipboard_focus::a_program_that_stays_up_is_offered_what_was_copied_while_something_else_had_the_keyboard", |dir| {
        let mut rig = Rig::new(dir);
        let front = rig.join(ClientState::default());
        let browser = rig.boxed_as(Some("org.flatpak"), Some("com.brave.Browser"));
        let manager = rig.join(ClientState::default());
        let (sf, sb) = (rig.window(front, false), rig.window(browser, false));
        let (wf, wb) = (rig.server_side(front, &sf), rig.server_side(browser, &sb));
        let (wf, wb) = (rig.state.window_for_surface(&wf).unwrap(), rig.state.window_for_surface(&wb).unwrap());
        rig.state.space.map_element(wf, (0, 0), true);
        rig.state.space.map_element(wb, (600, 300), true);
        rig.window_listen(browser);
        rig.control_listen(manager);

        click_window(&mut rig, browser, &sb);
        let locker = rig.lock_screen();
        rig.lock_by(locker);
        rig.lock_surfaces(locker);
        rig.control_copy(manager, KIND, b"While locked");
        rig.unlock_by(locker);
        browser_after(&mut rig, browser, manager, "While locked", "the lock screen");

        click_window(&mut rig, browser, &sb);
        let panel = rig.join(ClientState::default());
        rig.panel(panel, "ring");
        rig.control_copy(manager, KIND, b"While the ring was open");
        rig.hang_up(panel);
        browser_after(&mut rig, browser, manager, "While the ring was open", "a panel that took every key");

        click_window(&mut rig, front, &sf);
        rig.control_copy(manager, KIND, b"While the other had it");
        click_window(&mut rig, browser, &sb);
        browser_after(&mut rig, browser, manager, "While the other had it", "another program had the keyboard");

        click_window(&mut rig, front, &sf);
        rig.control_copy(manager, KIND, b"Before the front program ended");
        rig.hang_up(front);
        browser_after(&mut rig, browser, manager, "Before the front program ended", "the program in front ended");
    });
}

#[test]
fn the_log_says_who_has_the_keyboard_and_what_was_offered_and_never_the_words() {
    alone("rig::tests::clipboard_focus::the_log_says_who_has_the_keyboard_and_what_was_offered_and_never_the_words", |dir| {
        use std::sync::{Arc, Mutex};
        struct Sink(Arc<Mutex<Vec<u8>>>);
        impl std::io::Write for Sink {
            fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }
        let written = Arc::new(Mutex::new(Vec::new()));
        let again = written.clone();
        let logger = tracing_subscriber::fmt().with_writer(move || Sink(again.clone())).with_ansi(false).finish();
        let _logging = tracing::subscriber::set_default(logger);
        let mut rig = Rig::new(dir);
        let [(behind, _), (front, _)] = two_windows(&mut rig);
        let manager = rig.join(ClientState::default());
        rig.window_copy(front, KIND, b"Letter to John Smith");
        for _ in 0..3 {
            rig.window_copy(behind, KIND, b"Letter written behind");
        }
        rig.control_copy(manager, KIND, b"Second letter to John Smith");
        let said = String::from_utf8(written.lock().unwrap().clone()).unwrap();
        assert!(said.contains("the keyboard and the clipboard go to a program"), "a change of keyboard went unsaid: {said}");
        assert!(said.matches("a copy was offered").count() >= 2, "a copy went unsaid: {said}");
        assert_eq!(said.matches("a copy by a program without the keyboard was refused").count(), 1, "a refused copy was not said once: {said}");
        assert!(!said.contains("John") && !said.contains("Letter") && !said.contains("text/plain"), "the log carries what was copied: {said}");
    });
}

#[test]
fn a_program_with_a_menu_open_is_offered_copies_when_the_keyboard_is_given_to_nothing() {
    alone("rig::tests::clipboard_focus::a_program_with_a_menu_open_is_offered_copies_when_the_keyboard_is_given_to_nothing", |dir| {
        let mut rig = Rig::new(dir);
        let browser = rig.boxed_as(Some("org.flatpak"), Some("com.brave.Browser"));
        let manager = rig.join(ClientState::default());
        let (window, _top) = rig.window_and_top(browser, (300, 200));
        rig.window_listen(browser);
        rig.control_listen(manager);
        rig.onto_the_window_in_front();
        let menu = rig.menu_with_grab(browser, &window);
        rig.state.give_keyboard(None, smithay::utils::SERIAL_COUNTER.next_serial());
        rig.pump();
        rig.control_copy(manager, KIND, b"While the menu was open");
        menu.destroy();
        rig.pump();
        browser_after(&mut rig, browser, manager, "While the menu was open", "the keyboard was given to nothing under a menu");
    });
}

fn two_windows(rig: &mut Rig) -> [(usize, wayland_client::protocol::wl_surface::WlSurface); 2] {
    let programs = [(0, 0), (600, 300)].map(|place| {
        let who = rig.join(ClientState::default());
        let surface = rig.window(who, false);
        let server = rig.server_side(who, &surface);
        let window = rig.state.window_for_surface(&server).unwrap();
        rig.state.space.map_element(window, place, true);
        rig.window_listen(who);
        (who, surface)
    });
    for (who, surface) in &programs {
        click_window(rig, *who, surface);
    }
    programs
}

#[test]
fn a_program_whose_copy_is_refused_is_told_and_the_copy_before_stays() {
    alone("rig::tests::clipboard_focus::a_program_whose_copy_is_refused_is_told_and_the_copy_before_stays", |dir| {
        let mut rig = Rig::new(dir);
        let [(browser, _), (front, _)] = two_windows(&mut rig);
        rig.window_copy(front, KIND, b"Copied by the program in front");
        rig.window_copy(browser, KIND, b"Written by a page behind");
        assert_eq!((rig.copies_cancelled(browser), rig.copies_cancelled(front)), (1, 0), "the refused copy, and it alone, is cancelled");
        assert!(wayland_gets(&mut rig, &mut Clips(Vec::new()), front, false, b"Copied by the program in front"), "the copy before is gone");
    });
}

#[test]
fn the_copy_in_use_is_not_cancelled_by_asking_for_it_again() {
    alone("rig::tests::clipboard_focus::the_copy_in_use_is_not_cancelled_by_asking_for_it_again", |dir| {
        let mut rig = Rig::new(dir);
        let [(behind, first), (front, second)] = two_windows(&mut rig);
        click_window(&mut rig, behind, &first);
        rig.window_copy(behind, KIND, b"Still the copy");
        click_window(&mut rig, front, &second);
        rig.window_copy_again(behind);
        assert_eq!(rig.copies_cancelled(behind), 0);
        assert!(wayland_gets(&mut rig, &mut Clips(Vec::new()), front, false, b"Still the copy"), "the copy in use is gone");
    });
}

#[test]
fn a_program_whose_selection_is_refused_is_told() {
    alone("rig::tests::clipboard_focus::a_program_whose_selection_is_refused_is_told", |dir| {
        let mut rig = Rig::new(dir);
        let [(behind, _), (front, _)] = two_windows(&mut rig);
        rig.window_select(front, KIND);
        rig.window_select(behind, KIND);
        let told = [behind, front].map(|who| rig.programs[who].program.primary_cancelled);
        assert_eq!(told, [1, 0], "the refused selection, and it alone, is cancelled");
    });
}

#[test]
fn a_program_whose_drag_is_refused_is_told() {
    alone("rig::tests::clipboard_focus::a_program_whose_drag_is_refused_is_told", |dir| {
        let mut rig = Rig::new(dir);
        let [_, (front, surface)] = two_windows(&mut rig);
        rig.drag_from(front, &surface, KIND, b"Dragged too late");
        assert!(!rig.dragging());
        assert_eq!(rig.copies_cancelled(front), 1);
    });
}

#[test]
fn a_copy_made_in_a_box_is_said_to_be_a_boxs() {
    alone("rig::tests::clipboard_focus::a_copy_made_in_a_box_is_said_to_be_a_boxs", |dir| {
        let mut rig = Rig::new(dir);
        let [(boxed, sb), (front, sf)] = two_boxed_and_front(&mut rig);
        let manager = rig.join(ClientState::default());
        rig.control_listen(manager);
        assert_eq!(copied_by_a_box(), None, "nothing copied yet");
        click_window(&mut rig, boxed, &sb);
        rig.window_copy(boxed, "text/uri-list", b"file:///home/john/notes.txt\r\n");
        assert_eq!(copied_by_a_box(), Some(true), "a box's copy was not said to be a box's");
        click_window(&mut rig, front, &sf);
        rig.window_copy(front, KIND, b"Copied in front");
        assert_eq!(copied_by_a_box(), Some(false));
        rig.control_copy(manager, KIND, b"Put back by the manager");
        assert_eq!(copied_by_a_box(), Some(false));
    });
}

fn two_boxed_and_front(rig: &mut Rig) -> [(usize, wayland_client::protocol::wl_surface::WlSurface); 2] {
    let boxed = rig.boxed_as(Some("org.flatpak"), Some("org.example.Notes"));
    let front = rig.join(ClientState::default());
    let (sb, sf) = (rig.window(boxed, false), rig.window(front, false));
    let (wb, wf) = (rig.server_side(boxed, &sb), rig.server_side(front, &sf));
    let (wb, wf) = (rig.state.window_for_surface(&wb).unwrap(), rig.state.window_for_surface(&wf).unwrap());
    rig.state.space.map_element(wb, (0, 0), true);
    rig.state.space.map_element(wf, (600, 300), true);
    rig.window_listen(boxed);
    rig.window_listen(front);
    [(boxed, sb), (front, sf)]
}
