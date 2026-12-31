//! trindle_layouts_v1 (layouts.xml).

use super::Filtered;
use smithay::reexports::wayland_server::backend::ClientId;
use smithay::reexports::wayland_server::{
    Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New, Resource,
};

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case,
        unused_imports, missing_docs, clippy::all)]
pub mod server {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;

    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/layouts.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_server_code!("src/compose/protocols/layouts.xml");
}

pub use server::trindle_layouts_manager_v1::{self as manager, TrindleLayoutsManagerV1};

const VERSION: u32 = 1;

pub trait LayoutsHandler {
    fn layouts_state(&mut self) -> &mut LayoutsState;
    fn next_layout_asked(&mut self);
}

pub type Told = (Vec<String>, u32);

#[derive(Debug)]
pub struct LayoutsState {
    listeners: Vec<TrindleLayoutsManagerV1>,
    pub told: Option<Told>,
}

impl LayoutsState {
    pub fn new<D, F>(display: &DisplayHandle, filter: F) -> LayoutsState
    where
        D: GlobalDispatch<TrindleLayoutsManagerV1, Filtered>
            + Dispatch<TrindleLayoutsManagerV1, ()>
            + LayoutsHandler
            + 'static,
        F: for<'c> Fn(&'c Client) -> bool + Send + Sync + 'static,
    {
        display.create_global::<D, TrindleLayoutsManagerV1, _>(VERSION, Filtered::new(filter));
        LayoutsState { listeners: Vec::new(), told: None }
    }
}

pub fn same<'a>(told: Option<&Told>, mut names: impl Iterator<Item = &'a str>, typing: u32) -> bool {
    told.is_some_and(|(was, t)| *t == typing && was.iter().all(|w| names.next() == Some(w.as_str())) && names.next().is_none())
}

pub fn refresh<D: LayoutsHandler>(state: &mut D, now: Option<Told>, changed: bool) {
    let st = state.layouts_state();
    st.listeners.retain(|l| l.is_alive());
    st.told = now;
    if !changed {
        return;
    }
    if let Some(told) = &st.told {
        for listener in &st.listeners {
            tell(listener, told);
        }
    }
}

fn tell(listener: &TrindleLayoutsManagerV1, (names, typing): &Told) {
    listener.layouts(names.join("\n"), *typing);
}

impl<D> GlobalDispatch<TrindleLayoutsManagerV1, Filtered, D> for LayoutsState
where
    D: GlobalDispatch<TrindleLayoutsManagerV1, Filtered>
        + Dispatch<TrindleLayoutsManagerV1, ()>
        + LayoutsHandler
        + 'static,
{
    fn bind(
        state: &mut D,
        _: &DisplayHandle,
        _: &Client,
        resource: New<TrindleLayoutsManagerV1>,
        _: &Filtered,
        data_init: &mut DataInit<'_, D>,
    ) {
        let listener = data_init.init(resource, ());
        let st = state.layouts_state();
        if let Some(told) = &st.told {
            tell(&listener, told);
        }
        st.listeners.push(listener);
    }

    fn can_view(client: Client, data: &Filtered) -> bool {
        data.can_view(&client)
    }
}

impl<D> Dispatch<TrindleLayoutsManagerV1, (), D> for LayoutsState
where
    D: Dispatch<TrindleLayoutsManagerV1, ()> + LayoutsHandler + 'static,
{
    fn request(
        state: &mut D,
        _: &Client,
        _: &TrindleLayoutsManagerV1,
        request: manager::Request,
        _: &(),
        _: &DisplayHandle,
        _: &mut DataInit<'_, D>,
    ) {
        match request {
            manager::Request::Destroy => {}
            manager::Request::Next => state.next_layout_asked(),
        }
    }

    fn destroyed(state: &mut D, _: ClientId, listener: &TrindleLayoutsManagerV1, _: &()) {
        state.layouts_state().listeners.retain(|l| l != listener);
    }
}

#[macro_export]
macro_rules! delegate_layouts {
    ($(@<$( $lt:tt $( : $clt:tt $(+ $dlt:tt )* )? ),+>)? $ty: ty) => {
        smithay::reexports::wayland_server::delegate_global_dispatch!($(@< $( $lt $( : $clt $(+ $dlt )* )? ),+ >)? $ty: [
            $crate::protocols::layouts::TrindleLayoutsManagerV1: $crate::protocols::Filtered
        ] => $crate::protocols::layouts::LayoutsState);
        smithay::reexports::wayland_server::delegate_dispatch!($(@< $( $lt $( : $clt $(+ $dlt )* )? ),+ >)? $ty: [
            $crate::protocols::layouts::TrindleLayoutsManagerV1: ()
        ] => $crate::protocols::layouts::LayoutsState);
    };
}

#[cfg(test)]
mod tests {
    use super::same;

    #[test]
    fn the_layouts_are_told_again_only_when_they_changed() {
        let told = Some((vec!["English (UK)".to_string(), "Russian".to_string()], 0));
        assert!(same(told.as_ref(), ["English (UK)", "Russian"].into_iter(), 0));
        assert!(!same(told.as_ref(), ["English (UK)", "Russian"].into_iter(), 1), "the layout typing changed");
        assert!(!same(told.as_ref(), ["English (UK)", "German"].into_iter(), 0), "a layout was swapped for another");
        assert!(!same(told.as_ref(), ["English (UK)"].into_iter(), 0), "the second layout was taken away");
        assert!(!same(None, ["English (UK)"].into_iter(), 0), "nothing told yet");
    }
}
