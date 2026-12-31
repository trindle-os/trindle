//! A later start with a link.

use super::*;

fn runs(name: &str) -> std::path::PathBuf {
    let at = crate::store::pulse_guard::runtime_dir().join(name);
    std::fs::create_dir_all(&at).unwrap();
    at
}

fn words(w: &[&str]) -> Vec<String> {
    w.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_running_app_is_handed_its_command_and_no_other_start_is() {
    let top = runs("again");
    let (app, allowed) = ("chat", words(&["network", "sound"]));
    let run = top.join(format!("{app}-{}", std::process::id()));
    std::fs::create_dir_all(&run).unwrap();
    let link = |to: &str| words(&["sh", "-c", "printf %s \"$1$KEPT$GONE$XDG_ACTIVATION_TOKEN\" > \"$2\"", "sh", "chat://a b", to]);
    let told = top.join("told").to_string_lossy().into_owned();
    assert!(!handed_in(&top, app, &allowed, &link(&told)), "none runs yet");
    let mut first = Command::new("true");
    first.env("KEPT", "+kept").env_remove("GONE");
    take_all(listen(&run, app, &allowed).unwrap(), &first);
    assert!(handed_in(&top, app, &words(&["sound", "network"]), &link(&told)), "allowed the same, in any order");
    assert!(crate::common::test_clock::until(200, || std::fs::read_to_string(&told).is_ok_and(|t| t == "chat://a b+kept")));
    assert!(!handed_in(&top, app, &words(&["network"]), &link(&told)), "allowed other things now");
    assert!(!handed_in(&top, "other", &allowed, &link(&told)), "another app");
    assert!(!handed_in(&top, app, &allowed, &words(&["/nowhere/chat", "chat://x"])), "one that does not start is started afresh");
    let _ = std::fs::remove_dir_all(top);
}

#[test]
fn a_box_that_does_not_answer_holds_no_link_up() {
    let top = runs("again-dead");
    let run = top.join(format!("chat-{}", std::process::id()));
    std::fs::create_dir_all(&run).unwrap();
    let silent = listen(&run, "chat", &[]).unwrap();
    assert!(!handed_in(&top, "chat", &[], &words(&["true", "chat://x"])));
    drop(silent);
    assert!(!handed_in(&top, "chat", &[], &words(&["true", "chat://x"])));
    let _ = std::fs::remove_dir_all(top);
}

#[test]
fn a_box_that_took_the_words_and_ended_is_not_started_again() {
    let top = runs("again-ends");
    let run = top.join(format!("chat-{}", std::process::id()));
    std::fs::create_dir_all(&run).unwrap();
    let end = listen(&run, "chat", &[]).unwrap();
    let box_end = std::thread::spawn(move || {
        let mut end = UnixStream::from(end);
        take(&mut end).unwrap();
        end.write_all(b"t").unwrap();
    });
    assert!(handed_in(&top, "chat", &[], &words(&["true", "chat://x"])));
    box_end.join().unwrap();
    let _ = std::fs::remove_dir_all(top);
}

#[test]
fn words_no_one_waits_for_are_not_run() {
    let top = runs("again-gone");
    let ran = top.join("ran");
    let (mut ours, theirs) = UnixStream::pair().unwrap();
    send(&mut ours, &["", "touch", &ran.to_string_lossy()]).unwrap();
    drop(ours);
    take_all(theirs.into(), &Command::new("true"));
    crate::common::test_clock::let_pass(300);
    assert!(!ran.exists());
    let _ = std::fs::remove_dir_all(top);
}

#[test]
fn only_a_start_with_links_alone_is_handed_over() {
    for (given, only) in [(&["chat://x"][..], true), (&["https://example.com", "chat://x"], true), (&[], false), (&["/home/john/a.txt"], false),
                          (&["chat://x", "/home/john/a.txt"], false), (&["file:///a"], false), (&["--flag"], false)] {
        assert_eq!(only_links(&words(given)), only, "{given:?}");
    }
}
