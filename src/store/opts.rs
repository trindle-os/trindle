//! The command line's choices, and what each does to the open Store.

use std::path::PathBuf;

use crate::toolkit::t;
use crate::toolkit::widget::Tone;

use super::{dropped, pages, Store};

pub(super) const MOST_INSTALLS: usize = 8;

#[derive(Default)]
pub(super) struct Opts {
    pub(super) search: Option<String>,
    pub(super) backup: Option<String>,
    pub(super) restore: Option<String>,
    pub(super) app: Option<String>,
    pub(super) page: Option<String>,
    pub(super) plugin: Option<String>,
    pub(super) updates: Option<String>,
    pub(super) renew_steam: bool,
    pub(super) deb: Option<PathBuf>,
    pub(super) appimage: Option<PathBuf>,
    pub(super) flatpakref: Option<PathBuf>,
}

impl Opts {
    pub(super) fn read(args: &[String]) -> Opts {
        let mut o = Opts::default();
        let mut it = args.iter().skip(1);
        while let Some(a) = it.next() {
            let Some(a) = a.strip_prefix("--") else { continue };
            let (key, inline) = match a.split_once('=') {
                Some((k, v)) => (k, Some(v.to_string())),
                None => (a, None),
            };
            if key == "updates" && inline.is_none() {
                o.updates = Some(String::new());
                continue;
            }
            if key == "renew-steam" {
                o.renew_steam = true;
                continue;
            }
            let Some(v) = inline.or_else(|| it.next().cloned()) else { continue };
            match key {
                "search" => o.search = Some(v),
                "backup" => o.backup = Some(v),
                "restore" => o.restore = Some(v),
                "app" => o.app = Some(v),
                "page" => o.page = Some(v),
                "plugin" => o.plugin = Some(v),
                "updates" => o.updates = Some(v),
                "deb" => o.deb = Some(PathBuf::from(v)),
                "appimage" => o.appimage = Some(PathBuf::from(v)),
                "flatpakref" => o.flatpakref = Some(PathBuf::from(v)),
                _ => {}
            }
        }
        o
    }
}

impl Store {
    fn show_plugin(&mut self, id: String) {
        if !crate::plugins::good_id(&id) {
            self.top = Some((t!("store-plugins-not-found").to_string(), Tone::Problem));
            return;
        }
        self.select_nav("plugins");
        self.spot.plugin = Some(id);
    }

    fn installs_waiting(&self) -> usize {
        self.debs.len() + self.flatpaks.len() + pages::appimage_warning::waiting(self)
    }

    pub(super) fn installs_full(&mut self) -> bool {
        let full = self.installs_waiting() >= MOST_INSTALLS;
        if full {
            self.top = Some((t!("store-too-many-installs", most = &MOST_INSTALLS.to_string()).to_string(), Tone::Problem));
        }
        full
    }

    pub(super) fn apply(&mut self, mut o: Opts) {
        if (o.deb.is_some() || o.appimage.is_some() || o.flatpakref.is_some()) && self.installs_full() {
            (o.deb, o.appimage, o.flatpakref) = (None, None, None);
        }
        if let Some(file) = o.deb {
            pages::add_file::open_deb(self, file, crate::store::boxed::unboxed::Source::File);
            return;
        }
        for file in [o.appimage, o.flatpakref].into_iter().flatten() {
            dropped::given_by_command(self, file);
        }
        if let Some(id) = o.app {
            self.opening.app = Some(id);
            self.show_pending_app();
        }
        if let Some(page) = o.page {
            self.select_nav(&page);
        }
        if let Some(id) = o.plugin {
            self.show_plugin(id);
        }
        if let Some(part) = o.updates {
            self.select_nav("updates");
            self.spot.asked = Some(part).filter(|p| !p.is_empty());
        }
        if let Some(words) = o.search.filter(|w| !w.is_empty()) {
            self.search_for(&words);
        }
    }
}

const FILE_WORDS: [&str; 3] = ["deb", "appimage", "flatpakref"];

pub(super) fn whole_paths(args: &[String]) -> Vec<String> {
    let whole = |file: &str| match std::env::current_dir() {
        Ok(here) if !file.is_empty() => here.join(file).display().to_string(),
        _ => file.to_string(),
    };
    let mut out: Vec<String> = Vec::with_capacity(args.len());
    let mut file_next = false;
    for (i, word) in args.iter().enumerate() {
        let named = word.strip_prefix("--").map(|w| w.split_once('=').map_or((w, None), |(k, v)| (k, Some(v))));
        out.push(match named {
            _ if file_next => whole(word),
            Some((key, Some(file))) if i > 0 && FILE_WORDS.contains(&key) => format!("--{key}={}", whole(file)),
            _ => word.clone(),
        });
        file_next = i > 0 && !file_next && named.is_some_and(|(key, file)| file.is_none() && FILE_WORDS.contains(&key));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_to_install_is_handed_on_by_its_whole_path() {
        let here = std::env::current_dir().unwrap();
        let whole = |name: &str| here.join(name).display().to_string();
        let w = |a: &[&str]| a.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(whole_paths(&w(&["trindle-apps", "--deb", "a.deb", "--search", "Cargo.toml"])), w(&["trindle-apps", "--deb", &whole("a.deb"), "--search", "Cargo.toml"]));
        assert_eq!(whole_paths(&w(&["trindle-apps", "--appimage=b.AppImage", "--flatpakref", "/home/john/c.flatpakref"])),
                   w(&["trindle-apps", &format!("--appimage={}", whole("b.AppImage")), "--flatpakref", "/home/john/c.flatpakref"]));
        assert_eq!(whole_paths(&w(&["trindle-apps", "--deb"])), w(&["trindle-apps", "--deb"]));
    }

    #[test]
    fn no_more_files_wait_to_be_installed_than_the_most_and_the_rest_are_said() {
        let dir = crate::common::files::private_temp("most-installs").unwrap();
        let events = crate::toolkit::event::Loop::new();
        let mut s = Store::new(&events, events.post(|_: super::super::Do| {}), None);
        let ask = |s: &mut Store, how: &str, file: &std::path::Path| s.apply(Opts::read(&["trindle-apps".into(), format!("--{how}={}", file.display())]));
        crate::common::flatpak_on::with(false, || {
            for n in 0..MOST_INSTALLS - 2 {
                let file = dir.join(format!("{n}.flatpakref"));
                std::fs::write(&file, format!("[Flatpak Ref]\nName=org.example.App{n}\nUrl=https://x.example.com/\n")).unwrap();
                ask(&mut s, "flatpakref", &file);
            }
            for n in 0..2 {
                let file = dir.join(format!("{n}.appimage"));
                std::fs::copy("/bin/true", &file).unwrap();
                ask(&mut s, "appimage", &file);
            }
            assert_eq!(s.installs_waiting(), MOST_INSTALLS, "the files asked for so far were not all taken");
            assert!(s.top.is_none(), "{:?}", s.top);
            let more = dir.join("more.flatpakref");
            std::fs::write(&more, "[Flatpak Ref]\nName=org.example.More\nUrl=https://x.example.com/\n").unwrap();
            ask(&mut s, "flatpakref", &more);
            ask(&mut s, "appimage", &dir.join("0.appimage"));
        });
        assert_eq!(s.installs_waiting(), MOST_INSTALLS, "a file past the most was taken");
        assert!(s.top.as_ref().is_some_and(|(w, _)| w.contains(&MOST_INSTALLS.to_string())), "{:?}", s.top);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
