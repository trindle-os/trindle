//! A second start of Trindle's own part hands its words to the one running through the compositor, on the connection the desktop handed it (common/handed.rs, protocols/own_press.rs `hand_on`), and the one running is told them there (`hear`).

use std::os::fd::AsRawFd;

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry;
use wayland_client::{Connection, Dispatch, EventQueue, QueueHandle};

use crate::common::desktop_word::{handed_on, words_handed_on};
use crate::plugins::press_asks::wire::trindle_own_press_v1::{Event, TrindleOwnPressV1};
use crate::toolkit::event::{Flow, Loop};

const HANDS_ON: u32 = 7;
const TELLS_PRESS: u32 = 9;

#[derive(Default)]
struct Heard {
    taken: Option<bool>,
    press: Option<String>,
    handed: Vec<(Vec<String>, bool, Option<String>)>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Heard {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<TrindleOwnPressV1, ()> for Heard {
    fn event(heard: &mut Self, _: &TrindleOwnPressV1, event: Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        match event {
            Event::Heard { taken } => heard.taken = Some(taken != 0),
            Event::Press { token } => heard.press = Some(token),
            Event::Handed { words, unasked } => {
                let press = heard.press.take();
                if let Some(words) = words_handed_on(&words) {
                    heard.handed.push((words, unasked != 0, press));
                }
            }
            _ => {}
        }
    }
}

fn bound(conn: &Connection) -> Option<(EventQueue<Heard>, TrindleOwnPressV1)> {
    let (globals, queue) = registry_queue_init::<Heard>(conn).ok()?;
    let own = globals.bind::<TrindleOwnPressV1, _, _>(&queue.handle(), HANDS_ON..=TELLS_PRESS, ()).ok()?;
    Some((queue, own))
}

pub fn hand_on(part: &str, words: &[String]) -> bool {
    if !crate::common::handed::trusted() {
        return false;
    }
    let (Some(carried), Some(conn)) = (handed_on(words), crate::common::handed::connection()) else { return false };
    hand_on_over(&conn, part, carried)
}

fn hand_on_over(conn: &Connection, part: &str, carried: Vec<u8>) -> bool {
    let Some((mut queue, own)) = bound(conn) else { return false };
    own.hand_on(part.into(), carried);
    let mut heard = Heard::default();
    let answered = queue.roundtrip(&mut heard).is_ok();
    own.destroy();
    let _ = conn.flush();
    answered && heard.taken == Some(true)
}

pub struct Hearing {
    _conn: Connection,
    _own: TrindleOwnPressV1,
}

pub fn hear(lp: &Loop, part: &str, told: impl Fn(Vec<String>, bool, Option<String>) + 'static) -> Option<Hearing> {
    use crate::plugins::press_asks::{hand_out, Asking};
    if !crate::common::handed::trusted() {
        return None;
    }
    let end = hand_out(&crate::common::handed::connection()?, Asking::Person)?;
    let conn = Connection::from_socket(std::os::unix::net::UnixStream::from(end)).ok()?;
    hear_on(lp, conn, part, told)
}

fn hear_on(lp: &Loop, conn: Connection, part: &str, told: impl Fn(Vec<String>, bool, Option<String>) + 'static) -> Option<Hearing> {
    let (mut queue, own) = bound(&conn)?;
    own.hear(part.into());
    queue.roundtrip(&mut Heard::default()).ok()?;
    let reading = conn.clone();
    let mut heard = Heard::default();
    lp.watch(conn.backend().poll_fd().as_raw_fd(), move |_| {
        if let Some(guard) = reading.prepare_read() {
            match guard.read() {
                Ok(_) => {}
                Err(wayland_client::backend::WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(_) => return Flow::Stop,
            }
        }
        if queue.dispatch_pending(&mut heard).is_err() {
            return Flow::Stop;
        }
        for (words, unasked, press) in heard.handed.drain(..) {
            told(words, unasked, press);
        }
        Flow::Continue
    });
    Some(Hearing { _conn: conn, _own: own })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::os::unix::net::UnixStream;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use wayland_server::{Client, DataInit, Dispatch, Display, DisplayHandle, GlobalDispatch, New, Resource};

    #[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case, unused_imports, missing_docs, clippy::all)]
    mod served {
        use wayland_server;
        use wayland_server::protocol::*;

        pub mod __interfaces {
            use wayland_server::backend as wayland_backend;
            use wayland_server::protocol::__interfaces::*;
            wayland_scanner::generate_interfaces!("src/compose/protocols/own_press.xml");
        }
        use self::__interfaces::*;

        wayland_scanner::generate_server_code!("src/compose/protocols/own_press.xml");
    }
    use served::trindle_own_press_v1::{Request, TrindleOwnPressV1 as Offered};

    #[derive(Default)]
    struct Stand {
        hearer: Option<Offered>,
    }

    impl GlobalDispatch<Offered, ()> for Stand {
        fn bind(_: &mut Self, _: &DisplayHandle, _: &Client, new: New<Offered>, _: &(), init: &mut DataInit<'_, Self>) {
            init.init(new, ());
        }
    }

    impl Dispatch<Offered, ()> for Stand {
        fn request(stand: &mut Self, _: &Client, told: &Offered, request: Request, _: &(), _: &DisplayHandle, _: &mut DataInit<'_, Self>) {
            match request {
                Request::Hear { .. } => stand.hearer = Some(told.clone()),
                Request::HandOn { words, .. } => {
                    if let Some(hearer) = &stand.hearer {
                        if hearer.version() >= TELLS_PRESS {
                            hearer.press("token".into());
                        }
                        hearer.handed(words, 1);
                    }
                    told.heard(u32::from(stand.hearer.is_some()));
                }
                _ => {}
            }
        }
    }

    fn handed_under(version: u32) -> (Vec<String>, bool, Option<String>) {
        let mut display = Display::<Stand>::new().expect("a stand-in compositor");
        display.handle().create_global::<Stand, Offered, ()>(version, ());
        let connect = || {
            let (theirs, ours) = UnixStream::pair().unwrap();
            display.handle().insert_client(theirs, Arc::new(())).unwrap();
            Connection::from_socket(ours).unwrap()
        };
        let (hearing, second) = (connect(), connect());
        let over = Arc::new(AtomicBool::new(false));
        let stop = over.clone();
        let serving = std::thread::spawn(move || {
            let mut stand = Stand::default();
            crate::common::test_clock::until(u32::MAX, || {
                let _ = display.dispatch_clients(&mut stand);
                let _ = display.flush_clients();
                stop.load(Ordering::Relaxed)
            });
        });
        let lp = Loop::new();
        let got = Rc::new(RefCell::new(None));
        let (keep, ev) = (got.clone(), lp.clone());
        let heard = hear_on(&lp, hearing.clone(), "trindle-apps", move |words, unasked, press| {
            *keep.borrow_mut() = Some((words, unasked, press));
            ev.quit();
        });
        assert!(heard.is_some(), "a compositor at version {version} refused the one running");
        assert!(hand_on_over(&second, "trindle-apps", handed_on(&["--deb".to_string()]).unwrap()), "version {version}: words not taken");
        lp.run();
        assert!(hearing.protocol_error().is_none() && second.protocol_error().is_none(), "version {version}: a protocol error");
        over.store(true, Ordering::Relaxed);
        serving.join().unwrap();
        let told = got.borrow_mut().take();
        told.expect("the words were handed on")
    }

    #[test]
    fn words_reach_the_one_running_under_an_older_compositor_and_the_press_under_this_one() {
        let words = vec!["--deb".to_string()];
        assert_eq!(handed_under(8), (words.clone(), true, None));
        assert_eq!(handed_under(TELLS_PRESS), (words, true, Some("token".into())));
    }
}
