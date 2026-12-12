//! La presentación de Spotlight: una tarjeta bajo la barra que explica en tres líneas qué es y
//! para qué sirve, con un botón «Continuar». Es el equivalente de la introducción que macOS
//! Tahoe muestra la primera vez, sin los atajos de teclado.

use dokka_scene::{Color, Divider, Icon, Panel, Rect, Text, TextAlign};
use dokka_search_field::search_magnifier_at;
use dokka_theme::Theme;

use crate::layout::BAR_HEIGHT;
use crate::view::{faded, panel, reveal, text};
use crate::{SpotlightCategory, SpotlightIcons};

/// Alto de la tarjeta con la presentación (barra incluida).
pub(crate) const INTRO_HEIGHT: f32 = 342.0;
const FIRST_TOP: f32 = BAR_HEIGHT + 28.0;
const BLOCK_PITCH: f32 = 66.0;
const ICON_BOX: f32 = 40.0;
const SIDE_INSET: f32 = 56.0;
const BUTTON_WIDTH: f32 = 100.0;
const BUTTON_HEIGHT: f32 = 32.0;
const BUTTON_BOTTOM: f32 = 24.0;

/// Lo que explica cada bloque: categoría del icono, título y línea de apoyo.
const BLOCKS: [(SpotlightCategory, &str, &str); 3] = [
    (
        SpotlightCategory::Apps,
        "Encuentra lo que buscas",
        "Apps, archivos y personas desde una sola barra.",
    ),
    (
        SpotlightCategory::Actions,
        "Ejecuta acciones",
        "Lanza acciones de tus apps sin abrirlas.",
    ),
    (
        SpotlightCategory::Files,
        "Acota la búsqueda",
        "Filtra por Apps, Archivos, Personas o Acciones.",
    ),
];

/// El botón «Continuar», centrado abajo.
pub(crate) fn button(bounds: Rect) -> Rect {
    Rect {
        x: bounds.x + (bounds.width - BUTTON_WIDTH) / 2.0,
        y: bounds.y + INTRO_HEIGHT - BUTTON_BOTTOM - BUTTON_HEIGHT,
        width: BUTTON_WIDTH,
        height: BUTTON_HEIGHT,
    }
}

/// Lo que se añade a la tarjeta.
#[derive(Default)]
pub(crate) struct Intro {
    pub(crate) flat: Vec<Panel>,
    pub(crate) texts: Vec<Text>,
    pub(crate) icons: Vec<Icon>,
    pub(crate) dividers: Vec<Divider>,
}

/// La línea, los tres bloques y el botón. `height` es el alto actual de la tarjeta: con ella
/// creciendo o encogiéndose, cada pieza aparece cuando ya cabe.
pub(crate) fn build(
    theme: &Theme,
    drawings: &SpotlightIcons,
    bounds: Rect,
    height: f32,
    hovered_button: bool,
) -> Intro {
    let mut intro = Intro::default();
    let bottom = bounds.y + height;
    intro.dividers.push(Divider {
        bounds: Rect {
            x: bounds.x + 16.0,
            y: bounds.y + BAR_HEIGHT,
            width: bounds.width - 32.0,
            height: 1.0,
        },
        color: theme.tray.circle,
    });
    for (index, (category, title, detail)) in BLOCKS.into_iter().enumerate() {
        let top = bounds.y + FIRST_TOP + index as f32 * BLOCK_PITCH;
        let area = Rect {
            x: bounds.x + 40.0,
            y: top,
            width: bounds.width - 80.0,
            height: ICON_BOX,
        };
        let shown = reveal(area, bottom);
        if shown <= 0.0 {
            continue;
        }
        let tile = Rect {
            width: ICON_BOX,
            ..area
        };
        intro
            .flat
            .push(panel(tile, 12.0, faded(theme.tray.circle, shown)));
        if shown >= 0.5 {
            intro.icons.push(search_magnifier_at(
                theme.tray.text,
                tile.x + 10.0,
                tile.y + 10.0,
                20.0,
                drawings.category(category),
            ));
        }
        let x = area.x + SIDE_INSET;
        let mut heading = text(x, top + 10.0, title, 15.0, faded(theme.tray.text, shown));
        heading.is_bold = true;
        intro.texts.push(heading);
        intro.texts.push(text(
            x,
            top + 31.0,
            detail,
            13.0,
            faded(theme.tray.secondary, shown),
        ));
    }
    let area = button(bounds);
    let shown = reveal(area, bottom);
    if shown > 0.0 {
        let blue = if hovered_button {
            theme.updates.accent_hover
        } else {
            theme.updates.accent
        };
        intro
            .flat
            .push(panel(area, area.height / 2.0, faded(blue, shown)));
        let mut label = text(
            area.x + area.width / 2.0,
            area.y + area.height / 2.0,
            "Continuar",
            14.0,
            faded(Color::rgba(255, 255, 255, 255), shown),
        );
        label.align = TextAlign::Center;
        label.is_bold = true;
        intro.texts.push(label);
    }
    intro
}
