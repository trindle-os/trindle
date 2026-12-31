//! Which kinds of app Discover, a kind and results list (all, or Flatpaks, AppImages or Debian's alone), and whether the AppImage warning is still wanted.

use std::path::Path;

use crate::common::files::{read_env, update_env};
use crate::toolkit::t;

const SHOW: &str = "apps_show";
const WARNING_OFF: &str = "appimage_warning_off";
const SEARCH_IN: &str = "apps_search_in";

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Show {
    #[default]
    All,
    Flatpaks,
    AppImages,
    Debian,
}

impl Show {
    pub const ALL: [Show; 4] = [Show::All, Show::Flatpaks, Show::AppImages, Show::Debian];

    pub fn offered(flatpak: bool) -> Vec<Show> {
        Show::ALL.into_iter().filter(|s| flatpak || *s != Show::Flatpaks).collect()
    }

    fn word(self) -> &'static str {
        match self {
            Show::All => "all",
            Show::Flatpaks => "flatpaks",
            Show::AppImages => "appimages",
            Show::Debian => "debian",
        }
    }

    fn read(word: &str) -> Show {
        Show::ALL.into_iter().find(|s| s.word() == word.trim()).unwrap_or_default()
    }

    pub fn flatpaks(self) -> bool {
        matches!(self, Show::All | Show::Flatpaks)
    }

    pub fn appimages(self) -> bool {
        matches!(self, Show::All | Show::AppImages)
    }

    pub fn debian(self) -> bool {
        matches!(self, Show::All | Show::Debian)
    }

    pub fn name(self) -> &'static str {
        match self {
            Show::All => t!("store-show-all"),
            Show::Flatpaks => t!("store-show-flatpaks"),
            Show::AppImages => t!("store-show-appimages"),
            Show::Debian => t!("store-show-debian"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SearchIn {
    Flatpak,
    AppImage,
    GitHub,
    Debian,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kinds {
    pub flatpaks: bool,
    pub appimages: bool,
    pub debian: bool,
}

impl SearchIn {
    const ALL: [SearchIn; 4] = [SearchIn::Flatpak, SearchIn::AppImage, SearchIn::GitHub, SearchIn::Debian];

    pub fn word(self) -> &'static str {
        match self {
            SearchIn::Flatpak => "flatpak",
            SearchIn::AppImage => "appimage",
            SearchIn::GitHub => "github",
            SearchIn::Debian => "debian",
        }
    }

    pub fn offered(flatpak: bool) -> Vec<SearchIn> {
        SearchIn::ALL.into_iter().filter(|p| flatpak || *p != SearchIn::Flatpak).collect()
    }

    pub fn first(flatpak: bool) -> SearchIn {
        if flatpak { SearchIn::Flatpak } else { SearchIn::Debian }
    }

    pub fn read(words: &str, flatpak: bool) -> Vec<SearchIn> {
        let kept: Vec<SearchIn> = SearchIn::offered(flatpak).into_iter().filter(|p| words.split(',').any(|w| w.trim() == p.word())).collect();
        if kept.is_empty() { vec![SearchIn::first(flatpak)] } else { kept }
    }

    pub fn name(self) -> &'static str {
        match self {
            SearchIn::Flatpak => t!("store-in-flatpak"),
            SearchIn::AppImage => t!("store-in-appimage"),
            SearchIn::GitHub => t!("store-in-github"),
            SearchIn::Debian => t!("store-in-debian"),
        }
    }

    pub fn kinds(chosen: &[SearchIn]) -> Kinds {
        let has = |p| chosen.contains(&p);
        Kinds { flatpaks: has(SearchIn::Flatpak), appimages: has(SearchIn::AppImage), debian: has(SearchIn::Debian) }
    }
}

impl Kinds {
    pub fn only_appimages(self) -> bool {
        self.appimages && !self.flatpaks && !self.debian
    }

    pub fn only_debian(self) -> bool {
        self.debian && !self.flatpaks && !self.appimages
    }
}

impl Show {
    pub fn kinds(self) -> Kinds {
        Kinds { flatpaks: self.flatpaks(), appimages: self.appimages(), debian: self.debian() }
    }
}

pub fn search_in_of(conf: &Path, flatpak: bool) -> Vec<SearchIn> {
    SearchIn::read(read_env(conf).get(SEARCH_IN).map_or("", String::as_str), flatpak)
}

pub fn set_search_in_of(conf: &Path, places: &[SearchIn]) -> std::io::Result<()> {
    let words: Vec<&str> = places.iter().map(|p| p.word()).collect();
    update_env(conf, &[(SEARCH_IN, Some(&words.join(",")))])
}

pub fn show_in(conf: &Path) -> Show {
    Show::read(read_env(conf).get(SHOW).map_or("", String::as_str))
}

pub fn set_show_in(conf: &Path, show: Show) -> std::io::Result<()> {
    update_env(conf, &[(SHOW, Some(show.word()))])
}

pub fn warning_off_in(conf: &Path) -> bool {
    read_env(conf).get(WARNING_OFF).is_some_and(|v| v.trim() == "yes")
}

pub fn set_warning_off_in(conf: &Path) -> std::io::Result<()> {
    update_env(conf, &[(WARNING_OFF, Some("yes"))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("trindle-formats-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir.join("trindle.conf")
    }

    #[test]
    fn the_choice_is_kept_and_starts_on_all() {
        let conf = scratch("choice");
        assert_eq!(show_in(&conf), Show::All);
        for show in Show::ALL {
            set_show_in(&conf, show).unwrap();
            assert_eq!(show_in(&conf), show);
        }
        update_env(&conf, &[("clock_format", Some("%H:%M"))]).unwrap();
        assert_eq!(show_in(&conf), Show::Debian, "another setting leaves it be");
        for word in ["everything", "both"] {
            update_env(&conf, &[(SHOW, Some(word))]).unwrap();
            assert_eq!(show_in(&conf), Show::All, "{word}");
        }
    }

    #[test]
    fn the_search_places_are_kept_and_flatpak_is_offered_only_when_on() {
        use SearchIn::*;
        assert_eq!(SearchIn::offered(true), [Flatpak, AppImage, GitHub, Debian]);
        assert_eq!(SearchIn::offered(false), [AppImage, GitHub, Debian]);
        let conf = scratch("search-in");
        assert_eq!(search_in_of(&conf, false), [Debian], "Debian until a choice is kept, with no Flatpak");
        assert_eq!(search_in_of(&conf, true), [Flatpak], "Flatpak first when it is on");
        for places in [vec![GitHub], vec![Flatpak, Debian], vec![AppImage, GitHub, Debian], SearchIn::ALL.to_vec()] {
            set_search_in_of(&conf, &places).unwrap();
            assert_eq!(search_in_of(&conf, true), places);
        }
        update_env(&conf, &[(SEARCH_IN, Some("debian, flatpak"))]).unwrap();
        assert_eq!(search_in_of(&conf, true), [Flatpak, Debian], "kept in the usual order");
        set_search_in_of(&conf, &[Flatpak, GitHub]).unwrap();
        assert_eq!(search_in_of(&conf, false), [GitHub], "Flatpak switched off: it is dropped from the mix");
        set_search_in_of(&conf, &[Flatpak]).unwrap();
        assert_eq!(search_in_of(&conf, false), [Debian], "Flatpak alone, switched off: the first place");
        update_env(&conf, &[(SEARCH_IN, Some("everywhere"))]).unwrap();
        assert_eq!(search_in_of(&conf, true), [Flatpak]);
        set_search_in_of(&conf, &[AppImage]).unwrap();
        assert_eq!(search_in_of(&conf, true), [AppImage], "an older single word still reads");
    }

    #[test]
    fn each_choice_lists_what_it_names() {
        let each = |s: Show| (s.flatpaks(), s.appimages(), s.debian());
        assert_eq!(each(Show::All), (true, true, true));
        assert_eq!(each(Show::Flatpaks), (true, false, false));
        assert_eq!(each(Show::AppImages), (false, true, false));
        assert_eq!(each(Show::Debian), (false, false, true));
    }

    #[test]
    fn the_warning_is_wanted_until_it_is_ticked_away() {
        let conf = scratch("warning");
        assert!(!warning_off_in(&conf));
        set_warning_off_in(&conf).unwrap();
        assert!(warning_off_in(&conf));
    }
}
