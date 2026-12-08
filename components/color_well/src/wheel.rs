//! La rueda de color: el tono gira y la saturación crece desde el centro.

use std::sync::Arc;

use dokka_scene::Bitmap;

use crate::color::ColorValue;

/// La rueda como imagen de `side` píxeles con el brillo pedido. Guárdala y
/// vuelve a crearla solo cuando cambie el brillo.
pub fn color_wheel(side: u32, brightness: f32) -> Arc<Bitmap> {
    let radius = side as f32 / 2.0;
    let mut pixels = Vec::with_capacity(side as usize * side as usize * 4);
    for y in 0..side {
        for x in 0..side {
            let (dx, dy) = (x as f32 + 0.5 - radius, y as f32 + 0.5 - radius);
            let distance = dx.hypot(dy);
            // El borde se suaviza en un píxel.
            let alpha = (radius - distance).clamp(0.0, 1.0);
            let color = ColorValue {
                hue: (-dy).atan2(dx) / std::f32::consts::TAU,
                saturation: (distance / radius).min(1.0),
                brightness,
                alpha: 1.0,
            }
            .to_color();
            let faded = |c: u8| (f32::from(c) * alpha).round() as u8;
            pixels.extend_from_slice(&[
                faded(color.blue),
                faded(color.green),
                faded(color.red),
                faded(255),
            ]);
        }
    }
    Arc::new(Bitmap {
        width: side,
        height: side,
        pixels,
    })
}
