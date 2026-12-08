//! Carátulas de muestra, dibujadas aquí: un cielo con un sol y dos lomas.

use std::sync::Arc;

use dokka_scene::Bitmap;

/// Lados: para la carátula grande y para las miniaturas.
pub(crate) const LARGE: u32 = 640;
pub(crate) const SMALL: u32 = 128;

type Rgb = [f32; 3];

fn mix(from: Rgb, to: Rgb, amount: f32) -> Rgb {
    let amount = amount.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| from[i] + (to[i] - from[i]) * amount)
}

/// Cubre de 0 a 1 el borde de una forma, para suavizarlo.
fn edge(distance: f32, side: u32) -> f32 {
    (0.5 - distance * side as f32).clamp(0.0, 1.0)
}

/// `[cielo arriba, cielo abajo, sol, loma lejana, loma cercana]`.
pub(crate) fn art(colors: [Rgb; 5], side: u32) -> Arc<Bitmap> {
    let [top, bottom, sun, far, near] = colors;
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    for row in 0..side {
        for column in 0..side {
            let x = column as f32 / side as f32;
            let y = row as f32 / side as f32;
            let mut color = mix(top, bottom, y * 1.4);
            let from_sun = (x - 0.66).hypot(y - 0.3);
            // Halo suave y disco.
            color = mix(color, sun, (1.0 - from_sun / 0.4).max(0.0).powi(2) * 0.6);
            color = mix(color, sun, edge(from_sun - 0.13, side));
            let back = 0.56 + 0.09 * (x * 7.0 + 0.6).sin() + 0.03 * (x * 17.0).sin();
            color = mix(color, far, edge(back - y, side));
            let front = 0.72 + 0.1 * (x * 5.0 + 3.4).sin() + 0.02 * (x * 23.0).sin();
            let shade = mix(near, far, (y - front) * 1.6);
            color = mix(color, shade, edge(front - y, side));
            let [red, green, blue] = color.map(|c| c.round() as u8);
            pixels.extend_from_slice(&[blue, green, red, 255]);
        }
    }
    Arc::new(Bitmap {
        width: side,
        height: side,
        pixels,
    })
}
