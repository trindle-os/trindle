//! Opening an installed program.

use std::cell::RefCell;
use std::fs::File;
use std::os::fd::OwnedFd;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Instant;

use crate::common::{apps::{generic_icon_for, Entry}, keyfile::KeyFile, x11_rooms};
use crate::icons::appimages;
use crate::store::first_opening;
use crate::store::sandbox_ask::{ask, one_line, About};
use crate::toolkit::t;
use super::open::Still;
use super::unboxed::{self, Ended, Kind, Source};

enum Held {
    Package(PathBuf),
    Image(File, String),
    Flathub,
}

pub struct Opening {
    held: Held,
    id: String,
}

impl Opening {
    pub fn package(at: &Path, name: &str) -> Opening {
        Opening { held: Held::Package(at.to_path_buf()), id: name.to_string() }
    }

    pub fn image(image: &OwnedFd, id: &str, file: &str) -> std::io::Result<Opening> {
        Ok(Opening { held: Held::Image(image.try_clone()?.into(), file.to_string()), id: id.to_string() })
    }

    pub fn flathub(app: &str) -> Opening {
        Opening { held: Held::Flathub, id: app.to_string() }
    }

    fn kind(&self) -> Option<Kind> {
        match self.held {
            Held::Package(_) => Some(Kind::Deb),
            Held::Image(..) => Some(Kind::AppImage),
            Held::Flathub => None,
        }
    }

    fn tie(&self) -> Option<String> {
        match &self.held {
            Held::Package(at) => unboxed::package_tie(at),
            Held::Image(image, _) => unboxed::image_tie(image),
            Held::Flathub => None,
        }
    }

    fn older_windows_off(&self) -> bool {
        let (at, wants) = match &self.held {
            Held::Package(at) => (at.clone(), super::lines_at(&at.join("wants")).iter().any(|w| w == "x11")),
            Held::Image(..) => (crate::store::loose::root().join(format!("appimage-{}", self.id)), true),
            Held::Flathub => return false,
        };
        wants && !super::allowed_of(&at).iter().any(|w| w == "x11")
    }

    fn off(&self, data: &Path) -> bool {
        match self.kind() {
            Some(kind) => unboxed::off_in(data, kind, &self.id, || self.tie()),
            None => super::flathub::on(&self.id),
        }
    }

    fn let_out(&self, data: &Path) -> Option<Option<Still>> {
        let Held::Image(image, _) = &self.held else { return self.off(data).then_some(None) };
        if !unboxed::answered_in(data, Kind::AppImage, &self.id) {
            return None;
        }
        let still = Still::of(image, data, &self.id).inspect_err(|e| eprintln!("trindle-boxed: {}: it opens in its sandbox, as it could not be copied: {e}", self.id)).ok()?;
        unboxed::off_in(data, Kind::AppImage, &self.id, || unboxed::image_tie(&File::open(&still.file).ok()?)).then_some(Some(still))
    }

    fn yes(&self, data: &Path) -> std::io::Result<Option<Still>> {
        let Held::Image(image, _) = &self.held else { return self.turn(data, true).map(|()| None) };
        let still = Still::of(image, data, &self.id)?;
        let tie = unboxed::image_tie(&File::open(&still.file)?).ok_or(std::io::ErrorKind::InvalidData)?;
        unboxed::keep_in(data, Kind::AppImage, &self.id, &tie, true)?;
        Ok(Some(still))
    }

    fn turn(&self, data: &Path, off: bool) -> std::io::Result<()> {
        let Some(kind) = self.kind() else { return super::flathub::turn(&self.id, off) };
        let tie = if off { self.tie().ok_or(std::io::ErrorKind::NotFound)? } else { String::new() };
        unboxed::keep_in(data, kind, &self.id, &tie, off)
    }

    fn about(&self) -> About {
        match &self.held {
            Held::Package(at) => {
                let face = super::added::face(&self.id);
                let (package, version) = (&self.id, super::version(&self.id).unwrap_or_default());
                let what = match unboxed::source_of(at) {
                    Source::Debian => t!("store-sandbox-from-debian", package = package, version = version),
                    Source::GitHub(repo) => t!("store-sandbox-from-github", package = package, version = version, repo = repo),
                    Source::File => t!("store-sandbox-from-file", package = package, version = version),
                };
                let icons = face.icon.into_iter().chain([generic_icon_for(&self.id, &face.name)]).collect();
                About { name: face.name, what: what.to_string(), icons, flathub: false }
            }
            Held::Image(_, file) => {
                let name = crate::common::apps::appimage_stem(file).to_string();
                About { icons: image_icons(&self.id, &name), name, what: t!("store-sandbox-from-image", file = file).to_string(), flathub: false }
            }
            Held::Flathub => {
                let name = crate::common::apps::entries().into_iter().find(|e| e.id.trim_end_matches(".desktop") == self.id).map_or_else(|| self.id.clone(), |e| e.name);
                About { icons: vec![self.id.clone(), generic_icon_for(&self.id, &name)], name, what: t!("store-sandbox-from-flathub", app = &self.id).to_string(), flathub: true }
            }
        }
    }

    pub fn run(self, app_id: &str, boxed: impl FnOnce() -> i32, open: impl Fn(Option<&Path>) -> i32) -> i32 {
        self.run_in(&super::data_home(), app_id, boxed, open)
    }

    fn run_in(self, data: &Path, app_id: &str, boxed: impl FnOnce() -> i32, open: impl Fn(Option<&Path>) -> i32) -> i32 {
        let as_own = |still: Option<Still>| open(still.as_ref().map(|s| s.file.as_path()));
        if let Some(still) = self.let_out(data) {
            return as_own(still);
        }
        let kind = match self.kind() {
            Some(Kind::Deb) => first_opening::Kind::Deb,
            Some(Kind::AppImage) => first_opening::Kind::AppImage,
            None => first_opening::Kind::Flathub,
        };
        let running = first_opening::runs(kind, &self.id);
        let token = std::env::var("XDG_ACTIVATION_TOKEN").unwrap_or_default();
        let (watch, began) = (x11_rooms::watch(app_id, &token), Instant::now());
        if let Some(watch) = watch.as_ref().filter(|w| w.by_person) {
            let id = self.id.clone();
            watch.when_shown(move || first_opening::show(kind, &id));
        }
        let code = boxed();
        drop(running);
        let Some(watch) = watch else { return code };
        let ended = Ended { code, shown: watch.shown(), ran: began.elapsed() };
        if unboxed::part_missing(ended) {
            let title = t!("store-boxed-did-not-open", app = one_line(&self.about().name));
            let body = t!("store-boxed-part-missing");
            if watch.by_person {
                super::x11::tell(&title, body);
            } else {
                super::x11::tell_once_a_login(app_id, &title, body);
            }
            return SAID;
        }
        if !unboxed::did_not_open(ended) {
            return code;
        }
        let about = self.about();
        if self.older_windows_off() {
            super::x11::tell_once_a_login(&format!("{app_id}.x11"), &t!("store-boxed-older-off", app = one_line(&about.name)), t!("store-boxed-older-off-where"));
        }
        if !watch.by_person {
            super::x11::tell_once_a_login(app_id, &t!("store-sandbox-did-not-open", app = one_line(&about.name)),
                                          if about.flathub { t!("store-sandbox-flathub-where") } else { t!("store-sandbox-where") });
            return SAID;
        }
        let data = data.to_path_buf();
        let out = Rc::new(RefCell::new(None));
        let still = out.clone();
        let keep = move || {
            self.yes(&data).map(|copy| *still.borrow_mut() = copy).map_err(|e| {
                eprintln!("trindle-boxed: {}: the answer about its sandbox could not be kept: {e}", self.id);
                t!("store-sandbox-not-saved").to_string()
            })
        };
        match ask(about, keep) {
            Some(true) => as_own(out.take()),
            Some(false) => SAID,
            None => code,
        }
    }
}

fn there(kind: Kind, id: &str) -> Option<Opening> {
    if kind == Kind::Deb {
        return Some(Opening::package(&super::folder(id), id));
    }
    let from = std::fs::read_to_string(crate::store::loose::root().join(format!("appimage-{id}/from"))).ok()?;
    let file = std::fs::canonicalize(from.trim_end_matches('\n')).ok()?;
    let held = super::opened::held(&file, std::fs::Metadata::is_file)?;
    Opening::image(&held, id, &file.file_name()?.to_string_lossy()).ok()
}

fn image_icons(id: &str, name: &str) -> Vec<String> {
    let own = || {
        let from = std::fs::read_to_string(crate::store::loose::root().join(format!("appimage-{id}/from"))).ok()?;
        let from = Path::new(from.trim_end_matches('\n'));
        let launcher = appimages::launcher_for(from);
        let file = KeyFile::load(&launcher).ok()?;
        let of = file.string("Desktop Entry", appimages::MARK.trim_end_matches('='))?;
        let of = of.rsplitn(3, '|').nth(2)?;
        if std::fs::canonicalize(of).ok()? != from {
            return None;
        }
        let known = launcher.file_name()?.to_string_lossy().into_owned();
        Some(Entry { id: known, name: name.to_string(), icon: file.string("Desktop Entry", "Icon"), ..Entry::default() }.icons())
    };
    own().unwrap_or_else(|| vec![generic_icon_for(id, name)])
}

pub fn face_of(kind: first_opening::Kind, id: &str) -> (String, Vec<String>) {
    let found = match kind {
        first_opening::Kind::Deb => there(Kind::Deb, id),
        first_opening::Kind::AppImage => there(Kind::AppImage, id),
        first_opening::Kind::Flathub => Some(Opening::flathub(id)),
    };
    found.map_or_else(|| (id.to_string(), vec![generic_icon_for(id, id)]), |o| { let a = o.about(); (a.name, a.icons) })
}

pub fn face_at(at: &Path, app_id: &str) -> (String, Vec<String>) {
    if at.parent() != Some(crate::store::loose::root().as_path()) {
        return face_of(first_opening::Kind::Deb, app_id);
    }
    let name = crate::store::loose::name_of(at).unwrap_or_else(|| app_id.to_string());
    let icons = app_id.strip_prefix("appimage-").map_or_else(|| vec![generic_icon_for(app_id, &name)], |id| image_icons(id, &name));
    (name, icons)
}

pub fn answered(kind: Kind, id: &str) -> bool {
    unboxed::answered_in(&super::data_home(), kind, id)
}

pub fn off_now(kind: Kind, id: &str) -> bool {
    unboxed::off_in(&super::data_home(), kind, id, || there(kind, id)?.tie())
}

pub fn turn(kind: Kind, id: &str, off: bool) -> std::io::Result<()> {
    let data = super::data_home();
    if !off {
        return unboxed::keep_in(&data, kind, id, "", false);
    }
    there(kind, id).ok_or(std::io::ErrorKind::NotFound)?.turn(&data, true)
}

const SAID: i32 = 1;

#[cfg(test)]
#[path = "opening_tests.rs"]
mod tests;
