use super::test_tmp::write_program;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

const RUNS: usize = 400;

#[test]
fn a_program_written_while_other_threads_fork_can_be_run_at_once() {
    let dir = std::env::temp_dir().join(format!("trindle-write-program-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let stop = AtomicBool::new(false);
    let mut failed = None;
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| {
                while !stop.load(Ordering::Relaxed) {
                    let _ = Command::new("true").status();
                }
            });
        }
        for n in 0..RUNS {
            let program = dir.join(format!("p{}", n % 8));
            write_program(&program, "#!/bin/sh\nexit 0\n");
            let ran = Command::new(&program).status();
            if !ran.as_ref().is_ok_and(|st| st.success()) {
                failed = Some(format!("run {n}: {ran:?}"));
                break;
            }
        }
        stop.store(true, Ordering::Relaxed);
    });
    assert_eq!(failed, None);
    let _ = std::fs::remove_dir_all(&dir);
}
