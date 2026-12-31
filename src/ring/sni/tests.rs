//! Tests of the tray icons.

use crate::toolkit::colour::Colour;
use crate::toolkit::icon::Icons;
use crate::toolkit::widget::{Pen, Rect};

use super::*;
use super::menu::{menu_frame, menu_line, menu_words, Part};

pub(in crate::ring) fn sni_code() -> &'static str {
    static CODE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CODE.get_or_init(|| {
        let files = [include_str!("look.rs"), include_str!("menu.rs"), include_str!("outside.rs"), include_str!("mod.rs")];
        files.iter().map(|text| crate::common::source::code(text).split("\n#[cfg(test)]\nmod tests {").next().unwrap_or_default().replace("#[cfg(test)]\nmod tests;\n", "")).collect::<Vec<_>>().join("\n")
    })
}

fn lines(words: &[&str]) -> Vec<Part> {
    words.iter().map(|w| menu_line(w.to_string(), msg(|_| {}))).collect()
}

#[test]
fn a_menu_says_its_lines_in_order() {
    let mut parts = lines(&["Open", "Pause", "Mute"]);
    parts.extend(lines(&["Quit"]));
    assert_eq!(menu_frame(parts).said(), ["Open", "Pause", "Mute", "Quit"]);
}

#[test]
fn an_icon_outside_the_set_is_told_from_its_names_alone() {
    let want = |name: &str, folder: &str| Some(Want { name: name.into(), folder: folder.into() });
    assert_eq!(wanted_outside("player", "/mnt/share/icons", false, false), want("player", "/mnt/share/icons"));
    assert_eq!(wanted_outside("player", "/mnt/share/icons", false, true), want("player", "/mnt/share/icons"));
    assert_eq!(wanted_outside("player", "/mnt/share/icons", true, false), None);
    assert_eq!(wanted_outside("player", "", false, false), None);
    assert_eq!(wanted_outside("", "/mnt/share/icons", false, false), None);
    assert_eq!(wanted_outside("/mnt/share/player.png", "/mnt/share/icons", false, false), want("/mnt/share/player.png", ""));
    assert_eq!(wanted_outside("/mnt/share/player.png", "", false, true), None);
}

#[test]
fn one_look_for_an_icon_is_out_at_a_time_and_an_old_answer_is_not_shown() {
    let want = |name: &str| Some(Want { name: name.into(), folder: "/mnt/share/icons".into() });
    let mut outside = Outside::default();
    assert_eq!(outside.asks(None), Step::Nothing);
    assert_eq!(outside.asks(want("a")), Step::Look(want("a").unwrap()));
    assert_eq!(outside.asks(want("a")), Step::Nothing);
    assert_eq!(outside.asks(want("b")), Step::Nothing);
    assert_eq!(outside.back(), (false, Step::Look(want("b").unwrap())));
    assert_eq!(outside.back(), (true, Step::Nothing));
    assert_eq!(outside.asks(want("b")), Step::Look(want("b").unwrap()));
    assert_eq!(outside.asks(None), Step::Nothing);
    assert_eq!(outside.back(), (false, Step::Nothing));
    let stand_in = || Rc::new(Look::Named("trindle-generic-01".into()));
    let mut outside = Outside::default();
    assert!(!outside.keeps(&want("a"), stand_in()), "nothing was on show to keep");
    assert_eq!(outside.asks(want("a")), Step::Look(want("a").unwrap()));
    assert_eq!(outside.back(), (true, Step::Nothing));
    assert!(matches!(outside.shows(Some(Look::Named("/mnt/share/icons/a-symbolic.svg".into()))).as_deref(), Some(Look::Named(n)) if n.starts_with("/mnt")));
    assert!(outside.keeps(&want("a"), stand_in()), "the icon blinked to its stand-in while it was looked for again");
    assert!(!outside.keeps(&want("b"), stand_in()) && !outside.keeps(&want("a"), stand_in()));
    outside.asks(want("a"));
    outside.back();
    assert!(outside.shows(Some(Look::Named("/mnt/share/a.svg".into()))).is_some());
    assert!(outside.keeps(&want("a"), stand_in()));
    assert!(matches!(outside.shows(None).as_deref(), Some(Look::Named(n)) if n == "trindle-generic-01"));
    assert!(outside.shows(None).is_none());
}

#[test]
#[ignore]
fn shoot_ring_tray_menu() {
    let mut parts = vec![menu_words("Playing now".into())];
    parts.extend(lines(&["Open", "Pause", "Mute", "Share", "Settings", "Quit"]));
    crate::ring::shots::save("tray-menu", widget::placed(widget::card(menu_frame(parts)).snug().floats(), |_, _| (8.0, 8.0)), (300, 260));
}
#[test]
fn shoot_flow_tray_menu() {
    let parts = lines(&["Connect", "Disconnect", "Settings"]);
    crate::ring::shots::save("tray-menu-flow", widget::placed(widget::card(menu_frame(parts)).snug().floats(), |_, _| (8.0, 8.0)), (330, 160));
}

#[test]
fn a_tray_icon_with_none_is_drawn_in_the_ink_alone() {
    let (t, fonts, icons) = (crate::toolkit::theme::Theme::new(false, ""), crate::toolkit::text::Fonts::new(), Icons::new());
    let pen = Pen { theme: &t, fonts: &fonts, icons: &icons, scale: 1.0 };
    let look = Look::shape(Rc::new(Icons::new()), crate::common::apps::generic_icon_for("org.example.Flow", "Flow"));
    let ink = Colour::rgb(1.0, 1.0, 1.0);
    let mut pix = tiny_skia::Pixmap::new(24, 24).unwrap();
    look.paint(&mut pix.as_mut(), Rect { x: 0.0, y: 0.0, w: 24.0, h: 24.0 }, ink, &pen);
    let drawn: Vec<_> = pix.pixels().iter().filter(|p| p.alpha() > 0).collect();
    assert!(!drawn.is_empty(), "something is drawn");
    assert!(drawn.iter().all(|p| p.red() == p.green() && p.green() == p.blue()), "only the ink's own colour");
}

#[test]
fn the_tray_takes_no_more_than_its_ceiling_of_items() {
    assert!(room_for_another(0, 0) && room_for_another(ITEMS_MOST - 1, 0));
    assert!(!room_for_another(ITEMS_MOST, 0) && !room_for_another(usize::MAX, 0));
    assert!(room_for_another(ITEMS_PER_PROCESS - 1, ITEMS_PER_PROCESS - 1) && !room_for_another(ITEMS_PER_PROCESS, ITEMS_PER_PROCESS));
}

#[test]
#[ignore]
fn shoot_bar_tray_menu_tab() {
    let parts = lines(&["Connect", "Disconnect", "Hide"]);
    let tab = widget::card(menu_frame(parts)).snug().tab(crate::ring::view::bar::popup_tab_radius());
    crate::ring::shots::save("tray-menu-bar-tab", widget::placed(tab, |(_, ch), (_, ah)| (20.0, ah - ch)), (300, 170));
}

#[test]
fn a_tray_icon_that_changes_many_times_a_second_is_asked_once_a_wait() {
    let mut pace = Pace::default();
    let asked = (0..50).filter(|_| pace.heard()).count();
    assert_eq!(asked, 1);
    assert!(pace.ended(), "a change heard in the wait is asked for when it ends");
    assert!(pace.heard());
    assert!(!pace.ended(), "nothing heard, nothing asked");
    assert!(pace.heard(), "a quiet item is asked at once");
    assert!(sni_code().contains("if !item.pace.borrow_mut().heard() {\n            return;"));
}

fn tray_menu() -> crate::toolkit::widget::Node<()> {
    use super::menu::menu_line_in;
    menu_frame(vec![menu_line_in("Open the main window".into(), true, ()), menu_line_in("Preferences".into(), true, ()),
                    menu_line_in(crate::toolkit::t!("ring-bar-hide").into(), true, ()), menu_line_in(crate::toolkit::t!("ring-close").into(), true, ())])
}

#[test]
fn no_line_of_a_tray_menu_breaks_or_is_cut_at_any_scale_or_in_any_language() {
    use crate::ring::menu_look::drawn::{on_bar, on_ring, whole, SCALES};
    for tag in crate::common::shipped_languages::tags() {
        crate::common::shipped_languages::in_language(&tag, || {
            for scale in SCALES {
                whole(&format!("{tag}: a tray menu on the ring"), on_ring(tray_menu()), 4, (500.0, 400.0), scale, false);
                whole(&format!("{tag}: a tray menu on the bar"), on_bar(tray_menu()), 4, (500.0, 400.0), scale, false);
            }
        });
    }
}

#[test]
#[ignore]
fn shoot_tray_menu() {
    use crate::ring::menu_look::drawn::{on_bar, on_page, on_ring, whole};
    let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/menu-pics".into()));
    std::fs::create_dir_all(&out).unwrap();
    for scale in [1.25, 1.5, 2.0] {
        on_page(&whole("a tray menu", on_ring(tray_menu()), 4, (280.0, 240.0), scale, false)).save_png(out.join(format!("ring-tray-at-{scale}.png"))).unwrap();
        on_page(&whole("a tray menu", on_bar(tray_menu()), 4, (280.0, 240.0), scale, false)).save_png(out.join(format!("bar-tray-at-{scale}.png"))).unwrap();
    }
}

#[derive(Clone, Default)]
struct Heard(std::sync::Arc<std::sync::Mutex<Vec<String>>>);

impl Heard {
    fn note(&self, what: String) {
        self.0.lock().unwrap().push(what);
    }
}

struct StandItem(Heard);

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl StandItem {
    #[zbus(name = "ProvideXdgActivationToken")]
    fn pass(&self, token: &str) {
        self.0.note(format!("pass {token}"));
    }
    fn activate(&self, _x: i32, _y: i32) {
        self.0.note("pressed".into());
    }
    fn secondary_activate(&self, _x: i32, _y: i32) {
        self.0.note("middle pressed".into());
    }
}

struct StandMenu(Heard);

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl StandMenu {
    fn event(&self, id: i32, what: &str, _data: Value<'_>, _time: u32) {
        self.0.note(format!("{what} {id}"));
    }
}

#[test]
fn a_press_that_opens_an_icons_window_asks_for_a_token_and_a_middle_click_asks_for_none() {
    use crate::toolkit::bus::testing::{own_daemon, until};
    const PLACE: &str = "/Stand";
    let daemon = own_daemon();
    let heard = Heard::default();
    let program = zbus::blocking::connection::Builder::address(daemon.1.as_str()).unwrap()
        .serve_at(PLACE, StandItem(heard.clone())).unwrap()
        .serve_at(PLACE, StandMenu(heard.clone())).unwrap()
        .build().unwrap();
    let name = program.unique_name().unwrap().to_string();
    let lp = Loop::new();
    let bus = Bus::at(&lp, &daemon.1).unwrap();
    let asked = heard.clone();
    crate::common::run::vouch_with(Rc::new(move |call: Box<dyn FnOnce(Option<String>)>| {
        asked.note("asked".into());
        call(Some("token".into()));
    }));
    let gives = |want: &[&str]| {
        let h = heard.clone();
        let count = want.len();
        until(&lp, move || h.0.lock().unwrap().len() >= count);
        assert_eq!(std::mem::take(&mut *heard.0.lock().unwrap()), want);
    };
    press_item(&bus, &lp, &name, PLACE, "Activate", |_| {});
    gives(&["asked", "pass token", "pressed"]);
    press_item(&bus, &lp, &name, PLACE, "SecondaryActivate", |_| {});
    gives(&["middle pressed"]);
    menu::choose(&bus, &lp, &name, PLACE, 7);
    gives(&["asked", "clicked 7"]);
}
