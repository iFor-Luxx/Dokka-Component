use std::sync::Arc;

use dokka_scene::{
    Color, Divider, Drawing, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Shape, Text,
    TextAlign,
};
use dokka_tag::chip;
use dokka_theme::Theme;

use crate::apps_layout::{
    Measure, Metrics, SECTION_SIZE, apps_max_scroll, chip_rects, fit, fit_name, is_on_screen,
    layout, scrolled, token_rect, visible_items,
};
use crate::apps_props::{AppsProps, AppsView};

const CLEAR: Color = Color::rgba(0, 0, 0, 0);
/// Grosor del cursor de texto y de la línea bajo la cabecera, en píxeles de pantalla.
const HAIRLINE: f32 = 1.0;
const CARET_WIDTH: f32 = 2.0;
const CARET_HEIGHT: f32 = 31.0;
const SCROLLBAR_WIDTH: f32 = 6.0;
const SCROLLBAR_INSET: f32 = 3.0;
const CORNER_STEPS: usize = 10;

/// Lo que hay que pintar. Primero `frame` (el cristal con la cabecera) y encima `content` (las
/// apps), que va recortado a la ventana para que al desplazarse no asome por la cabecera ni por
/// las esquinas.
#[derive(Debug, Clone)]
pub struct AppsParts {
    pub frame: Overlay,
    pub content: Overlay,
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

fn text(x: f32, center_y: f32, content: String, size: f32, color: Color, align: TextAlign) -> Text {
    Text {
        x,
        center_y,
        content,
        size,
        is_bold: false,
        color,
        align,
    }
}

fn drawing_icon(x: f32, y: f32, side: f32, shapes: Vec<Shape>) -> Icon {
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(Drawing { shapes }))),
        placeholder: CLEAR,
        placeholder_radius: 0.0,
    }
}

fn line(from: (f32, f32), to: (f32, f32), width: f32, color: Color) -> Shape {
    Shape::Line {
        from,
        to,
        width,
        color,
    }
}

fn blank(panel: Panel) -> Overlay {
    Overlay {
        panel,
        highlight: None,
        tiles: Vec::new(),
        panel_shadow: None,
        tile_shadow: None,
        lift_shadow: None,
        glass: None,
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

/// Contorno del contenido: la ventana bajo la línea, con las esquinas de abajo redondeadas.
fn viewport_outline(viewport: Rect, radius: f32) -> Vec<(f32, f32)> {
    let (left, top) = (viewport.x, viewport.y);
    let (right, bottom) = (left + viewport.width, top + viewport.height);
    let mut points = vec![(left, top), (right, top)];
    for step in 0..=CORNER_STEPS {
        let angle = std::f32::consts::FRAC_PI_2 * step as f32 / CORNER_STEPS as f32;
        points.push((
            right - radius + radius * angle.cos(),
            bottom - radius + radius * angle.sin(),
        ));
    }
    for step in 0..=CORNER_STEPS {
        let angle = std::f32::consts::FRAC_PI_2 * (1.0 + step as f32 / CORNER_STEPS as f32);
        points.push((
            left + radius + radius * angle.cos(),
            bottom - radius + radius * angle.sin(),
        ));
    }
    points
}

/// La ventana Apps: cabecera con título y búsqueda, píldoras de categoría y las apps en
/// cuadrícula o lista. `measure` mide los textos.
/// Colores de la ventana. La imagen de Apple (claro): el texto de las apps es casi negro, el título
/// y las píldoras son un gris de la misma tinta, y el cristal es claro y lechoso con el color del
/// fondo. Todo se deriva de una tinta para que siga al tema.
struct Palette {
    /// Nombres de las apps y títulos de sección.
    primary: Color,
    /// Título «Apps», glifo y puntos del ⋯.
    secondary: Color,
    line: Color,
    tint: Color,
    border: Color,
    glass: dokka_glass::Glass,
}

impl Palette {
    fn of(dark: bool) -> Self {
        if dark {
            Self {
                primary: Color::rgba(255, 255, 255, 240),
                secondary: Color::rgba(255, 255, 255, 170),
                line: Color::rgba(255, 255, 255, 40),
                tint: CLEAR,
                border: Color::rgba(255, 255, 255, 70),
                glass: dokka_glass::presets::WINDOW.dark(),
            }
        } else {
            Self {
                primary: Color::rgba(24, 14, 0, 240),
                secondary: Color::rgba(24, 14, 0, 150),
                line: Color::rgba(24, 14, 0, 34),
                tint: CLEAR,
                border: Color::rgba(255, 255, 255, 190),
                glass: dokka_glass::presets::WINDOW,
            }
        }
    }
}

/// La ventana Apps: cabecera con título y búsqueda, píldoras de categoría y las apps en
/// cuadrícula, por categorías o en lista. `measure` mide los textos.
pub fn apps_window(theme: &Theme, props: &AppsProps, measure: Measure) -> AppsParts {
    let _ = theme;
    let m = Metrics::of(props);
    let b = props.bounds;
    let dark = props.dark;
    let s = m.scale.0;
    let palette = Palette::of(dark);

    let mut frame = blank(panel(b, m.radius, palette.tint, palette.border));
    frame.glass = Some(palette.glass);
    frame.panel_shadow = Some(dokka_scene::DROP_SHADOW);

    // El glifo de la App Store y, si la app no pone su botón, el ⋯.
    let logo = 26.0 * s;
    frame.icons.push(drawing_icon(
        m.logo_center_x - logo / 2.0,
        m.title_center - logo / 2.0,
        logo,
        vec![
            line((22.0, 84.0), (50.0, 16.0), 9.0, palette.secondary),
            line((78.0, 84.0), (50.0, 16.0), 9.0, palette.secondary),
            line((32.0, 62.0), (68.0, 62.0), 9.0, palette.secondary),
        ],
    ));
    if props.draw_more {
        let dots = (0..3)
            .map(|index| Shape::Circle {
                x: 26.0 + index as f32 * 24.0,
                y: 50.0,
                radius: 7.0,
                color: palette.secondary,
            })
            .collect();
        frame
            .icons
            .push(drawing_icon(m.more.x, m.more.y, m.more.width, dots));
    }

    // Título o búsqueda: la ficha de la categoría, lo escrito y el cursor.
    let mut text_x = m.title_x;
    if let Some(token) = token_rect(props, measure)
        && let Some(name) = props.category.and_then(|index| props.categories.get(index))
    {
        let chip = chip(token, name, true, false, dark, s);
        frame.flat_panels.push(chip.panel);
        frame.texts.push(chip.text);
        text_x = token.x + token.width + m.scale.px(8.0);
    }
    let caret_x = if props.query.is_empty() {
        if props.category.is_none() {
            frame.texts.push(text(
                text_x,
                m.title_center,
                "Apps".to_owned(),
                m.title_size,
                palette.secondary,
                TextAlign::Left,
            ));
        }
        text_x - m.scale.px(3.0)
    } else {
        frame.texts.push(text(
            text_x,
            m.title_center,
            props.query.to_owned(),
            m.title_size,
            palette.primary,
            TextAlign::Left,
        ));
        text_x + measure(props.query, m.title_size, false) + m.scale.px(2.0)
    };
    if props.caret_visible {
        let height = m.scale.px(CARET_HEIGHT);
        frame.dividers.push(Divider {
            bounds: Rect {
                x: caret_x,
                y: m.title_center - height / 2.0,
                width: CARET_WIDTH * s.max(1.0),
                height,
            },
            color: palette.primary,
        });
    }

    // Píldoras de categoría (solo sin categoría elegida): llenan todo el ancho.
    if props.category.is_none() {
        for (index, (rect, name)) in chip_rects(props, measure)
            .into_iter()
            .zip(props.categories)
            .enumerate()
        {
            let chip = chip(
                rect,
                name,
                false,
                props.hovered_chip == Some(index),
                dark,
                s,
            );
            frame.flat_panels.push(chip.panel);
            frame.texts.push(chip.text);
        }
    }
    // Una línea sobre las píldoras (si se ven) y otra bajo la cabecera.
    for y in m.top_line.into_iter().chain([m.separator_y]) {
        frame.dividers.push(Divider {
            bounds: Rect {
                x: b.x + m.side,
                y,
                width: b.width - m.side * 2.0,
                height: HAIRLINE,
            },
            color: palette.line,
        });
    }

    // Barra de desplazamiento: solo si el contenido no cabe.
    let max = apps_max_scroll(props);
    if max > 0.0 {
        let track = m.viewport.height - m.scale.px(SCROLLBAR_INSET) * 2.0;
        let content = track * (m.viewport.height / (m.viewport.height + max));
        let travel = track - content;
        let y = m.viewport.y
            + m.scale.px(SCROLLBAR_INSET)
            + travel * (props.scroll / max).clamp(0.0, 1.0);
        let width = m.scale.px(SCROLLBAR_WIDTH);
        frame.flat_panels.push(panel(
            Rect {
                x: b.x + b.width - m.scale.px(SCROLLBAR_INSET) - width,
                y,
                width,
                height: content,
            },
            width / 2.0,
            faded(palette.primary, 90),
            CLEAR,
        ));
    }

    // Las apps y los títulos de sección, recortados al contenido.
    let mut content = blank(panel(b, m.radius, CLEAR, CLEAR));
    content.content_clip = Some(viewport_outline(m.viewport, m.radius));
    let placed = layout(props);
    for header in &placed.headers {
        if let Some(line_y) = header.line_y {
            let y = scrolled(line_y, props);
            if is_on_screen(y, HAIRLINE, m.viewport) {
                content.dividers.push(Divider {
                    bounds: Rect {
                        x: b.x + m.side,
                        y,
                        width: b.width - m.side * 2.0,
                        height: HAIRLINE,
                    },
                    color: palette.line,
                });
            }
        }
        let y = scrolled(header.title_y, props);
        if is_on_screen(
            y - m.scale.px(SECTION_SIZE),
            m.scale.px(SECTION_SIZE * 2.0),
            m.viewport,
        ) {
            let mut title = text(
                b.x + m.side,
                y,
                header.title.clone(),
                m.scale.px(SECTION_SIZE),
                palette.primary,
                TextAlign::Left,
            );
            title.is_bold = true;
            content.texts.push(title);
        }
    }
    let visible = visible_items(props);
    let hidden = panel(
        Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
        m.scale.px(12.0),
        faded(palette.primary, 30),
        faded(palette.primary, 30),
    );
    content.highlight = Some(hidden);
    for (index, (app, slot)) in visible.iter().zip(&placed.slots).enumerate() {
        let icon_y = scrolled(slot.icon.y, props);
        let area_y = scrolled(slot.highlight.y, props);
        if !is_on_screen(area_y, slot.highlight.height, m.viewport) {
            continue;
        }
        if props.highlighted == Some(index) {
            content.highlight = Some(Panel {
                bounds: Rect {
                    y: area_y,
                    ..slot.highlight
                },
                ..hidden
            });
        }
        let radius = slot.icon.width * 0.225;
        content.icons.push(Icon {
            x: slot.icon.x,
            y: icon_y,
            side: slot.icon.width,
            image: app.image.clone(),
            placeholder: faded(palette.primary, 40),
            placeholder_radius: radius,
        });
        let name_y = scrolled(slot.name_y, props);
        content.texts.push(match props.view {
            AppsView::List => text(
                slot.name_x,
                name_y,
                fit(
                    &app.name,
                    m.list_name_size,
                    b.x + b.width - slot.name_x - m.side,
                    measure,
                ),
                m.list_name_size,
                palette.primary,
                TextAlign::Left,
            ),
            _ => text(
                slot.name_x,
                name_y,
                fit_name(&app.name, m.name_size, m.scale, measure),
                m.name_size,
                palette.primary,
                TextAlign::Center,
            ),
        });
    }
    AppsParts { frame, content }
}
