use dokka_liquid::lens_panel;
use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

use super::{SegmentedGlide, SegmentedProps, SegmentedStyle, layout::segment_bounds};

/// Color de la selección rellena.
const FILL: Color = Color::rgba(0, 122, 255, 255);
const WHITE: Color = Color::rgba(255, 255, 255, 255);
/// Aire entre la cápsula y la pastilla en las pestañas y el relleno.
const ROOMY_INSET: f32 = 3.0;
/// Lo que crece la lente respecto a la pastilla: sobresale de la cápsula, como
/// las del interruptor y el deslizador.
const GROWTH: (f32, f32) = (14.0, 16.0);
/// Opacidad que conserva el color de la selección rellena hecha lente.
const FILL_GLASS: f32 = 150.0;

/// Cápsula de fondo, de extremos redondos.
fn segment_track_panel(theme: &Theme, touch: Rect, style: SegmentedStyle) -> Panel {
    let (tint, border, border_width) = match style {
        SegmentedStyle::Gray => (
            theme.settings.segment_track,
            theme.settings.segment_track,
            0.0,
        ),
        // Cápsula de cristal.
        _ => (theme.tray.panel, theme.tray.panel_border, 1.0),
    };
    Panel {
        bounds: touch,
        corner_radius: touch.height / 2.0,
        border_width,
        tint,
        border,
    }
}

/// Sitio de la pastilla en la posición `at` (en segmentos), con el aire
/// interior: así su radio es concéntrico con el de la cápsula.
fn pill_bounds(touch: Rect, at: f32, count: usize, style: SegmentedStyle) -> Rect {
    let first = segment_bounds(touch, 0, count);
    let inset = match style {
        SegmentedStyle::Gray => measures::SEGMENTED_INSET,
        _ => ROOMY_INSET,
    };
    Rect {
        x: first.x + first.width * at + inset,
        y: first.y + inset,
        width: (first.width - inset * 2.0).max(0.0),
        height: (first.height - inset * 2.0).max(0.0),
    }
}

fn pill_color(theme: &Theme, style: SegmentedStyle) -> Color {
    match style {
        SegmentedStyle::Gray => theme.settings.segment_selected,
        SegmentedStyle::Tabs => Color {
            alpha: 52,
            ..theme.settings.row_text
        },
        SegmentedStyle::Fill => FILL,
    }
}

fn pill_panel(bounds: Rect, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: (bounds.height / 2.0).max(0.0),
        border_width: 0.0,
        tint,
        border: tint,
    }
}

/// Fondo y pastilla elegida, siempre dos planos: al cambiar de segmento solo
/// se mueve la pastilla, sin reconstruir capas.
pub fn segmented_panels(theme: &Theme, touch: Rect, props: &SegmentedProps) -> [Panel; 2] {
    let count = props.options.len().max(1);
    let selected = props.selected.min(count - 1);
    [
        segment_track_panel(theme, touch, props.style),
        pill_panel(
            pill_bounds(touch, selected as f32, count, props.style),
            pill_color(theme, props.style),
        ),
    ]
}

/// La pastilla según el movimiento: sólida en reposo y lente al moverse.
fn moving_pill(
    theme: &Theme,
    touch: Rect,
    count: usize,
    style: SegmentedStyle,
    glide: &SegmentedGlide,
) -> Panel {
    let rest = pill_bounds(touch, glide.position(), count.max(1), style);
    let color = pill_color(theme, style);
    if glide.lift() <= 0.0 {
        return pill_panel(rest, color);
    }
    let grown = (rest.width + GROWTH.0, rest.height + GROWTH.1);
    let mut lens = lens_panel(rest, grown, glide.lift(), color, WHITE);
    if style == SegmentedStyle::Fill {
        // Cristal de color: no se queda transparente del todo.
        let clearing = (glide.lift() * 1.6).min(1.0);
        lens.tint.alpha = (255.0 + (FILL_GLASS - 255.0) * clearing) as u8;
    }
    lens
}

/// Como `segmented_panels`, con la pastilla donde la lleva el movimiento.
pub fn segmented_liquid(
    theme: &Theme,
    touch: Rect,
    props: &SegmentedProps,
    glide: &SegmentedGlide,
) -> [Panel; 2] {
    [
        segment_track_panel(theme, touch, props.style),
        moving_pill(theme, touch, props.options.len(), props.style, glide),
    ]
}

/// Los textos mientras se mueve: manda la opción que la pastilla tiene debajo.
pub fn segmented_liquid_texts(
    theme: &Theme,
    touch: Rect,
    props: &SegmentedProps,
    glide: &SegmentedGlide,
) -> Vec<Text> {
    let under = SegmentedProps {
        selected: glide.position().max(0.0).round() as usize,
        ..props.clone()
    };
    segmented_texts(theme, touch, &under)
}

/// Mueve la pastilla de un segmentado gris ya dibujado en `panels`. Devuelve
/// la lente, si lo es, para pintarla encima de todo.
pub fn segmented_animate(
    theme: &Theme,
    panels: &mut [Panel],
    touch: Rect,
    count: usize,
    glide: &SegmentedGlide,
) -> Option<Panel> {
    let same = |a: f32, b: f32| (a - b).abs() < 0.5;
    let at = panels.iter().position(|panel| {
        let found = panel.bounds;
        same(found.x, touch.x) && same(found.y, touch.y) && same(found.width, touch.width)
    })?;
    let pill = moving_pill(theme, touch, count, SegmentedStyle::Gray, glide);
    *panels.get_mut(at + 1)? = pill;
    (glide.lift() > 0.0).then_some(pill)
}

/// Textos centrados en cada tercio: con el ancho del tema caben sin salirse.
/// En gris, el elegido va en tinta y el resto apagado; en pestañas todo en
/// tinta, y en relleno el elegido en blanco.
pub fn segmented_texts(theme: &Theme, touch: Rect, props: &SegmentedProps) -> Vec<Text> {
    let count = props.options.len();
    props
        .options
        .iter()
        .enumerate()
        .map(|(index, option)| {
            let cell = segment_bounds(touch, index, count.max(1));
            Text {
                x: cell.x + cell.width / 2.0,
                center_y: touch.y + touch.height / 2.0,
                content: option.clone(),
                size: measures::SEGMENTED_TEXT_SIZE,
                // En las pestañas la elegida va además en negrita.
                is_bold: props.style == SegmentedStyle::Tabs
                    && index == props.selected.min(count.saturating_sub(1)),
                color: match (
                    props.style,
                    index == props.selected.min(count.saturating_sub(1)),
                ) {
                    (SegmentedStyle::Fill, true) => WHITE,
                    (SegmentedStyle::Gray, false) => theme.settings.card_text,
                    _ => theme.settings.row_text,
                },
                align: TextAlign::Center,
            }
        })
        .collect()
}

/// Segmento bajo el punto con la misma geometría del dibujo: la cápsula
/// completa dividida en tercios iguales; fuera, nada.
pub fn segmented_at(touch: Rect, count: usize, x: f32, y: f32) -> Option<usize> {
    if count == 0 {
        return None;
    }
    if !(touch.x..touch.x + touch.width).contains(&x)
        || !(touch.y..touch.y + touch.height).contains(&y)
    {
        return None;
    }
    let ratio = (x - touch.x) / touch.width;
    let index = (ratio * count as f32).floor() as usize;
    Some(index.min(count - 1))
}
