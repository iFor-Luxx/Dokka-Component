use std::sync::Arc;

use dokka_liquid::{Bud, Droplet, Neck};
use dokka_scene::{
    Color, Divider, Drawing, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Shadow, Shape,
    Size, Text, TextAlign, TextCursor,
};
use dokka_search_field::{search_label_at, search_magnifier_at, text_cursor};
use dokka_theme::{Theme, search as measures};

use crate::intro::{self, INTRO_HEIGHT};
use crate::layout::{self, BAR_HEIGHT, BOTTOM, CHIPS_HEIGHT, MAX_ROWS, ROW_HEIGHT};
use crate::{
    SpotlightCategory, SpotlightHit, SpotlightIcons, SpotlightProps, spotlight_completion,
};

const CARD_RADIUS: f32 = 26.0;
/// Cuánto puede faltarle de ancho a la tarjeta para dibujar ya su contenido.
const NARROW: f32 = 16.0;
/// Parte de una pieza que tiene que caber en la tarjeta para empezar a verse.
const SHOW_FROM: f32 = 0.7;
const ROW_RADIUS: f32 = 16.0;
const RIGHT_ICON: f32 = 20.0;

/// Tamaño que ocupa ahora: solo la barra, o la tarjeta de resultados.
pub fn spotlight_size(props: &SpotlightProps) -> Size {
    let height = if props.intro {
        INTRO_HEIGHT
    } else if layout::showing_results(props) {
        let rows = props.results.len().clamp(1, MAX_ROWS) as f32;
        BAR_HEIGHT + CHIPS_HEIGHT + rows * ROW_HEIGHT + BOTTOM
    } else {
        BAR_HEIGHT
    };
    Size {
        width: measures::WIDTH,
        height,
    }
}

pub(crate) fn panel(bounds: Rect, corner_radius: f32, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius,
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

fn glass(theme: &Theme, bounds: Rect, corner_radius: f32) -> Panel {
    Panel {
        bounds,
        corner_radius,
        border_width: measures::RESULTS_BORDER_WIDTH,
        tint: theme.tray.tile,
        border: theme.tray.tile_border,
    }
}

pub(crate) fn text(x: f32, center_y: f32, content: &str, size: f32, color: Color) -> Text {
    Text {
        x,
        center_y,
        content: content.to_owned(),
        size,
        is_bold: false,
        color,
        align: TextAlign::Left,
    }
}

/// Lo que se pinta, pieza a pieza.
struct Parts {
    tiles: Vec<Panel>,
    flat: Vec<Panel>,
    texts: Vec<Text>,
    icons: Vec<Icon>,
    dividers: Vec<Divider>,
}

/// El buscador con su esquina en `bounds` (usa su `x`, `y` y ancho). Las piezas
/// de cristal van en `tiles`.
pub fn spotlight_panel(
    theme: &Theme,
    drawings: &SpotlightIcons,
    bounds: Rect,
    props: &SpotlightProps,
) -> Overlay {
    let mut size = spotlight_size(props);
    if props.height > 0.0 {
        size.height = props.height.max(BAR_HEIGHT);
    }
    // Sigue siendo tarjeta mientras no termine de encogerse.
    let open = props.intro || layout::showing_results(props) || size.height > BAR_HEIGHT + 1.0;
    let budding = layout::buttons(bounds, &props.buttons);
    let field = budding.capsule;
    let mut parts = Parts {
        tiles: Vec::new(),
        flat: Vec::new(),
        texts: Vec::new(),
        icons: Vec::new(),
        dividers: Vec::new(),
    };
    if open {
        // Los accesos que queden fuera se funden en ella: se ensancha con ellos.
        let card = Rect {
            width: field.width,
            height: size.height,
            ..bounds
        };
        parts.tiles.push(glass(theme, card, CARD_RADIUS));
        if props.intro {
            presentation(theme, drawings, bounds, size.height, props, &mut parts);
        } else {
            results(theme, drawings, bounds, size.height, props, &mut parts);
        }
    } else {
        parts.tiles.push(glass(theme, field, BAR_HEIGHT / 2.0));
    }
    buttons(theme, drawings, &budding.droplets, props, &mut parts);
    let cursor = field_row(theme, drawings, field, props, &mut parts);
    Overlay {
        panel: panel(
            Rect {
                height: size.height,
                ..bounds
            },
            CARD_RADIUS,
            theme.tray.clear,
        ),
        tiles: parts.tiles,
        panel_shadow: Some(dokka_scene::DROP_SHADOW),
        tile_shadow: Some(Shadow {
            color: theme.tray.shadow,
            blur: measures::SHADOW_BLUR,
            offset: (0.0, measures::SHADOW_OFFSET_Y),
        }),
        lift_shadow: None,
        glass: Some(dokka_glass::presets::DROP),
        tile_glass: Some(dokka_glass::presets::DROP),
        pill: None,
        highlight: None,
        flat_panels: parts.flat,
        dividers: parts.dividers,
        cursors: vec![cursor],
        dots: Vec::new(),
        pointer: None,
        texts: parts.texts,
        icons: parts.icons,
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

/// Los cuellos líquidos que unen ahora la barra y sus accesos; quien pinta los
/// funde con las piezas de `tiles`.
pub fn spotlight_necks(bounds: Rect, props: &SpotlightProps) -> Vec<Neck> {
    layout::buttons(bounds, &props.buttons).necks
}

/// Los accesos redondos que han salido de la barra.
fn buttons(
    theme: &Theme,
    drawings: &SpotlightIcons,
    droplets: &[Droplet],
    props: &SpotlightProps,
    parts: &mut Parts,
) {
    for (category, droplet) in SpotlightCategory::ALL.into_iter().zip(droplets) {
        let area = droplet.bounds;
        if area.width <= 0.0 {
            continue;
        }
        parts.tiles.push(glass(theme, area, area.height / 2.0));
        if props.hovered == Some(category) {
            parts
                .flat
                .push(panel(area, area.height / 2.0, theme.tray.hover));
        }
        if droplet.shown <= 0.0 {
            continue;
        }
        let side = area.width * 0.4;
        let drawing = drawings.category(category);
        let ghost;
        let drawing = if droplet.shown < 1.0 {
            ghost = Arc::new(faded_drawing(drawing, droplet.shown));
            &ghost
        } else {
            drawing
        };
        parts.icons.push(search_magnifier_at(
            theme.tray.text,
            area.x + (area.width - side) / 2.0,
            area.y + (area.height - side) / 2.0,
            side,
            drawing,
        ));
    }
}

/// El mismo dibujo, transparentado para que aparezca poco a poco.
fn faded_drawing(drawing: &Drawing, amount: f32) -> Drawing {
    let mut copy = drawing.clone();
    for shape in &mut copy.shapes {
        match shape {
            Shape::RoundedRect { color, .. }
            | Shape::Circle { color, .. }
            | Shape::Line { color, .. }
            | Shape::Triangle { color, .. }
            | Shape::Text { color, .. }
            | Shape::Glyph { color, .. } => *color = faded(*color, amount),
        }
    }
    copy
}

/// Cuánto se ve ya algo dentro de la tarjeta que crece, de 0 a 1.
pub(crate) fn reveal(area: Rect, bottom: f32) -> f32 {
    let inside = (bottom - area.y) / area.height;
    ((inside - SHOW_FROM) / (1.0 - SHOW_FROM)).clamp(0.0, 1.0)
}

pub(crate) fn faded(color: Color, amount: f32) -> Color {
    Color {
        alpha: (f32::from(color.alpha) * amount) as u8,
        ..color
    }
}

/// Lupa, lo escrito, la propuesta de autocompletar y el cursor.
fn field_row(
    theme: &Theme,
    drawings: &SpotlightIcons,
    field: Rect,
    props: &SpotlightProps,
    parts: &mut Parts,
) -> TextCursor {
    let middle = field.y + field.height / 2.0;
    let text_x = field.x + measures::SEARCH_TEXT_INSET;
    parts.icons.push(search_magnifier_at(
        theme.tray.text,
        field.x + measures::SEARCH_ICON_INSET,
        field.y + (field.height - measures::SEARCH_ICON_SIDE) / 2.0,
        measures::SEARCH_ICON_SIDE,
        drawings.field(),
    ));
    let empty = props.query.is_empty();
    parts.texts.push(search_label_at(
        if empty {
            theme.tray.secondary
        } else {
            theme.tray.text
        },
        text_x,
        middle,
        if empty {
            measures::SEARCH_PLACEHOLDER
        } else {
            &props.query
        },
        measures::SEARCH_TEXT_SIZE,
    ));
    let shown = props
        .category
        .or_else(|| {
            props
                .results
                .get(props.highlighted.unwrap_or(0))
                .map(|item| item.category)
        })
        .filter(|_| layout::showing_results(props));
    if let Some(rest) = spotlight_completion(props) {
        let start = text_x + props.query_width;
        let area = Rect {
            x: start,
            y: middle - 13.0,
            width: props.completion_width,
            height: 26.0,
        };
        parts.flat.push(panel(area, 5.0, theme.tray.circle));
        let size = measures::SEARCH_TEXT_SIZE;
        parts
            .texts
            .push(text(start, middle, &rest, size, theme.tray.text));
        if let Some(category) = shown {
            parts.texts.push(text(
                start + props.completion_width + 4.0,
                middle,
                &format!("— {}", category.label()),
                size,
                theme.tray.secondary,
            ));
        }
    }
    if let Some(category) = shown {
        parts.icons.push(search_magnifier_at(
            theme.tray.text,
            field.x + field.width - RIGHT_ICON - 18.0,
            middle - RIGHT_ICON / 2.0,
            RIGHT_ICON,
            drawings.category(category),
        ));
    }
    text_cursor(TextCursor {
        text_x,
        center_y: middle,
        content: props.query.clone(),
        size: measures::SEARCH_TEXT_SIZE,
        is_bold: false,
        max_x: field.x + field.width - measures::SEARCH_TEXT_INSET,
        gap: measures::SEARCH_CURSOR_GAP,
        width: measures::SEARCH_CURSOR_WIDTH,
        height: measures::SEARCH_CURSOR_HEIGHT,
        color: theme.tray.text,
        visible: props.cursor_visible,
    })
}

/// La presentación: línea, tres bloques y «Continuar».
fn presentation(
    theme: &Theme,
    drawings: &SpotlightIcons,
    bounds: Rect,
    height: f32,
    props: &SpotlightProps,
    parts: &mut Parts,
) {
    let width = layout::buttons(bounds, &props.buttons).capsule.width;
    if height < BAR_HEIGHT + 4.0 || width < bounds.width - NARROW {
        return;
    }
    let built = intro::build(theme, drawings, bounds, height, props.intro_hovered);
    parts.flat.extend(built.flat);
    parts.texts.extend(built.texts);
    parts.icons.extend(built.icons);
    parts.dividers.extend(built.dividers);
}

/// La línea, las etiquetas y las filas.
fn results(
    theme: &Theme,
    drawings: &SpotlightIcons,
    bounds: Rect,
    height: f32,
    props: &SpotlightProps,
    parts: &mut Parts,
) {
    // Con los accesos aún fuera la tarjeta es estrecha: el contenido se saldría.
    let width = layout::buttons(bounds, &props.buttons).capsule.width;
    if height < BAR_HEIGHT + 4.0 || width < bounds.width - NARROW {
        return;
    }
    let bottom = bounds.y + height;
    parts.dividers.push(Divider {
        bounds: Rect {
            x: bounds.x + 16.0,
            y: bounds.y + BAR_HEIGHT,
            width: bounds.width - 32.0,
            height: 1.0,
        },
        color: theme.tray.circle,
    });
    for (index, category) in SpotlightCategory::ALL.into_iter().enumerate() {
        let area = layout::chip(bounds, index);
        let shown = reveal(area, bottom);
        if shown <= 0.0 {
            continue;
        }
        let color = if props.category == Some(category) || props.hovered == Some(category) {
            theme.tray.track
        } else {
            theme.tray.circle
        };
        parts
            .flat
            .push(panel(area, area.height / 2.0, faded(color, shown)));
        let middle = area.y + area.height / 2.0;
        // Los dibujos no admiten transparencia: entran a media aparición.
        if shown >= 0.5 {
            parts.icons.push(search_magnifier_at(
                theme.tray.text,
                area.x + 12.0,
                middle - 7.5,
                15.0,
                drawings.category(category),
            ));
        }
        parts.texts.push(text(
            area.x + 33.0,
            middle,
            category.label(),
            13.0,
            faded(theme.tray.text, shown),
        ));
    }
    let first = layout::row(bounds, 0);
    if props.results.is_empty() && reveal(first, bottom) > 0.0 {
        let mut empty = text(
            bounds.x + bounds.width / 2.0,
            first.y + first.height / 2.0,
            measures::EMPTY_TEXT,
            measures::EMPTY_TEXT_SIZE,
            faded(theme.tray.secondary, reveal(first, bottom)),
        );
        empty.align = TextAlign::Center;
        parts.texts.push(empty);
    }
    for (index, item) in props.results.iter().take(MAX_ROWS).enumerate() {
        let area = layout::row(bounds, index);
        let shown = reveal(area, bottom);
        if shown <= 0.0 {
            break;
        }
        let ink = faded(theme.tray.text, shown);
        let soft = faded(theme.tray.secondary, shown);
        if props.highlighted == Some(index) {
            parts
                .flat
                .push(panel(area, ROW_RADIUS, faded(theme.tray.hover, shown)));
        }
        let middle = area.y + area.height / 2.0;
        let side = measures::ROW_ICON_SIDE;
        let (x, y) = (area.x + 12.0, middle - side / 2.0);
        let icon = match &item.image {
            Some(image) => Icon {
                x,
                y,
                side,
                image: Some(IconImage::Pixels(image.clone())),
                placeholder: theme.tray.circle,
                placeholder_radius: measures::ROW_ICON_RADIUS,
            },
            // Sin imagen, el dibujo de su categoría, algo más pequeño.
            None => search_magnifier_at(
                theme.tray.text,
                x + 4.0,
                y + 4.0,
                side - 8.0,
                drawings.category(item.category),
            ),
        };
        if shown >= 0.5 {
            parts.icons.push(icon);
        }
        let name_x = x + side + 12.0;
        let two_lines = !item.detail.is_empty();
        parts.texts.push(text(
            name_x,
            if two_lines { middle - 8.0 } else { middle },
            &item.name,
            measures::ROW_TEXT_SIZE,
            ink,
        ));
        if two_lines {
            parts
                .texts
                .push(text(name_x, middle + 10.0, &item.detail, 11.5, soft));
        }
        let mut kind = text(
            area.x + area.width - 14.0,
            middle,
            item.category.label(),
            12.0,
            soft,
        );
        kind.align = TextAlign::Right;
        parts.texts.push(kind);
    }
}

/// Lo que hay bajo el punto.
pub fn spotlight_hit(bounds: Rect, x: f32, y: f32, props: &SpotlightProps) -> Option<SpotlightHit> {
    let inside = |a: Rect| x >= a.x && x < a.x + a.width && y >= a.y && y < a.y + a.height;
    let categories = SpotlightCategory::ALL.into_iter().enumerate();
    if props.intro {
        if inside(intro::button(bounds)) {
            return Some(SpotlightHit::Continue);
        }
        return inside(layout::buttons(bounds, &Bud::default()).capsule)
            .then_some(SpotlightHit::Field);
    }
    if layout::showing_results(props) {
        for (index, category) in categories {
            if inside(layout::chip(bounds, index)) {
                return Some(SpotlightHit::Category(category));
            }
        }
        let rows = props.results.len().min(MAX_ROWS);
        if let Some(index) = (0..rows).find(|&index| inside(layout::row(bounds, index))) {
            return Some(SpotlightHit::Result(index));
        }
        return inside(layout::buttons(bounds, &Bud::default()).capsule)
            .then_some(SpotlightHit::Field);
    }
    let budding = layout::buttons(bounds, &props.buttons);
    for ((_, category), droplet) in categories.zip(&budding.droplets) {
        if droplet.shown >= 0.5 && inside(droplet.bounds) {
            return Some(SpotlightHit::Category(category));
        }
    }
    inside(budding.capsule).then_some(SpotlightHit::Field)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_spills_out_while_the_buttons_are_still_out() {
        let theme = dokka_theme::light();
        let drawings = SpotlightIcons::new(&theme);
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: measures::WIDTH,
            height: BAR_HEIGHT,
        };
        let props = SpotlightProps {
            buttons: Bud::opened(),
            height: 300.0,
            ..SpotlightProps::default()
        };
        let overlay = spotlight_panel(&theme, &drawings, bounds, &props);
        let card = layout::buttons(bounds, &Bud::opened()).capsule.width;
        assert!(overlay.texts.iter().all(|text| text.x < card));
    }

    #[test]
    fn the_bar_makes_room_for_the_four_buttons() {
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: measures::WIDTH,
            height: BAR_HEIGHT,
        };
        let mut props = SpotlightProps::default();
        let right = bounds.width - 20.0;
        assert_eq!(
            spotlight_hit(bounds, right, 20.0, &props),
            Some(SpotlightHit::Field)
        );
        props.buttons = Bud::opened();
        assert_eq!(
            spotlight_hit(bounds, right, 20.0, &props),
            Some(SpotlightHit::Category(SpotlightCategory::Actions))
        );
        props.query = "a".to_owned();
        assert!(spotlight_size(&props).height > BAR_HEIGHT);
    }
}
