//! Posiciones del menú, compartidas por el dibujo y el hit.

use dokka_scene::{Rect, Size};
use dokka_switch::switch_touch;
use dokka_theme::settings;

use crate::NetworkPanelData;
use crate::rows::{Row, rows};

/// Radio de las esquinas del menú.
pub const NETWORK_PANEL_RADIUS: f32 = 20.0;

pub(crate) const WIDTH: f32 = 308.0;
/// Margen arriba y abajo.
const PAD: f32 = 6.0;
/// Margen de los textos a los lados.
pub(crate) const SIDE: f32 = 14.0;
/// Diámetro del círculo de cada red y su separación del nombre.
pub(crate) const CIRCLE: f32 = 26.0;
pub(crate) const CIRCLE_GAP: f32 = 8.0;

/// Cada fila con la zona que ocupa dentro de `bounds`.
pub(crate) fn placed(bounds: Rect, data: &NetworkPanelData) -> Vec<(Row, Rect)> {
    let mut y = bounds.y + PAD;
    rows(data)
        .into_iter()
        .map(|row| {
            let area = Rect {
                x: bounds.x,
                y,
                width: bounds.width,
                height: row.height(data),
            };
            y += area.height;
            (row, area)
        })
        .collect()
}

/// Tamaño del menú: crece con las redes que muestre.
pub fn network_size(data: &NetworkPanelData) -> Size {
    Size {
        width: WIDTH,
        height: PAD * 2.0 + rows(data).iter().map(|row| row.height(data)).sum::<f32>(),
    }
}

/// Dónde va el interruptor del Wi-Fi.
pub fn network_switch_touch(bounds: Rect) -> Rect {
    let header = Rect {
        x: bounds.x,
        y: bounds.y + PAD,
        // `switch_touch` deja su propio margen: se compensa para alinearlo.
        width: bounds.width - SIDE + settings::CONTENT_PADDING,
        height: Row::Header.height(&NetworkPanelData::default()),
    };
    switch_touch(header)
}
