// Every window of an app has the version in its corner, and no other window has.

use crate::toolkit::corner::{with_version, KEY};
use crate::toolkit::host::host;
use crate::toolkit::theme::Theme;
use crate::toolkit::ui::Ui;
use crate::toolkit::widget::{Node, Rect};
use accesskit::{Action, Role};

const NOT_PAGES: &[&str] = &["src/corner/mod.rs", "src/screenshot/eye_dropper.rs", "src/session/screensaver.rs"];

fn parts() -> Vec<String> {
    let main = include_str!("../main.rs");
    let list = main.split_once("fn run_part(").expect("main.rs runs the parts by name").1;
    let list = list.split_once("\n}").expect("the list ends").0;
    list.lines().filter_map(|l| l.trim().split_once(" => ")).flat_map(|(names, _)| names.split(" | "))
        .filter_map(|n| n.trim().strip_prefix('"')?.strip_suffix('"')).map(str::to_string).collect()
}

#[test]
fn only_an_apps_windows_have_the_version_and_it_reads_as_the_number_alone() {
    let parts = parts();
    assert!(parts.len() > 30 && super::version::APPS.iter().all(|app| parts.iter().any(|p| p == app)), "{parts:?}");
    let apps: Vec<&String> = parts.iter().filter(|part| super::version::is_app(part)).collect();
    assert_eq!(apps, ["trindle-settings", "trindle-apps", "trindle-store", "trindle-text", "trindle-activity", "trindle-drives", "trindle-disks"]);
    assert_eq!(host().version(), None, "a program not started as an app shows no version");
    assert_eq!(super::version::worded("0.9.5", Some("134")), "0.9.5.134 Beta");
    assert_eq!(super::version::worded("0.9.5", None), "0.9.5 Beta");
    assert_eq!(super::version::worded("1.0.0", Some("7")), "1.0.0.7");
    assert!(super::version::own().starts_with(env!("CARGO_PKG_VERSION")));
}

#[test]
fn every_window_with_a_page_is_made_by_the_toolkit_that_draws_the_corner() {
    let mut files = Vec::new();
    super::words_tests::rust_files(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    for path in files {
        let rel = path.strip_prefix(env!("CARGO_MANIFEST_DIR")).unwrap().to_string_lossy().trim_start_matches('/').to_string();
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let own = text.contains("display.open(") && text.contains("Kind::Window");
        assert!(!own || NOT_PAGES.contains(&rel.as_str()) || rel.starts_with("src/compose/"), "{rel} opens a window itself, so it would have no version in its corner");
    }
}

fn clear() -> f32 {
    crate::toolkit::theme::sheet().bento.page_gap
}

#[derive(Default)]
pub(crate) struct Walk {
    windows: usize,
    over: Vec<String>,
}

const SCALES: [f32; 4] = [1.0, 1.5, 1.75, 2.0];

const ROOMS: [Role; 7] = [Role::GenericContainer, Role::ListBox, Role::List, Role::Tree, Role::Grid, Role::Table, Role::ScrollView];

impl Walk {
    pub(crate) fn lay<M: Clone + 'static>(&mut self, name: &str, size: (u32, u32), view: impl Fn() -> Node<M>) {
        self.windows += 1;
        let tall = |node: Node<M>| Ui::new(node, Theme::chosen()).natural_height(size.0 as f32);
        let (bare, with) = (tall(view()), tall(with_version(view(), &super::version::own())));
        if bare != with {
            self.over.push(format!("{name}: the version makes the window {with} tall, not {bare}"));
        }
        for scale in SCALES {
            let room = ((size.0 as f32 * scale).round() as u32, (size.1 as f32 * scale).round() as u32);
            let mut ui = Ui::new(with_version(view(), &super::version::own()), Theme::chosen());
            let Some(corner) = ui.places_at_scale(room, scale).into_iter().find(|(id, _)| id.ends_with(KEY)).map(|p| p.1) else {
                self.over.push(format!("{name} at {scale}: no version"));
                continue;
            };
            let by = clear() * scale;
            let near = Rect { x: corner.x - by, y: corner.y - by, w: corner.w + by * 2.0, h: corner.h + by * 2.0 };
            let boxes = ui.boxes();
            for (_, part) in ui.access("").nodes {
                let control = !ROOMS.contains(&part.role()) && (part.supports_action(Action::Focus) || part.supports_action(Action::Click));
                let Some(b) = part.bounds().filter(|_| control) else { continue };
                let r = Rect { x: b.x0 as f32, y: b.y0 as f32, w: (b.x1 - b.x0) as f32, h: (b.y1 - b.y0) as f32 };
                let over = clipped(r, &boxes).intersect(&near);
                if over.w > 0.5 && over.h > 0.5 {
                    self.over.push(format!("{name} at {scale}: {:?} {:?} at {r:?}", part.role(), part.label().unwrap_or_default()));
                }
            }
        }
    }
}

fn clipped(r: Rect, boxes: &[(String, Rect, Option<Rect>)]) -> Rect {
    let across = |o: &Rect| o.x <= r.x + 0.5 && o.y <= r.y + 0.5 && o.x + o.w + 0.5 >= r.x + r.w;
    let holds = |o: &Rect| across(o) && o.y + o.h + 0.5 >= r.y + r.h;
    let tightest = |all: Vec<(f32, Rect)>| all.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|p| p.1);
    let clip = tightest(boxes.iter().filter_map(|(_, o, clip)| clip.filter(|_| holds(o)).map(|c| (o.w * o.h, c))).collect());
    let start = tightest(boxes.iter().filter(|(_, o, _)| across(o)).map(|(_, o, _)| (o.w * o.h, *o)).collect());
    [clip, start].into_iter().flatten().fold(r, |r, c| r.intersect(&c))
}

const NOT_WALKED: &[&str] = &["Folders"];

#[test]
fn the_version_has_clear_space_round_it_in_every_window() {
    let kinds: [(&str, fn(&mut Walk)); 5] = [
        ("Settings", crate::settings::corner_walk),
        ("Apps", crate::store::corner_walk),
        ("Text", crate::text::corner_walk),
        ("Activity", crate::activity::corner_walk),
        ("Drives", crate::disks::corner_walk),
    ];
    let (mut walked, mut over) = (Vec::new(), Vec::new());
    for (kind, walk) in kinds {
        let mut w = Walk::default();
        walk(&mut w);
        assert!(w.windows > 0, "{kind} walked no window");
        walked.push(format!("{kind} {}", w.windows));
        over.extend(w.over);
    }
    eprintln!("walked {}; not walked {NOT_WALKED:?}", walked.join(", "));
    assert!(over.is_empty(), "a control is nearer than {} points to the version:\n{}", clear(), over.join("\n"));
}
