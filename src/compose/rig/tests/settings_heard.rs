//! The compositor hears its settings saved at once, through inotify, even when their folder is made later.

#[cfg(test)]
use crate::rig::*;
use std::time::Duration;

#[test]
fn a_setting_saved_is_taken_up_at_once() {
    alone("rig::tests::settings_heard::a_setting_saved_is_taken_up_at_once", |dir| {
        let mut rig = Rig::new(dir);
        let conf = crate::common::files::trindle_conf();
        assert!(!conf.exists(), "the test began with settings saved");
        rig.state.watch_settings();
        assert_eq!(rig.state.config.workspaces, 1);
        let folder = conf.parent().expect("a folder");
        std::fs::create_dir_all(folder).unwrap();
        let beside = folder.join("trindle.conf.new");
        std::fs::write(&beside, "desktops=4\n").unwrap();
        std::fs::rename(&beside, &conf).unwrap();
        let heard = rig.until(Duration::from_millis(400), |r| r.state.config.workspaces == 4 && r.state.workspaces == 4);
        assert!(heard, "a setting saved was not taken up at once");
    });
}

#[test]
fn a_screen_chosen_for_a_touch_device_is_taken_up_at_once() {
    alone("rig::tests::settings_heard::a_screen_chosen_for_a_touch_device_is_taken_up_at_once", |dir| {
        let mut rig = Rig::new(dir);
        let conf = crate::common::files::trindle_conf();
        rig.state.watch_settings();
        assert!(rig.state.config.touch_screens.is_empty());
        let folder = conf.parent().expect("a folder");
        std::fs::create_dir_all(folder).unwrap();
        let beside = folder.join("trindle.conf.new");
        std::fs::write(&beside, "touch_screen_056a_0384_wacom=HDMI-A-1\ntouch_screen_0001_0002_bad=not a screen\n").unwrap();
        std::fs::rename(&beside, &conf).unwrap();
        let heard = rig.until(Duration::from_millis(400), |r| r.state.config.touch_screens.len() == 1);
        assert!(heard, "a screen chosen was not taken up at once");
        assert_eq!(rig.state.config.touch_screens.get("touch_screen_056a_0384_wacom").map(String::as_str), Some("HDMI-A-1"));
    });
}
