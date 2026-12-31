//! Made-up page states for the failure pictures (page_shots_test.rs).

use super::*;
use crate::store::{Store, View};

pub(in crate::store) fn backup_waiting() -> BackupPage {
    BackupPage { waiting: Some(Waiting { path: std::path::PathBuf::from("/home/john/trindle-backup-2026-10-01.fmpack"), ticked: false }), ..made_up::backup() }
}

pub(in crate::store) fn source_form(uri: &str, suite: &str, key: &str, package: &str) -> SourcesPage {
    let mut p = made_up::sources();
    p.known.truncate(1);
    p.others.clear();
    p.form = SourceForm { uri: uri.into(), suite: suite.into(), comps: "main".into(), key: key.into(), package: package.into() };
    p
}

pub(in crate::store) fn searching_github(s: &mut Store, words: &str) {
    s.search = words.into();
    s.view = View::Search(words.into());
    s.prefs.search_in = vec![crate::store::formats::SearchIn::GitHub];
}
