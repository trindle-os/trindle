//! Turning the picture with the tablet.

use zbus::blocking::{Connection, Proxy};

pub const SETTING: &str = "auto_rotate";

const SERVICE: &str = "net.hadess.SensorProxy";
const PATH: &str = "/net/hadess/SensorProxy";
const ORIENTATION: &str = "AccelerometerOrientation";

pub fn wanted(value: &str) -> bool {
    value.trim() != "no"
}

pub fn quarters(orientation: &str) -> Option<u8> {
    match orientation {
        "normal" => Some(0),
        "left-up" => Some(1),
        "bottom-up" => Some(2),
        "right-up" => Some(3),
        _ => None,
    }
}

pub fn turned(base: u8, quarters: u8) -> u8 {
    (base % 4 + quarters % 4) % 4
}

fn proxy(bus: &Connection) -> zbus::Result<Proxy<'_>> {
    Proxy::new(bus, SERVICE, PATH, SERVICE)
}

pub fn has_sensor(bus: &Connection) -> bool {
    proxy(bus).and_then(|p| p.get_property::<bool>("HasAccelerometer")).unwrap_or(false)
}

pub fn follow(bus: &Connection, mut tell: impl FnMut(u8) -> bool) -> zbus::Result<()> {
    let p = proxy(bus)?;
    p.call_method("ClaimAccelerometer", &())?;
    let changes = p.receive_property_changed::<String>(ORIENTATION);
    let mut last = None;
    let now = p.get_property::<String>(ORIENTATION).ok();
    for side in now.into_iter().chain(changes.filter_map(|c| c.get().ok())) {
        let Some(q) = quarters(&side).filter(|q| last != Some(*q)) else { continue };
        last = Some(q);
        if !tell(q) {
            break;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn the_sides_that_are_up_are_quarter_turns() {
        assert_eq!(quarters("normal"), Some(0));
        assert_eq!(quarters("left-up"), Some(1));
        assert_eq!(quarters("bottom-up"), Some(2));
        assert_eq!(quarters("right-up"), Some(3));
        assert_eq!(quarters("undefined"), None);
        assert_eq!(quarters(""), None);
    }

    #[test]
    fn a_panel_fitted_turned_stays_turned_by_its_own_quarter_on_top_of_the_sensor() {
        assert_eq!(turned(0, 3), 3);
        assert_eq!(turned(1, 0), 1);
        assert_eq!(turned(1, 3), 0);
        assert_eq!(turned(2, 2), 0);
        assert_eq!(turned(9, 9), 2, "nothing past a full turn");
    }

    #[test]
    fn the_switch_is_on_unless_it_says_no() {
        assert!(wanted("yes") && wanted("") && wanted("on"));
        assert!(!wanted("no") && !wanted(" no\n"));
    }

    struct Sensor {
        orientation: String,
        claims: mpsc::Sender<()>,
    }

    #[zbus::interface(name = "net.hadess.SensorProxy")]
    impl Sensor {
        fn claim_accelerometer(&self) {
            let _ = self.claims.send(());
        }
        #[zbus(property)]
        fn has_accelerometer(&self) -> bool {
            true
        }
        #[zbus(property)]
        fn accelerometer_orientation(&self) -> String {
            self.orientation.clone()
        }
    }

    #[test]
    fn turning_the_tablet_is_heard_and_a_bus_with_no_sensor_has_none() {
        let daemon = trindle_toolkit::bus::testing::own_daemon();
        assert!(daemon.1.starts_with("unix:"), "{}", daemon.1);
        let connect = || zbus::blocking::connection::Builder::address(daemon.1.as_str()).unwrap().build().unwrap();
        assert!(!has_sensor(&connect()), "no service, no sensor");
        let (claims, claimed) = mpsc::channel();
        let service = zbus::blocking::connection::Builder::address(daemon.1.as_str()).unwrap()
            .name(SERVICE).unwrap()
            .serve_at(PATH, Sensor { orientation: "normal".into(), claims }).unwrap()
            .build().unwrap();
        let bus = connect();
        assert!(has_sensor(&bus));
        let (told, heard) = mpsc::channel();
        let thread = std::thread::spawn(move || follow(&bus, |q| told.send(q).is_ok()));
        crate::common::test_clock::heard(&claimed, 10000).expect("the sensor was claimed");
        assert_eq!(crate::common::test_clock::heard(&heard, 10000), Ok(0), "where it stands now");
        let iface = service.object_server().interface::<_, Sensor>(PATH).unwrap();
        let turn_to = |side: &str| {
            iface.get_mut().orientation = side.into();
            zbus::block_on(iface.get().accelerometer_orientation_changed(iface.signal_emitter())).unwrap();
        };
        turn_to("left-up");
        assert_eq!(crate::common::test_clock::heard(&heard, 10000), Ok(1), "turned left-up");
        drop(heard);
        turn_to("bottom-up");
        thread.join().unwrap().unwrap();
    }
}
