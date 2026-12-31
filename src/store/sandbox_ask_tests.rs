use super::*;

fn editor() -> About {
    About { name: "Editor".into(), what: "editor 1.2, from Debian".into(), icons: vec!["accessories-text-editor".into()], flathub: false }
}

fn asking(keep: impl Fn() -> Result<(), String> + 'static) -> (Ask, Rc<Cell<bool>>) {
    let yes = Rc::new(Cell::new(false));
    (Ask { about: editor(), keep: Rc::new(keep), yes: yes.clone(), early: Rc::default(), failed: String::new(), events: Loop::new() }, yes)
}

#[test]
fn the_sandbox_question_draws_only_pairs_the_table_holds() {
    use crate::toolkit::theme::{drawn, Theme};
    drawn::none(drawn::in_every_look("the sandbox question", 8, || {
        for (state, failed) in [("asked", ""), ("not kept", "Not saved")] {
            drawn::window(state, view_of(&editor(), failed), Theme::chosen(), (over_screen::window_width(WIDTH), 420), true);
        }
    }));
}

#[test]
fn it_says_both_ways_and_names_the_file_and_its_source() {
    let v = view_of(&editor(), "");
    let said = v.said().join("\n");
    for words in ["Editor did not open in its sandbox", "editor 1.2, from Debian", "read, change and delete everything in this account", "may not open", "Turn the sandbox off?"] {
        assert!(said.contains(words), "{words}: {said}");
    }
    assert_eq!(v.buttons().into_iter().map(|(tip, _)| tip).collect::<Vec<_>>(), [t!("store-sandbox-no"), t!("store-sandbox-yes")]);
}

#[test]
fn a_flathub_app_is_asked_about_in_words_that_are_true_of_it() {
    let said = view_of(&About { flathub: true, ..editor() }, "").said().join("\n");
    assert!(said.contains("not the same as no sandbox") && said.contains("Allow everything Flatpak can?"), "{said}");
    assert!(!said.contains("sandbox off"), "{said}");
}

#[test]
fn only_a_kept_yes_turns_the_sandbox_off() {
    let (mut a, yes) = asking(|| Ok(()));
    a.update(Msg::No);
    assert!(!yes.get());
    a.update(Msg::Yes);
    assert!(yes.get());
    let (mut a, yes) = asking(|| Err("Not saved".into()));
    a.update(Msg::Yes);
    assert!(!yes.get(), "a yes that was not kept counted");
    assert!(a.view().said().iter().any(|w| w == "Not saved"));
}

#[test]
fn a_yes_before_it_could_be_read_does_not_count() {
    let (mut a, yes) = asking(|| Ok(()));
    a.early.set(true);
    a.update(Msg::Yes);
    assert!(!yes.get());
    a.early.set(false);
    a.update(Msg::Yes);
    assert!(yes.get());
}

#[test]
fn a_name_is_one_short_plain_line() {
    assert_eq!(one_line("Edi\u{202e}tor\n\u{200b}  Two\t"), "Editor Two");
    assert_eq!(one_line("Éditeur 编辑器"), "Éditeur 编辑器");
    let long = one_line(&"a".repeat(500));
    assert_eq!(long.chars().count(), NAME_MOST + 1);
    assert!(long.ends_with('\u{2026}'));
}

#[test]
fn it_is_one_floating_card_and_a_failure_moves_nothing() {
    use crate::common::{cut_window::{moved, not_beside, unframed}, shipped_languages::{in_language, tags}};
    let mut wrong = Vec::new();
    for tag in tags() {
        in_language(&tag, || for flathub in [false, true] {
            let view = |failed: &str| view_of(&About { name: "Example Notes".into(), flathub, ..editor() }, failed);
            let not_saved = t!("store-sandbox-not-saved");
            wrong.extend(unframed(|| view(""), over_screen::window_width(WIDTH)).into_iter()
                .chain(moved(|| view(""), || view(not_saved), over_screen::window_width(WIDTH)))
                .chain(not_beside(|| view(not_saved), not_saved, t!("store-sandbox-no"), over_screen::window_width(WIDTH))).map(|w| format!("{tag}: {w}")));
        });
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
