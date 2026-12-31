use super::*;
use std::os::unix::fs::PermissionsExt;

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("trindle-float-socket-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn only_a_good_plugin_id_names_a_socket_inside_its_own_folder() {
    assert_eq!(path_of("org.example.Talk"), Some(folder().join("org.example.Talk").join(SOCKET)));
    let top = scratch("ids");
    for bad in ["", "..", "../x", "a/b", ".hidden", "-x", "a..b", &"a".repeat(101)] {
        assert_eq!(path_of(bad), None, "{bad}");
        assert_eq!(ensure_in(&top.join("f"), bad), None, "{bad}");
    }
    let _ = std::fs::remove_dir_all(&top);
}

#[test]
fn the_folders_are_made_for_the_person_alone_and_kept_as_found_when_sound() {
    let top = scratch("made").join("f");
    let own = ensure_in(&top, "org.example.Talk").expect("made");
    assert_eq!(own, top.join("org.example.Talk"));
    for dir in [&top, &own] {
        assert_eq!(dir.metadata().unwrap().permissions().mode() & 0o777, MODE, "{dir:?}");
    }
    assert_eq!(ensure_in(&top, "org.example.Talk"), Some(own), "a sound folder already there was refused");
    let _ = std::fs::remove_dir_all(top.parent().unwrap());
}

#[test]
fn a_link_a_file_or_a_folder_others_can_open_is_refused() {
    let base = scratch("refused");
    let elsewhere = base.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();

    let linked_top = base.join("linked-top");
    std::os::unix::fs::symlink(&elsewhere, &linked_top).unwrap();
    assert_eq!(ensure_in(&linked_top, "org.example.Talk"), None, "a link in place of the folder was followed");
    assert!(!elsewhere.join("org.example.Talk").exists(), "something was made through the link");

    let top = base.join("top");
    ensure_in(&top, "org.example.A").unwrap();
    std::os::unix::fs::symlink(&elsewhere, top.join("org.example.B")).unwrap();
    assert_eq!(ensure_in(&top, "org.example.B"), None, "a link in place of a plugin's folder was followed");
    std::fs::write(top.join("org.example.C"), "").unwrap();
    assert_eq!(ensure_in(&top, "org.example.C"), None, "a plain file was taken for a folder");
    std::fs::create_dir(top.join("org.example.D")).unwrap();
    std::fs::set_permissions(top.join("org.example.D"), std::fs::Permissions::from_mode(0o750)).unwrap();
    assert_eq!(ensure_in(&top, "org.example.D"), None, "a folder the group can open was used");

    std::fs::set_permissions(&top, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(ensure_in(&top, "org.example.A"), None, "a top folder others can open was used");
    let _ = std::fs::remove_dir_all(&base);
}
