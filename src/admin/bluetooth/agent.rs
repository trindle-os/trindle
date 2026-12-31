//! Root's own pairing agent, for the one pairing root's step makes.

use std::sync::{Arc, Mutex};

use zbus::blocking::Connection;
use zbus::zvariant::{ObjectPath, OwnedObjectPath};

use super::call;

const AGENT_PATH: &str = "/org/trindle/pairing";
const AGENT_MANAGER: &str = "org.bluez.AgentManager1";
const CAPABILITY: &str = "KeyboardDisplay";
const PIN_ROOF: u32 = 1_000_000;

pub(super) trait Show: Send {
    fn show(&mut self, code: &str) -> bool;
}

pub(super) struct Asks {
    device: String,
    screen: Option<Box<dyn Show>>,
    shown: bool,
}

#[derive(Debug, zbus::DBusError)]
#[zbus(prefix = "org.bluez.Error")]
pub(super) enum Refused {
    #[zbus(error)]
    ZBus(zbus::Error),
    Rejected,
}

impl Asks {
    pub(super) fn new(device: String, screen: Option<Box<dyn Show>>) -> Asks {
        Asks { device, screen, shown: false }
    }

    fn ours(&self, device: &str) -> Result<(), Refused> {
        if device == self.device { Ok(()) } else { Err(Refused::Rejected) }
    }

    pub(super) fn pin(&mut self, device: &str) -> Result<String, Refused> {
        self.ours(device)?;
        let mut raw = [0u8; 4];
        getrandom::fill(&mut raw).map_err(|_| Refused::Rejected)?;
        let code = format!("{:06}", u32::from_le_bytes(raw) % PIN_ROOF);
        self.display(device, &code)?;
        Ok(code)
    }

    pub(super) fn display(&mut self, device: &str, code: &str) -> Result<(), Refused> {
        self.ours(device)?;
        let on_screen = self.screen.as_mut().is_some_and(|s| s.show(code));
        self.shown |= on_screen;
        if on_screen { Ok(()) } else { Err(Refused::Rejected) }
    }

    pub(super) fn allow(&self, device: &str) -> Result<(), Refused> {
        self.ours(device)
    }

    pub(super) fn shown(&self) -> bool {
        self.shown
    }
}

struct Agent(Arc<Mutex<Asks>>);

impl Agent {
    fn with<T>(&self, f: impl FnOnce(&mut Asks) -> Result<T, Refused>) -> Result<T, Refused> {
        f(&mut *self.0.lock().map_err(|_| Refused::Rejected)?)
    }
}

#[zbus::interface(name = "org.bluez.Agent1")]
impl Agent {
    fn release(&self) {}

    fn request_pin_code(&self, device: OwnedObjectPath) -> Result<String, Refused> {
        self.with(|a| a.pin(device.as_str()))
    }

    fn display_pin_code(&self, device: OwnedObjectPath, pincode: String) -> Result<(), Refused> {
        self.with(|a| a.display(device.as_str(), &pincode))
    }

    fn request_passkey(&self, _device: OwnedObjectPath) -> Result<u32, Refused> {
        Err(Refused::Rejected)
    }

    fn display_passkey(&self, device: OwnedObjectPath, passkey: u32, _entered: u16) -> Result<(), Refused> {
        self.with(|a| a.display(device.as_str(), &format!("{passkey:06}")))
    }

    fn request_confirmation(&self, device: OwnedObjectPath, _passkey: u32) -> Result<(), Refused> {
        self.with(|a| a.allow(device.as_str()))
    }

    fn request_authorization(&self, device: OwnedObjectPath) -> Result<(), Refused> {
        self.with(|a| a.allow(device.as_str()))
    }

    fn authorize_service(&self, device: OwnedObjectPath, _uuid: String) -> Result<(), Refused> {
        self.with(|a| a.allow(device.as_str()))
    }

    fn cancel(&self) {}
}

pub(super) struct Registered<'a> {
    bus: &'a Connection,
    asks: Arc<Mutex<Asks>>,
}

impl<'a> Registered<'a> {
    pub(super) fn on(bus: &'a Connection, asks: Asks) -> Result<Registered<'a>, String> {
        let asks = Arc::new(Mutex::new(asks));
        bus.object_server().at(AGENT_PATH, Agent(asks.clone())).map_err(|e| e.to_string())?;
        let here = ObjectPath::from_static_str_unchecked(AGENT_PATH);
        call(bus, &manager(), AGENT_MANAGER, "RegisterAgent", &(here, CAPABILITY))?;
        Ok(Registered { bus, asks })
    }

    pub(super) fn shown(&self) -> bool {
        self.asks.lock().is_ok_and(|a| a.shown())
    }
}

impl Drop for Registered<'_> {
    fn drop(&mut self) {
        let here = ObjectPath::from_static_str_unchecked(AGENT_PATH);
        let _ = call(self.bus, &manager(), AGENT_MANAGER, "UnregisterAgent", &(here,));
        let _ = self.bus.object_server().remove::<Agent, _>(AGENT_PATH);
    }
}

fn manager() -> OwnedObjectPath {
    OwnedObjectPath::from(ObjectPath::from_static_str_unchecked("/org/bluez"))
}
