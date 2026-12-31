//! A box's socket, named for the compositor.

use std::os::fd::{AsFd, BorrowedFd};
use std::os::unix::net::UnixListener;
use std::path::Path;

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_registry;
use wayland_client::{delegate_noop, Connection, Dispatch, QueueHandle};
use wayland_protocols::wp::security_context::v1::client::{
    wp_security_context_manager_v1::WpSecurityContextManagerV1, wp_security_context_v1::WpSecurityContextV1,
};

struct State;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents,
             _: &Connection, _: &QueueHandle<Self>) {}
}
delegate_noop!(State: ignore WpSecurityContextManagerV1);
delegate_noop!(State: ignore WpSecurityContextV1);

pub fn listen_on(conn: &Connection, socket: &Path, app_id: &str, engine: &str, close: BorrowedFd<'_>) -> Result<(), String> {
    let (globals, mut queue) = registry_queue_init::<State>(conn).map_err(|e| e.to_string())?;
    let qh = queue.handle();
    let manager: WpSecurityContextManagerV1 = globals.bind(&qh, 1..=1, ())
        .map_err(|_| "the desktop has no security context".to_string())?;
    let _ = std::fs::remove_file(socket);
    let listener = UnixListener::bind(socket).map_err(|e| format!("{}: {e}", socket.display()))?;
    let context = manager.create_listener(listener.as_fd(), close, &qh, ());
    context.set_sandbox_engine(engine.into());
    context.set_app_id(app_id.into());
    context.set_instance_id(std::process::id().to_string());
    context.commit();
    queue.roundtrip(&mut State).map_err(|e| e.to_string())?;
    context.destroy();
    manager.destroy();
    queue.roundtrip(&mut State).map_err(|e| e.to_string())?;
    drop(listener);
    Ok(())
}
