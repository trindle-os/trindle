//! The helper's step for the compressed memory switch.

use super::{and_undone, at, gone, reading, replace, run, Outcome};
use crate::common::zram::{GENERATOR, OFF_FILE, OFF_TEXT, UNIT};
use crate::toolkit::t;

pub(super) fn switch(args: &[String]) -> Outcome {
    let on = match args {
        [w] if w == "on" => true,
        [w] if w == "off" => false,
        _ => return Err("usage: trindle-admin zram on|off".into()),
    };
    if !at(GENERATOR).exists() {
        return Err(t!("admin-zram-none").into());
    }
    if on {
        gone(&at(OFF_FILE))?;
        run(&["systemctl", "daemon-reload"], None)?;
        return run(&["systemctl", "start", UNIT], None).map_err(|why| t!("admin-zram-not-started", why = why));
    }
    let running = reading(&["systemctl", "is-active", UNIT]).trim() == "active";
    if running {
        run(&["systemctl", "stop", UNIT], None).map_err(|why| t!("admin-zram-not-stopped", why = why))?;
    }
    let file = at(OFF_FILE);
    let kept = file.parent().map_or(Ok(()), |d| std::fs::create_dir_all(d).map_err(|e| e.to_string()))
        .and_then(|()| replace(&file, OFF_TEXT.as_bytes(), 0o644))
        .and_then(|()| run(&["systemctl", "daemon-reload"], None));
    kept.map_err(|why| and_undone(why, if running { run(&["systemctl", "start", UNIT], None) } else { Ok(()) }))
}

#[cfg(test)]
mod tests {
    use super::super::stand_in::StandIn;
    use crate::common::zram::{GENERATOR, OFF_FILE, OFF_TEXT, UNIT};

    fn off() -> Vec<String> {
        vec!["off".into()]
    }

    #[test]
    fn off_stops_the_running_device_and_keeps_the_empty_size_and_on_takes_it_away_and_starts_it() {
        let stand = StandIn::all_well("zram");
        stand.write(GENERATOR, b"");
        stand.prints("systemctl is-active", "active\n");
        assert_eq!(super::switch(&off()), Ok(()));
        assert_eq!(std::fs::read_to_string(stand.path(OFF_FILE)).unwrap(), OFF_TEXT);
        assert_eq!(stand.ran(), [format!("systemctl stop {UNIT}"), "systemctl daemon-reload".to_string()]);
        assert_eq!(super::switch(&["on".into()]), Ok(()));
        assert!(!stand.path(OFF_FILE).exists());
        assert!(stand.ran().ends_with(&["systemctl daemon-reload".to_string(), format!("systemctl start {UNIT}")]));
    }

    #[test]
    fn a_device_that_is_not_running_is_not_stopped() {
        let stand = StandIn::all_well("zram-idle");
        stand.write(GENERATOR, b"");
        stand.prints("systemctl is-active", "inactive\n");
        assert_eq!(super::switch(&off()), Ok(()));
        assert_eq!(stand.ran(), ["systemctl daemon-reload"]);
    }

    #[test]
    fn a_failed_reload_starts_the_device_again_and_says_so() {
        let stand = StandIn::failing("zram-fail", "systemctl daemon-reload", "no bus");
        stand.write(GENERATOR, b"");
        stand.prints("systemctl is-active", "active\n");
        assert!(super::switch(&off()).is_err());
        assert!(stand.ran().last().is_some_and(|c| c == &format!("systemctl start {UNIT}")));
    }

    #[test]
    fn nothing_is_done_where_there_is_no_generator_or_for_another_word() {
        let stand = StandIn::all_well("zram-none");
        assert!(super::switch(&off()).is_err());
        assert!(super::switch(&["maybe".into()]).is_err());
        assert!(stand.ran().is_empty());
    }
}
