//! The start-up menu matched against what GRUB measured.

use super::*;

pub const MENU: &str = "if [ -s $prefix/grubenv ]; then\n  set have_grubenv=true\n  load_env\nfi\nif [ \"${next_entry}\" ] ; then\n   set default=\"${next_entry}\"\n   set next_entry=\n   save_env next_entry\n   set boot_once=true\nelse\n   set default=\"0\"\nfi\nif [ x\"${feature_menuentry_id}\" = xy ]; then\n  menuentry_id_option=\"--id\"\nelse\n  menuentry_id_option=\"\"\nfi\nexport menuentry_id_option\nfunction savedefault {\n  if [ -z \"${boot_once}\" ]; then\n    saved_entry=\"${chosen}\"\n    save_env saved_entry\n  fi\n}\nfunction load_video { insmod all_video; }\nif [ x$feature_default_font_path = xy ] ; then font=unicode; else font=\"/grub/fonts/unicode.pf2\"; fi\nif loadfont $font ; then\n  set gfxmode=auto\n  load_video\n  insmod gfxterm\nfi\nterminal_output gfxterm\ninsmod gfxmenu\ninsmod png\nset theme=($root)/grub/themes/trindle/theme.txt\nexport theme\nif [ \"${recordfail}\" = 1 ] ; then set timeout=30; else\n  if [ x$feature_timeout_style = xy ] ; then\n    set timeout_style=hidden\n    set timeout=4\n  else set timeout=0; fi\nfi\n# The mark from the moment GRUB starts, through the hidden menu's wait, so\n# the screen is never simply black.\ninsmod regexp\nif regexp --set=1:trindle_dir '^(.*)/theme.txt$' \"$theme\"; then\n  background_image \"$trindle_dir/starting.png\"\nfi\nfunction load_video {\n  set color_normal=black/black\n  insmod regexp\n  if regexp --set=1:trindle_dir '^(.*)/theme.txt$' \"$theme\"; then\n    background_image \"$trindle_dir/starting.png\"\n  fi\n  if [ x$feature_all_video_module = xy ]; then\n    insmod all_video\n  else\n    insmod efi_gop\n    insmod efi_uga\n    insmod ieee1275_fb\n    insmod vbe\n    insmod vga\n    insmod video_bochs\n    insmod video_cirrus\n  fi\n}\nfunction gfxmode { set gfxpayload=\"${1}\"; }\nset linux_gfx_mode=keep\nexport linux_gfx_mode\nmenuentry 'Trindle GNU/Linux' --class trindle $menuentry_id_option 'gnulinux-simple' {\n\tload_video\n\tinsmod gzio\n\tinsmod part_gpt\n\tinsmod ext2\n\tsearch --no-floppy --fs-uuid --set=root 0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b\n\techo\t'Loading Linux {K} ...'\n\tlinux\t/vmlinuz-{K} root=/dev/mapper/trindle ro rootflags=subvol=@rootfs quiet {X}\n\techo\t'Loading initial ramdisk ...'\n\tinitrd\t/initrd.img-{K}\n}\nmenuentry 'Trindle recovery' --class trindle $menuentry_id_option 'recovery' {\n\tlinux\t/vmlinuz-{K} root=/dev/mapper/trindle ro single\n\tinitrd\t/initrd.img-{K}\n}\nsubmenu 'Trindle snapshots' {\n    menuentry 'one' { \n        linux /vmlinuz-{K} root=x ro trindle.snapshot=1\n        initrd /initrd.img-{K}\n    }\n\n}\n";

pub const SAID: [&str; 52] = [
    "grub_cmd: search.fs_uuid 0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b root",
    "grub_cmd: set prefix=(hd1)/grub",
    "grub_cmd: configfile (hd1)/grub/grub.cfg",
    "grub_cmd: [ -s (hd1)/grub/grubenv ]",
    "grub_cmd: set have_grubenv=true",
    "grub_cmd: load_env",
    "grub_cmd: [  ]",
    "grub_cmd: set default=0",
    "grub_cmd: [ xy = xy ]",
    "grub_cmd: menuentry_id_option=--id",
    "grub_cmd: export menuentry_id_option",
    "grub_cmd: [ xy = xy ]",
    "grub_cmd: font=unicode",
    "grub_cmd: loadfont unicode",
    "grub_cmd: set gfxmode=auto",
    "grub_cmd: load_video",
    "grub_cmd: insmod all_video",
    "grub_cmd: insmod gfxterm",
    "grub_cmd: terminal_output gfxterm",
    "grub_cmd: insmod gfxmenu",
    "grub_cmd: insmod png",
    "grub_cmd: set theme=(hd1)/grub/themes/trindle/theme.txt",
    "grub_cmd: export theme",
    "grub_cmd: [  = 1 ]",
    "grub_cmd: [ xy = xy ]",
    "grub_cmd: set timeout_style=hidden",
    "grub_cmd: set timeout=4",
    "grub_cmd: insmod regexp",
    "grub_cmd: regexp --set=1:trindle_dir ^(.*)/theme.txt$ (hd1)/grub/themes/trindle/theme.txt",
    "grub_cmd: background_image (hd1)/grub/themes/trindle/starting.png",
    "grub_cmd: set linux_gfx_mode=keep",
    "grub_cmd: export linux_gfx_mode",
    "grub_cmd: menuentry Trindle GNU/Linux --class trindle --id gnulinux-simple {\n\tload_video\n\tinsmod gzio\n\tinsmod part_gpt\n\tinsmod ext2\n\tsearch --no-floppy --fs-uuid --set=root 0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b\n\techo\t'Loading Linux {K} ...'\n\tlinux\t/vmlinuz-{K} root=/dev/mapper/trindle ro rootflags=subvol=@rootfs quiet {X}\n\techo\t'Loading initial ramdisk ...'\n\tinitrd\t/initrd.img-{K}\n}",
    "grub_cmd: menuentry Trindle recovery --class trindle --id recovery {\n\tlinux\t/vmlinuz-{K} root=/dev/mapper/trindle ro single\n\tinitrd\t/initrd.img-{K}\n}",
    "grub_cmd: submenu Trindle snapshots {\n    menuentry 'one' { \n        linux /vmlinuz-{K} root=x ro trindle.snapshot=1\n        initrd /initrd.img-{K}\n    }\n\n}",
    "grub_cmd: setparams Trindle GNU/Linux",
    "grub_cmd: load_video",
    "grub_cmd: set color_normal=black/black",
    "grub_cmd: insmod regexp",
    "grub_cmd: regexp --set=1:trindle_dir ^(.*)/theme.txt$ (hd1)/grub/themes/trindle/theme.txt",
    "grub_cmd: background_image (hd1)/grub/themes/trindle/starting.png",
    "grub_cmd: [ xy = xy ]",
    "grub_cmd: insmod all_video",
    "grub_cmd: insmod gzio",
    "grub_cmd: insmod part_gpt",
    "grub_cmd: insmod ext2",
    "grub_cmd: search --no-floppy --fs-uuid --set=root 0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b",
    "grub_cmd: echo Loading Linux {K} ...",
    "grub_cmd: linux /vmlinuz-{K} root=/dev/mapper/trindle ro rootflags=subvol=@rootfs quiet {X}",
    "kernel_cmdline: /vmlinuz-{K} root=/dev/mapper/trindle ro rootflags=subvol=@rootfs quiet {X}",
    "grub_cmd: echo Loading initial ramdisk ...",
    "grub_cmd: initrd /initrd.img-{K}",
];

pub const STUB: &str = "search.fs_uuid 0b5f6a7e-1c2d-4e3f-8a9b-0c1d2e3f4a5b root\nset prefix=($root)/grub\nconfigfile $prefix/grub.cfg\n";
pub const KERNEL: &str = "6.12.9";
pub const WORDS: &str = "loglevel=3 nmi_watchdog=0";
pub fn grubenv(lines: &str) -> String {
    let head = format!("# GRUB Environment Block\n{lines}");
    format!("{head}{}", "#".repeat(1024 - head.len()))
}

fn filled(text: &str, words: &str) -> String {
    text.replace("{K}", KERNEL).replace("{X}", words)
}

pub fn menu_with(words: &str) -> String {
    filled(MENU, words)
}

pub fn said_with(words: &str) -> Vec<String> {
    SAID.iter().map(|s| filled(s, words)).collect()
}

fn menu() -> String {
    menu_with(WORDS)
}

fn said() -> Vec<String> {
    said_with(WORDS)
}

fn matched(said: &[String], cfg: &str, env: &str) -> Option<Boot> {
    first_entry(said, STUB, cfg, "/grub/grub.cfg", &grubenv(env))
}

fn at(said: &[String], text: &str) -> usize {
    said.iter().position(|s| s.ends_with(text)).unwrap()
}

#[test]
fn the_menu_as_grub_ran_it_is_its_first_entry() {
    let boot = matched(&said(), &menu(), "").expect("the run as measured");
    assert_eq!(boot.kernel, "/vmlinuz-6.12.9");
    assert_eq!(boot.line.join(" "), format!("root=/dev/mapper/trindle ro rootflags=subvol=@rootfs quiet {WORDS}"));
    assert_eq!(boot.images, ["/initrd.img-6.12.9"]);
}

#[test]
fn a_command_typed_at_the_prompt_is_never_the_first_entry() {
    let said = said();
    let entry = at(&said, "setparams Trindle GNU/Linux");
    let lines: Vec<String> = said[entry + 1..].to_vec();
    let typed = |extra: &[&str], from: usize| -> Vec<String> {
        let mut s = said[..from].to_vec();
        s.extend(extra.iter().map(|c| format!("grub_cmd: {c}")));
        s.extend(said[from..].iter().cloned());
        s
    };
    let mut prompt = said[..entry].to_vec();
    prompt.extend(["insmod memrw", "write_dword 0x1000 0x90909090"].map(|c| format!("grub_cmd: {c}")));
    prompt.extend(lines.iter().filter(|l| l.contains("linux") || l.contains("initrd")).cloned());
    assert_eq!(matched(&prompt, &menu(), ""), None, "the entry's lines typed after a command of one's own");
    assert_eq!(matched(&typed(&["set root=(hd2)"], entry), &menu(), ""), None, "a command before the entry");
    assert_eq!(matched(&typed(&["set root=(hd2)"], entry + 1), &menu(), ""), None, "a command inside it");
    let mut after = said.clone();
    after.push("grub_cmd: insmod memrw".into());
    assert_eq!(matched(&after, &menu(), ""), None, "a command after the entry");
    let mut missing = said.clone();
    missing.remove(at(&said, "insmod gzio"));
    assert_eq!(matched(&missing, &menu(), ""), None, "a command left out");
}

#[test]
fn another_entry_or_one_edited_at_the_menu_is_not_the_first() {
    let said = said();
    let entry = at(&said, "setparams Trindle GNU/Linux");
    let mut other = said[..entry].to_vec();
    other.extend(["setparams Trindle recovery", "linux /vmlinuz-6.12.9 root=/dev/mapper/trindle ro single", "initrd /initrd.img-6.12.9"]
        .map(|c| format!("grub_cmd: {c}")));
    other.insert(other.len() - 1, "kernel_cmdline: /vmlinuz-6.12.9 root=/dev/mapper/trindle ro single".into());
    assert_eq!(matched(&other, &menu(), ""), None, "the recovery entry");
    let edited: Vec<String> = said.iter().map(|s| s.replace(" nmi_watchdog=0", " nmi_watchdog=0 init=/bin/sh")).collect();
    assert_eq!(matched(&edited, &menu(), ""), None, "a word added at the menu");
    let edited = menu().replacen(" nmi_watchdog=0", " nmi_watchdog=0 init=/bin/sh", 1);
    assert!(matched(&said, &edited, "").is_none(), "the menu file is not the one GRUB ran");
}

#[test]
fn the_settings_file_is_the_one_grub_read() {
    assert_eq!(matched(&said(), &menu(), "recordfail=1\n"), None, "GRUB measured the setting as unset");
    let mut waits = said();
    let i = at(&waits, "[  = 1 ]");
    assert_eq!(&waits[i + 1..i + 4], ["grub_cmd: [ xy = xy ]", "grub_cmd: set timeout_style=hidden", "grub_cmd: set timeout=4"]);
    waits.splice(i..i + 4, ["grub_cmd: [ 1 = 1 ]".to_string(), "grub_cmd: set timeout=30".to_string()]);
    assert_eq!(matched(&waits, &menu(), ""), None, "measured as set where the file has none");
    assert!(matched(&waits, &menu(), "recordfail=1\n").is_some(), "the menu as it runs with the setting");
}

#[test]
fn the_menu_file_s_own_folder_is_known_as_grub_knows_it() {
    let custom = "if [ -f  ${config_directory}/custom.cfg ]; then\n  source ${config_directory}/custom.cfg\nelif [ -z \"${config_directory}\" -a -f  $prefix/custom.cfg ]; then\n  source $prefix/custom.cfg\nfi\n";
    let cfg = menu().replacen("submenu 'Trindle snapshots'", &format!("{custom}submenu 'Trindle snapshots'"), 1);
    let mut said = said();
    let i = at(&said, "setparams Trindle GNU/Linux") - 1;
    said.splice(i..i, ["grub_cmd: [ -f (hd1)/grub/custom.cfg ]".to_string(), "grub_cmd: [ -z (hd1)/grub -a -f (hd1)/grub/custom.cfg ]".to_string()]);
    assert!(matched(&said, &cfg, "").is_some(), "the first entry is found past the custom file's check");
    let changed = |at: usize, line: &str| {
        let mut s = said.clone();
        s[at] = format!("grub_cmd: {line}");
        matched(&s, &cfg, "")
    };
    assert_eq!(changed(i, "[ -f /custom.cfg ]"), None, "a folder GRUB did not give is not taken");
    assert_eq!(changed(i, "[ -f (hd2)/grub/custom.cfg ]"), None, "nor another device's");
    assert_eq!(changed(i + 1, "[ -z (hd1)/boot -a -f (hd1)/grub/custom.cfg ]"), None, "nor another folder");
    assert_eq!(changed(i, "[ -f (hd1)/grub/other.cfg ]"), None, "a block edited since the menu was recorded");
    let mut sourced = said.clone();
    sourced.insert(i + 1, "grub_cmd: source (hd1)/grub/custom.cfg".into());
    assert_eq!(matched(&sourced, &cfg, ""), None, "a custom file there and read is another file's commands");
    let mut more = said.clone();
    more.insert(i + 1, "grub_cmd: insmod part_msdos".into());
    assert_eq!(matched(&more, &cfg, ""), None, "a command the block does not hold");
    assert_eq!(menu_file("/grub/grub.cfg", Some(&"hd1,gpt3".into())), Some(["(hd1,gpt3)/grub/grub.cfg".into(), "(hd1,gpt3)/grub".into()]));
    assert_eq!(menu_file("/grub/grub.cfg", None), None, "no device known, nothing taken");
}

#[test]
fn a_menu_using_what_is_not_known_here_is_never_matched() {
    let looped = menu().replacen("export menuentry_id_option\n", "export menuentry_id_option\nfor x in a; do echo $x; done\n", 1);
    assert_eq!(matched(&said(), &looped, ""), None);
    let sourced = menu().replacen("export menuentry_id_option\n", "export menuentry_id_option\nsource /grub/custom.cfg\n", 1);
    let mut said = said();
    let i = at(&said, "export menuentry_id_option");
    said.insert(i + 1, "grub_cmd: source /grub/custom.cfg".into());
    assert_eq!(matched(&said, &sourced, ""), None, "another file's commands are not known");
}

#[test]
fn words_are_read_as_grub_reads_them() {
    let toks = tokens("set a=\"x $b\"'y'\\ z;echo ${c}$? {\n}\n").unwrap();
    let Tok::Word(w) = &toks[1] else { panic!() };
    assert_eq!(w.parts, vec![Part::Text("a=x ".into()), Part::Var("b".into()), Part::Text("y z".into())]);
    assert_eq!(toks[2], Tok::End);
    let Tok::Word(w) = &toks[4] else { panic!() };
    assert_eq!(w.parts, vec![Part::Var("c".into()), Part::Var("?".into())]);
    assert_eq!(toks[5], Tok::Block("\n".into()));
    assert_eq!(settings(&grubenv("a=b\\\\c\\nd\nnext_entry=\n")).unwrap(), Env::from([("a".into(), "b\\c\nd".into()), ("next_entry".into(), String::new())]));
}
