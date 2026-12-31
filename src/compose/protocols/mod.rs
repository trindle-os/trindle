//! Wayland protocols Trindle's own programs need that Smithay does not carry.

pub mod fill;
pub mod night;
pub mod image_capture;
pub mod input_capture;
pub mod layouts;
pub mod own_press;
pub mod screens;
pub mod typing;
pub mod unlock;
pub mod output_power;
pub mod virtual_pointer;
pub mod windows;
pub mod workspaces;

use smithay::reexports::wayland_server::Client;

pub struct Filtered {
    filter: Box<dyn for<'c> Fn(&'c Client) -> bool + Send + Sync>,
}

impl Filtered {
    pub fn new(filter: impl for<'c> Fn(&'c Client) -> bool + Send + Sync + 'static) -> Self {
        Filtered { filter: Box::new(filter) }
    }

    pub fn can_view(&self, client: &Client) -> bool {
        (self.filter)(client)
    }
}

#[cfg(test)]
mod tests;
