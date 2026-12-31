//! What a screen of the rig really shows, pixel by pixel.

use smithay::backend::allocator::Fourcc;
use smithay::backend::renderer::{damage::OutputDamageTracker, pixman::PixmanRenderer, Bind, ExportMem, Offscreen};
use smithay::output::Output;
use smithay::reexports::pixman::Image;
use smithay::utils::{Buffer, Rectangle, Size};

use super::Rig;

#[derive(PartialEq)]
pub struct Shot {
    pub w: i32,
    pub h: i32,
    bytes: Vec<u8>,
}

impl Shot {
    pub fn at(&self, x: i32, y: i32) -> [u8; 3] {
        let i = ((y * self.w + x) * 4) as usize;
        [self.bytes[i], self.bytes[i + 1], self.bytes[i + 2]]
    }
}

pub struct Kept {
    renderer: PixmanRenderer,
    picture: Image<'static, 'static>,
    damage: OutputDamageTracker,
    drawn: bool,
}

impl Kept {
    pub fn new(output: &Output) -> Kept {
        let mut renderer = PixmanRenderer::new().expect("the processor's renderer");
        let picture = renderer.create_buffer(Fourcc::Argb8888, pixels_of(output)).expect("a picture");
        Kept { renderer, picture, damage: OutputDamageTracker::from_output(output), drawn: false }
    }

    pub fn shot(&mut self, rig: &Rig, output: &Output) -> Shot {
        let size = pixels_of(output);
        let mut target = self.renderer.bind(&mut self.picture).expect("the picture to draw on");
        let age = usize::from(self.drawn);
        crate::render::render_output(output, &rig.state.space, Vec::new(), &mut self.renderer, &mut target, &mut self.damage, age, &rig.state.session_lock)
            .expect("the screen drawn");
        self.drawn = true;
        let mapping = self.renderer.copy_framebuffer(&target, Rectangle::from_size(size), Fourcc::Argb8888).expect("the pixels");
        let bytes = self.renderer.map_texture(&mapping).expect("the pixels to read").to_vec();
        Shot { w: size.w, h: size.h, bytes }
    }
}

fn pixels_of(output: &Output) -> Size<i32, Buffer> {
    let mode = output.current_mode().expect("a mode").size;
    (mode.w, mode.h).into()
}

impl Rig {
    pub fn shot(&self, output: &Output) -> Shot {
        Kept::new(output).shot(self, output)
    }
}
