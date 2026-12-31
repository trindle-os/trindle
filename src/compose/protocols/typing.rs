//! trindle_type_v1 (typing.xml).

use super::Filtered;
use smithay::reexports::wayland_server::{Client, DataInit, Dispatch, DisplayHandle, GlobalDispatch, New};

#[allow(dead_code, non_camel_case_types, unused_unsafe, unused_variables, non_upper_case_globals, non_snake_case,
        unused_imports, missing_docs, clippy::all)]
pub mod server {
    use smithay::reexports::wayland_server;
    use smithay::reexports::wayland_server::protocol::*;

    pub mod __interfaces {
        use smithay::reexports::wayland_server::backend as wayland_backend;
        use smithay::reexports::wayland_server::protocol::__interfaces::*;
        wayland_scanner::generate_interfaces!("src/compose/protocols/typing.xml");
    }
    use self::__interfaces::*;

    wayland_scanner::generate_server_code!("src/compose/protocols/typing.xml");
}

pub use server::trindle_type_v1::{self as typing, TrindleTypeV1};

pub trait TypingHandler {
    fn type_words(&mut self, client: &Client, words: &str) -> bool;
}

pub struct TypingState;

impl TypingState {
    pub fn new<D, F>(display: &DisplayHandle, filter: F) -> TypingState
    where
        D: GlobalDispatch<TrindleTypeV1, Filtered> + Dispatch<TrindleTypeV1, ()> + TypingHandler + 'static,
        F: for<'c> Fn(&'c Client) -> bool + Send + Sync + 'static,
    {
        display.create_global::<D, TrindleTypeV1, _>(1, Filtered::new(filter));
        TypingState
    }
}

impl<D> GlobalDispatch<TrindleTypeV1, Filtered, D> for TypingState
where
    D: GlobalDispatch<TrindleTypeV1, Filtered> + Dispatch<TrindleTypeV1, ()> + TypingHandler + 'static,
{
    fn bind(_: &mut D, _: &DisplayHandle, _: &Client, resource: New<TrindleTypeV1>, _: &Filtered, data_init: &mut DataInit<'_, D>) {
        data_init.init(resource, ());
    }

    fn can_view(client: Client, global_data: &Filtered) -> bool {
        global_data.can_view(&client)
    }
}

impl<D> Dispatch<TrindleTypeV1, (), D> for TypingState
where
    D: Dispatch<TrindleTypeV1, ()> + TypingHandler + 'static,
{
    fn request(state: &mut D, client: &Client, object: &TrindleTypeV1, request: typing::Request, _: &(), _: &DisplayHandle, _: &mut DataInit<'_, D>) {
        match request {
            typing::Request::Destroy => {}
            typing::Request::Words { words } if state.type_words(client, &words) => object.typed(),
            typing::Request::Words { .. } => object.refused(),
        }
    }
}

#[macro_export]
macro_rules! delegate_typing {
    ($(@<$( $lt:tt $( : $clt:tt $(+ $dlt:tt )* )? ),+>)? $ty: ty) => {
        smithay::reexports::wayland_server::delegate_global_dispatch!($(@< $( $lt $( : $clt $(+ $dlt )* )? ),+ >)? $ty: [
            $crate::protocols::typing::TrindleTypeV1: $crate::protocols::Filtered
        ] => $crate::protocols::typing::TypingState);
        smithay::reexports::wayland_server::delegate_dispatch!($(@< $( $lt $( : $clt $(+ $dlt )* )? ),+ >)? $ty: [
            $crate::protocols::typing::TrindleTypeV1: ()
        ] => $crate::protocols::typing::TypingState);
    };
}
