//! The words highlighted now (the primary selection), read once as plain text over the desktop's data-control protocol.

use std::collections::HashMap;
use std::io::Read;
use std::os::fd::{AsFd, AsRawFd, FromRawFd, OwnedFd};
use std::time::{Duration, Instant};

use wayland_client::backend::ObjectId;
use wayland_client::globals::GlobalListContents;
use wayland_client::protocol::{wl_registry, wl_seat};
use wayland_client::{event_created_child, Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols::ext::data_control::v1::client::{
    ext_data_control_device_v1::{self, ExtDataControlDeviceV1},
    ext_data_control_manager_v1::ExtDataControlManagerV1,
    ext_data_control_offer_v1::{self, ExtDataControlOfferV1},
    ext_data_control_source_v1::ExtDataControlSourceV1,
};
use wayland_protocols_wlr::data_control::v1::client::{
    zwlr_data_control_device_v1::{self, ZwlrDataControlDeviceV1},
    zwlr_data_control_manager_v1::ZwlrDataControlManagerV1,
    zwlr_data_control_offer_v1::{self, ZwlrDataControlOfferV1},
    zwlr_data_control_source_v1::ZwlrDataControlSourceV1,
};

use super::selection::TEXT;
use crate::toolkit::common::windowless::Windowless;

const PATIENCE: Duration = Duration::from_secs(1);
const SECRET: &str = super::person_only::SECRET_COPY;

#[derive(Clone)]
enum Offer {
    Ext(ExtDataControlOfferV1),
    Wlr(ZwlrDataControlOfferV1),
}

impl Offer {
    fn id(&self) -> ObjectId {
        match self {
            Offer::Ext(o) => o.id(),
            Offer::Wlr(o) => o.id(),
        }
    }

    fn receive(&self, mime: &str, fd: std::os::fd::BorrowedFd) {
        match self {
            Offer::Ext(o) => o.receive(mime.into(), fd),
            Offer::Wlr(o) => o.receive(mime.into(), fd),
        }
    }
}

#[derive(Default)]
struct State {
    types: HashMap<ObjectId, Vec<String>>,
    primary: Option<Offer>,
}

macro_rules! primary_events {
    ($kind:ident, $manager:ty, $device:ident, $Device:ty, $offer:ident, $Offer:ty, $Source:ty) => {
        impl Dispatch<$Device, ()> for State {
            fn event(state: &mut Self, _: &$Device, event: $device::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
                match event {
                    $device::Event::DataOffer { id } => {
                        state.types.insert(id.id(), Vec::new());
                    }
                    $device::Event::PrimarySelection { id } => state.primary = id.map(Offer::$kind),
                    _ => {}
                }
            }

            event_created_child!(State, $Device, [$device::EVT_DATA_OFFER_OPCODE => ($Offer, ())]);
        }

        impl Dispatch<$Offer, ()> for State {
            fn event(state: &mut Self, offer: &$Offer, event: $offer::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
                if let $offer::Event::Offer { mime_type } = event {
                    state.types.entry(offer.id()).or_default().push(mime_type);
                }
            }
        }

        impl Dispatch<$manager, ()> for State {
            fn event(_: &mut Self, _: &$manager, _: <$manager as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }

        impl Dispatch<$Source, ()> for State {
            fn event(_: &mut Self, _: &$Source, _: <$Source as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
        }
    };
}

primary_events!(Ext, ExtDataControlManagerV1, ext_data_control_device_v1, ExtDataControlDeviceV1, ext_data_control_offer_v1, ExtDataControlOfferV1, ExtDataControlSourceV1);
primary_events!(Wlr, ZwlrDataControlManagerV1, zwlr_data_control_device_v1, ZwlrDataControlDeviceV1, zwlr_data_control_offer_v1, ZwlrDataControlOfferV1, ZwlrDataControlSourceV1);

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<wl_seat::WlSeat, ()> for State {
    fn event(_: &mut Self, _: &wl_seat::WlSeat, _: wl_seat::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

pub fn read(limit: usize) -> Option<String> {
    let mut wl = Windowless::<State>::open().ok()?;
    let qh = wl.queue.handle();
    let mut state = State::default();
    let _device: Box<dyn std::any::Any> = match wl.globals.bind::<ExtDataControlManagerV1, _, _>(&qh, 1..=1, ()) {
        Ok(m) => Box::new(m.get_data_device(&wl.seat, &qh, ())),
        Err(_) => Box::new(wl.globals.bind::<ZwlrDataControlManagerV1, _, _>(&qh, 1..=2, ()).ok()?.get_data_device(&wl.seat, &qh, ())),
    };
    wl.queue.roundtrip(&mut state).ok()?;
    let Some(offer) = state.primary.clone() else { return Some(String::new()) };
    let types = state.types.get(&offer.id()).cloned().unwrap_or_default();
    let Some(mime) = TEXT.iter().find(|t| types.iter().any(|o| o == *t)).filter(|_| !types.iter().any(|t| t == SECRET)) else { return Some(String::new()) };
    let (read, write) = pipe()?;
    offer.receive(mime, write.as_fd());
    wl.conn.flush().ok()?;
    drop(write);
    let data = read_by(read, limit + 4, Instant::now() + PATIENCE)?;
    let whole = String::from_utf8_lossy(&data).into_owned();
    Some(super::float::cut(whole, limit))
}

fn pipe() -> Option<(OwnedFd, OwnedFd)> {
    let mut fds = [0; 2];
    // SAFETY: pipe2 fills two descriptors on success, and nothing else owns them.
    unsafe { (libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) == 0).then(|| (OwnedFd::from_raw_fd(fds[0]), OwnedFd::from_raw_fd(fds[1]))) }
}

fn read_by(fd: OwnedFd, limit: usize, deadline: Instant) -> Option<Vec<u8>> {
    let (mut data, mut buf) = (Vec::new(), [0u8; 8192]);
    let mut file = std::fs::File::from(fd);
    while data.len() < limit {
        let left = deadline.saturating_duration_since(Instant::now()).as_millis().min(i32::MAX as u128) as i32;
        let mut p = libc::pollfd { fd: file.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY: one valid pollfd and a count of one.
        if unsafe { libc::poll(&mut p, 1, left) } <= 0 {
            return None;
        }
        match file.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => data.extend_from_slice(&buf[..n.min(limit - data.len())]),
            Err(e) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::Interrupted) => {}
            Err(_) => return None,
        }
    }
    Some(data)
}
