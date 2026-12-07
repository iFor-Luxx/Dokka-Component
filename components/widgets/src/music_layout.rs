//! Dónde va cada cosa en cada tamaño; lo comparten el dibujo y los toques.

use crate::{WIDGET_MARGIN, WidgetSize};
use dokka_scene::Rect;

/// Botón pulsado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicHit {
    /// Canción anterior.
    Previous,
    /// Reproducir o pausar.
    PlayPause,
    /// Canción siguiente.
    Next,
}

pub(crate) const BUTTONS: [MusicHit; 3] = [MusicHit::Previous, MusicHit::PlayPause, MusicHit::Next];

pub(crate) struct Layout {
    pub(crate) art: Rect,
    /// Izquierda, altura del título y ancho del texto.
    pub(crate) title: (f32, f32, f32),
    pub(crate) centered: bool,
    /// Barra de avance, si cabe.
    pub(crate) progress: Option<Rect>,
    /// Centro de los botones y separación entre ellos.
    pub(crate) controls: (f32, f32, f32),
}

pub(crate) fn layout(bounds: Rect, size: WidgetSize) -> Layout {
    let rect = |x: f32, y: f32, width: f32, height: f32| Rect {
        x: bounds.x + x,
        y: bounds.y + y,
        width,
        height,
    };
    match size {
        WidgetSize::Small => Layout {
            art: rect(WIDGET_MARGIN, 16.0, 62.0, 62.0),
            title: (bounds.x + WIDGET_MARGIN, bounds.y + 94.0, 128.0),
            centered: false,
            progress: None,
            controls: (bounds.x + bounds.width / 2.0, bounds.y + 141.0, 42.0),
        },
        WidgetSize::Medium => Layout {
            art: rect(WIDGET_MARGIN, 18.0, 128.0, 128.0),
            title: (bounds.x + 162.0, bounds.y + 38.0, 164.0),
            centered: false,
            progress: Some(rect(162.0, 82.0, 164.0, 5.0)),
            controls: (bounds.x + 244.0, bounds.y + 122.0, 50.0),
        },
        WidgetSize::Large => Layout {
            art: rect(77.0, 20.0, 190.0, 190.0),
            title: (bounds.x + bounds.width / 2.0, bounds.y + 232.0, 308.0),
            centered: true,
            progress: Some(rect(WIDGET_MARGIN, 274.0, 308.0, 5.0)),
            controls: (bounds.x + bounds.width / 2.0, bounds.y + 310.0, 70.0),
        },
    }
}

/// El botón que hay en (`x`, `y`), si lo hay.
pub fn music_widget_hit(bounds: Rect, size: WidgetSize, x: f32, y: f32) -> Option<MusicHit> {
    let (center, middle, gap) = layout(bounds, size).controls;
    BUTTONS.into_iter().enumerate().find_map(|(index, button)| {
        let at = center + (index as f32 - 1.0) * gap;
        ((x - at).abs() <= gap / 2.0 && (y - middle).abs() <= 18.0).then_some(button)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_button_plays() {
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 164.0,
            height: 164.0,
        };
        let hit = |x| music_widget_hit(bounds, WidgetSize::Small, x, 141.0);
        assert_eq!(hit(82.0), Some(MusicHit::PlayPause));
        assert_eq!(hit(40.0), Some(MusicHit::Previous));
        assert_eq!(hit(124.0), Some(MusicHit::Next));
        assert_eq!(hit(5.0), None);
    }
}
