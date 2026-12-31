//! The ring's and the bar's own window pictures never light the screen recording dot.

use std::time::Duration;

use crate::rig::{alone, origin::origin, Rig};
use crate::state::ClientState;

#[derive(Clone, Copy, Debug)]
enum Copied {
    Screen,
    Window,
}

const WINDOW: (i32, i32) = (300, 200);

fn copy_once(rig: &mut Rig, who: usize, what: Copied) {
    use wayland_protocols::ext::image_copy_capture::v1::client::ext_image_copy_capture_manager_v1::Options;
    let (w, h) = match what {
        Copied::Screen => rig.screen_size(),
        Copied::Window => WINDOW,
    };
    let buffer = rig.picture(who, w, h);
    let (program, qh) = rig.program(who);
    let source = match what {
        Copied::Screen => program.screen_sources.as_ref().expect("screen copies are offered").create_source(&program.outputs[0], &qh, ()),
        Copied::Window => program.window_sources.as_ref().expect("window copies are offered").create_source(&program.windows[0], &qh, ()),
    };
    let session = program.copier.as_ref().expect("copies are offered").create_session(&source, Options::empty(), &qh, ());
    let frame = session.create_frame(&qh, ());
    frame.attach_buffer(&buffer);
    frame.capture();
    rig.pump();
}

fn lit(rig: &mut Rig, from: Duration) -> bool {
    let at = |ms| origin() + from + Duration::from_millis(ms);
    rig.state.image_capture_state.recording_at(at(0));
    rig.state.image_capture_state.recording_at(at(500));
    !rig.state.image_capture_state.recording_at(at(1000)).is_empty()
}

#[test]
fn only_window_pictures_of_trindles_own_panel_program_leave_the_dot_dark() {
    alone("rig::tests::own_pictures::only_window_pictures_of_trindles_own_panel_program_leave_the_dot_dark", |dir| {
        let handed = || ClientState { ours: true, ..ClientState::default() };
        let later = || ClientState { panel_program: true, ..ClientState::default() };
        let cases: [(&str, ClientState, Copied, bool); 6] = [
            ("the handed connection", handed(), Copied::Window, false),
            ("a later connection", later(), Copied::Window, false),
            ("the handed connection", handed(), Copied::Screen, true),
            ("a later connection", later(), Copied::Screen, true),
            ("another program", ClientState::default(), Copied::Window, true),
            ("another program", ClientState::default(), Copied::Screen, true),
        ];
        for (whose, known, what, lights) in cases {
            let mut rig = Rig::new(dir);
            let shown = rig.join(ClientState::default());
            rig.window_first_drawn(shown, false, WINDOW);
            rig.state.refresh_panel();
            let who = rig.join(known);
            rig.pump();
            copy_once(&mut rig, who, what);
            assert!(!rig.cut_off(who), "{whose}: the copy was refused");
            assert_eq!(lit(&mut rig, Duration::from_secs(60)), lights, "{whose}, copying a {what:?}: the recording dot");
        }
    });
}
