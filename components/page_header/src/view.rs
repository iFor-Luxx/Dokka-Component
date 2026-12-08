use std::sync::Arc;

use dokka_button::{RoundButtonProps, RoundGlyph, round_button, round_button_side};
use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

/// Lo que cuenta la cabecera.
#[derive(Debug, Clone)]
pub struct PageHeader<'a> {
    /// Color del azulejo.
    pub color: Color,
    /// Dibujo sobre el azulejo.
    pub glyph: Arc<Drawing>,
    /// Título.
    pub title: &'a str,
    /// Dos líneas de ayuda; la segunda puede ir vacía.
    pub help: [&'a str; 2],
    /// La X de la esquina, con su estado; `None` si la cabecera no se puede
    /// cerrar. Ocultarla al pulsarla es cosa de tu aplicación.
    pub close: Option<RoundButtonProps>,
}

/// Piezas que hay que pintar, en este orden.
#[derive(Debug, Clone)]
pub struct PageHeaderParts {
    /// Tarjeta y azulejo.
    pub panels: [Panel; 2],
    /// Dibujo del azulejo.
    pub icon: Icon,
    /// Título y ayudas.
    pub texts: Vec<Text>,
    /// El botón redondo de cerrar: se pinta lo último.
    pub close: Option<(Panel, Icon)>,
}

/// Alto de la tarjeta.
pub fn page_header_height() -> f32 {
    measures::GENERAL_HEADER_HEIGHT
}

/// Del borde de la tarjeta a la X.
const CLOSE_INSET: f32 = 10.0;

/// Dónde va la X de una cabecera con su esquina en (`x`, `y`): arriba a la
/// derecha. Úsalo con `round_button_hit` para saber si se pulsó.
pub fn page_header_close_bounds(x: f32, y: f32, width: f32) -> Rect {
    let side = round_button_side();
    Rect {
        x: x + width - CLOSE_INSET - side,
        y: y + CLOSE_INSET,
        width: side,
        height: side,
    }
}

/// La cabecera con su esquina en (`x`, `y`) y el ancho dado.
pub fn page_header(
    theme: &Theme,
    x: f32,
    y: f32,
    width: f32,
    header: &PageHeader<'_>,
) -> PageHeaderParts {
    let center = x + width / 2.0;
    let side = measures::GENERAL_HEADER_BADGE_SIDE;
    let tile_top = y + measures::GENERAL_HEADER_PAD;
    let card = Panel {
        bounds: Rect {
            x,
            y,
            width,
            height: measures::GENERAL_HEADER_HEIGHT,
        },
        corner_radius: measures::CARD_RADIUS,
        border_width: measures::CARD_BORDER_WIDTH,
        tint: theme.settings.card,
        border: theme.settings.card_border,
    };
    let tile = Panel {
        bounds: Rect {
            x: center - side / 2.0,
            y: tile_top,
            width: side,
            height: side,
        },
        corner_radius: measures::GENERAL_HEADER_BADGE_RADIUS,
        border_width: 0.0,
        tint: header.color,
        border: header.color,
    };
    let glyph_side = measures::GENERAL_GEAR_SIDE;
    let icon = Icon {
        x: center - glyph_side / 2.0,
        y: tile_top + (side - glyph_side) / 2.0,
        side: glyph_side,
        image: Some(IconImage::Drawing(Arc::clone(&header.glyph))),
        placeholder: theme.settings.row_text_selected,
        placeholder_radius: 0.0,
    };
    let title_y =
        tile_top + side + measures::GENERAL_HEADER_GAP + measures::GENERAL_HEADER_TITLE_SIZE / 2.0;
    let first_y = title_y
        + measures::GENERAL_HEADER_TITLE_SIZE / 2.0
        + measures::GENERAL_HEADER_GAP
        + measures::GENERAL_HEADER_SUBTITLE_SIZE / 2.0;
    let second_y =
        first_y + measures::GENERAL_HEADER_SUBTITLE_SIZE + measures::GENERAL_HEADER_HELP_GAP;
    let [first, second] = header.help;
    let line = |content: &str, center_y, size, is_bold, color| Text {
        x: center,
        center_y,
        content: content.to_owned(),
        size,
        is_bold,
        color,
        align: TextAlign::Center,
    };
    let help = measures::GENERAL_HEADER_SUBTITLE_SIZE;
    let texts = vec![
        line(
            header.title,
            title_y,
            measures::GENERAL_HEADER_TITLE_SIZE,
            true,
            theme.settings.row_text,
        ),
        line(first, first_y, help, false, theme.settings.card_text),
        line(second, second_y, help, false, theme.settings.card_text),
    ];
    let close = header.close.map(|props| {
        let props = RoundButtonProps {
            glyph: RoundGlyph::Close,
            ..props
        };
        round_button(theme, page_header_close_bounds(x, y, width), &props)
    });
    PageHeaderParts {
        panels: [card, tile],
        icon,
        texts,
        close,
    }
}
