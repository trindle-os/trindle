//! An app's right click menu.

use std::path::Path;
use std::rc::Rc;
use std::time::Duration;

use crate::common::{apps, autostart, favourites, other_gpu};
use crate::common::removal::{self, How};
use crate::common::run::{admin_error, admin_helper, capture, on_thread};
use crate::ring::{kept, menu_button, menu_look, open_windows, store};
use crate::ring::ctx::{Ctx, msg, Msg, Program};
use crate::ring::windows::Window;
use crate::toolkit::t;
use crate::toolkit::widget::{button, card, column, label, Length, Node, note, ring, row, space, title, Tone};

use super::Face;

fn failure(detail: String) -> String {
    eprintln!("trindle-ring: a removal failed: {}", detail.trim());
    t!("ring-uninstall-failed").to_string()
}

fn begin_removal(removing: &mut Vec<String>, id: &str) -> bool {
    if removing.iter().any(|r| r == id) {
        return false;
    }
    removing.push(id.to_string());
    true
}

pub(in crate::ring) fn app_menu_frame(mut items: Vec<Node<Msg>>, tools: Vec<Node<Msg>>, close: Option<Node<Msg>>, notes: Vec<Node<Msg>>) -> Node<Msg> {
    let sheet = crate::toolkit::theme::sheet();
    items.push(space().height(Length::Fixed(menu_look::group_gap())));
    items.push(menu_look::tool_row(tools, close, sheet.ring_button_gap));
    for note in notes {
        items.push(space().height(Length::Fixed(menu_look::group_gap())));
        items.push(note);
    }
    card(menu_look::frame(items)).snug().width(Length::Shrink).on_escape(msg(|f| f.close_menu()))
}

fn menu_notes(full: bool) -> Vec<Node<Msg>> {
    if full { vec![note(t!("ring-middle-full", n = store::MAX_FAVOURITES))] } else { Vec::new() }
}

fn uninstall_words() -> [&'static str; 3] {
    [t!("ring-uninstall"), t!("ring-uninstalling"), t!("ring-uninstalled")]
}

fn hide_words() -> [&'static str; 3] {
    [crate::common::t_ring_or_bar!(t!("ring-take-off"), t!("ring-take-off-bar")), t!("ring-taking-off"), t!("ring-taken-off")]
}

const TIP_SECONDS: u64 = 2;

pub(super) const MENU_TITLE_CHARS: usize = 28;

pub(super) enum Gone {
    Done(bool, String),
}

pub(super) struct FlatAsk {
    id: String,
    bytes: Option<u64>,
    uncounted: bool,
    working: bool,
    said: Option<(String, Tone)>,
}

pub(super) fn startup_button(launcher: &Path) -> Node<Msg> {
    let on = autostart::of_launcher(launcher).is_some();
    let launcher = launcher.to_path_buf();
    let b = if on { button("system-run-symbolic", t!("ring-startup-remove")).on(true) } else { crate::toolkit::widget::remove("system-run-symbolic", t!("ring-startup-add")) };
    b.on_press(msg(move |f| {
            let _ = autostart::toggle_app(&launcher);
            f.close_menu();
            f.win_menu = None;
        }))
}

fn other_gpu_button(i: usize, env: Vec<(String, String)>) -> Node<Msg> {
    button("video-display-symbolic", t!("ring-other-gpu")).on_press(msg(move |f| {
        let started = f.menu_app(i).is_some_and(|a| apps::launch_with_env(&a, &env));
        f.close_menu();
        if started {
            f.close();
        } else {
            f.say(t!("ring-could-not-open"), super::REFUSED_SECONDS);
        }
    }))
}

pub(super) fn still_at<'a>(all: &'a [Program], i: usize, id: &str) -> Option<&'a Program> {
    all.get(i).filter(|a| a.id == id)
}

impl Face {
    pub(super) fn menu_app(&self, i: usize) -> Option<Program> {
        let (_, id, _) = self.menu.as_ref().filter(|(j, ..)| *j == i)?;
        still_at(&self.all(), i, id).cloned()
    }

    pub(in crate::ring) fn close_menu(&mut self) {
        self.menu = None;
        self.gone = None;
        self.how = None;
    }

    pub(super) fn open_menu(&mut self, i: usize, at: [f32; 4]) {
        self.how = None;
        self.other_gpu = None;
        self.gone = None;
        self.wipe = false;
        self.flat_ask = None;
        let Some(app) = self.all().get(i).cloned() else {
            self.menu = None;
            return;
        };
        let id = app.id.clone();
        self.menu = Some((i, id.clone(), at));
        let (ctx, images) = (self.ctx.clone(), self.images_there.clone());
        let (ctx2, id2) = (ctx.clone(), id.clone());
        on_thread(other_gpu::on_this_computer, move |env| {
            ctx2.face(move |f| if let Some(env) = env.filter(|_| f.menu_app(i).is_some_and(|a| a.id == id2)) { f.other_gpu = Some((id2, env)) })
        });
        on_thread(move || removal::how(&app, &removal::Real, &images), move |how| {
            ctx.face(move |f| if f.menu_app(i).is_some_and(|a| a.id == id) { f.how = Some((id, how)) })
        });
    }

    fn how_of(&self, i: usize) -> Option<(Program, How)> {
        let app = self.menu_app(i)?;
        match &self.how {
            Some((id, Some(how))) if *id == app.id => Some((app, how.clone())),
            _ => None,
        }
    }

    fn ask_flatpak(&mut self, i: usize) {
        let Some((app, How::Flatpak { id, .. })) = self.how_of(i) else { return };
        self.flat_ask = Some(FlatAsk { id: app.id.clone(), bytes: None, uncounted: false, working: false, said: None });
        let ctx = self.ctx.clone();
        on_thread(move || removal::data_dir(&crate::common::files::home(), &id).map_or(Ok(0), |d| removal::data_size(&d)), move |n: std::io::Result<u64>| {
            ctx.face(move |f| {
                if let Some(a) = f.flat_ask.as_mut().filter(|a| a.id == app.id) {
                    match n {
                        Ok(n) => a.bytes = Some(n),
                        Err(_) => a.uncounted = true,
                    }
                }
            })
        });
    }

    fn flatpak_answer(&mut self, i: usize, wipe: bool) {
        if !kept::own_press() {
            return;
        }
        self.flat_ask = None;
        self.wipe = wipe;
        self.uninstall(i);
    }

    fn flatpak_data_only(&mut self, i: usize) {
        if !kept::own_press() {
            return;
        }
        let Some((app, How::Flatpak { id, .. })) = self.how_of(i) else { return };
        let Some(a) = self.flat_ask.as_mut().filter(|a| a.id == app.id && !a.working) else { return };
        a.working = true;
        a.said = Some((t!("store-flatpak-data-going").into(), Tone::Plain));
        let ctx = self.ctx.clone();
        on_thread(move || removal::delete_data_only(&crate::common::files::home(), &id), move |res: Result<(), &'static str>| {
            ctx.face(move |f| {
                let Some(a) = f.flat_ask.as_mut().filter(|a| a.id == app.id) else { return };
                a.working = false;
                match res {
                    Ok(()) => {
                        a.bytes = Some(0);
                        a.said = Some((t!("store-flatpak-data-gone").into(), Tone::Plain));
                    }
                    Err(why) => a.said = Some((why.into(), Tone::Problem)),
                }
            })
        });
    }

    fn flatpak_card(&self, i: usize, a: &FlatAsk, name: &str) -> Node<Msg> {
        use crate::toolkit::widget::{form_label, main_word};
        let size = match a.bytes {
            None if a.uncounted => t!("store-flatpak-ask-uncounted").to_string(),
            None => t!("store-flatpak-ask-measuring").to_string(),
            Some(0) => t!("store-flatpak-ask-none").to_string(),
            Some(n) => t!("store-flatpak-ask-size", size = crate::common::volumes::exact_size_words(n)),
        };
        let why = if a.bytes == Some(0) { Some(t!("store-flatpak-data-only-none")) } else { crate::common::ui::wait_while((a.bytes.is_none() && !a.uncounted) || a.working) };
        let mut rows = vec![form_label(t!("store-flatpak-ask-head", name = name)), note(size)];
        if let Some((w, tone)) = &a.said {
            rows.push(note(w.clone()).tone(*tone));
        }
        rows.push(column(vec![
            main_word(t!("store-flatpak-keep")).on_press(msg(move |f| f.flatpak_answer(i, false))).off_because(crate::common::ui::wait_while(a.working)),
            main_word(t!("store-flatpak-wipe")).cannot_be_undone().on_press(msg(move |f| f.flatpak_answer(i, true))).off_because(why),
            main_word(t!("store-flatpak-data-only")).cannot_be_undone().on_press(msg(move |f| f.flatpak_data_only(i))).off_because(why),
            button(crate::common::icons::CLOSE_ICON, t!("store-flatpak-cancel")).size(menu_button()).on_press(msg(|f| f.flat_ask = None)),
        ]).gap(8.0));
        rows.push(note(t!("store-flatpak-ask-undone")));
        card(column(rows).gap(8.0).width(Length::Shrink)).width(Length::Shrink).on_escape(msg(|f| f.flat_ask = None))
    }

    fn uninstall(&mut self, i: usize) {
        if !kept::own_press() {
            return;
        }
        let Some((app, how)) = self.how_of(i) else { return };
        if matches!(how, How::Refused(_)) {
            return;
        }
        if !begin_removal(&mut self.removing, &app.id) {
            return;
        }
        let done = Self::removal_done(self.ctx.clone(), app.id.clone());
        Self::start_removal(how, &app.id, &mut self.wipe, done);
    }

    fn removal_done(ctx: Rc<Ctx>, id: String) -> impl FnOnce(bool, String) + 'static {
        move |ok: bool, err: String| {
            ctx.face(move |f| {
                f.removing.retain(|r| *r != id);
                f.gone = (ok || !crate::common::refused::closed_box(&err)).then(|| (id.clone(), Gone::Done(ok, err.trim().to_string())));
                if ok {
                    let ctx = f.ctx.clone();
                    f.ctx.lp.after(Duration::from_secs(TIP_SECONDS), move || {
                        ctx.reread_apps();
                        ctx.face(move |f| {
                            if f.menu.as_ref().is_some_and(|(_, j, _)| *j == id) {
                                f.close_menu();
                            }
                            f.set_favourite(&id, false);
                            f.reload();
                        })
                    });
                }
            })
        }
    }

    fn start_removal(how: How, key: &str, wipe: &mut bool, done: impl FnOnce(bool, String) + 'static) {
        let on_disk = |r: std::io::Result<()>| match r {
            Ok(()) => (true, String::new()),
            Err(e) => (false, failure(e.to_string())),
        };
        match how {
            How::Flatpak { place, id, launcher } => {
                let argv = removal::flatpak_uninstall(place, &id, std::mem::take(wipe));
                let argv: Vec<&str> = argv.iter().map(String::as_str).collect();
                let (home, key) = (crate::common::files::home(), key.to_string());
                capture(&argv, None, move |ok, _, err| {
                    if !ok {
                        return done(false, failure(err));
                    }
                    on_thread(move || { crate::store::boxed::flathub::forget_gone(); launcher.map(|l| removal::hide(&l, &key, &home)) }, move |hidden| match hidden {
                        Some(Err(e)) => done(false, failure(e.to_string())),
                        _ => done(true, String::new()),
                    });
                });
            }
            How::Image(file) => on_thread(move || on_disk(crate::icons::appimages::remove(&file)), move |(ok, e)| done(ok, e)),
            How::Boxed(name) => on_thread(move || on_disk(crate::store::boxed::install::remove(&name)), move |(ok, e)| done(ok, e)),
            How::Hide { launcher, id } => {
                let home = crate::common::files::home();
                on_thread(move || on_disk(removal::hide(&launcher, &id, &home)), move |(ok, e)| done(ok, e));
            }
            How::Package(package) => {
                let helper = admin_helper();
                capture(&[crate::common::system_programs::PKEXEC, helper.as_str(), "app-remove", package.as_str()], None,
                        move |ok, _, err| done(ok, if ok { err } else { admin_error(&err) }));
            }
            How::Refused(_) => {}
        }
    }

    pub(super) fn menu_card(&self, i: usize) -> Node<Msg> {
        let Some(app) = self.menu_app(i) else { return space() };
        if let Some(ask) = self.flat_ask.as_ref().filter(|a| a.id == app.id) {
            return self.flatpak_card(i, ask, &app.name);
        }
        let open = self.windows_of(&app);
        let mut items = vec![title(app.name.chars().take(MENU_TITLE_CHARS).collect::<String>())];
        items.extend(Self::window_rows(&app, &open));
        let (mut tools, close) = self.open_tools(i, &open);
        let fav = self.favourites.contains(&app.id);
        let full = !fav && self.favourites.len() >= store::MAX_FAVOURITES;
        if fav && crate::ring::bar::popups_only() {
            tools.insert(0, self.keep_button(&app.id));
        }
        tools.push(Self::star_button(&app, fav, full));
        if !favourites::is_path(&app.id) {
            tools.push(startup_button(&app.path));
        }
        if let Some((_, env)) = self.other_gpu.as_ref().filter(|(id, _)| *id == app.id) {
            tools.push(other_gpu_button(i, env.clone()));
        }
        let how = match &self.how {
            Some((id, Some(how))) if *id == app.id => Some(how),
            _ => None,
        };
        if let Some(how) = how.filter(|h| !matches!(h, How::Refused(_))) {
            tools.push(self.uninstall_button(i, &app.id, how));
        }
        app_menu_frame(items, tools, close, menu_notes(full))
    }

    fn window_rows(app: &Program, open: &[Window]) -> Vec<Node<Msg>> {
        let mut rows = Vec::new();
        let titles: Vec<&str> = open.iter().map(|w| w.title.as_str()).collect();
        for (n, (at, shown)) in open_windows::window_lines(&app.name, &titles).into_iter().enumerate() {
            let w = open[at].clone();
            rows.push(menu_look::line(label(shown), n % 2 == 1).on_press(msg(move |f| {
                if let Some(ws) = f.windows.clone() {
                    ws.activate(&w);
                    f.close();
                }
            })));
        }
        rows
    }

    fn open_tools(&self, i: usize, open: &[Window]) -> (Vec<Node<Msg>>, Option<Node<Msg>>) {
        if open.is_empty() {
            return (Vec::new(), None);
        }
        let new = button("window-new-symbolic", t!("ring-new-window")).on_press(msg(move |f| {
            if let Some(a) = f.menu_app(i) {
                f.launch_new(&a)
            }
        }));
        let forced = self.windows.as_ref().is_some_and(|ws| open.iter().any(|w| ws.force_offered(w)));
        let close = if forced {
            button(crate::common::icons::FORCE_CLOSE_ICON, t!("ring-window-force-close")).tone(Tone::Problem)
        } else {
            button(crate::common::icons::CLOSE_ICON, t!("ring-close-window", n = open.len()))
        };
        (vec![new], Some(close.on_press(msg(move |f| f.close_app_windows(i)))))
    }

    fn close_app_windows(&mut self, i: usize) {
        let Some(ws) = self.windows.clone() else { return };
        let wins = self.menu_app(i).map(|a| self.windows_of(&a)).unwrap_or_default();
        let own = crate::ring::kept::own_press();
        if !own && wins.iter().any(|w| ws.force_offered(w)) {
            crate::toolkit::window::refuse();
        }
        #[allow(clippy::unnecessary_fold)]
        let asked = wins.iter().fold(false, |asked, w| ws.close_asked(w, own) || asked);
        if asked {
            let ctx = self.ctx.clone();
            self.ctx.lp.after(crate::ring::windows::FORCE_AFTER + std::time::Duration::from_millis(200), move || ctx.face(|_| {}));
        }
    }

    fn keep_button(&self, id: &str) -> Node<Msg> {
        let on = self.kept().iter().any(|k| k == id);
        let id = id.to_string();
        button(crate::common::icons::PIN_ICON, if on { t!("ring-bar-take-off") } else { t!("ring-bar-keep") })
            .on(on)
            .on_press(msg(move |f| {
                f.keep_on_bar(&id, !on);
                f.close_menu();
            }))
    }

    fn star_button(app: &Program, fav: bool, full: bool) -> Node<Msg> {
        let id = app.id.clone();
        let star = if favourites::is_path(&app.id) { crate::common::t_ring_or_bar!(t!("ring-star-unpin"), t!("ring-star-unpin-bar")) } else if fav { t!("ring-star-remove") } else { t!("ring-star-add") };
        button(crate::common::icons::FAVOURITES_ICON, star)
            .on(fav)
            .off(full)
            .on_press(msg(move |f| {
                f.set_favourite(&id, !fav);
                f.close_menu();
            }))
    }

    fn uninstall_button(&self, i: usize, id: &str, how: &How) -> Node<Msg> {
        let [words, running, finished] = if how.only_hides() { hide_words() } else { uninstall_words() };
        let icon = if how.only_hides() { crate::common::icons::REMOVE_ICON } else { crate::common::icons::UNINSTALL_ICON };
        match &self.gone {
            _ if self.removing.iter().any(|r| r == id) => row(vec![ring(0.0, 16.0), note(running)]).gap(8.0),
            Some((j, Gone::Done(true, _))) if j == id => note(finished),
            Some((j, Gone::Done(false, e))) if j == id => button("dialog-error-symbolic", e.clone()).tone(Tone::Problem).spoken(t!("ring-not-done")),
            _ if matches!(how, How::Flatpak { .. }) => button(icon, words).key(format!("uninstall-{i}"))
                .on_press(msg(move |f| f.ask_flatpak(i))),
            _ => crate::toolkit::widget::remove(icon, words).key(format!("uninstall-{i}"))
                .on_press(msg(move |f| f.uninstall(i))),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use super::{begin_removal, failure, still_at, Program};
    use crate::common::removal::{self, How};
    use crate::toolkit::widget::{button, card, label, Length, row, title};
    use crate::ring::menu_look;

    #[test]
    fn a_failed_removal_shows_a_plain_sentence_not_the_programs_words() {
        let shown = failure("error: Failed to uninstall org.example.One: not installed\n".into());
        assert_eq!(shown, "Couldn't uninstall it.");
    }

    #[test]
    fn a_removal_already_running_is_not_started_again() {
        let mut running = Vec::new();
        assert!(begin_removal(&mut running, "a.desktop"));
        assert!(!begin_removal(&mut running, "a.desktop"));
        assert!(begin_removal(&mut running, "b.desktop"));
    }

    #[test]
    fn the_app_menu_has_no_open_and_its_close_turns_into_force_close() {
        let code = crate::common::source::code(include_str!("menu.rs"));
        let tools = code.split("fn open_tools").nth(1).and_then(|r| r.split("fn close_app_windows").next()).expect("the tools");
        assert!(!tools.contains("ring-open\"") && !tools.contains("media-playback-start"), "no Open on the menu");
        assert!(tools.contains("if open.is_empty()") && tools.contains("ring-new-window"), "New window only while it has windows");
        assert!(tools.contains("force_offered") && tools.contains("ring-window-force-close") && tools.contains("Tone::Problem"));
        assert!(code.contains("close_asked(w, own)"), "forcing is the person's own press, as for a window");
    }

    #[test]
    fn the_other_card_button_shows_only_for_the_app_the_system_answered_for() {
        let code = crate::common::source::code(include_str!("menu.rs"));
        let card = code.split("fn menu_card").nth(1).and_then(|r| r.split("fn window_rows").next()).expect("the card");
        assert!(card.contains("self.other_gpu.as_ref().filter(|(id, _)| *id == app.id)") && card.contains("other_gpu_button"));
        assert!(code.contains("env.filter(|_| f.menu_app(i).is_some_and(|a| a.id == id2))"), "an answer for another app's menu is dropped");
        assert!(code.contains("self.other_gpu = None;"), "each menu starts without the button");
    }

    #[test]
    fn shoot_app_menu() {
        for (light, look) in [(false, "dark"), (true, "light")] {
            let rows = vec![title("Firefox".to_string()), menu_look::line(label("Example Domain - example.com"), false), menu_look::line(label("Documents"), true)];
            let tools = vec![button("window-new-symbolic", "New window"),
                             button(crate::common::icons::FAVOURITES_ICON, "Remove from favourites"), button("system-run-symbolic", "Start at login"),
                             button(crate::common::icons::UNINSTALL_ICON, "Uninstall")];
            crate::ring::shots::save_in(&format!("app-menu-{look}"), crate::toolkit::widget::placed(super::app_menu_frame(rows, tools, Some(button("window-close-symbolic", "Close")), Vec::new()), |_, _| (8.0, 8.0)), (330, 200), light);
        }
    }

    #[test]
    fn no_line_of_an_apps_menu_breaks_or_is_cut_at_any_scale_or_in_any_language() {
        for tag in crate::common::shipped_languages::tags() {
            crate::common::shipped_languages::in_language(&tag, || {
                for scale in menu_look::drawn::SCALES {
                    menu_look::drawn::whole(&format!("{tag}: an app's menu"), app_menu(), 3, (500.0, 300.0), scale, false);
                }
            });
        }
    }

    fn app_menu() -> crate::toolkit::widget::Node<crate::ring::ctx::Msg> {
        let rows = vec![title("Firefox".to_string()), menu_look::line(label("Example Domain - example.com"), false), menu_look::line(label("Documents"), true)];
        let tools = vec![button("window-new-symbolic", "New window"), button(crate::common::icons::FAVOURITES_ICON, "Remove from favourites")];
        crate::toolkit::widget::placed(super::app_menu_frame(rows, tools, Some(button("window-close-symbolic", "Close")), Vec::new()), |_, _| (16.0, 16.0))
    }

    #[test]
    #[ignore]
    fn shoot_app_menu_at_every_scale() {
        let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/menu-pics".into()));
        std::fs::create_dir_all(&out).unwrap();
        for scale in [1.25, 1.5, 2.0] {
            let pix = menu_look::drawn::whole("an app's menu", app_menu(), 3, (300.0, 200.0), scale, false);
            menu_look::drawn::on_page(&pix).save_png(out.join(format!("app-menu-at-{scale}.png"))).unwrap();
        }
    }

    fn every_app() -> Vec<String> {
        let mut all: Vec<String> = crate::activity::procs::TRINDLE_APPS.iter().map(|a| a.to_string()).collect();
        all.push("Signal".into());
        all
    }

    #[test]
    fn a_window_row_that_only_repeats_the_apps_name_is_not_shown() {
        for name in every_app() {
            let shown = |titles: &[&str]| crate::ring::open_windows::window_lines(&name, titles).into_iter().map(|(_, t)| t).collect::<Vec<_>>();
            assert!(shown(&[&name]).is_empty(), "{name}: its own name shows as a row");
            assert!(shown(&[&name.to_uppercase()]).is_empty(), "{name}: its name in capitals shows as a row");
            assert!(shown(&[&format!("  {name} ")]).is_empty(), "{name}: its name in spaces shows as a row");
            assert!(shown(&[""]).is_empty(), "{name}: a window with no title shows as a row of the name");
            assert_eq!(shown(&[&name, "Documents", &name]), ["Documents"], "{name}");
            assert_eq!(shown(&[&format!("{name} settings")]), [format!("{name} settings")], "{name}: another title is kept");
        }
        assert_eq!(crate::ring::open_windows::window_lines("Signal", &["Signal", "Chat with John Smith"]), [(1, "Chat with John Smith".to_string())], "the place of the window is kept");
    }

    #[test]
    fn no_menu_says_why_an_app_stays_and_none_leaves_a_gap_where_uninstall_would_be() {
        use crate::common::removal::{how, Look};
        struct Owned;
        impl Look for Owned {
            fn home(&self) -> std::path::PathBuf { "/home/john".into() }
            fn is_file(&self, _: &Path) -> bool { false }
            fn is_dir(&self, _: &Path) -> bool { false }
            fn owner(&self, _: &Path) -> Option<String> { Some("trindle-settings".into()) }
            fn facts(&self, _: &str) -> removal::Facts { removal::Facts::default() }
            fn boxed(&self, _: &str) -> bool { false }
        }
        let words = [removal::trindle(), removal::needed(), removal::trindle_needs()];
        for id in every_app() {
            let mut one = app(&format!("{id}.desktop"));
            one.path = format!("/usr/share/applications/{id}.desktop").into();
            assert!(matches!(how(&one, &Owned, &[]), Some(How::Refused(_))), "{id}: the walk is of an app that stays");
            for full in [false, true] {
                let said: Vec<String> = super::menu_notes(full).iter().flat_map(|n| n.said()).collect();
                assert_eq!(said.len(), usize::from(full), "{id}: the menu says {said:?}");
                assert!(said.iter().all(|s| !words.contains(&s.as_str())), "{id}: the menu says why it stays");
            }
        }
        let package = removal::Facts { essential: true, ..Default::default() };
        assert_eq!(removal::refusal("trindle-settings", &package), Some(removal::trindle()), "Apps still says why");
        assert_eq!(removal::refusal("libc6", &package), Some(removal::needed()), "Apps still says why");
    }

    #[test]
    fn the_buttons_are_as_far_under_the_last_row_with_window_rows_as_without() {
        use crate::toolkit::theme::{drawn, Theme};
        use crate::toolkit::ui::Ui;
        use crate::toolkit::widget::{placed, space};
        let tall = |n: f32| space().width(Length::Fixed(80.0)).height(Length::Fixed(n));
        let buttons = || vec![button("window-new-symbolic", "New window")];
        let top_of_buttons = |node: crate::toolkit::widget::Node<crate::ring::ctx::Msg>| {
            let mut pix = tiny_skia::Pixmap::new(300, 300).unwrap();
            drawn::begin();
            Ui::new(placed(node, |_, _| (8.0, 8.0)), Theme::new(false, "")).paint(&mut pix.as_mut(), 1.0);
            drawn::end().drawn.iter().filter(|d| d.kind == drawn::Kind::Icon).map(|d| d.at.1).min().expect("a button was drawn")
        };
        let gap = menu_look::group_gap();
        for heights in [vec![20.0], vec![20.0, 30.0], vec![]] {
            let framed = top_of_buttons(super::app_menu_frame(heights.iter().map(|h| tall(*h)).collect(), buttons(), None, Vec::new()));
            let mut apart = heights.iter().map(|h| tall(*h)).collect::<Vec<_>>();
            apart.push(tall(gap));
            apart.push(row(buttons().into_iter().map(|t| t.size(crate::ring::menu_button())).collect()).gap(crate::toolkit::theme::sheet().ring_button_gap));
            let by_hand = top_of_buttons(card(menu_look::frame(apart)).snug().width(Length::Shrink));
            assert_eq!(framed, by_hand, "{heights:?}: the buttons are not the style sheet's group gap under the rows");
        }
    }

    #[test]
    fn a_note_stands_the_group_gap_under_the_buttons() {
        use crate::toolkit::theme::{drawn, Theme};
        let size = crate::ring::menu_button();
        let small = || button("window-new-symbolic", "New window");
        let menu = super::app_menu_frame(vec![title("Firefox".to_string())], vec![small()], None, vec![small().size(size)]);
        let mut pix = tiny_skia::Pixmap::new(300, 300).unwrap();
        drawn::begin();
        crate::toolkit::ui::Ui::new(crate::toolkit::widget::placed(menu, |_, _| (8.0, 8.0)), Theme::new(false, "")).paint(&mut pix.as_mut(), 1.0);
        let tops: Vec<i32> = drawn::end().drawn.iter().filter(|d| d.kind == drawn::Kind::Icon).map(|d| d.at.1).collect();
        assert_eq!((tops[1] - tops[0]) as f32, (size + menu_look::group_gap()).round(), "{tops:?}");
    }

    fn app(id: &str) -> Program {
        Program { id: id.into(), name: id.into(), icon: None, exec: String::new(), try_exec: None, wm_class: String::new(), program: String::new(),
                  kinds: Vec::new(), path: Default::default(), category: "", keywords: Vec::new(), flatpak: None, appimage: None, terminal: false }
    }

    #[test]
    fn a_menu_opened_on_an_app_does_not_follow_another_into_its_place() {
        let before = [app("a.desktop"), app("b.desktop"), app("c.desktop")];
        assert_eq!(still_at(&before, 1, "b.desktop").map(|a| a.id.as_str()), Some("b.desktop"));
        let after = [app("a.desktop"), app("c.desktop")];
        assert!(still_at(&after, 1, "b.desktop").is_none(), "c now sits where b was");
        assert!(still_at(&after, 2, "b.desktop").is_none(), "the place is gone");
    }

    #[test]
    fn close_is_the_last_button_of_an_apps_menu() {
        let said = |close: Option<crate::toolkit::widget::Node<crate::ring::ctx::Msg>>| {
            let tools = vec![button("window-new-symbolic", "New window"), button(crate::common::icons::FAVOURITES_ICON, "Star"), button("system-run-symbolic", "Start")];
            super::app_menu_frame(vec![title("Firefox".to_string())], tools, close, Vec::new()).said()
        };
        let force = || button(crate::common::icons::FORCE_CLOSE_ICON, "Force close");
        assert_eq!(said(Some(button("window-close-symbolic", "Close"))).last().map(String::as_str), Some("button: Close"));
        assert_eq!(said(Some(force())).last().map(String::as_str), Some("button: Force close"));
        assert_eq!(said(None), ["Firefox", "button: New window", "button: Star", "button: Start"], "an app that is not open has no Close");
    }

    #[test]
    fn close_stands_at_the_right_edge_of_an_apps_menu() {
        for scale in [1.0, 1.5, 1.75] {
            let rows = vec![title("Firefox".to_string()), menu_look::line(label("A window title that is much wider than the buttons"), false)];
            let tools = vec![button("window-new-symbolic", "New window"), button(crate::common::icons::FAVOURITES_ICON, "Star")];
            let menu = crate::toolkit::widget::placed(super::app_menu_frame(rows, tools, Some(button("window-close-symbolic", "Close")), Vec::new()), |_, _| (8.0, 8.0));
            let (left, right, ..) = menu_look::drawn::button_margins(menu, scale);
            assert!(left.abs_diff(right) <= 2, "scale {scale}: {left} pixels before the first icon, {right} after the last");
        }
    }

    #[test]
    fn no_menu_places_close_by_hand() {
        let code = crate::common::source::code(include_str!("menu.rs"));
        let tools = code.split("fn open_tools").nth(1).and_then(|r| r.split("fn close_app_windows").next()).expect("the tools");
        assert!(tools.contains("Some(close.on_press") && !tools.contains("vec![new, close"), "Close is given apart from the tools");
        assert!(code.contains("menu_look::tool_row(tools, close"));
        assert!(crate::common::source::code(include_str!("window_ring.rs")).contains("menu_look::tool_row(tools, Some(close)"));
    }
}
