//! A QR code drawn module by module, dark on a white square with its quiet zone, as an authenticator app reads it.

use crate::settings::ui::Msg;
use crate::toolkit::widget::{drawing, Node};

const QUIET: usize = 4;
const SIDE: f32 = 176.0;

pub fn modules(text: &str) -> Option<(usize, Vec<bool>)> {
    let code = qrcode::QrCode::new(text.as_bytes()).ok()?;
    Some((code.width(), code.to_colors().into_iter().map(|c| c == qrcode::Color::Dark).collect()))
}

pub fn view(text: &str) -> Option<Node<Msg>> {
    let (across, dark) = modules(text)?;
    let whole = (across + 2 * QUIET) as f32;
    Some(drawing((SIDE, SIDE), "", move |canvas, _| {
        let k = canvas.width().min(canvas.height()) as f32 / whole;
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(255, 255, 255, 255);
        if let Some(all) = tiny_skia::Rect::from_xywh(0.0, 0.0, whole * k, whole * k) {
            canvas.fill_rect(all, &paint, tiny_skia::Transform::identity(), None);
        }
        paint.set_color_rgba8(0, 0, 0, 255);
        for (i, _) in dark.iter().enumerate().filter(|(_, d)| **d) {
            let (x, y) = ((i % across + QUIET) as f32 * k, (i / across + QUIET) as f32 * k);
            if let Some(r) = tiny_skia::Rect::from_xywh(x, y, k + 0.5, k + 0.5) {
                canvas.fill_rect(r, &paint, tiny_skia::Transform::identity(), None);
            }
        }
    }).called("QR code"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_is_drawn_as_a_square_of_modules_with_the_finder_corners() {
        let (across, dark) = modules(&trindle_shared::phone_code::link(b"12345678901234567890", "john-laptop")).unwrap();
        assert!(across >= 21 && (across - 21) % 4 == 0, "a QR version's width: {across}");
        assert_eq!(dark.len(), across * across);
        assert!(dark[..7].iter().all(|d| *d), "the top left finder's first row is solid");
        assert!(dark[across - 7..across].iter().all(|d| *d), "and the top right's");
        assert!(dark.iter().any(|d| !*d));
    }
}
