//! Every switch that hands something the person's own standing, with the password refused.

use super::ai_programs::AiPrograms;
use super::appearance::Appearance;
use super::bluetooth::Bluetooth;
use super::keyboard::{made_key, Keyboard};
use crate::common::files::setting;
use crate::common::own_helpers::{kept_at, record};
use crate::common::password_ask::{self, Guard, GUARDED};
use crate::plugins::press_asks::{self, stand};
use crate::settings::ui::stand::Stand;
use crate::settings::ui::{Kit, Page};
use crate::toolkit::window::{with_named, with_press};

const NOT_GIVEN: &str = "Password not given";
const NOW: u32 = 8;

fn refused<P: Page + 'static>(page: P, key: &str, f: impl FnOnce(&mut P, &mut Kit)) -> (Option<String>, usize) {
    let mut s = Stand::new(Box::new(page));
    let ((), asked) = password_ask::refused(|| with_named(true, Some(7), || with_press(Some(7), || s.page::<P, _>(f))));
    s.turn();
    (s.red(key), asked.len())
}

fn walk(g: Guard, home: &std::path::Path) -> Option<String> {
    match g {
        Guard::ScreenReader => {
            let (said, asked) = refused(Appearance::made_up(), "appearance:reader", |p, k| p.read_aloud(k, true));
            assert!(asked == 1 && setting(crate::common::screen_reader::KEY) != "on", "{g:?}");
            said
        }
        Guard::OnScreenKeyboard => {
            let (said, asked) = refused(Keyboard::made_up(), "keyboard-button", |p, k| p.keyboard_button(k, true));
            assert!(asked == 1 && setting("keyboard_button") != "on", "{g:?}");
            said
        }
        Guard::MadeInput => {
            let id = "0FAC:0ADE";
            let (said, asked) = refused(Keyboard::made_up(), &made_key(id), |p, k| p.allow_made(k, id.into(), "keyd virtual keyboard", true));
            assert_eq!(asked, 1, "{g:?}");
            said
        }
        Guard::Pair | Guard::Forget => {
            let (page, path) = Bluetooth::made_up_speaker();
            let at = path.clone();
            let (said, asked) = refused(page, &path, |p, k| if g == Guard::Pair { p.pair(k, at) } else { p.forget(k, &at) });
            assert_eq!(asked, 1, "{g:?}");
            said
        }
        Guard::Visible => {
            let (said, asked) = refused(Bluetooth::made_up(), "bluetooth:visible", |p, k| p.set_visible(k, true));
            assert_eq!(asked, 1, "{g:?}");
            said
        }
        Guard::AiShare => {
            let (root, at) = (home.join("ai"), home.join("shared-home"));
            std::fs::create_dir_all(at.join("Projects")).unwrap();
            let (said, asked) = refused(AiPrograms::made_up_in(root.clone(), at.clone()), "ai:share", |p, k| p.chosen(k, Some(at.join("Projects"))));
            assert!(asked == 1 && crate::store::fence::shared(&root, &at).is_empty(), "{g:?}");
            said
        }
        Guard::Control | Guard::Capture => {
            let what = if g == Guard::Control { "control" } else { "capture" };
            let (not, _) = password_ask::refused(|| crate::plugins::give("org.example.Steer", &[(what, true)], Some(7)));
            not.map(|n| n.why).filter(|w| !w.is_empty())
        }
    }
}

#[test]
fn a_refused_password_switches_nothing_on_and_says_so() {
    let Some(home) = crate::common::scratch_home::inside() else {
        return crate::common::scratch_home::rerun(module_path!(), "a_refused_password_switches_nothing_on_and_says_so");
    };
    let plugins = crate::common::files::data_home().join("trindle/plugins");
    let reader = plugins.join(crate::common::own_hands::SCREEN_READER);
    std::fs::create_dir_all(reader.join("bin")).unwrap();
    std::fs::write(reader.join("bin/trindle-screen-reader"), "").unwrap();
    crate::common::own_hands::mark(&plugins, crate::common::own_hands::SCREEN_READER, &"a".repeat(64)).unwrap();
    kept_at(&home.join("record"), || {
        let nothing = record().text();
        for g in GUARDED {
            let seen = stand::standing(NOW, || {
                let said = walk(g, &home);
                if matches!(g, Guard::Control | Guard::Capture) {
                    assert!(said.is_some_and(|w| !w.is_empty()), "{g:?}: nothing said");
                } else {
                    assert_eq!(said.as_deref(), Some(NOT_GIVEN), "{g:?}");
                }
            });
            assert!(!seen.clicker && !seen.steers && !seen.on_while_asked, "{g:?}: on in the compositor");
            assert_eq!(record().text(), nothing, "{g:?}: marked");
        }
        let seen = stand::standing(NOW, || {
            let (said, _) = refused(Keyboard::made_up(), "keyboard-clicker", |p, k| p.clicking_helper(k, true));
            assert_eq!((said.as_deref(), stand::seen().clicker), (Some(NOT_GIVEN), false), "the clicking aid was left on");
        });
        assert_eq!((seen.sent, seen.clicker, seen.waits, seen.on_while_asked), (vec!["on", "drop"], false, None, false), "the clicking aid");
        assert_eq!(record().text(), nothing, "the clicking aid: marked");
        let seen = stand::standing(NOW, || {
            let (kept, _) = password_ask::refused(press_asks::clicker_keep);
            assert!(kept.is_err(), "Keep went through with the box closed");
        });
        assert_eq!((seen.sent, seen.clicker), (Vec::new(), false), "Keep");
        assert_eq!(record().text(), nothing, "Keep: marked");
    });
}
