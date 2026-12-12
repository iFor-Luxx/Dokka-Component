use std::sync::Arc;

use dokka_scene::{
    Color, Drawing, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Shape, Text, TextAlign,
};
use dokka_theme::Theme;

use crate::layout::{CHECK_COLUMN, PADDING};
use crate::{DROPDOWN_LIST_HEIGHT, DROPDOWN_LIST_RADIUS};

const TEXT_SIZE: f32 = 14.0;
/// Del borde de la casilla a su texto.
const TEXT_INSET: f32 = 12.0;
const BUTTON_RADIUS: f32 = 10.0;
/// El cuadro de las dos flechas.
const INDICATOR_SIDE: f32 = 22.0;
const INDICATOR_INSET: f32 = 5.0;
const HIGHLIGHT_RADIUS: f32 = 10.0;
const ACCENT: Color = Color::rgba(0, 122, 255, 255);
const WHITE: Color = Color::rgba(255, 255, 255, 255);
const CLEAR: Color = Color::rgba(0, 0, 0, 0);

/// Lo que muestra el menú abierto.
#[derive(Debug, Clone, Copy, Default)]
pub struct DropdownListProps<'a> {
    /// Las opciones.
    pub options: &'a [&'a str],
    /// La elegida: lleva la marca.
    pub selected: usize,
    /// La que está bajo el cursor o el teclado.
    pub highlighted: Option<usize>,
}

fn faded(color: Color, alpha: u8) -> Color {
    Color { alpha, ..color }
}

fn panel(bounds: Rect, radius: f32, tint: Color, border: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: if border.alpha == 0 { 0.0 } else { 1.0 },
        tint,
        border,
    }
}

fn label(x: f32, center_y: f32, content: &str, color: Color) -> Text {
    Text {
        x,
        center_y,
        content: content.to_owned(),
        size: TEXT_SIZE,
        is_bold: false,
        color,
        align: TextAlign::Left,
    }
}

fn icon(x: f32, y: f32, side: f32, shapes: Vec<Shape>) -> Icon {
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(Drawing { shapes }))),
        placeholder: CLEAR,
        placeholder_radius: 0.0,
    }
}

/// Trazos seguidos por estos puntos, en un lienzo de 100×100.
fn strokes(points: &[(f32, f32)], width: f32, color: Color) -> impl Iterator<Item = Shape> {
    points.windows(2).filter_map(move |pair| match pair {
        [from, to] => Some(Shape::Line {
            from: *from,
            to: *to,
            width,
            color,
        }),
        _ => None,
    })
}

fn overlay(panel: Panel) -> Overlay {
    Overlay {
        panel,
        highlight: None,
        tiles: Vec::new(),
        panel_shadow: Some(dokka_scene::DROP_SHADOW),
        tile_shadow: None,
        lift_shadow: None,
        glass: Some(dokka_glass::presets::DROP),
        tile_glass: None,
        pill: None,
        flat_panels: Vec::new(),
        dividers: Vec::new(),
        cursors: Vec::new(),
        dots: Vec::new(),
        pointer: None,
        texts: Vec::new(),
        icons: Vec::new(),
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
        liquid: Vec::new(),
        fused: Vec::new(),
        content_clip: None,
    }
}

/// La casilla cerrada: el valor y, a la derecha, las flechas arriba y abajo.
pub fn dropdown_list_button(theme: &Theme, bounds: Rect, value: &str, hovered: bool) -> Overlay {
    let mut tint = theme.menu.background;
    if hovered {
        tint.alpha = tint.alpha.saturating_add(40);
    }
    let mut button = overlay(panel(bounds, BUTTON_RADIUS, tint, theme.menu.border));
    let middle = bounds.y + bounds.height / 2.0;
    let indicator = Rect {
        x: bounds.x + bounds.width - INDICATOR_INSET - INDICATOR_SIDE,
        y: middle - INDICATOR_SIDE / 2.0,
        width: INDICATOR_SIDE,
        height: INDICATOR_SIDE,
    };
    let box_tint = faded(theme.menu.text, 24);
    button.highlight = Some(panel(indicator, 7.0, box_tint, CLEAR));
    let color = theme.menu.text;
    let up = [(32.0, 38.0), (50.0, 21.0), (68.0, 38.0)];
    let down = [(32.0, 62.0), (50.0, 79.0), (68.0, 62.0)];
    let chevrons = strokes(&up, 9.0, color)
        .chain(strokes(&down, 9.0, color))
        .collect();
    button
        .icons
        .push(icon(indicator.x, indicator.y, INDICATOR_SIDE, chevrons));
    button
        .texts
        .push(label(bounds.x + TEXT_INSET, middle, value, color));
    button
}

/// El menú abierto en `bounds`.
pub fn dropdown_list_menu(theme: &Theme, bounds: Rect, props: &DropdownListProps) -> Overlay {
    let mut menu = overlay(panel(
        bounds,
        DROPDOWN_LIST_RADIUS,
        theme.menu.background,
        theme.menu.border,
    ));
    let left = bounds.x + CHECK_COLUMN + TEXT_INSET;
    for (index, option) in props.options.iter().enumerate() {
        let row = Rect {
            x: bounds.x + PADDING,
            y: bounds.y + PADDING + index as f32 * DROPDOWN_LIST_HEIGHT,
            width: bounds.width - PADDING * 2.0,
            height: DROPDOWN_LIST_HEIGHT,
        };
        let middle = row.y + row.height / 2.0;
        let lit = props.highlighted == Some(index);
        let color = if lit { WHITE } else { theme.menu.text };
        if lit {
            menu.highlight = Some(panel(row, HIGHLIGHT_RADIUS, ACCENT, CLEAR));
        }
        if index == props.selected {
            let tick = [(18.0, 54.0), (40.0, 76.0), (84.0, 26.0)];
            let side = 13.0;
            menu.icons.push(icon(
                row.x + 7.0,
                middle - side / 2.0,
                side,
                strokes(&tick, 12.0, color).collect(),
            ));
        }
        menu.texts.push(label(left, middle, option, color));
    }
    menu
}
