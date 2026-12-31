//! Putting a package in its own folder with the parts it needs, and taking it off again.

use crate::toolkit::t;
use std::collections::{HashSet, VecDeque};
use std::path::{Path, PathBuf};
use crate::store::parts;
use super::added::{ADDED};
use super::unboxed::Source;
use super::launchers::{launchers_of, put_launchers, take_launchers};
use super::needs::{answered, debs_in, find_part, work_out_wants};
use super::{MOST_PARTS, asked, folder, write_lines};

pub struct Installed {
    pub name: String,
    pub missing: Vec<String>,
    pub left: Vec<String>,
    pub ask: bool,
}

pub(super) fn give_wants(at: &Path, wants: &[String], asked: &[String]) -> std::io::Result<bool> {
    let had = super::allowed_of(at);
    for w in wants.iter().filter(|w| w.as_str() != "computer" && !asked.contains(w) && !had.contains(w)) {
        super::allow_of(at, w, true)?;
    }
    let ask = wants.iter().any(|w| w == "computer") && !asked.iter().any(|w| w == "computer");
    if !ask {
        super::mark_asked_at(at)?;
    }
    Ok(ask)
}

fn swap_in(at: &Path, fresh: &Path) -> Result<(), String> {
    let (files, old) = (at.join("files"), at.join("files.old"));
    let _ = std::fs::remove_dir_all(&old);
    let had = std::fs::symlink_metadata(&files).is_ok();
    if had {
        std::fs::rename(&files, &old).map_err(|e| e.to_string())?;
    }
    if let Err(e) = std::fs::rename(fresh, &files) {
        if had {
            let _ = std::fs::rename(&old, &files);
        }
        return Err(e.to_string());
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(())
}

pub fn relink(at: &Path, keys: &[String]) -> Result<(), String> {
    let fresh = at.join("files.new");
    let _ = std::fs::remove_dir_all(&fresh);
    std::fs::create_dir_all(&fresh).map_err(|e| e.to_string())?;
    for key in keys {
        parts::link_tree(&parts::tree(key), &fresh).map_err(|e| format!("{key}: {e}"))?;
    }
    super::chosen::link_in(&fresh).map_err(|e| e.to_string())?;
    swap_in(at, &fresh)?;
    write_lines(&at.join("parts"), keys).map_err(|e| e.to_string())?;
    let carried: Vec<String> = keys.iter().map(|k| {
        let c = parts::control(k);
        format!("{} {} {}", parts::field_of(&c, "Package"), parts::field_of(&c, "Version"), parts::field_of(&c, "Architecture"))
    }).collect();
    write_lines(&at.join("packages"), &carried).map_err(|e| e.to_string())
}

pub fn install(deb: &Path, source: &Source, heard: impl Fn(&str)) -> Result<Installed, String> {
    let done = install_with(deb, None, heard)?;
    if let Err(e) = super::unboxed::keep_source(&folder(&done.name), source) {
        eprintln!("trindle-boxed: {}: where it came from could not be kept: {e}", done.name);
    }
    // The person opened this file themselves, so it is theirs: see `added`.
    let _ = std::fs::write(folder(&done.name).join(ADDED), "");
    Ok(done)
}

pub fn install_with(deb: &Path, local: Option<&Path>, heard: impl Fn(&str)) -> Result<Installed, String> {
    let control = parts::control_of(deb);
    let name = parts::field_of(&control, "Package");
    if !crate::store::deb::valid_name(&name) {
        return Err(t!("store-boxed-not-deb").into());
    }
    if super::is_anothers(&name) {
        return Err(t!("store-fence-bad-name").into());
    }
    let at = folder(&name);
    let was_there = at.join("version").is_file();
    if !was_there {
        super::disown(&at).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(at.join("home")).map_err(|e| e.to_string())?;
    let attempt = Attempt { name: &name, control: &control, pending: at.join("parts.new"), at, was_there };
    heard(&t!("store-boxed-unpacking", name = &name));
    let main = parts::make(deb)?;
    super::unboxed::forget_source(&attempt.at).map_err(|e| e.to_string())?;
    let mut found = vec![main.clone()];
    let _ = write_lines(&attempt.pending, &found);
    if crate::common::driver::cannot_box(&parts::walk(&parts::tree(&main))) {
        return attempt.give_up(t!("store-boxed-driver", name = &name).to_string());
    }
    let missing = attempt.gather_needs(local, &mut found, &heard);
    attempt.finish(&main, &found, missing)
}

struct Attempt<'a> {
    name: &'a str,
    control: &'a str,
    at: PathBuf,
    pending: PathBuf,
    was_there: bool,
}

struct Needs {
    have: HashSet<String>,
    waiting: VecDeque<(Vec<String>, bool)>,
    missing: Vec<String>,
}

impl Needs {
    fn miss(&mut self, group: &[String], optional: bool) {
        if !optional {
            self.missing.push(group.join(" or "));
        }
    }
}

impl Attempt<'_> {
    fn give_up(&self, why: String) -> Result<Installed, String> {
        let _ = std::fs::remove_file(&self.pending);
        if !self.was_there {
            let _ = std::fs::remove_dir_all(&self.at);
        }
        parts::sweep();
        Err(why)
    }

    fn gather_needs(&self, local: Option<&Path>, found: &mut Vec<String>, heard: &impl Fn(&str)) -> Vec<String> {
        let local: Vec<(PathBuf, String)> = local.map(debs_in).unwrap_or_default().into_iter()
            .map(|d| { let c = parts::control_of(&d); (d, c) }).collect();
        let downloads = self.at.join("downloads");
        let _ = std::fs::remove_dir_all(&downloads);
        let mut have = parts::base_here();
        have.insert(self.name.to_string());
        have.extend(parts::groups(&parts::field_of(self.control, "Provides")).into_iter().flatten());
        let mut needs = Needs {
            have,
            waiting: parts::needs(self.control).into_iter().map(|g| (g, false)).collect(),
            missing: Vec::new(),
        };
        let mut extras_added = false;
        loop {
            let Some((group, optional)) = needs.waiting.pop_front() else {
                if extras_added {
                    break;
                }
                extras_added = true;
                let extras = parts::recommended_extras(self.control, &needs.have);
                needs.waiting.extend(extras.into_iter().map(|g| (g, true)));
                continue;
            };
            if answered(&group, &needs.have) {
                continue;
            }
            if found.len() > MOST_PARTS {
                needs.miss(&group, optional);
                continue;
            }
            match group.iter().find_map(|p| find_part(p, &local, &downloads).map(|k| (p.clone(), k))) {
                Some((part, key)) => {
                    heard(&t!("store-boxed-adding", part = &part));
                    self.take_part(&mut needs, found, (part, key), optional);
                }
                None => {
                    needs.miss(&group, optional);
                    needs.have.extend(group);
                }
            }
        }
        let _ = std::fs::remove_dir_all(&downloads);
        needs.missing
    }

    fn take_part(&self, needs: &mut Needs, found: &mut Vec<String>, (part, key): (String, String), optional: bool) {
        let c = parts::control(&key);
        needs.have.insert(part);
        needs.have.insert(parts::field_of(&c, "Package"));
        needs.have.extend(parts::groups(&parts::field_of(&c, "Provides")).into_iter().flatten());
        needs.waiting.extend(parts::needs(&c).into_iter().map(|g| (g, optional)));
        if !found.contains(&key) {
            found.push(key);
            let _ = write_lines(&self.pending, found);
        }
    }

    fn finish(&self, main: &str, found: &[String], missing: Vec<String>) -> Result<Installed, String> {
        let mut keys: Vec<String> = found[1..].iter().rev().cloned().collect();
        keys.push(main.to_string());
        if let Err(e) = relink(&self.at, &keys) {
            return self.give_up(e);
        }
        let files = self.at.join("files");
        take_launchers(self.name);
        let left = match put_launchers(self.name, &files) {
            Ok(left) => left.into_iter().filter(|l| parts::tree(main).join("usr/share/applications").join(l).symlink_metadata().is_ok()).collect(),
            Err(e) => return self.give_up(e),
        };
        if let Err(e) = crate::common::files::write_whole(&self.at.join("version"), parts::field_of(self.control, "Version").as_bytes()) {
            return self.give_up(e.to_string());
        }
        let _ = std::fs::remove_file(&self.pending);
        let wants = work_out_wants(&parts::tree(main), &files, self.control);
        if let Err(e) = write_lines(&self.at.join("wants"), &wants) {
            return self.give_up(e.to_string());
        }
        parts::sweep();
        let ask = match give_wants(&self.at, &wants, &asked(self.name)) {
            Ok(done) => done,
            Err(e) => return self.give_up(e.to_string()),
        };
        Ok(Installed { name: self.name.to_string(), missing, left, ask })
    }
}

pub fn remove(name: &str) -> std::io::Result<()> {
    if !crate::store::deb::valid_name(name) {
        return Err(std::io::Error::other("not a package's name"));
    }
    crate::common::removal::stop_boxed(name, None);
    for path in launchers_of(name) {
        if let Some(id) = path.file_name() {
            let _ = crate::common::favourites::unpin_app(&crate::common::favourites::file(), &id.to_string_lossy());
        }
    }
    take_launchers(name);
    super::take_folder(&folder(name))?;
    super::unboxed::forget(super::unboxed::Kind::Deb, name);
    super::mic::forget(&format!("deb-{name}"));
    parts::sweep();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_recommendation_is_never_listed_as_missing_but_a_missing_need_is() {
        let mut needs = Needs { have: HashSet::new(), waiting: VecDeque::new(), missing: Vec::new() };
        needs.miss(&["qt6-wayland".to_string()], true);
        assert!(needs.missing.is_empty(), "{:?}", needs.missing);
        needs.miss(&["libfoo1".to_string(), "libfoo2".to_string()], false);
        assert_eq!(needs.missing, ["libfoo1 or libfoo2"]);
    }
}
