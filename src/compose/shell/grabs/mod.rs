// Origin: began from anvil, Smithay's example compositor (MIT, Copyright (c) 2017 Victor Berger and Victoria Brekenfeld), changed by Trindle. Licence text: THIRD-PARTY.txt.
//! The pointer and touch grabs that move and resize windows and hold presses on panels.

mod layer;
mod move_grab;
mod resize;
mod resize_touch;

pub use layer::LayerClickGrab;
pub use move_grab::{PointerMoveSurfaceGrab, TouchMoveSurfaceGrab};
pub use resize::{ResizeEdge, ResizeState};
pub use resize_touch::TouchResizeSurfaceGrab;
