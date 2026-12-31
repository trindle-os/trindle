//! Tests of how a search of GitHub finds and orders projects, on GitHub's own answers to the search "photocraft", recorded on 6 December 2026.

use super::*;

fn recorded() -> Value {
    serde_json::from_str(include_str!("recorded/photocraft.json")).expect("the recorded answers")
}

fn listed(searched: &Searched, answers: &Value) -> Vec<(Found, Release)> {
    let mut found = Vec::new();
    for f in &searched.found {
        if let Ok(rel) = newest(&answers["releases"][&f.repo]) {
            found.push((f.clone(), rel));
        }
    }
    let mut names: Vec<Found> = found.iter().map(|(f, _)| f.clone()).collect();
    by_stars(&mut names);
    names.into_iter().map(|n| found.iter().find(|(f, _)| f.repo == n.repo).cloned().unwrap()).collect()
}

#[test]
fn photocraft_finds_the_real_project_first() {
    let answers = recorded();
    let searched = both(repos(&answers["search-plain"]), Ok(repos(&answers["search-appimage"])));
    assert_eq!(searched.missed, None);
    assert!(searched.found.len() <= PLAIN_LOOKS + HINTED_LOOKS, "{} looks", searched.found.len());
    assert_eq!(searched.found[0].repo, "storytold/photocraft");
    let list = listed(&searched, &answers);
    let repos: Vec<&str> = list.iter().map(|(f, _)| f.repo.as_str()).collect();
    assert_eq!(repos[0], "storytold/photocraft", "{repos:?}");
    assert!(repos[1..].contains(&"john-smith-15/PhotoCraft-AppImage"), "{repos:?}");
    let stars: Vec<u64> = list.iter().map(|(f, _)| f.stars.unwrap_or(0)).collect();
    assert!(stars.windows(2).all(|w| w[0] >= w[1]), "most stars first: {stars:?}");
    let (_, rel) = &list[0];
    assert_eq!(rel.tag, "v0.24.2");
    let arch = if std::env::consts::ARCH == "aarch64" { "aarch64" } else { "x86_64" };
    let names: Vec<&str> = rel.files.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, [format!("photocraft-0.24.2-linux-{arch}.AppImage"), format!("photocraft-0.24.2-linux-{arch}.flatpak")]);
    assert!(rel.files.iter().all(|f| f.sha256.as_ref().is_some_and(|s| s.len() == 64)), "{:?}", rel.files);
}

#[test]
fn the_plain_words_are_searched_first() {
    let [plain, hinted] = search_paths("photo+craft");
    assert_eq!(plain, "/search/repositories?q=photo+craft+fork:false&sort=stars&per_page=15");
    assert_eq!(hinted, "/search/repositories?q=photo+craft+appimage+fork:false&sort=stars&per_page=15");
}

#[test]
fn words_outside_ascii_are_percent_encoded() {
    let [plain, _] = search_paths("foto+\u{e9}\u{4e2d}");
    assert_eq!(plain, "/search/repositories?q=foto+%C3%A9%E4%B8%AD+fork:false&sort=stars&per_page=15");
}

#[test]
fn a_second_search_unanswered_leaves_the_first() {
    let answers = recorded();
    let half = both(repos(&answers["search-plain"]), Err("GitHub could not be reached.".into()));
    assert_eq!((half.found.len(), half.found[0].repo.as_str()), (PLAIN_LOOKS, "storytold/photocraft"));
    let said = half_words(half.missed.as_deref().unwrap());
    assert_eq!(said, "Projects that mention AppImage weren't searched for, because GitHub didn't respond. GitHub could not be reached.");
}

#[test]
fn a_hostile_answer_is_read_with_care() {
    let item = |n: &str| serde_json::json!({ "full_name": n, "name": "x", "stargazers_count": 9 });
    let mut items: Vec<Value> = ["../../user", "a/b/c", "a/b?x=1", "a b/c", "-o/x", ".a/b"].iter().map(|n| item(n)).collect();
    items.extend((0..40).map(|n| item(&format!("john-smith/ok-{n}"))));
    let found = repos(&serde_json::json!({ "items": items }));
    assert!(found.len() <= PER_PAGE);
    assert!(found.iter().all(|f| f.repo.starts_with("john-smith/ok-")), "{found:?}");
    let hex = "A".repeat(64);
    assert_eq!(sha256_of(&Value::from(format!("sha256:{hex}"))), Some("a".repeat(64)));
    for odd in [Value::from("sha1:abc"), Value::from(format!("sha256:{}", "g".repeat(64))), Value::from("sha256:"), Value::Null, Value::from(7)] {
        assert_eq!(sha256_of(&odd), None, "{odd}");
    }
}

#[test]
fn a_download_must_match_githubs_checksum() {
    let dir = std::env::temp_dir().join(format!("trindle-github-sum-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let file = dir.join("a.part");
    std::fs::write(&file, b"abc").unwrap();
    let abc = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(matches_sum(&file, Some(abc)), Ok(()));
    assert_eq!(matches_sum(&file, None), Ok(()));
    let wrong = matches_sum(&file, Some(&"0".repeat(64)));
    assert_eq!(wrong, Err("The download doesn't match GitHub's checksum, so it wasn't installed.".to_string()));
    assert!(!file.exists(), "a file that does not match is removed");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn one_star_is_said_as_one() {
    use crate::store::came_from::CameFrom;
    let from = CameFrom::GitHub("john-smith/example".into());
    assert_eq!(from.words(Some(1)), "On GitHub: john-smith/example, 1 star");
    assert_eq!(from.words(Some(0)), "On GitHub: john-smith/example, 0 stars");
}
