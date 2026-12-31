//! Permissions.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

use crate::common::apps::{self, Entry};
use crate::common::keyfile::KeyFile;
use crate::common::{access, files, run, x11_rooms};
use crate::plugins;
use crate::settings::ui::{app_icon, confirm, group, headline, icon, in_use_key, info, in_words, line, on, page, Cause, Kit, Msg, Page};

const PICTURE: f32 = 24.0;

fn not_changed() -> &'static str {
    t!("settings-permissions-not-changed")
}

fn take_up_plugin(kit: &mut Kit, id: &str, key: &str) {
    let started = plugins::take_up(id, &[key], run::spawn);
    kit.started(&said_key(Kind::Plugin, id), started,
                t!("settings-permissions-plugin-not-restarted"));
}
use crate::store::boxed::unboxed::Kind as Unboxed;
use crate::store::{boxed, first_opening, loose};
use crate::thunder::{self, sysfs::Level, Listing};
use crate::toolkit::t;
use crate::toolkit::widget::{button, note, row, spinner, switch, Length, Node, Tone};

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Flathub,
    Deb,
    Plugin,
    Appimage,
    Program,
}

enum Picture {
    App(Vec<String>),
    File(PathBuf),
    Nothing,
}

struct Owner {
    id: String,
    name: String,
    sub: String,
    picture: Picture,
    known: Vec<(&'static str, &'static str)>,
    on: Vec<String>,
}

type Tied = (Kind, String, &'static str);

fn loose_kind(kind: Kind) -> &'static str {
    if kind == Kind::Appimage { "appimage" } else { "program" }
}

fn known_of(terminal: bool) -> Vec<(&'static str, &'static str)> {
    boxed::ALLOWED.iter().copied().filter(|k| terminal || *k != "computer").chain([access::SANDBOX_OFF]).map(|k| (k, k)).collect()
}

const CODES_KEY: &str = "permissions:codes-unread";

const MOST_CODES_SHOWN: usize = 200;
const MOST_DRAWN: usize = 40;

#[derive(Debug, PartialEq)]
struct Codes {
    id: String,
    name: String,
    list: Vec<(String, String)>,
}

fn drawn(text: &str) -> String {
    use crate::common::expand::{hidden, hides_in_words};
    let mut clean = String::new();
    for c in text.chars() {
        let joiner = hidden(c) && !hides_in_words(c);
        if !hides_in_words(c) && (!joiner || clean.chars().last().is_some_and(|p| !p.is_ascii() && !hidden(p))) {
            clean.push(c);
        }
    }
    if clean.chars().count() > MOST_DRAWN {
        format!("{}…", clean.chars().take(MOST_DRAWN).collect::<String>())
    } else {
        clean
    }
}

fn read_codes(folders: &Path, name_of: &dyn Fn(&str) -> Option<String>) -> std::io::Result<Vec<Codes>> {
    let read = match std::fs::read_dir(folders) {
        Ok(read) => read,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut ids: Vec<String> = read.flatten()
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|id| crate::common::summon::good(id) && crate::common::summon::record_says(folders, id, &[crate::common::expand::WORD]))
        .collect();
    ids.sort();
    Ok(ids.into_iter().filter_map(|id| {
        let list: Vec<(String, String)> = crate::common::expand::read(&folders.join(&id)).into_iter().map(|e| (e.trigger, e.words)).collect();
        let name = name_of(&id).map(|n| drawn(&n)).filter(|n| !n.trim().is_empty()).unwrap_or_else(|| id.clone());
        (!list.is_empty()).then_some(Codes { id, name, list })
    }).collect())
}

type Found = Vec<(String, Vec<&'static str>)>;

fn ask_flatpak() -> Found {
    access::flatpak_apps().into_iter().map(|id| { let on = access::flatpak_allowed(&id); (id, on) }).collect()
}

fn apps_named() -> Vec<String> {
    access::flatpak_apps_named(&access::flatpak_places())
}

fn plugin_picture(file: Option<&Path>) -> Picture {
    match file {
        Some(path) if path.is_file() => Picture::File(path.to_path_buf()),
        Some(_) => Picture::App(Vec::new()),
        None => Picture::Nothing,
    }
}

fn flathub_known() -> Vec<(&'static str, &'static str)> {
    access::FLATPAK.iter().map(|p| (p.key, p.words)).chain([(access::FLATHUB_ALL, access::FLATHUB_ALL)]).collect()
}

fn owners_of(all: &[Entry], found: Found) -> Vec<Owner> {
    let known = flathub_known();
    let mut out: Vec<Owner> = found.into_iter().map(|(id, on)| {
        let (name, icons) = flathub_app(all, &id);
        let all_given = boxed::flathub::on(&id).then(|| access::FLATHUB_ALL.to_string());
        Owner { id, name, sub: String::new(), picture: Picture::App(icons), known: known.clone(),
                on: on.iter().map(|s| s.to_string()).chain(all_given).collect() }
    }).collect();
    out.sort_by_key(|o| o.name.to_lowercase());
    out
}

type Stands = Vec<Option<[i64; 4]>>;

#[derive(Default)]
pub struct Permissions {
    tab: Option<usize>,
    flathub: Option<Vec<Owner>>,
    fresh: bool,
    answered: bool,
    turn: u64,
    stood: Option<[Stands; 2]>,
    look: Option<Receiver<[Stands; 2]>>,
    looking: Vec<Tied>,
    #[cfg(test)]
    asker: Option<fn() -> Found>,
    #[cfg(test)]
    namer: Option<fn() -> Vec<String>>,
    entries: Vec<Entry>,
    debs: Vec<Owner>,
    plugins: Vec<Owner>,
    appimages: Vec<Owner>,
    programs: Vec<Owner>,
    #[cfg(test)]
    loose_top: Option<PathBuf>,
    thunder: Option<(Listing, Option<String>)>,
    older: bool,
    pub(super) outside: super::outside_card::Outside,
    codes: Vec<Codes>,
    codes_unread: bool,
    #[cfg(test)]
    plugins_top: Option<PathBuf>,
}

fn added_images(top: &Path) -> Vec<String> {
    crate::icons::appimages::found().iter().filter_map(|file| {
        let stem = crate::common::apps::appimage_stem(file.file_name()?.to_str()?).to_string();
        let id = loose::id_for(&stem);
        let at = top.join(format!("appimage-{id}"));
        loose::prepare(&at, loose::APPIMAGE_STARTS).ok()?;
        loose::remember_name(&at, &stem);
        Some(id)
    }).collect()
}

const OLDER_KEY: &str = "permissions:older-programs";

fn lets_in(level: Level) -> &'static str {
    match level {
        Level::DpOnly => t!("settings-permissions-lets-in-screens"),
        Level::UsbOnly | Level::NoPcie => t!("settings-permissions-lets-in-usb"),
        _ => t!("settings-permissions-lets-in-all"),
    }
}

fn lets_in_short(level: Level) -> &'static str {
    match level {
        Level::DpOnly => t!("settings-permissions-short-screens"),
        Level::UsbOnly | Level::NoPcie => t!("settings-permissions-short-usb"),
        _ => t!("settings-permissions-short-firmware"),
    }
}

const THUNDER: &str = "permissions:thunder";

fn said_key(kind: Kind, id: &str) -> String {
    let kind = match kind {
        Kind::Flathub => "flathub",
        Kind::Deb => "deb",
        Kind::Plugin => "plugin",
        Kind::Appimage => "appimage",
        Kind::Program => "program",
    };
    format!("permissions:{kind}:{id}")
}

fn launcher(path: &Path) -> Option<(String, Vec<String>)> {
    let file = KeyFile::load(path).ok()?;
    let name = file.string("Desktop Entry", "Name").unwrap_or_default();
    Some((name, file.string("Desktop Entry", "Icon").into_iter().collect()))
}

fn with_generic(mut icons: Vec<String>, id: &str, name: &str) -> Vec<String> {
    icons.push(apps::generic_icon_for(id, name));
    icons
}

fn flathub_app(all: &[Entry], id: &str) -> (String, Vec<String>) {
    let file = format!("{id}.desktop");
    if let Some(e) = all.iter().find(|e| e.id == file) {
        return (e.name.clone(), e.icons());
    }
    let (name, icons) = apps::app_dirs().iter().map(|d| d.join(&file)).find(|p| p.is_file())
        .and_then(|p| launcher(&p)).filter(|(name, _)| !name.is_empty())
        .unwrap_or_else(|| (id.to_string(), Vec::new()));
    let icons = with_generic(icons, id, &name);
    (name, icons)
}

fn version_line(v: &str, asks_nothing: bool, notes: &[String]) -> String {
    match (asks_nothing, notes) {
        (true, _) => t!("settings-permissions-version-asks-nothing", v = v),
        (false, []) => t!("settings-permissions-version", v = v),
        (false, notes) => t!("settings-permissions-version-notes", v = v, notes = in_words(notes)),
    }
}

impl Permissions {
    fn flatpak_asker(&self) -> fn() -> Found {
        #[cfg(test)]
        if let Some(f) = self.asker {
            return f;
        }
        ask_flatpak
    }

    fn apps_namer(&self) -> fn() -> Vec<String> {
        #[cfg(test)]
        if let Some(f) = self.namer {
            return f;
        }
        apps_named
    }

    fn loose_folder(&self) -> PathBuf {
        #[cfg(test)]
        if let Some(top) = &self.loose_top {
            return top.clone();
        }
        loose::root()
    }

    fn plugins_folder(&self) -> PathBuf {
        #[cfg(test)]
        if let Some(top) = &self.plugins_top {
            return top.clone();
        }
        plugins::folders()
    }

    fn read(&mut self, kit: &mut Kit) {
        self.older = x11_rooms::allowed(&files::setting(x11_rooms::SETTING));
        self.outside.read();
        self.read_thunder(kit);
        self.entries = apps::entries();
        if !self.fresh {
            self.ask(kit);
        }
        self.read_own();
        self.look_at_files(kit);
        if self.codes_unread {
            kit.say(CODES_KEY, t!("settings-permissions-codes-unread"), false, true);
        } else {
            kit.hush(CODES_KEY);
        }
    }

    fn stand_now(loose: PathBuf) -> [Stands; 2] {
        let within = |top: PathBuf| -> Vec<PathBuf> {
            let mut all: Vec<PathBuf> = std::fs::read_dir(top).into_iter().flatten().flatten().map(|e| e.path()).collect();
            all.sort();
            all
        };
        let boxes = within(boxed::folders()).into_iter().chain(within(loose)).map(|at| at.join("allowed"));
        [boxed::stands_of(boxes.chain([crate::store::pulse_guard::answers_file(), plugins::catalogue::kept_file()])), boxed::stands_of(within(first_opening::flathub_overrides()))]
    }

    fn ask(&mut self, kit: &mut Kit) {
        self.turn += 1;
        if self.flathub.is_none() {
            let named = self.apps_namer()();
            self.flathub = Some(owners_of(&self.entries, named.into_iter().map(|id| (id, Vec::new())).collect()));
        }
        let turn = self.turn;
        let back = kit.then::<Permissions, Found>(move |me, _, found| me.heard(turn, found));
        run::on_thread(self.flatpak_asker(), back);
    }

    fn heard(&mut self, turn: u64, found: Found) {
        if turn != self.turn {
            return;
        }
        (self.fresh, self.answered) = (true, true);
        self.flathub = Some(owners_of(&self.entries, found));
    }

    fn look_at_files(&mut self, kit: &mut Kit) {
        let of = |kind: Kind, all: &[Owner]| -> Vec<Tied> {
            all.iter().flat_map(|o| [access::SANDBOX_OFF, boxed::mic::MICROPHONE].into_iter()
                .filter(|k| o.on.iter().any(|on| on == k)).map(|k| (kind, o.id.clone(), k)).collect::<Vec<_>>()).collect()
        };
        self.looking = [of(Kind::Appimage, &self.appimages), of(Kind::Program, &self.programs)].concat();
        if self.looking.is_empty() {
            return;
        }
        let (asked, top) = (self.looking.clone(), self.loose_folder());
        let back = kit.then::<Permissions, Vec<Tied>>(|me, _, old| me.looked(old));
        run::on_thread(move || asked.into_iter().filter(|(kind, id, key)| match *key {
            access::SANDBOX_OFF => !boxed::opening::off_now(Unboxed::AppImage, id),
            _ => !boxed::mic::is_on(&top.join(format!("{}-{id}", loose_kind(*kind)))),
        }).collect(), back);
    }

    fn looked(&mut self, old: Vec<Tied>) {
        for one in old {
            if self.looking.contains(&one) {
                self.set(one.0, &one.1, one.2, false);
            }
        }
    }

    fn read_own(&mut self) {
        let all = &self.entries;
        self.debs = boxed::installed().into_iter().map(|id| {
            let name = all.iter().find(|e| e.id.trim_end_matches(".desktop").eq_ignore_ascii_case(&id)).map_or_else(|| id.clone(), |e| e.name.clone());
            let icons = boxed::launchers::launchers_of(&id).first().and_then(|p| launcher(p)).map(|(_, i)| i).unwrap_or_default();
            let icons = with_generic(icons, &id, &name);
            let mut o = Owner { sub: boxed::version(&id).map(|v| t!("settings-permissions-version", v = v)).unwrap_or_default(),
                                picture: Picture::App(icons), known: Vec::new(), on: boxed::allowed(&id), id, name };
            let terminal = o.on.iter().chain(&boxed::asked(&o.id)).any(|k| k == "computer");
            o.known = known_of(terminal);
            if boxed::opening::off_now(Unboxed::Deb, &o.id) {
                o.on.push(access::SANDBOX_OFF.into());
            }
            o
        }).collect();
        self.debs.sort_by_key(|o| o.name.to_lowercase());
        let top = self.loose_folder();
        let real = !cfg!(test) && top == loose::root();
        let added = if real { added_images(&top) } else { Vec::new() };
        let (mut images, mut programs) = (Vec::new(), Vec::new());
        for b in loose::listed_in(&top).into_iter().filter(|b| !(real && b.kind == "appimage" && !added.contains(&b.id))) {
            let mut o = Owner { sub: String::new(), picture: Picture::Nothing, known: known_of(false), on: b.allowed, id: b.id, name: b.name };
            if b.kind == "appimage" {
                if boxed::opening::answered(Unboxed::AppImage, &o.id) {
                    o.on.push(access::SANDBOX_OFF.into());
                }
                images.push(o);
            } else {
                o.known.retain(|(k, _)| *k != access::SANDBOX_OFF);
                programs.push(o);
            }
        }
        (self.appimages, self.programs) = (images, programs);
        let top = self.plugins_folder();
        match read_codes(&top, &|id| plugins::find(id).map(|p| p.name)) {
            Ok(codes) => (self.codes, self.codes_unread) = (codes, false),
            Err(_) => self.codes_unread = true,
        }
        self.plugins = plugins::installed().into_iter().map(|p| {
            let known: Vec<(&'static str, &'static str)> = plugins::PERMISSIONS.iter().map(|k| (*k, *k))
                .filter(|(k, _)| p.asks.iter().any(|a| a == k)).collect();
            let mut notes: Vec<String> = Vec::new();
            for note in known.iter().filter_map(|(k, _)| access::row_note(k)) {
                if !notes.iter().any(|n| n == note) {
                    notes.push(note.to_string());
                }
            }
            let mut sub = version_line(&p.version, known.is_empty(), &notes);
            if !p.listen.is_empty() {
                sub = t!("settings-permissions-sub-listen", sub = &sub, detail = access::listen_detail(&p.listen));
            }
            if let Some(why) = plugins::unlisted(&p) {
                sub = format!("{why} {sub}");
            }
            let picture = plugin_picture(p.ring.as_ref().map(|(icon, _, _)| icon.as_path()));
            Owner { on: plugins::allowed(&p), id: p.id, name: p.name, sub, picture, known }
        }).collect();
    }

    fn read_thunder(&mut self, kit: &mut Kit) {
        let back = kit.then::<Permissions, (Listing, Option<String>)>(|me, _, found| me.thunder = Some(found));
        run::on_thread(thunder::listing, back);
    }

    fn forget_thunder(&mut self, kit: &mut Kit, id: String) {
        let back = kit.then::<Permissions, Option<()>>(move |me, k, err| {
            if err.is_some() {
                k.say(THUNDER, t!("settings-permissions-not-forgotten"), false, false);
            }
            me.read_thunder(k);
        });
        run::on_thread(move || thunder::forget(&id).err().map(|_| ()), back);
    }

    fn thunder_card(&self, kit: &Kit) -> Node<Msg> {
        let card = |about: &str, rows: Vec<Node<Msg>>| group(t!("settings-permissions-thunder")).icon("thunderbolt-symbolic")
            .about(t!("settings-permissions-thunder-about", about = about))
            .rows(rows)
            .node(kit);
        let Some((listing, problem)) = &self.thunder else {
            return card("", vec![line(t!("settings-permissions-ports")).sub(t!("settings-permissions-reading-ports")).node(kit),
                                 line(t!("settings-permissions-devices-allowed")).sub(t!("settings-permissions-reading")).node(kit),
                                 line(t!("settings-permissions-memory-apart")).sub(t!("settings-permissions-reading")).node(kit)]);
        };
        if listing.domains.is_empty() {
            return card("", vec![line(t!("settings-permissions-no-ports")).node(kit),
                                 line(t!("settings-permissions-devices-allowed")).sub(t!("settings-permissions-none-plug")).node(kit)]);
        }
        if listing.domains.iter().all(|d| !d.level.asks()) {
            let level = listing.domains[0].level;
            return card(lets_in(level), vec![line(t!("settings-permissions-nothing-ask")).sub(lets_in_short(level)).node(kit),
                                             line(t!("settings-permissions-devices-allowed")).sub(t!("settings-permissions-every-one")).node(kit)]);
        }
        let iommu = listing.domains.iter().all(|d| d.iommu);
        let about = if iommu {
            t!("settings-permissions-iommu")
        } else {
            t!("settings-permissions-no-iommu")
        };
        let mut rows = vec![line(t!("settings-permissions-asked-before"))
            .key(THUNDER).node(kit)];
        if let Some(p) = problem {
            rows.push(note(t!("settings-permissions-devices-not-read", why = p)).tone(Tone::Problem));
        } else if listing.devices.is_empty() {
            rows.push(line(t!("settings-permissions-no-device")).node(kit));
        }
        for (id, vendor, name) in &listing.devices {
            let key = format!("{THUNDER}:{id}");
            let who = id.clone();
            let forget = confirm::<Permissions>(&key, crate::common::icons::REMOVE_ICON, t!("settings-permissions-forget-device"),
                                                move |me, k| me.forget_thunder(k, who.clone()));
            let name = if name.is_empty() { t!("settings-permissions-a-device").to_string() } else { name.clone() };
            let sub = if vendor.is_empty() { t!("settings-permissions-may-always").to_string() } else { t!("settings-permissions-made-by", vendor = vendor) };
            rows.push(row(vec![crate::settings::ui::icon("thunderbolt-symbolic", 24.0),
                               line(name).sub(sub).key(key).control(forget).node(kit).width(Length::Fill)])
                .gap(12.0).width(Length::Fill));
        }
        card(about, rows)
    }

    fn owners(&mut self, kind: Kind) -> Option<&mut Vec<Owner>> {
        match kind {
            Kind::Flathub => self.flathub.as_mut(),
            Kind::Deb => Some(&mut self.debs),
            Kind::Plugin => Some(&mut self.plugins),
            Kind::Appimage => Some(&mut self.appimages),
            Kind::Program => Some(&mut self.programs),
        }
    }

    fn set(&mut self, kind: Kind, id: &str, key: &str, allow: bool) {
        let Some(o) = self.owners(kind).and_then(|all| all.iter_mut().find(|o| o.id == id)) else { return };
        o.on.retain(|k| k != key);
        if allow {
            o.on.push(key.to_string());
        }
    }

    fn toggle(&mut self, kit: &mut Kit, kind: Kind, id: String, key: &'static str) {
        if !crate::toolkit::window::persons_own(crate::common::person_only::SETTINGS_PERMISSIONS) {
            return;
        }
        let Some(allow) = self.owners(kind).and_then(|all| all.iter().find(|o| o.id == id))
            .map(|o| !o.on.iter().any(|k| k == key)) else { return };
        self.looking.retain(|(k, i, w)| (*k, i.as_str(), *w) != (kind, id.as_str(), key));
        self.set(kind, &id, key, allow);
        match kind {
            Kind::Flathub => {
                self.turn += 1;
                self.fresh = false;
                let back = kit.then::<Permissions, Option<String>>({
                    let id = id.clone();
                    move |me, k, err| {
                        me.settled(k, kind, &id, key, allow, err);
                        if key == access::FLATHUB_ALL {
                            me.ask(k);
                        }
                    }
                });
                run::on_thread(move || match key {
                    access::FLATHUB_ALL => boxed::flathub::turn(&id, allow).err().map(|e| e.words(not_changed())),
                    _ => access::flatpak_set(&id, key, allow).err(),
                }, back);
            }
            Kind::Deb | Kind::Appimage if key == access::SANDBOX_OFF => {
                let back = kit.then::<Permissions, Option<String>>({
                    let id = id.clone();
                    move |me, k, err| me.settled(k, kind, &id, key, allow, err)
                });
                let of = if kind == Kind::Deb { Unboxed::Deb } else { Unboxed::AppImage };
                run::on_thread(move || boxed::opening::turn(of, &id, allow).err().map(|e| e.words(not_changed())), back);
            }
            Kind::Appimage | Kind::Program if key == boxed::mic::MICROPHONE => {
                let at = self.loose_folder().join(format!("{}-{id}", loose_kind(kind)));
                let back = kit.then::<Permissions, Option<String>>(move |me, k, err| me.settled(k, kind, &id, key, allow, err));
                run::on_thread(move || boxed::mic::turn(&at, allow).err().map(|e| e.words(not_changed())), back);
            }
            Kind::Deb => {
                let err = boxed::allow(&id, key, allow).err().map(|e| e.words(not_changed()));
                self.settled(kit, kind, &id, key, allow, err);
            }
            Kind::Appimage | Kind::Program => {
                let top = self.loose_folder();
                let err = loose::allow_in(&top, loose_kind(kind), &id, key, allow).err().map(|e| e.words(not_changed()));
                self.settled(kit, kind, &id, key, allow, err);
            }
            Kind::Plugin => {
                let serial = crate::toolkit::window::press_now();
                let slow = plugins::STEERING.contains(&key) || (matches!(key, "listen" | "network") && plugins::find(&id).is_some_and(|p| !p.listen.is_empty()));
                if !slow {
                    let not = plugins::give(&id, &[(key, allow)], serial);
                    return self.plugin_given(kit, &id, key, allow, not);
                }
                let back = kit.then::<Permissions, Option<plugins::NotGiven>>({
                    let id = id.clone();
                    move |me, k, not| me.plugin_given(k, &id, key, allow, not)
                });
                run::on_thread(move || plugins::give(&id, &[(key, allow)], serial), back);
            }
        }
    }

    fn plugin_given(&mut self, kit: &mut Kit, id: &str, key: &str, allow: bool, not: Option<plugins::NotGiven>) {
        let changed = not.is_none();
        self.settled(kit, Kind::Plugin, id, key, allow, not.map(|n| n.why));
        if changed {
            take_up_plugin(kit, id, key);
        }
    }

    fn first_opening(&self, kind: Kind, id: &str) -> Option<(first_opening::Kind, PathBuf)> {
        Some(match kind {
            Kind::Flathub => (first_opening::Kind::Flathub, first_opening::Kind::Flathub.place(id)),
            Kind::Deb => (first_opening::Kind::Deb, first_opening::Kind::Deb.place(id)),
            Kind::Appimage => (first_opening::Kind::AppImage, self.loose_folder().join(format!("{}-{id}", loose_kind(kind)))),
            Kind::Plugin | Kind::Program => return None,
        })
    }

    fn settled(&mut self, kit: &mut Kit, kind: Kind, id: &str, key: &str, allow: bool, err: Option<String>) {
        if err.is_some() {
            self.set(kind, id, key, !allow);
        } else if let Some((of, at)) = self.first_opening(kind, id) {
            first_opening::turned(of, &at, key);
        }
        let said = err.as_deref().map(|e| if kind == Kind::Plugin { e } else { not_changed() });
        let saved = if matches!(key, access::SANDBOX_OFF | access::FLATHUB_ALL) { t!("settings-permissions-next-opening") } else { t!("settings-permissions-saved") };
        kit.done(&said_key(kind, id), said, saved);
    }

    fn row(&self, kit: &Kit, kind: Kind, o: &Owner) -> Node<Msg> {
        let waiting = kind == Kind::Flathub && !self.answered;
        let fixed = |key: &str| (kind == Kind::Plugin && plugins::STEERING.contains(&key) && !crate::common::handed::trusted())
            .then(|| t!("settings-common-desktop-only"));
        let mut toggles: Vec<Node<Msg>> = o.known.iter().map(|&(key, words)| {
            let id = o.id.clone();
            button(access::icon(words), access::title(words)).on(o.on.iter().any(|k| k == key))
                .on_press(on::<Permissions>(move |me, k| me.toggle(k, kind, id.clone(), key))).off(waiting).off_because(fixed(key))
        }).collect();
        if matches!(kind, Kind::Appimage | Kind::Program) && o.known.iter().any(|&(key, _)| key == "files") {
            let name = access::title("files");
            toggles.push(info(kit, &format!("files:{}", said_key(kind, &o.id)), &t!("settings-common-about-card", name = name), t!("settings-permissions-files-off-about")));
        }
        let open = [access::SANDBOX_OFF, access::FLATHUB_ALL].into_iter().find(|k| o.on.iter().any(|on| on == k)).and_then(access::row_note);
        let sub = match open {
            None => o.sub.clone(),
            Some(note) if o.sub.is_empty() => note.to_string(),
            Some(note) => t!("settings-permissions-version-and-note", version = &o.sub, note = note),
        };
        let text = line(o.name.clone()).sub(sub).key(said_key(kind, &o.id)).controls(toggles).node(kit)
            .width(Length::Fill);
        let name = format!("row:{}", said_key(kind, &o.id));
        let picture = match &o.picture {
            Picture::App(_) if waiting => spinner().size(PICTURE),
            Picture::App(icons) => app_icon(icons.clone(), PICTURE),
            Picture::File(path) => icon(path.to_string_lossy().into_owned(), PICTURE),
            Picture::Nothing => return text.key(name),
        };
        row(vec![picture, text]).gap(12.0).width(Length::Fill).key(name)
    }

    fn older(&mut self, kit: &mut Kit, allow: bool) {
        if allow && !crate::toolkit::window::persons_own(crate::common::person_only::SETTINGS_PERMISSIONS) {
            return;
        }
        self.older = allow;
        let err = files::set_setting(x11_rooms::SETTING, if allow { "yes" } else { "no" }).err();
        if err.is_some() {
            self.older = !allow;
        }
        kit.done(OLDER_KEY, err.map(|_| not_changed()), t!("settings-permissions-saved"));
    }

    fn codes_card(&self, kit: &Kit) -> Node<Msg> {
        let mut rows = Vec::new();
        for c in &self.codes {
            let id = c.id.clone();
            let off = button(access::icon("expand"), t!("settings-permissions-codes-off", name = &c.name)).on(true)
                .on_press(on::<Permissions>(move |me, k| me.toggle(k, Kind::Plugin, id.clone(), "expand")));
            let sub = t!("settings-permissions-codes-count", n = c.list.len() as i64, id = &c.id);
            rows.push(line(c.name.clone()).sub(sub).key(said_key(Kind::Plugin, &c.id)).control(off).node(kit));
            for (trigger, words) in c.list.iter().take(MOST_CODES_SHOWN) {
                rows.push(line(drawn(trigger)).sub(t!("settings-permissions-code-types", words = drawn(words), name = &c.name))
                    .key(format!("code:{}:{trigger}", c.id)).node(kit));
            }
            if c.list.len() > MOST_CODES_SHOWN {
                rows.push(line(t!("settings-permissions-codes-more", n = (c.list.len() - MOST_CODES_SHOWN) as i64)).node(kit));
            }
        }
        if self.codes_unread {
            rows.push(line(t!("settings-permissions-codes-unread-line")).key(CODES_KEY).node(kit));
        } else if rows.is_empty() {
            rows.push(line(t!("settings-permissions-codes-none")).node(kit));
        }
        group(t!("settings-permissions-codes")).icon(access::icon("expand")).about(t!("settings-permissions-codes-about"))
            .rows(rows).grows().node(kit)
    }

    fn older_card(&self, kit: &Kit) -> Node<Msg> {
        let title = t!("settings-permissions-allow-older");
        let sw = switch(self.older, title, |b| on::<Permissions>(move |me, k| me.older(k, b)));
        group(t!("settings-permissions-older")).icon("preferences-desktop-display-symbolic")
            .about(t!("settings-permissions-older-why"))
            .rows(vec![line(title).key(OLDER_KEY).control(sw).node(kit)])
            .node(kit)
    }

    fn card(&self, kit: &Kit, heading: &str, icon: &str, about: &str, kind: Kind, owners: &[Owner], empty: &str) -> Node<Msg> {
        let rows = if owners.is_empty() {
            vec![line(empty).node(kit)]
        } else {
            crate::toolkit::widget::banded_list(owners.iter().map(|o| self.row(kit, kind, o)).collect())
        };
        let mut parts = vec![about.to_string()];
        for o in owners {
            for w in o.known.iter().filter_map(|(k, _)| access::warning(k)) {
                parts.push(t!("settings-permissions-title-and-words", title = &o.name, words = w));
            }
        }
        let about = crate::common::words_list::sentences(&parts);
        let card = group(heading).icon(icon);
        let about = about.trim();
        let card = if about.is_empty() { card } else { card.about(about) };
        card.rows(rows).node(kit)
            .span(12, 12, crate::toolkit::theme::bento().words).wide_by_choice()
    }
}

impl Page for Permissions {
    fn id(&self) -> &'static str {
        "permissions"
    }
    fn title(&self) -> &'static str {
        t!("settings-permissions-title")
    }
    fn icon(&self) -> &'static str {
        "security-high-symbolic"
    }
    fn keywords(&self) -> &'static str {
        t!("settings-permissions-keywords")
    }
    fn shown(&mut self, kit: &mut Kit) {
        self.read(kit);
    }
    fn second(&mut self, kit: &mut Kit) -> bool {
        let now = match self.look.as_ref().map(Receiver::try_recv) {
            Some(Err(TryRecvError::Empty)) => return false,
            Some(Ok(now)) => Some(now),
            _ => None,
        };
        let (loose, (back, look)) = (self.loose_folder(), channel());
        self.look = Some(look);
        std::thread::spawn(move || back.send(Permissions::stand_now(loose)));
        let Some(now) = now.filter(|now| self.stood.as_ref() != Some(now)) else { return false };
        self.fresh &= self.stood.as_ref().is_none_or(|was| was[1] == now[1]);
        self.stood = Some(now);
        self.read(kit);
        true
    }
    fn preload(&mut self, kit: &mut Kit) {
        self.fresh = false;
        self.read(kit);
    }
    fn view(&self, kit: &Kit) -> Node<Msg> {
        let n = self.flathub.as_ref().map_or(0, Vec::len) + self.debs.len() + self.plugins.len()
            + self.appimages.len() + self.programs.len();
        let words = match (&self.flathub, n) {
            (None, _) => t!("settings-permissions-reading-apps").to_string(),
            (Some(_), n) if !self.answered && n > 0 => t!("settings-permissions-reading-each", n = n),
            (_, 0) => t!("settings-permissions-no-apps").to_string(),
            (_, 1) => t!("settings-permissions-one-app").to_string(),
            (_, n) => t!("settings-permissions-many-apps", n = n),
        };
        let mut items = vec![headline(words)];
        let flathub = self.flathub.as_deref().unwrap_or(&[]);
        let kinds: [(&str, &str, &str, Kind, &[Owner], &str); 5] = [
            (t!("settings-permissions-flathub-apps"), crate::common::icons::APPS_ICON, "", Kind::Flathub, flathub,
             if self.flathub.is_some() { t!("settings-permissions-none-installed") } else { t!("settings-permissions-reading-apps") }),
            (t!("settings-permissions-own-folder"), "folder-symbolic", "", Kind::Deb, &self.debs, t!("settings-permissions-none-installed")),
            (t!("settings-permissions-plugins"), "application-x-addon-symbolic", t!("settings-permissions-plugins-about"), Kind::Plugin, &self.plugins, t!("settings-permissions-none-installed")),
            (t!("settings-permissions-appimages"), "application-x-executable-symbolic", "", Kind::Appimage, &self.appimages, t!("settings-permissions-none-run")),
            (t!("settings-permissions-from-folders"), crate::common::icons::OPEN_FOLDER_ICON, "", Kind::Program, &self.programs, t!("settings-permissions-none-run")),
        ];
        let other = kinds.len();
        let at = self.tab.filter(|t| *t <= other).unwrap_or_else(|| kinds.iter().position(|k| !k.4.is_empty()).unwrap_or(0));
        let mut names: Vec<String> = kinds.iter().map(|(heading, _, _, _, owners, _)| if owners.is_empty() { heading.to_string() } else { format!("{heading} ({})", owners.len()) }).collect();
        names.push(t!("settings-permissions-other").to_string());
        items.push(crate::toolkit::widget::choice(names, at, t!("settings-permissions-kind-tip"),
                                                  |i| on::<Permissions>(move |p, _| p.tab = Some(i))).hushed().width(crate::toolkit::widget::Length::Shrink).key("permissions-kind"));
        if let Some(&(heading, icon, words, kind, owners, none)) = kinds.get(at) {
            items.push(self.card(kit, heading, icon, words, kind, owners, none));
        } else {
            items.push(self.codes_card(kit));
            items.push(self.older_card(kit));
            items.extend(self.outside.cards(kit));
            items.push(self.thunder_card(kit));
            items.push(group(t!("common-in-use-key")).icon("dialog-information-symbolic").about(t!("common-in-use-where")).rows(in_use_key()).node(kit));
        }
        page(kit, self.title(), self.help(), items)
    }
}

#[cfg(test)]
fn boxed_one(id: &str, name: &str, on: &[&str]) -> Owner {
    Owner { id: id.into(), name: name.into(), sub: String::new(), picture: Picture::Nothing,
            known: boxed::ALLOWED.iter().map(|k| (*k, *k)).collect(), on: on.iter().map(|s| s.to_string()).collect() }
}

#[cfg(test)]
impl Permissions {
    pub(crate) fn made_up() -> Permissions {
        let known = flathub_known();
        let app = |id: &str, name: &str, on: &[&str]| Owner {
            id: id.into(), name: name.into(), sub: String::new(), picture: Picture::App(Vec::new()), known: known.clone(),
            on: on.iter().map(|s| s.to_string()).collect(),
        };
        let first = known.first().map(|k| k.0).unwrap_or("");
        let asked: Vec<(&'static str, &'static str)> = plugins::PERMISSIONS.iter().take(3).map(|k| (*k, *k)).collect();
        let plugin = Owner { id: "org.example.Pair".into(), name: "Pair".into(), sub: "Version 1.2".into(),
                             picture: Picture::Nothing, on: asked.iter().take(1).map(|k| k.0.to_string()).collect(), known: asked };
        let domains = vec![crate::thunder::sysfs::Domain { number: "0".into(), level: Level::User, iommu: true }];
        let dock = ("aaaa-1".to_string(), "Dock Makers".to_string(), "Big Dock".to_string());
        Permissions { flathub: Some(vec![app("org.example.Browser", "Browser", &[first]), app("org.example.Notes", "Notes", &[])]),
                      debs: Vec::new(), plugins: vec![plugin], fresh: true,
                      appimages: vec![boxed_one("krita", "Krita", &["network", "sound", "x11"])],
                      programs: vec![boxed_one("gimp", "gimp", &["network", "sound", "files"])], answered: true,
                      thunder: Some((Listing { domains, devices: vec![dock] }, None)), ..Permissions::default() }
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn a_plugins_notes_are_one_sentence_from_the_words_files() {
        let notes = vec![t!("access-note-acts-as-you").to_string(), t!("access-note-expand").to_string()];
        let line = super::version_line("1.2", false, &notes);
        assert_eq!(line, t!("settings-permissions-version-notes", v = "1.2", notes = crate::settings::ui::in_words(&notes)));
        assert!(!line.contains(';'), "{line}");
        assert_eq!(super::version_line("1.2", false, &[]), t!("settings-permissions-version", v = "1.2"));
    }

    #[test]
    fn a_row_never_has_two_full_stops_together() {
        for tag in crate::common::shipped_languages::tags() {
            crate::common::shipped_languages::in_language(&tag, || {
                for notes in [vec![], vec![t!("access-note-acts-as-you").to_string()]] {
                    let sub = super::version_line("1.2", false, &notes);
                    let row = t!("settings-permissions-sub-listen", sub = &sub, detail = "Reached.");
                    let stop = |c: char| ".\u{3002}\u{964}\u{6d4}".contains(c);
                    let mut stops = row.chars().zip(row.chars().skip(1)).filter(|(a, b)| stop(*a) && stop(*b));
                    assert!(stops.next().is_none() && row.trim_end_matches("Reached.").trim_end().ends_with(stop), "{tag}: {row}");
                }
            });
        }
    }

    #[test]
    fn an_app_with_no_launcher_falls_back_to_the_shared_generic_icon() {
        let id = "org.example.NoLauncherAnywhere";
        let (name, icons) = super::flathub_app(&[], id);
        assert_eq!(name, id);
        assert_eq!(icons.last(), Some(&crate::common::apps::generic_icon_for(id, id)));
    }

    #[test]
    fn no_line_under_a_permissions_control_explains_it() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let said = Permissions::made_up().view(&kit).said().join("|");
        for old in [
            "Once for each program.",
            "The program can only read that file, with no internet.",
            "They open as normal, with the internet.",
            "Forget one to be asked again.",
            "Codes from your plugins appear here.",
            "Each runs separately. If this is off, they won\'t open.",
        ] {
            assert!(!said.contains(old), "{old} is still on the page");
        }
    }
    use super::*;

    #[test]
    fn a_plugins_control_says_why_it_cannot_change_outside_the_desktop() {
        let events = crate::toolkit::event::Loop::new();
        let asks = events.post(|_: crate::settings::ui::Do| {});
        let kit = Kit::new(events, asks, None, None);
        let mut page = Permissions::made_up();
        let known: Vec<(&'static str, &'static str)> = ["network", "control", "capture"].map(|k| (k, k)).into();
        page.plugins[0].known = known;
        let shut = page.row(&kit, Kind::Plugin, &page.plugins[0]).shut();
        let why = Some(t!("settings-common-desktop-only").to_string());
        let greyed: Vec<&str> = shut.iter().filter(|(_, off, said)| *off && *said == why).map(|(tip, ..)| tip.as_str()).collect();
        assert_eq!(greyed, [access::title("control"), access::title("capture")], "{shut:?}");
        assert!(shut.iter().any(|(tip, off, _)| tip == access::title("network") && !off), "{shut:?}");
    }
    use crate::settings::ui::Do;
    use crate::thunder::sysfs::Domain;
    use crate::toolkit::event::Loop;

    #[test]
    fn the_page_ends_with_the_card_that_says_what_the_dots_mean() {
        use crate::common::in_use::Kind;
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let kit = Kit::new(events.clone(), asks, None, None);
        let words = Permissions { tab: Some(5), ..Permissions::made_up() }.view(&kit).said();
        let head = words.iter().rposition(|w| w == t!("common-in-use-key")).expect("the card");
        for kind in Kind::ALL {
            assert!(words[head..].contains(&kind.spoken(&[])), "{kind:?}");
        }
    }

    fn code_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("trindle-codes-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn plugin_with(dir: &Path, id: &str, record: &str, file: &str) {
        std::fs::create_dir_all(dir.join(id).join("home")).unwrap();
        std::fs::write(dir.join(id).join("allowed"), record).unwrap();
        std::fs::write(dir.join(id).join("home").join(crate::common::expand::FILE), file).unwrap();
    }

    const TWO: &str = r#"{"version":1,"snippets":[{"trigger":"tn#","replace":"Trindle"},{"trigger":"addr;","replace":"1 High Street"}]}"#;

    #[test]
    fn the_list_has_every_active_code_under_its_own_plugin_and_no_other() {
        let dir = code_dir("list");
        plugin_with(&dir, "org.example.One", "network\nexpand\n", TWO);
        plugin_with(&dir, "org.example.Two", "expand\n", r#"{"version":1,"snippets":[{"trigger":"tn#","replace":"Other"}]}"#);
        plugin_with(&dir, "org.example.Off", "network\n", TWO);
        plugin_with(&dir, "org.example.Bad", "expand\n", r#"{"version":1,"snippets":[{"trigger":"ab","replace":"short"},{"trigger":"go#","replace":"x\ny"}]}"#);
        plugin_with(&dir, "..sneaky", "expand\n", TWO);
        let name = |id: &str| match id {
            "org.example.One" => Some("Fine\u{202e}Snippets\n".to_string()),
            "org.example.Two" => Some("Fine Snippets".to_string()),
            _ => None,
        };
        let all = read_codes(&dir, &name).unwrap();
        let ids: Vec<&str> = all.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, ["org.example.One", "org.example.Two"], "only plugins allowed expand, with codes that count");
        assert_eq!(all[0].list.len(), 2);
        assert_eq!(all[0].name, "FineSnippets", "direction marks and control characters are not drawn");
        assert_eq!(all[1].list, [("tn#".to_string(), "Other".to_string())], "the same code is shown under each owner");
        assert_eq!(drawn("a\u{200b}b\u{2028}c\u{feff}d\u{e0041}e"), "abcde", "invisible characters are not left to hide text");
        assert_eq!(drawn("\u{1F468}\u{200d}\u{1F469}"), "\u{1F468}\u{200d}\u{1F469}", "a joiner in an emoji stays");
        let long = "x".repeat(200);
        assert!(drawn(&long).chars().count() <= MOST_DRAWN + 1);
        let unnamed = read_codes(&dir, &|_| Some("\u{7}".into())).unwrap();
        assert_eq!(unnamed[0].name, "org.example.One", "a name that draws as nothing falls back to the folder's name");
    }

    #[test]
    fn invisible_text_is_not_drawn_and_an_unreadable_folder_is_not_an_empty_one() {
        for hidden in ["\u{200b}", "\u{200d}", "\u{2060}", "\u{ad}", "\u{feff}", "\u{e0041}", "\u{200e}", "\u{7}"] {
            assert_eq!(drawn(&format!("a{hidden}b")), "ab", "{hidden:?}");
            assert!(drawn(hidden).is_empty());
        }
        let dir = code_dir("hidden");
        plugin_with(&dir, "org.example.Blank", "expand\n", TWO);
        let blank = read_codes(&dir, &|_| Some("\u{200b}\u{2060}\u{feff}".into())).unwrap();
        assert_eq!(blank[0].name, "org.example.Blank", "a name of invisible text falls back to the folder's name");
        let not_a_folder = dir.join("org.example.Blank").join("allowed");
        assert!(read_codes(&not_a_folder, &|_| None).is_err(), "a file where the folder should be");
        assert_eq!(read_codes(&dir.join("nothing-here"), &|_| None).unwrap().len(), 0, "no folder yet means no plugins");
    }

    #[test]
    fn a_linked_file_or_a_withdrawn_permission_lists_nothing() {
        let dir = code_dir("links");
        plugin_with(&dir, "org.example.Real", "expand\n", TWO);
        std::fs::create_dir_all(dir.join("org.example.Linked").join("home")).unwrap();
        std::fs::write(dir.join("org.example.Linked").join("allowed"), "expand\n").unwrap();
        std::os::unix::fs::symlink(dir.join("org.example.Real").join("home").join(crate::common::expand::FILE),
                                   dir.join("org.example.Linked").join("home").join(crate::common::expand::FILE)).unwrap();
        assert_eq!(read_codes(&dir, &|_| None).unwrap().iter().map(|c| c.id.as_str()).collect::<Vec<_>>(), ["org.example.Real"]);
        std::fs::write(dir.join("org.example.Real").join("allowed"), "network\n").unwrap();
        assert!(read_codes(&dir, &|_| None).unwrap().is_empty());
    }

    #[test]
    fn the_page_draws_each_code_and_a_made_up_press_cannot_switch_them_off() {
        use crate::toolkit::window::{with_named, with_press};
        let dir = code_dir("page");
        plugin_with(&dir, "org.example.One", "expand\n", TWO);
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        let mut page = Permissions { plugins_top: Some(dir.clone()), ..Permissions::default() };
        assert!(page.codes_card(&kit).said().iter().any(|w| w == t!("settings-permissions-codes-none")));
        page.codes = read_codes(&dir, &|_| Some("Snippets".into())).unwrap();
        let words = page.codes_card(&kit).said().join("|");
        for want in ["tn#", "addr;", "Snippets", "Trindle", "1 High Street"] {
            assert!(words.contains(want), "{want} missing from {words}");
        }
        page.plugins.push(Owner { id: "org.example.One".into(), name: "Snippets".into(), sub: String::new(), picture: Picture::Nothing,
                                  known: vec![("expand", "expand")], on: vec!["expand".into()] });
        with_named(true, Some(7), || with_press(Some(8), || page.toggle(&mut kit, Kind::Plugin, "org.example.One".into(), "expand")));
        assert_eq!(page.plugins[0].on, ["expand"], "a press that was not the person's own switched codes off");
    }

    #[test]
    fn a_plugins_missing_icon_file_is_found_missing_once_as_the_list_is_read() {
        let dir = code_dir("picture");
        let there = dir.join("icon.svg");
        std::fs::write(&there, "<svg/>").unwrap();
        assert!(matches!(plugin_picture(Some(&there)), Picture::File(p) if p == there));
        assert!(matches!(plugin_picture(Some(&dir.join("gone.svg"))), Picture::App(names) if names.is_empty()));
        assert!(matches!(plugin_picture(None), Picture::Nothing));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_long_list_is_cut_and_the_rest_counted() {
        let dir = code_dir("long");
        let many: Vec<String> = (0..300).map(|i| format!(r#"{{"trigger":"c{i:04}","replace":"x"}}"#)).collect();
        plugin_with(&dir, "org.example.Many", "expand\n", &format!(r#"{{"version":1,"snippets":[{}]}}"#, many.join(",")));
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let kit = Kit::new(events.clone(), asks, None, None);
        let page = Permissions { codes: read_codes(&dir, &|_| None).unwrap(), ..Permissions::default() };
        assert_eq!(page.codes[0].list.len(), 300);
        let words = page.codes_card(&kit).said();
        assert!(words.iter().any(|w| w == "c0199") && !words.iter().any(|w| w == "c0200"));
        assert!(words.iter().any(|w| w.contains("100 more codes")));
    }

    fn two_named() -> Vec<String> {
        vec!["org.example.Browser".into(), "org.example.Notes".into()]
    }

    fn two_found() -> Found {
        vec![("org.example.Browser".into(), vec!["network"]), ("org.example.Notes".into(), Vec::new())]
    }

    #[test]
    fn a_made_up_press_on_a_permission_changes_nothing() {
        use crate::toolkit::window::{with_named, with_press};
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        let mut page = Permissions::made_up();
        page.debs.push(Owner { id: "org.example.Package".into(), name: "Package".into(), sub: String::new(), picture: Picture::Nothing,
                               known: vec![("network", "network")], on: Vec::new() });
        let all = |page: &mut Permissions| -> Vec<Vec<String>> {
            [Kind::Flathub, Kind::Deb, Kind::Plugin].iter().flat_map(|k| page.owners(*k).unwrap().iter().map(|o| o.on.clone()).collect::<Vec<_>>()).collect()
        };
        let before = all(&mut page);
        for (kind, id, key) in [(Kind::Flathub, "org.example.Notes", "network"), (Kind::Deb, "org.example.Package", "network"),
                                (Kind::Plugin, "org.example.Pair", "network")] {
            with_named(true, Some(7), || with_press(Some(8), || page.toggle(&mut kit, kind, id.to_string(), key)));
            with_named(true, None, || with_press(Some(7), || page.toggle(&mut kit, kind, id.to_string(), key)));
            with_named(true, Some(7), || page.toggle(&mut kit, kind, id.to_string(), key));
        }
        assert_eq!(before, all(&mut page), "a permission was changed by a press that was not the person's own");
    }

    #[test]
    fn a_switch_turned_here_is_not_told_of_again() {
        use crate::common::scratch_home;
        if scratch_home::inside().is_none() {
            return scratch_home::rerun(module_path!(), "a_switch_turned_here_is_not_told_of_again");
        }
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        let mut page = Permissions::made_up();
        for (kind, id, key, told) in [
            (Kind::Deb, "example-notes", "camera", &["camera"][..]), (Kind::Appimage, "example-image", "files", &["files"]),
            (Kind::Flathub, "org.example.Notes", "network", &["network"]), (Kind::Flathub, "org.example.Call", "sound", &["sound", "may-record"]),
            (Kind::Flathub, "org.example.All", access::FLATHUB_ALL, &["network", "home", "devices", "sound", "bluetooth", "may-record"]),
        ] {
            let at = page.first_opening(kind, id).unwrap().1.join("told");
            page.settled(&mut kit, kind, id, key, true, Some("not saved".into()));
            assert!(!at.exists(), "{id}: told of a switch that was not turned");
            page.settled(&mut kit, kind, id, key, true, None);
            assert_eq!(std::fs::read_to_string(&at).unwrap_or_default().lines().collect::<Vec<_>>(), told, "{id}");
        }
        assert!(page.first_opening(Kind::Plugin, "org.example.Pair").is_none() && page.first_opening(Kind::Program, "gimp").is_none());
    }

    fn made_up_asker() -> Permissions {
        Permissions { asker: Some(two_found), namer: Some(two_named), thunder: Some((Listing { domains: Vec::new(), devices: Vec::new() }, None)),
                      ..Permissions::default() }
    }

    fn icons(p: &Permissions, kit: &Kit) -> Vec<(String, bool)> {
        let titles: Vec<String> = access::FLATPAK.iter().map(|k| access::title(k.words).to_string()).collect();
        p.view(kit).buttons().into_iter().filter(|(tip, _)| titles.contains(tip)).collect()
    }

    fn ahead(p: &mut Permissions, kit: &mut Kit) {
        p.preload(kit);
        (p.debs, p.plugins) = (Vec::new(), Vec::new());
    }

    fn open(p: &mut Permissions, kit: &mut Kit) {
        p.shown(kit);
        (p.debs, p.plugins) = (Vec::new(), Vec::new());
    }

    #[test]
    fn read_ahead_the_page_is_whole_when_first_opened_and_asks_nothing_more() {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        let mut p = made_up_asker();
        ahead(&mut p, &mut kit);
        assert_eq!((p.turn, p.fresh), (1, false), "reading ahead asks once");
        p.heard(1, two_found());
        assert!(p.fresh && p.answered);
        open(&mut p, &mut kit);
        assert_eq!(p.turn, 1, "opening the page asks Flatpak nothing");
        let said = p.view(&kit).said();
        assert!(said.iter().any(|w| w == "org.example.Browser") && said.iter().any(|w| w == "org.example.Notes"), "{said:?}");
        assert!(!said.iter().any(|w| w.starts_with("Checking")), "{said:?}");
        let all = icons(&p, &kit);
        assert_eq!(all.len(), 2 * access::FLATPAK.len());
        assert!(all.iter().all(|(_, can)| *can), "{all:?}");
        p.hidden(&mut kit);
        open(&mut p, &mut kit);
        assert_eq!(p.turn, 1);
    }

    #[test]
    fn a_change_to_an_app_reads_again_and_keeps_what_shows_meanwhile() {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        let mut p = made_up_asker();
        ahead(&mut p, &mut kit);
        p.heard(1, two_found());
        ahead(&mut p, &mut kit);
        assert_eq!((p.turn, p.fresh), (2, false));
        assert_eq!(p.flathub.as_ref().map(Vec::len), Some(2), "the list does not empty while it is read again");
        assert!(icons(&p, &kit).iter().all(|(_, can)| *can), "and its icons stay live");
        let mut three = two_found();
        three.push(("org.example.Paint".into(), vec!["home"]));
        p.heard(1, Vec::new());
        assert_eq!(p.flathub.as_ref().map(Vec::len), Some(2));
        p.heard(2, three);
        assert_eq!((p.flathub.as_ref().map(Vec::len), p.fresh), (Some(3), true));
        ahead(&mut p, &mut kit);
        let asked = p.turn;
        p.turn += 1;
        p.fresh = false;
        p.heard(asked, Vec::new());
        assert_eq!(p.flathub.as_ref().map(Vec::len), Some(3), "an answer older than the change is dropped");
        open(&mut p, &mut kit);
        assert_eq!(p.turn, asked + 2, "and the page asks again when next it reads");
    }

    #[test]
    fn opened_before_the_answer_the_rows_are_in_place_and_nothing_jumps() {
        use crate::toolkit::theme::Theme;
        use crate::toolkit::ui::Ui;
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        let mut p = made_up_asker();
        open(&mut p, &mut kit);
        assert_eq!((p.turn, p.answered), (1, false));
        let said = p.view(&kit).said();
        assert!(said.iter().any(|w| w == "org.example.Browser") && said.iter().any(|w| w == "org.example.Notes"), "{said:?}");
        assert!(said.iter().any(|w| w.starts_with("Checking what ") && w.ends_with(" may use…")), "{said:?}");
        let waiting = icons(&p, &kit);
        assert_eq!(waiting.len(), 2 * access::FLATPAK.len());
        assert!(waiting.iter().all(|(_, can)| !*can), "what is not known yet cannot be pressed: {waiting:?}");
        let rows = |p: &Permissions, kit: &Kit| -> Vec<(String, crate::toolkit::widget::Rect)> {
            let mut ui = Ui::new(p.view(kit), Theme::new(false, crate::common::style::DEFAULT_ACCENT));
            ui.places_at((1040, 2000)).into_iter().filter(|(id, _)| id.starts_with("row:permissions:flathub:")).collect()
        };
        let before = rows(&p, &kit);
        let names: std::collections::BTreeSet<&str> = before.iter().map(|(id, _)| id.split('/').next().unwrap_or_default()).collect();
        assert_eq!(names.len(), 2, "{before:?}");
        assert!(before.len() >= 2 * (2 + access::FLATPAK.len()), "{before:?}");
        p.heard(1, two_found());
        assert_eq!(rows(&p, &kit), before, "the answer moved a row, or something in one");
        assert!(icons(&p, &kit).iter().all(|(_, can)| *can));
        assert!(!p.view(&kit).said().iter().any(|w| w.starts_with("Checking")));
    }

    #[test]
    fn flatpak_s_apps_are_named_from_its_folders_with_nothing_run() {
        let dir = std::env::temp_dir().join(format!("trindle-permissions-named-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (own, all) = (dir.join("own"), dir.join("all"));
        for (place, app) in [(&own, "org.example.Notes"), (&own, "org.example.Browser"), (&all, "org.example.Browser"), (&all, "org.example.Paint")] {
            std::fs::create_dir_all(place.join("app").join(app)).unwrap();
        }
        std::fs::create_dir_all(own.join("app/.hidden.thing")).unwrap();
        std::fs::write(own.join("app/org.example.File"), "not a folder").unwrap();
        let named = access::flatpak_apps_named(&[own, all, dir.join("missing")]);
        assert_eq!(named, ["org.example.Browser", "org.example.Notes", "org.example.Paint"], "each once, in order");
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn two_boxes(tag: &str) -> PathBuf {
        let top = std::env::temp_dir().join(format!("trindle-permissions-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&top);
        loose::prepare(&top.join("appimage-krita"), loose::APPIMAGE_STARTS).unwrap();
        loose::prepare(&top.join("program-gimp"), loose::PROGRAM_STARTS).unwrap();
        std::fs::write(top.join("appimage-krita/name"), "Krita\n").unwrap();
        top
    }

    fn loose_page(top: &Path) -> Permissions {
        let mut p = Permissions { loose_top: Some(top.to_path_buf()), ..Permissions::default() };
        p.read_own();
        (p.debs, p.plugins) = (Vec::new(), Vec::new());
        p
    }

    #[test]
    fn the_page_lists_appimage_and_folders_boxes_with_every_switch() {
        let top = two_boxes("list");
        let p = loose_page(&top);
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let kit = Kit::new(events.clone(), asks, None, None);
        let mut p = p;
        let tab = |p: &mut Permissions, kind: usize| {
            p.tab = Some(kind);
            let view = p.view(&kit);
            (view.said(), view.buttons())
        };
        let (said, buttons) = tab(&mut p, 3);
        assert!(said.iter().any(|w| w == "Krita") && said.iter().any(|w| w == "AppImages"), "{said:?}");
        let switches = |buttons: &[(String, bool)], key: &str| buttons.iter().filter(|(t, can)| *t == access::title(key) && *can).count();
        for (key, _) in known_of(false) {
            assert_eq!(switches(&buttons, key), 1, "{key}: one switch per AppImage");
        }
        assert_eq!((switches(&buttons, "computer"), switches(&buttons, access::SANDBOX_OFF)), (0, 1), "the one that turns its sandbox off, not a terminal's");
        let (said, buttons) = tab(&mut p, 4);
        assert!(said.iter().any(|w| w == "gimp") && said.iter().any(|w| w == "Started from Folders"), "{said:?}");
        for key in boxed::ALLOWED.iter().filter(|k| **k != "computer") {
            assert_eq!(switches(&buttons, key), 1, "{key}: one switch per program");
        }
        assert_eq!(switches(&buttons, access::SANDBOX_OFF), 0);
        let about = t!("settings-common-about-card", name = access::title("files"));
        for kind in [3, 4] {
            let (_, buttons) = tab(&mut p, kind);
            assert_eq!(buttons.iter().filter(|(t, can)| *t == about && *can).count(), 1, "tab {kind}: one Files i");
        }
        assert!(t!("settings-permissions-files-off-about").starts_with("With this off"));
        assert_eq!(p.appimages[0].on, ["network", "sound", "files", "x11"]);
        assert_eq!(p.programs[0].on, ["network", "sound", "files"]);
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_plugin_without_control_says_why_on_its_row() {
        let Some(home) = crate::common::scratch_home::inside() else {
            return crate::common::scratch_home::rerun(module_path!(), "a_plugin_without_control_says_why_on_its_row");
        };
        const ID: &str = "org.example.Share";
        let app = plugins::folder(ID).join("app");
        std::fs::create_dir_all(app.join("bin")).unwrap();
        std::fs::write(app.join("plugin.ini"), format!("[Plugin]\nInterface=1\nId={ID}\nName=Share\nVersion=1.0\nPermissions=control\n\n\
                                                        [Ring]\nIcon=icon.svg\nLabel=Share\nRun=bin/go\n")).unwrap();
        std::fs::write(app.join("icon.svg"), "<svg/>").unwrap();
        crate::common::test_tmp::write_program(app.join("bin/go"), "#!/bin/sh\n");
        boxed::allow_at(&plugins::folder(ID), plugins::PERMISSIONS, "control", true).unwrap();
        let record = home.join("record");
        std::fs::write(&record, format!("control {ID}\n")).unwrap();
        std::fs::set_permissions(&record, std::os::unix::fs::PermissionsExt::from_mode(trindle_shared::hands_record::RECORD_MODE)).unwrap();
        crate::common::own_helpers::kept_at(&record, || {
            let mut p = Permissions::default();
            p.read_own();
            assert!(p.plugins[0].sub.starts_with("Share cannot control the computer until the plugin list is fetched. Check for updates in Apps. Version 1.0"), "{}", p.plugins[0].sub);
            assert_eq!(p.plugins[0].on, ["control"], "its switch still shows what was allowed");
            let before = Permissions::stand_now(p.loose_folder());
            std::fs::write(plugins::catalogue::kept_file(), "").unwrap();
            assert!(Permissions::stand_now(p.loose_folder()) != before, "the list came and the row was not read again");
        });
    }

    #[test]
    fn a_switch_turned_elsewhere_stands_here_as_it_is_kept() {
        if crate::common::scratch_home::inside().is_none() {
            return crate::common::scratch_home::rerun(module_path!(), "a_switch_turned_elsewhere_stands_here_as_it_is_kept");
        }
        let top = two_boxes("elsewhere");
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        let mut p = loose_page(&top);
        (p.fresh, p.asker, p.namer) = (true, Some(two_found as fn() -> Found), Some(two_named as fn() -> Vec<String>));
        let seen = |p: &mut Permissions, kit: &mut Kit, looks: u32| crate::common::test_clock::until(looks, || p.second(kit));
        assert!(seen(&mut p, &mut kit, crate::common::test_clock::TURNS), "the first look");
        assert!(!seen(&mut p, &mut kit, 200), "it is read again with nothing new");
        p.toggle(&mut kit, Kind::Appimage, "krita".into(), "files");
        assert!(!p.appimages[0].on.iter().any(|k| k == "files"));
        loose::allow_in(&top, "appimage", "krita", "files", true).unwrap();
        loose::allow_in(&top, "appimage", "krita", "network", false).unwrap();
        assert!(seen(&mut p, &mut kit, crate::common::test_clock::TURNS));
        let mut on = p.appimages[0].on.clone();
        on.sort();
        assert_eq!(on, ["files", "sound", "x11"]);
        assert!(!seen(&mut p, &mut kit, 200), "it is read again with nothing new");
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_row_says_that_its_sandbox_is_off() {
        let top = two_boxes("off");
        let mut p = loose_page(&top);
        let events = Loop::new();
        let kit = Kit::new(events.clone(), events.post(|_: Do| {}), None, None);
        p.tab = Some(3);
        let said = |p: &Permissions| p.view(&kit).said().iter().any(|w| w == t!("access-note-sandbox-off"));
        assert!(!said(&p));
        p.set(Kind::Appimage, "krita", access::SANDBOX_OFF, true);
        assert!(said(&p));
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn an_answer_for_another_file_goes_from_its_switch() {
        let top = two_boxes("tied");
        let mut p = loose_page(&top);
        let events = Loop::new();
        let mut kit = Kit::new(events.clone(), events.post(|_: Do| {}), None, None);
        let is_on = |p: &Permissions, key: &str| p.appimages[0].on.iter().any(|k| k == key);
        for key in [access::SANDBOX_OFF, boxed::mic::MICROPHONE] {
            p.set(Kind::Appimage, "krita", key, true);
        }
        p.look_at_files(&mut kit);
        assert_eq!(p.looking.len(), 2);
        assert!(is_on(&p, access::SANDBOX_OFF), "nothing moves before the file was read");
        let all = p.looking.clone();
        p.looking.retain(|(_, _, key)| *key == access::SANDBOX_OFF);
        p.looked(all);
        assert!(!is_on(&p, access::SANDBOX_OFF) && is_on(&p, boxed::mic::MICROPHONE));
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn a_grant_changes_the_boxs_next_start_and_a_made_up_press_is_refused() {
        use crate::toolkit::window::{with_named, with_press};
        let top = two_boxes("grant");
        boxed::allow_at(&top.join("appimage-krita"), boxed::ALLOWED, "files", false).unwrap();
        boxed::allow_at(&top.join("program-gimp"), boxed::ALLOWED, "files", false).unwrap();
        let mut p = loose_page(&top);
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let mut kit = Kit::new(events.clone(), asks, None, None);
        let args = |at: &Path| {
            let allowed = boxed::allowed_at(at, boxed::ALLOWED);
            boxed::walls::walls(at, &allowed, &boxed::walls::Gates::default(), &["x".to_string()]).join(" ")
        };
        let (image, program) = (top.join("appimage-krita"), top.join("program-gimp"));
        assert!(args(&image).contains("--share-net") && !args(&image).contains("--bind-try"));
        with_named(true, Some(7), || with_press(Some(8), || p.toggle(&mut kit, Kind::Appimage, "krita".into(), "files")));
        with_named(true, None, || with_press(Some(7), || p.toggle(&mut kit, Kind::Program, "gimp".into(), "network")));
        assert_eq!(boxed::allowed_at(&image, boxed::ALLOWED), ["network", "sound", "x11"]);
        assert_eq!(boxed::allowed_at(&program, boxed::ALLOWED), ["network", "sound"]);
        assert!(!p.appimages[0].on.iter().any(|k| k == "files"));
        with_named(true, Some(7), || with_press(Some(7), || {
            p.toggle(&mut kit, Kind::Appimage, "krita".into(), "files");
            p.toggle(&mut kit, Kind::Program, "gimp".into(), "network");
        }));
        assert!(args(&image).contains("--bind-try") && args(&image).contains("--share-net"), "{}", args(&image));
        assert!(!args(&program).contains("--share-net"), "{}", args(&program));
        assert!(p.appimages[0].on.iter().any(|k| k == "files") && !p.programs[0].on.iter().any(|k| k == "network"));
        let again = loose_page(&top);
        assert_eq!(again.appimages[0].on, p.appimages[0].on);
        for (kind, id) in [("appimage", "../program-gimp"), ("program", "nobody"), ("other", "gimp"), ("appimage", "")] {
            assert!(loose::allow_in(&top, kind, id, "files", true).is_err(), "{kind} {id}");
        }
        assert!(loose::allow_in(&top, "program", "gimp", "wheel", true).is_err(), "a grant that does not exist");
        let _ = std::fs::remove_dir_all(&top);
    }

    #[test]
    fn the_thunderbolt_card_says_what_the_ports_do() {
        let events = Loop::new();
        let asks = events.post(|_: Do| {});
        let kit = Kit::new(events.clone(), asks, None, None);
        let mut p = Permissions::default();
        let _ = p.thunder_card(&kit);
        let dock = ("aaaa-1".to_string(), "Dock Makers".to_string(), "Big Dock".to_string());
        for level in [None, Some(Level::None), Some(Level::DpOnly), Some(Level::UsbOnly), Some(Level::User), Some(Level::Secure)] {
            let domains: Vec<Domain> = level.into_iter().map(|level| Domain { number: "0".into(), level, iommu: true }).collect();
            p.thunder = Some((Listing { domains, devices: vec![dock.clone()] }, None));
            let _ = p.thunder_card(&kit);
        }
        let user = vec![Domain { number: "0".into(), level: Level::User, iommu: false }];
        p.thunder = Some((Listing { domains: user, devices: Vec::new() }, Some("not running".into())));
        let _ = p.thunder_card(&kit);
        for l in [Level::None, Level::DpOnly, Level::UsbOnly, Level::NoPcie] {
            assert!(lets_in(l).to_lowercase().contains("nothing to ask"), "{l:?}");
            assert!(!lets_in(l).contains('\u{2014}'));
        }
    }
}
