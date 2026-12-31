//! Your plugins.

use std::collections::{BTreeMap, HashMap};
use std::time::Duration;

use crate::common::run;
use crate::plugins::{self, Field, Kind, Plugin};
use crate::settings::ui::{confirm, dropdown, group, headline, in_words, line, on, page_with, Kit, Msg, Page, Rounds, not_saved};
use crate::toolkit::t;
use crate::toolkit::widget::{button, entry, main_action, note, switch, Length, Node};

mod list;
mod window;

fn ask_again(key: String, id: String) -> Msg {
    on::<Plugins>(move |_, k| {
        let started = plugins::ask_again(&id);
        k.started(&key, started, t!("settings-plugins-window-failed"));
    })
}

const TYPING_PAUSE: Duration = Duration::from_millis(700);

pub fn here() -> bool {
    !plugins::installed().is_empty() || !plugins::rows::load_all().is_empty()
}

#[derive(Default)]
pub struct Plugins {
    all: Vec<Plugin>,
    values: HashMap<String, BTreeMap<String, String>>,
    rounds: Rounds,
    choices: HashMap<(String, String), Vec<(String, String)>>,
    notes: HashMap<(String, String), String>,
    lists: HashMap<(String, String), Vec<String>>,
    standing: HashMap<String, (usize, usize)>,
    unlisted: HashMap<String, String>,
    asking: Option<list::Form>,
    window: Option<window::Open>,
    sure: Option<String>,
    pub(super) rows: super::plugin_rows::Cards,
    waiting: u8,
}

#[derive(Default)]
struct Look {
    values: HashMap<String, BTreeMap<String, String>>,
    choices: HashMap<(String, String), Vec<(String, String)>>,
    notes: HashMap<(String, String), String>,
    lists: HashMap<(String, String), Vec<String>>,
    standing: HashMap<String, (usize, usize)>,
    unlisted: HashMap<String, String>,
}

fn look(all: &[Plugin]) -> Look {
    let each = |want: fn(&Field) -> bool| all.iter().flat_map(move |p| p.fields.iter().filter(move |f| want(f)).map(move |f| (p, f)));
    Look {
        values: all.iter().map(|p| (p.id.clone(), plugins::values(p))).collect(),
        choices: each(|f| f.choices_from.is_some()).map(|(p, f)| ((p.id.clone(), f.name.clone()), plugins::choices_of(&p.id, f))).collect(),
        notes: each(|f| matches!(f.kind, Kind::Note(_))).map(|(p, f)| ((p.id.clone(), f.name.clone()), plugins::note_of(&p.id, f))).collect(),
        lists: each(|f| matches!(f.kind, Kind::List { .. })).map(|(p, f)| ((p.id.clone(), f.name.clone()), plugins::rows_of(&p.id, f))).collect(),
        standing: all.iter().map(|p| (p.id.clone(), plugins::standing(p))).collect(),
        unlisted: plugins::all_unlisted(all),
    }
}

const LOOK_PATIENCE: u8 = 10;

impl Plugins {
    fn read(&mut self) {
        self.all = plugins::installed();
        let seen = look(&self.all);
        self.values.clone_from(&seen.values);
        self.choices = self.all.iter().flat_map(|p| p.fields.iter().filter(|f| matches!(f.kind, Kind::Choice(_)) && f.choices_from.is_none())
            .map(|f| ((p.id.clone(), f.name.clone()), plugins::choices_of(&p.id, f)))).collect();
        self.take(seen);
    }

    fn take(&mut self, seen: Look) -> bool {
        let listed = |id: &str| self.all.iter().any(|p| p.id == id);
        let notes: HashMap<_, _> = seen.notes.into_iter().filter(|((id, _), _)| listed(id)).collect();
        let standing: HashMap<_, _> = seen.standing.into_iter().filter(|(id, _)| listed(id)).collect();
        let lists: HashMap<_, _> = seen.lists.into_iter().filter(|((id, _), _)| listed(id)).collect();
        let unlisted: HashMap<_, _> = seen.unlisted.into_iter().filter(|(id, _)| listed(id)).collect();
        let mut changed = notes != self.notes || standing != self.standing || unlisted != self.unlisted || lists != self.lists;
        self.lists = lists;
        self.notes = notes;
        self.standing = standing;
        self.unlisted = unlisted;
        for (key, now) in seen.choices.into_iter().filter(|((id, _), _)| listed(id)) {
            changed |= self.choices.insert(key, now.clone()).as_ref() != Some(&now);
        }
        for p in &self.all {
            let Some(now) = seen.values.get(&p.id) else { continue };
            let kept = self.values.entry(p.id.clone()).or_default();
            for f in p.fields.iter().filter(|f| matches!(f.kind, Kind::Switch | Kind::Choice(_))) {
                if let Some(v) = now.get(&f.name) {
                    changed |= kept.insert(f.name.clone(), v.clone()).as_ref() != Some(v);
                }
            }
        }
        changed
    }

    fn value(&self, id: &str, name: &str) -> String {
        self.values.get(id).and_then(|v| v.get(name)).cloned().unwrap_or_default()
    }

    fn save(&mut self, kit: &mut Kit, id: &str, name: &str, value: &str, put_back: bool) {
        self.values.entry(id.to_string()).or_default().insert(name.to_string(), value.to_string());
        let kept = kit.settle(&field_key(id, name), plugins::set_value(id, name, value), not_saved()).is_some();
        if !kept && put_back {
            if let Some(p) = self.all.iter().find(|p| p.id == id) {
                self.values.insert(id.to_string(), plugins::values(p));
            }
        }
    }

    fn shown_fields<'a>(&self, p: &'a Plugin) -> Vec<&'a Field> {
        let none = BTreeMap::new();
        let values = self.values.get(&p.id).unwrap_or(&none);
        p.fields.iter().filter(|f| {
            let offered = self.choices.get(&(p.id.clone(), f.name.clone())).map(Vec::as_slice).unwrap_or(&[]);
            let key = (p.id.clone(), f.name.clone());
            let said = match &f.kind {
                Kind::Note(_) => self.notes.get(&key).is_some_and(|n| !n.is_empty()),
                Kind::List { asking, window, .. } => window.is_some() || asking.add.is_some() || self.lists.get(&key).is_some_and(|r| !r.is_empty()),
                _ => true,
            };
            said && plugins::with_of(p, &f.name).is_none() && plugins::field_shown(p, f, values, offered)
        }).collect()
    }

    fn says<'a>(&self, p: &'a Plugin) -> Says<'a> {
        let (asks, allowed) = self.standing.get(&p.id).copied().unwrap_or((0, 0));
        let needs = plugins::needs_words(&p.name, asks, allowed);
        let settled = self.unlisted.get(&p.id).cloned().or_else(|| needs.is_none().then(|| plugins::settled_words(asks)));
        let about = match settled {
            None => t!("settings-plugins-version", v = &p.version),
            Some(settled) => t!("settings-plugins-version-settled", v = &p.version, settled = settled),
        };
        let fields = self.shown_fields(p);
        let none = fields.is_empty().then(|| no_settings_words(&p.name, p.fields.is_empty()));
        Says { change: needs.is_none() && asks > 0, needs, about, fields, none }
    }

    fn card(&self, kit: &Kit, p: &Plugin) -> Node<Msg> {
        let (asks, allowed) = self.standing.get(&p.id).copied().unwrap_or((0, 0));
        let names: Vec<String> = p.asks.iter().filter(|a| plugins::PERMISSIONS.contains(&a.as_str()))
            .map(|a| crate::common::access::ask(a).name.to_string()).collect();
        let longer = if names.is_empty() {
            t!("settings-plugins-asks-nothing", name = &p.name)
        } else {
            t!("settings-plugins-asks-for", name = &p.name, list = in_words(&names), allowed = allowed, asks = asks)
        };
        let says = self.says(p);
        let mut rows = Vec::new();
        if let Some(words) = &says.needs {
            rows.push(self.needs_row(kit, p, words));
        }
        rows.push(self.about_row(kit, p, &says));
        if let Some(words) = says.none {
            rows.push(note(words));
        }
        for f in says.fields {
            match &f.kind {
                Kind::List { .. } => rows.extend(self.list_rows(kit, p, f)),
                _ => rows.extend(self.field_row(kit, p, f)),
            }
        }
        group(p.name.clone()).known_as(format!("plugin:{}", p.id)).icon("application-x-addon-symbolic").about(longer).rows(rows).span(CARD_SPAN.0, CARD_SPAN.1).node(kit)
    }

    fn needs_row(&self, kit: &Kit, p: &Plugin, words: &str) -> Node<Msg> {
        let id = p.id.clone();
        let asks_key = format!("plugin-asks:{}", p.id);
        line(words.to_string()).key(asks_key.clone())
            .control(main_action(plugins::ALLOW_ICON, plugins::allow_word()).on_press(ask_again(asks_key, id)))
            .node(kit)
    }

    fn about_row(&self, kit: &Kit, p: &Plugin, says: &Says) -> Node<Msg> {
        let key = format!("plugin:{}", p.id);
        let mut about = line(t!("settings-plugins-about-it")).sub(says.about.clone()).key(key.clone());
        if says.change {
            let id = p.id.clone();
            about = about.control(button(plugins::ALLOW_ICON, t!("settings-plugins-change")).on_press(ask_again(key.clone(), id)));
        }
        let id = p.id.clone();
        about = about.control(confirm::<Plugins>(&key, crate::common::icons::UNINSTALL_ICON, t!("settings-plugins-remove"), move |me, k| {
            if k.settle_quietly(&format!("plugin:{id}"), plugins::remove(&id), t!("settings-plugins-not-removed")).is_some() {
                me.read();
            }
        }));
        about.node(kit)
    }

    fn field_row(&self, kit: &Kit, p: &Plugin, f: &Field) -> Option<Node<Msg>> {
        let now = self.value(&p.id, &f.name);
        let key = field_key(&p.id, &f.name);
        let (id, name) = (p.id.clone(), f.name.clone());
        if let Kind::Note(_) = &f.kind {
            let words = self.notes.get(&(p.id.clone(), f.name.clone())).cloned().unwrap_or_default();
            return Some(if f.label.is_empty() { note(words).key(key) } else { line(f.label.clone()).sub(words).key(key).node(kit) });
        }
        let control = match &f.kind {
            Kind::Switch => switch(now == "true", f.label.clone(), move |on_now| {
                let (id, name) = (id.clone(), name.clone());
                on::<Plugins>(move |me, k| me.save(k, &id, &name, if on_now { "true" } else { "false" }, true))
            }),
            Kind::Choice(_) => {
                let offered = self.choices.get(&(p.id.clone(), f.name.clone())).cloned().unwrap_or_default();
                let chosen = offered.iter().position(|(value, _)| *value == now);
                let labels: Vec<String> = offered.iter().map(|(_, label)| label.clone()).collect();
                let values: Vec<&str> = offered.iter().map(|(value, _)| value.as_str()).collect();
                dropdown(&format!("{key}:{}", values.join("|")), labels, chosen, &f.label, move |i| {
                    let (id, name, value) = (id.clone(), name.clone(), offered[i].0.clone());
                    on::<Plugins>(move |me, k| me.save(k, &id, &name, &value, true))
                })
            }
            Kind::Text => entry(now, text_hint(&f.label), move |text| {
                let (id, name) = (id.clone(), name.clone());
                on::<Plugins>(move |me, k| me.typed(k, &id, &name, text.clone()))
            }).spoken(f.label.clone()).width(Length::Fixed(TEXT_WIDTH)),
            Kind::Button { for_good: true, .. } => self.for_good_button(p, f),
            Kind::Button { .. } => {
                let key = key.clone();
                button(DO_ICON, f.label.clone()).on_press(on::<Plugins>(move |_, k| {
                    let started = run::spawn(&["trindle-plugin", "run", &id, "field", &name]);
                    k.started(&key, started, t!("settings-plugins-field-failed"));
                }))
            }
            Kind::Note(_) | Kind::List { .. } => return None,
        };
        Some(line(f.label.clone()).key(key).control(control).node(kit))
    }

    fn for_good_button(&self, p: &Plugin, f: &Field) -> Node<Msg> {
        let key = field_key(&p.id, &f.name);
        if self.sure.as_deref() != Some(key.as_str()) {
            let armed = key.clone();
            return button(crate::common::icons::DELETE_ICON, f.label.clone()).on_press(on::<Plugins>(move |me, k| {
                me.sure = Some(armed.clone());
                let mine = armed.clone();
                k.after::<Plugins>(crate::toolkit::theme::sheet().armed, move |me, _| {
                    if me.sure.as_deref() == Some(mine.as_str()) {
                        me.sure = None;
                    }
                });
            }));
        }
        let (id, name) = (p.id.clone(), f.name.clone());
        main_action(crate::common::icons::DELETE_ICON, f.label.clone()).cannot_be_undone().on_press(on::<Plugins>(move |me, k| {
            me.sure = None;
            let started = run::spawn(&["trindle-plugin", "run", &id, "field", &name]);
            k.started(&field_key(&id, &name), started, t!("settings-plugins-field-failed"));
        }))
    }

    fn typed(&mut self, kit: &mut Kit, id: &str, name: &str, text: String) {
        self.values.entry(id.to_string()).or_default().insert(name.to_string(), text);
        let box_ = field_key(id, name);
        let mine = self.rounds.next(&box_);
        let (id, name) = (id.to_string(), name.to_string());
        kit.after::<Plugins>(TYPING_PAUSE, move |me, k| {
            if me.rounds.latest(&box_, mine) {
                let value = me.value(&id, &name);
                me.save(k, &id, &name, &value, false);
            }
        });
    }
}

struct Says<'a> {
    needs: Option<String>,
    about: String,
    change: bool,
    fields: Vec<&'a Field>,
    none: Option<String>,
}

const CARD_SPAN: (u8, u8) = (4, 12);

use crate::common::icons::OPEN_APP_ICON as DO_ICON;

const TEXT_WIDTH: f32 = 220.0;
const TEXT_HINT_MAX: usize = 22;

fn text_hint(label: &str) -> String {
    if label.chars().count() <= TEXT_HINT_MAX { label.to_string() } else { t!("settings-plugins-type-here").to_string() }
}

fn no_settings_words(name: &str, none_at_all: bool) -> String {
    if none_at_all {
        t!("settings-plugins-no-settings", name = name)
    } else {
        t!("settings-plugins-no-settings-now", name = name)
    }
}

fn field_key(id: &str, name: &str) -> String {
    format!("plugin:{id}:{name}")
}

impl Page for Plugins {
    fn id(&self) -> &'static str {
        "plugins"
    }
    fn title(&self) -> &'static str {
        t!("settings-plugins-title")
    }
    fn icon(&self) -> &'static str {
        "application-x-addon-symbolic"
    }
    fn keywords(&self) -> &'static str {
        t!("settings-plugins-keywords")
    }
    fn shown(&mut self, kit: &mut Kit) {
        self.window = None;
        self.read();
        self.rows.read();
        self.rows.refresh(kit);
    }
    fn second(&mut self, kit: &mut Kit) -> bool {
        self.rows.second(kit);
        if self.waiting > 0 {
            self.waiting -= 1;
            return false;
        }
        self.waiting = LOOK_PATIENCE;
        let all = self.all.clone();
        let heard = kit.then_if::<Plugins, Look>(|me, _, seen| {
            me.waiting = 0;
            me.take(seen)
        });
        run::on_thread(move || look(&all), heard);
        false
    }
    fn over(&self, kit: &Kit, room: (f32, f32)) -> Option<(Node<Msg>, Msg)> {
        self.window_over(kit, room)
    }
    fn intercept(&self, input: &crate::toolkit::input::Input) -> Option<Msg> {
        let escape = matches!(input, crate::toolkit::input::Input::Key { sym: crate::toolkit::input::Keysym::Escape, .. });
        (escape && self.window.as_ref().is_some_and(|w| !w.going)).then(window::closing)
    }
    fn view(&self, kit: &Kit) -> Node<Msg> {
        let mut names: Vec<String> = self.all.iter().map(|p| p.name.clone()).collect();
        names.extend(self.rows.names());
        let words = t!("settings-plugins-installed", n = names.len(), list = in_words(&names));
        let mut items = vec![headline(words)];
        items.extend(self.all.iter().map(|p| self.card(kit, p)));
        items.extend(self.rows.nodes(kit));
        if self.all.is_empty() && self.rows.is_empty() {
            items.push(group(t!("settings-plugins-group")).rows(vec![line(t!("settings-plugins-none")).node(kit)]).grows().node(kit));
        }
        let permissions = button(crate::common::icons::SETTINGS_ICON, t!("settings-plugins-open-permissions")).key("plugins:permissions")
            .on_press(on::<Plugins>(|_, k| k.go_to("permissions")));
        page_with(kit, self.title(), self.help(), vec![permissions], items)
    }
}

#[cfg(test)]
impl Plugins {
    pub(crate) fn made_up() -> Plugins {
        let field = |name: &str, label: &str, kind: Kind, default: &str| Field {
            name: name.into(), label: label.into(), kind, default: default.into(), choices_from: None, show_when: None,
        };
        let plugin = |id: &str, name: &str, fields: Vec<Field>| Plugin {
            id: id.into(), name: name.into(), version: "1.2".into(), summary: String::new(),
            asks: ["network", "notifications"].iter().map(|a| a.to_string()).collect(),
            ring: None, float: None, background: None, listen: Vec::new(), shortcuts: Vec::new(), fields,
        };
        let sides = Kind::Choice(vec!["Left".into(), "Right".into()]);
        let all = vec![
            plugin("org.example.Pair", "Pair", vec![field("name", "Name the other computer sees", Kind::Text, ""),
                                                    field("start", "Start when you log in", Kind::Switch, "true"),
                                                    field("side", "Where the other computer is", sides, "Left")]),
            plugin("org.example.Weather", "Weather", vec![field("town", "Town", Kind::Text, "Anytown")]),
        ];
        let mut me = Plugins::default();
        for (i, p) in all.iter().enumerate() {
            me.values.insert(p.id.clone(), p.fields.iter().map(|f| (f.name.clone(), f.default.clone())).collect());
            for f in &p.fields {
                if let Kind::Choice(c) = &f.kind {
                    me.choices.insert((p.id.clone(), f.name.clone()), c.iter().map(|c| (c.clone(), c.clone())).collect());
                }
            }
            me.standing.insert(p.id.clone(), (p.asks.len(), if i == 0 { p.asks.len() } else { 0 }));
        }
        me.all = all;
        me
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn no_line_under_a_plugins_control_explains_it() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let said = Plugins::made_up().view(&kit).said().join("|");
        for old in [
            "Press Allow to choose what it may use.",
            "Find plugins in Apps.",
        ] {
            assert!(!said.contains(old), "{old} is still on the page");
        }
    }
    use super::*;
    use crate::settings::ui::Do;
    use crate::settings::Settings;
    use crate::toolkit::event::Loop;
    use crate::toolkit::theme::Theme;
    use crate::toolkit::ui::{App as _, Ui};

    fn field(name: &str, label: &str, kind: Kind, default: &str, from: Option<&str>, when: Option<(&str, &str)>) -> Field {
        Field { name: name.into(), label: label.into(), kind, default: default.into(), choices_from: from.map(String::from),
                show_when: when.map(|(o, v)| (o.to_string(), v.to_string())) }
    }

    fn choice(of: &[&str]) -> Kind {
        Kind::Choice(of.iter().map(|c| c.to_string()).collect())
    }

    fn pair() -> Plugin {
        let asks = ["network", "notifications", "background"].iter().map(|a| a.to_string()).collect();
        Plugin {
            id: "org.example.Pair".into(), name: "Pair".into(), version: "1.2".into(), summary: String::new(), asks,
            ring: None, float: None, background: None, listen: Vec::new(), shortcuts: Vec::new(),
            fields: vec![
                field("role", "This computer", choice(&["Controls the other computer", "Is controlled by the other computer"]),
                      "Controls the other computer", None, None),
                field("name", "The name the other computer sees, which may be long", Kind::Text, "", None, None),
                field("start", "Start when you log in", Kind::Switch, "true", None, None),
                field("side", "Where the other computer is", choice(&["Left", "Right"]), "Left", None,
                      Some(("role", "Controls the other computer"))),
                field("found", "The other computer", choice(&[]), "", Some("found.txt"), Some(("role", "Controls the other computer"))),
                field("desk", "Its desktop", choice(&[]), "", Some("desks.txt"), Some(("role", "Controls the other computer"))),
                field("fast", "Move the pointer faster on the other computer", Kind::Switch, "", None,
                      Some(("role", "Controls the other computer"))),
                field("quiet", "Say nothing when it joins", Kind::Switch, "", None, Some(("start", "true"))),
            ],
        }
    }

    #[test]
    fn a_long_status_line_is_drawn_to_its_last_word() {
        use crate::common::{shipped_languages::in_language, widest};
        let english = "To let the other computer use the keyboard and mouse of this one, press Allow above, tick both, then wait until its name comes up here. ".repeat(2);
        let arabic = "للسماح للكمبيوتر الآخر باستخدام لوحة المفاتيح والفأرة في هذا الكمبيوتر، اضغط على السماح في الأعلى، ثم انتظر حتى يظهر اسمه هنا. ".repeat(2);
        let events = Loop::new();
        for (tag, words, ends) in [("en_GB", &english, ["one", "two"]), ("ar", &arabic, ["نعم", "كلا"])] {
            for label in ["", "State"] {
                let drawn = |words: String| in_language(tag, || {
                    let mut p = pair();
                    p.fields = vec![field("state", label, Kind::Note("status.txt".into()), "", None, None)];
                    let mut me = page_of(vec![p], 3);
                    me.notes.insert(("org.example.Pair".into(), "state".into()), words);
                    let kit = Kit::new(events.clone(), events.post(|_: Do| {}), None, None);
                    let mut ui = Ui::new(me.view(&kit), Theme::new(true, "#fbc711"));
                    let mut pix = tiny_skia::Pixmap::new(700, ui.natural_height(700.0).ceil() as u32).unwrap();
                    ui.paint(&mut pix.as_mut(), 1.0);
                    pix
                });
                let [one, two] = ends.map(|end| drawn(format!("{words}{end}")));
                assert!(widest::note_lines(words, 700.0) > 1, "the line is too short to test with");
                assert!(one.height() as f32 > drawn("x".into()).height() as f32 + widest::note_tall("x", 700.0) - 1.0, "{tag} {label}: the page is no taller for a long line");
                assert_eq!(one.data(), drawn(format!("{words}{}", ends[0])).data(), "{tag} {label}: it is not drawn the same twice");
                assert_ne!(one.data(), two.data(), "{tag} {label}: the end of the line is not drawn");
            }
        }
    }

    fn page_of(all: Vec<Plugin>, allowed: usize) -> Plugins {
        let mut me = Plugins::default();
        for p in &all {
            let values = p.fields.iter().map(|f| (f.name.clone(), f.default.clone())).collect();
            me.values.insert(p.id.clone(), values);
            for f in p.fields.iter().filter(|f| matches!(f.kind, Kind::Choice(_))) {
                let own = match &f.kind {
                    Kind::Choice(c) => c.iter().map(|c| (c.clone(), c.clone())).collect(),
                    _ => Vec::new(),
                };
                me.choices.insert((p.id.clone(), f.name.clone()), own);
            }
            me.standing.insert(p.id.clone(), (p.asks.len(), allowed.min(p.asks.len())));
        }
        me.all = all;
        me
    }

    fn names(says: &Says) -> Vec<String> {
        says.fields.iter().map(|f| f.name.clone()).collect()
    }

    fn set(me: &mut Plugins, name: &str, value: &str) {
        me.values.get_mut("org.example.Pair").unwrap().insert(name.into(), value.into());
    }

    #[test]
    fn the_card_follows_the_other_field_at_once_and_keeps_what_is_hidden() {
        let p = pair();
        let mut me = page_of(vec![p.clone()], 3);
        assert_eq!(names(&me.says(&p)), ["role", "name", "start", "side", "fast", "quiet"]);
        set(&mut me, "side", "Right");
        set(&mut me, "role", "Is controlled by the other computer");
        assert_eq!(names(&me.says(&p)), ["role", "name", "start", "quiet"]);
        assert_eq!(me.value("org.example.Pair", "side"), "Right", "a hidden field keeps its value");
        set(&mut me, "role", "Controls the other computer");
        assert_eq!(names(&me.says(&p)), ["role", "name", "start", "side", "fast", "quiet"]);
        assert_eq!(me.value("org.example.Pair", "side"), "Right");
        set(&mut me, "start", "false");
        assert!(!names(&me.says(&p)).contains(&"quiet".to_string()));
    }

    fn laid(me: &Plugins) -> Ui<Msg> {
        let events = Loop::new();
        let kit = Kit::new(events.clone(), events.post(|_: Do| {}), None, None);
        let mut ui = Ui::new(me.view(&kit), Theme::new(true, "#fbc711"));
        ui.lay_at(900, 1600);
        ui
    }

    fn answers(ui: &Ui<Msg>, field: &str) -> (String, &'static str) {
        let key = format!("dropdown:{}", field_key("org.example.Pair", field));
        ui.pressables().into_iter().find(|(id, _)| id.contains(&key)).expect("the field's answers are on the page")
    }

    #[test]
    fn the_choice_of_nothing_is_kept_and_shown() {
        if crate::common::scratch_home::inside().is_none() {
            return crate::common::scratch_home::rerun(module_path!(), "the_choice_of_nothing_is_kept_and_shown");
        }
        let mut p = pair();
        p.fields.iter_mut().find(|f| f.name == "found").unwrap().default = "a".into();
        std::fs::create_dir_all(plugins::home_of(&p.id)).unwrap();
        let mut me = page_of(vec![p.clone()], 3);
        me.choices.insert((p.id.clone(), "found".into()), vec![(String::new(), "Nobody".into()), ("a".into(), "Desk".into())]);
        for (value, kind) in [("", "choice"), ("a", "choice"), ("gone", "dropdown"), ("", "choice")] {
            plugins::set_value(&p.id, "found", value).unwrap();
            me.values.insert(p.id.clone(), plugins::values(&p));
            assert_eq!(me.value(&p.id, "found"), value, "not kept as chosen");
            assert_eq!(answers(&laid(&me), "found").1, kind, "{value:?}");
        }
    }

    #[test]
    fn an_open_list_whose_choices_change_closes_and_chooses_nothing() {
        use crate::toolkit::input::{Input, Keysym, Mods};
        let key = |sym| Input::Key { sym, text: None, mods: Mods::default(), repeat: false };
        let now = crate::common::test_clock::origin();
        let row = |v: &str, l: &str| (v.to_string(), l.to_string());
        let first = vec![row("", "Nobody"), row("b", "The computer in the sitting room"), row("c", "The computer in the kitchen")];
        let renamed = vec![first[0].clone(), row("b", "The computer in the bedroom"), first[2].clone()];
        let mut more = first.clone();
        more.insert(1, row("a", "The computer in the attic"));
        for (next, stays) in [(first.clone(), true), (renamed, true), (more, false), (first[..2].to_vec(), false)] {
            let p = pair();
            let mut me = page_of(vec![p.clone()], 3);
            let at = (p.id.clone(), "found".to_string());
            me.choices.insert(at.clone(), first.clone());
            let events = Loop::new();
            let kit = Kit::new(events.clone(), events.post(|_: Do| {}), None, None);
            let mut ui = laid(&me);
            ui.keyboard_to(&answers(&ui, "found").0);
            ui.input(&key(Keysym::space), now);
            ui.input(&key(Keysym::Down), now);
            assert!(ui.dropdown_open(), "Space did not open it");
            me.choices.insert(at, next.clone());
            ui.set_view(me.view(&kit));
            ui.lay_at(900, 1600);
            assert_eq!(ui.dropdown_open(), stays, "{next:?}");
            let told = ui.input(&key(Keysym::Return), now).messages.len();
            assert_eq!(told, usize::from(stays), "{next:?}");
        }
    }

    #[test]
    fn a_list_the_plugin_fills_shows_once_it_has_two_to_choose_from() {
        let p = pair();
        let mut me = page_of(vec![p.clone()], 3);
        let key = ("org.example.Pair".to_string(), "found".to_string());
        assert!(!names(&me.says(&p)).contains(&"found".to_string()));
        me.choices.insert(key.clone(), vec![("a".into(), "Desk".into())]);
        assert!(!names(&me.says(&p)).contains(&"found".to_string()), "one is no choice");
        me.choices.insert(key.clone(), vec![("a".into(), "Desk".into()), ("b".into(), "Laptop".into())]);
        assert!(names(&me.says(&p)).contains(&"found".to_string()));
        me.choices.remove(&key);
        assert!(!names(&me.says(&p)).contains(&"found".to_string()), "gone again with its file");
    }

    #[test]
    fn a_card_short_of_permission_says_so_first_and_quietly_when_it_has_all() {
        let p = pair();
        let none = page_of(vec![p.clone()], 0);
        let says = none.says(&p);
        assert_eq!(says.needs.as_deref(), Some("Pair needs permission before it can work. None of the 3 permissions it asks for are allowed yet."));
        assert_eq!(says.about, "Version 1.2");
        assert!(!says.change);
        let some = page_of(vec![p.clone()], 2);
        assert_eq!(some.says(&p).needs.as_deref(), Some("Only 2 of the 3 permissions Pair asks for are allowed."));
        let all = page_of(vec![p.clone()], 3);
        let says = all.says(&p);
        assert_eq!(says.needs, None);
        assert_eq!(says.about, "Version 1.2. All 3 permissions it asks for are allowed.");
        assert!(says.change);
        let mut short = page_of(vec![p.clone()], 3);
        let look = |why: &[&str]| Look {
            standing: [(p.id.clone(), (3, 3))].into(), unlisted: why.iter().map(|w| (p.id.clone(), w.to_string())).collect(), ..Look::default()
        };
        assert!(short.take(look(&["No list."])), "it is news");
        assert_eq!(short.says(&p).about, "Version 1.2. No list.");
        assert!(short.take(look(&[])));
        assert_eq!(short.says(&p).about, "Version 1.2. All 3 permissions it asks for are allowed.");
        let mut plain = pair();
        plain.asks.clear();
        let me = page_of(vec![plain.clone()], 0);
        let says = me.says(&plain);
        assert_eq!((says.needs, says.change, says.about.as_str()), (None, false, "Version 1.2. It asks for nothing."));
    }

    #[test]
    fn the_card_of_a_plugin_short_of_permission_leads_with_the_words_and_one_allow_button() {
        let seen = |allowed: usize| {
            let me = page_of(vec![pair()], allowed);
            let events = Loop::new();
            let asks = events.post(|_: Do| {});
            let view = me.view(&Kit::new(events.clone(), asks, None, None));
            (view.said(), view.buttons())
        };
        let allow = |b: &[(String, bool)]| b.iter().filter(|(tip, _)| tip == "Allow").count();
        for (allowed, words) in [(0, "Pair needs permission"), (2, "Only 2 of the 3 permissions")] {
            let (said, buttons) = seen(allowed);
            let at = |w: &str| said.iter().position(|x| x.starts_with(w)).unwrap_or_else(|| panic!("{w} not in {said:?}"));
            assert!(at(words) < at("Version 1.2"), "the words come before the rest of the card");
            assert!(at(words) < at("button: Allow"));
            assert_eq!(allow(&buttons), 1, "one Allow button: {buttons:?}");
            assert!(buttons.iter().any(|(tip, can)| tip == "Allow" && *can));
        }
        let (said, buttons) = seen(3);
        assert!(!said.iter().any(|w| w.contains("needs your permission") || w.contains("You've allowed only")), "{said:?}");
        assert_eq!(allow(&buttons), 0, "{buttons:?}");
    }

    #[test]
    fn an_empty_text_box_never_shows_a_label_cut_short() {
        assert_eq!(text_hint("Town"), "Town");
        assert_eq!(text_hint(&"W".repeat(TEXT_HINT_MAX)), "W".repeat(TEXT_HINT_MAX));
        assert_eq!(text_hint(&"W".repeat(TEXT_HINT_MAX + 1)), "Type here");
    }

    #[test]
    fn a_card_with_no_settings_to_show_says_so() {
        let mut bare = pair();
        bare.fields.clear();
        let me = page_of(vec![bare.clone()], 3);
        assert_eq!(me.says(&bare).none.as_deref(), Some("Pair has no settings."));
        let mut hidden = pair();
        hidden.fields.retain(|f| f.name == "found");
        hidden.fields[0].show_when = None;
        let me = page_of(vec![hidden.clone()], 3);
        let says = me.says(&hidden);
        assert!(says.fields.is_empty());
        assert_eq!(says.none.as_deref(), Some("Pair has no settings to show at the moment."));
        let p = pair();
        assert_eq!(page_of(vec![p.clone()], 3).says(&p).none, None);
    }

    fn draw(me: Plugins, width: f32, height: f32, scale: f32) -> tiny_skia::Pixmap {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        kit.current = "plugins".into();
        let s = Settings { kit, pages: vec![Box::new(me)], current: 0, search: String::new(), wide: 1180.0, tall: height };
        let mut ui = Ui::new(s.view(), Theme::new(false, "#fbc711"));
        let mut pix = tiny_skia::Pixmap::new((width * scale) as u32, (height * scale) as u32).unwrap();
        ui.paint(&mut pix.as_mut(), scale);
        pix
    }

    #[test]
    fn how_plugins_work_is_behind_the_i_and_permissions_is_in_the_title_row() {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let kit = Kit::new(events.clone(), asks, None, None);
        let me = Plugins::made_up();
        let view = me.view(&kit);
        let said = view.said();
        assert!(!said.iter().any(|w| w == "How plugins work"), "{said:?}");
        for gone in ["Where they show", "Walled off", "Their own settings", "Removing one"] {
            assert!(!said.iter().any(|w| w == gone), "{gone} is no longer a line on the page");
        }
        assert!(me.help().is_empty(), "the page has no i");
        assert!(view.buttons().contains(&("Open Permissions".to_string(), true)));
        let s = Settings { kit, pages: vec![Box::new(me)], current: 0, search: String::new(), wide: 1180.0, tall: 692.0 };
        let mut ui = Ui::new(s.view(), Theme::new(true, "#fbc711"));
        ui.lay_at(1278, 692);
        let boxes = ui.boxes();
        let button = boxes.iter().find(|b| b.0.ends_with("plugins:permissions")).expect("the button is on the page").1;
        let cards = ui.puzzle_cards_named();
        let first = cards.iter().filter(|c| c.0.as_ref().is_some_and(|k| k.starts_with("card:"))).map(|c| c.1.y).fold(f32::MAX, f32::min);
        assert!(button.y + button.h <= first, "above every card: {button:?}, the first card at {first}");
        let names: Vec<String> = cards.into_iter().filter_map(|c| c.0).collect();
        assert_eq!(names, ["card:plugin:org.example.Pair", "card:plugin:org.example.Weather"]);
        let none = Plugins::default();
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let said = none.view(&Kit::new(events.clone(), asks, None, None)).said();
        assert!(said.contains(&"No plugins are installed.".to_string()));
    }

    #[test]
    fn every_kind_of_field_draws_in_every_state() {
        let mut long = pair();
        for f in &mut long.fields {
            f.label = "W".repeat(plugins::NAME_MAX);
        }
        long.name = "M".repeat(plugins::NAME_MAX);
        long.id = "org.example.Long".into();
        for allowed in [0, 2, 3] {
            for (w, h) in [(1280.0, 800.0), (400.0, 800.0)] {
                let mut me = page_of(vec![pair(), long.clone()], allowed);
                me.choices.insert(("org.example.Pair".into(), "found".into()),
                                  (0..plugins::CHOICES_MAX).map(|n| (format!("v{n}"), "L".repeat(plugins::CHOICE_TEXT_MAX))).collect());
                let _ = draw(me, w, h, 1.0);
            }
        }
        let mut bare = pair();
        bare.fields.clear();
        let _ = draw(page_of(vec![bare], 0), 1280.0, 800.0, 1.0);
    }

    #[test]
    fn a_second_while_open_reads_nothing_on_the_drawing_thread() {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events, asks, None, None);
        let mut me = Plugins::made_up();
        me.standing.insert("org.example.Weather".into(), (9, 9));
        assert!(!me.second(&mut kit), "the page is drawn again only when an answer brings news");
        assert_eq!(me.standing["org.example.Weather"], (9, 9), "nothing is read before the answer");
        assert!(!me.second(&mut kit), "a look still out is not asked for twice");
    }

    #[test]
    fn a_look_is_news_only_when_something_shown_changed() {
        let mut me = Plugins::made_up();
        let same = || Look { standing: me_standing(), ..Look::default() };
        fn me_standing() -> HashMap<String, (usize, usize)> {
            [("org.example.Pair".to_string(), (2, 2)), ("org.example.Weather".to_string(), (2, 0))].into_iter().collect()
        }
        assert!(!me.take(same()), "the same standing is no news");
        let mut moved = same();
        moved.standing.insert("org.example.Weather".into(), (2, 1));
        assert!(me.take(moved));
        let mut gone = Look { standing: me.standing.clone(), ..Look::default() };
        gone.standing.insert("org.example.Gone".into(), (1, 1));
        gone.values.insert("org.example.Pair".into(), [("start".to_string(), "false".to_string()), ("name".to_string(), "typed over".to_string())].into_iter().collect());
        assert!(me.take(gone), "a switch the plugin turned off is news");
        assert!(!me.standing.contains_key("org.example.Gone"));
        assert_eq!(me.value("org.example.Pair", "start"), "false");
        assert_eq!(me.value("org.example.Pair", "name"), "", "what is being typed is left alone");
    }

    #[test]
    #[ignore = "writes pictures to TRINDLE_SHOTS and asserts nothing; run it by hand with --ignored"]
    fn shoot_plugin_cards() {
        let out = std::path::PathBuf::from(std::env::var("TRINDLE_SHOTS").unwrap_or_else(|_| "target/style-check".into()));
        std::fs::create_dir_all(&out).unwrap();
        let found = |me: &mut Plugins| {
            me.choices.insert(("org.example.Pair".into(), "found".into()),
                              vec![("a".into(), "Desk in the study".into()), ("b".into(), "Laptop".into())]);
        };
        let mut bare = pair();
        bare.id = "org.example.Bare".into();
        bare.name = "Bare".into();
        bare.fields.clear();
        let controls = page_of(vec![pair()], 0);
        let mut controlled = page_of(vec![pair(), bare.clone()], 0);
        set(&mut controlled, "role", "Is controlled by the other computer");
        let mut filled = page_of(vec![pair(), bare], 3);
        found(&mut filled);
        let mut narrow = page_of(vec![pair()], 2);
        found(&mut narrow);
        for (name, me, w, h) in [("controls-none-allowed", controls, 1280.0, 1000.0), ("controlled-none-allowed", controlled, 1280.0, 1000.0),
                                 ("all-allowed-list-filled", filled, 1280.0, 1000.0), ("narrow-some-allowed", narrow, 640.0, 1400.0)] {
            draw(me, w, h, 1.0).save_png(out.join(format!("showwhen-card-{name}.png"))).unwrap();
        }
    }
}
