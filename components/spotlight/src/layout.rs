//! Dónde va cada cosa.

use dokka_liquid::{Bud, Budding, budding};
use dokka_scene::Rect;
use dokka_theme::search as measures;

use crate::{SpotlightCategory, SpotlightProps};

pub(crate) const BAR_HEIGHT: f32 = measures::SEARCH_HEIGHT;
/// Aire entre la barra y los accesos, y entre ellos.
const CIRCLE_GAP: f32 = 10.0;
/// Franja de las etiquetas y alto de cada una.
pub(crate) const CHIPS_HEIGHT: f32 = 48.0;
const CHIP_HEIGHT: f32 = 30.0;
const CHIP_GAP: f32 = 8.0;
pub(crate) const ROW_HEIGHT: f32 = 52.0;
pub(crate) const MAX_ROWS: usize = 6;
pub(crate) const BOTTOM: f32 = 8.0;

/// Con algo escrito o una categoría elegida se ven los resultados.
pub(crate) fn showing_results(props: &SpotlightProps) -> bool {
    !props.query.is_empty() || props.category.is_some()
}

/// La barra y los accesos que brotan de ella.
pub(crate) fn buttons(bounds: Rect, bud: &Bud) -> Budding {
    let bar = Rect {
        height: BAR_HEIGHT,
        ..bounds
    };
    budding(bar, SpotlightCategory::ALL.len(), CIRCLE_GAP, bud)
}

/// La etiqueta número `index`.
pub(crate) fn chip(bounds: Rect, index: usize) -> Rect {
    // Anchos para "Apps", "Archivos", "Personas" y "Acciones".
    const WIDTHS: [f32; 4] = [78.0, 102.0, 106.0, 104.0];
    let before: f32 = WIDTHS.iter().take(index).map(|w| w + CHIP_GAP).sum();
    Rect {
        x: bounds.x + 14.0 + before,
        y: bounds.y + BAR_HEIGHT + (CHIPS_HEIGHT - CHIP_HEIGHT) / 2.0,
        width: WIDTHS.get(index).copied().unwrap_or_default(),
        height: CHIP_HEIGHT,
    }
}

/// La fila de resultado número `index`.
pub(crate) fn row(bounds: Rect, index: usize) -> Rect {
    Rect {
        x: bounds.x + 6.0,
        y: bounds.y + BAR_HEIGHT + CHIPS_HEIGHT + index as f32 * ROW_HEIGHT,
        width: bounds.width - 12.0,
        height: ROW_HEIGHT - 2.0,
    }
}
