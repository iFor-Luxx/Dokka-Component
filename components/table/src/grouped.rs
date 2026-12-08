//! La lista agrupada: una tarjeta por sección.

use dokka_scene::{Icon, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

use crate::draw::{CHECK, RIGHT, faded, fit, flat, icon, seen, stroke};
use crate::{Accessory, ListRow, ListSection};

const ROW: f32 = 40.0;
const RADIUS: f32 = 14.0;
/// Aire entre el borde de la tarjeta y lo de dentro.
const INSET: f32 = 14.0;
const HEADER: f32 = 28.0;
const FOOTER: f32 = 26.0;
const GAP: f32 = 18.0;
const ICON: f32 = 24.0;

/// Lo que hay que pintar, de atrás hacia delante y recortado a `clip`.
#[derive(Debug, Clone)]
pub struct GroupedParts {
    pub cards: Vec<Panel>,
    pub highlights: Vec<Panel>,
    pub lines: Vec<Panel>,
    pub icons: Vec<Icon>,
    pub texts: Vec<Text>,
    /// Cada fila visible con su `id`.
    pub hits: Vec<(Rect, usize)>,
    pub clip: Rect,
    /// Alto de todo: sirve para saber cuánto se puede desplazar.
    pub content: f32,
}

fn text(x: f32, center_y: f32, content: String, size: f32, color: dokka_scene::Color) -> Text {
    Text {
        x,
        center_y,
        content,
        size,
        is_bold: false,
        color,
        align: TextAlign::Left,
    }
}

fn row(theme: &Theme, parts: &mut GroupedParts, area: Rect, row: &ListRow) {
    let colors = &theme.settings;
    let middle = area.y + area.height / 2.0;
    let mut x = area.x + INSET;
    if let Some(drawing) = &row.icon {
        parts.icons.push(icon(x, middle, ICON, drawing));
        x += ICON + 10.0;
    }
    let mut right = area.x + area.width - INSET;
    let soft = faded(colors.row_text, 130);
    match &row.accessory {
        Accessory::None => {}
        Accessory::Chevron | Accessory::Value(_) => {
            parts
                .icons
                .push(stroke(right - 10.0, middle, 11.0, RIGHT, faded(soft, 100)));
            right -= 18.0;
        }
        Accessory::Check => {
            parts
                .icons
                .push(stroke(right - 14.0, middle, 14.0, CHECK, colors.selection));
            right -= 22.0;
        }
    }
    if let Accessory::Value(value) = &row.accessory {
        let content = fit(value, area.width * 0.4, 13.0);
        parts.texts.push(Text {
            align: TextAlign::Right,
            ..text(right, middle, content, 13.0, soft)
        });
        right -= area.width * 0.4;
    }
    let content = fit(&row.label, right - x, 13.0);
    parts
        .texts
        .push(text(x, middle, content, 13.0, colors.row_text));
}

/// La lista dentro de `bounds`. `marked` es la fila resaltada: la que se está
/// pulsando o la del teclado.
pub fn grouped_list(
    theme: &Theme,
    bounds: Rect,
    sections: &[ListSection],
    marked: Option<usize>,
    scroll: f32,
) -> GroupedParts {
    let colors = &theme.settings;
    let mut parts = GroupedParts {
        cards: Vec::new(),
        highlights: Vec::new(),
        lines: Vec::new(),
        icons: Vec::new(),
        texts: Vec::new(),
        hits: Vec::new(),
        clip: bounds,
        content: 0.0,
    };
    let soft = faded(colors.row_text, 140);
    let start = bounds.y - scroll;
    let mut y = start;
    for (index, section) in sections.iter().enumerate() {
        if index > 0 {
            y += GAP;
        }
        if !section.header.is_empty() {
            let header = section.header.clone();
            parts.texts.push(Text {
                is_bold: true,
                ..text(
                    bounds.x + INSET,
                    y + HEADER / 2.0,
                    header,
                    13.0,
                    colors.row_text,
                )
            });
            y += HEADER;
        }
        let card = Rect {
            x: bounds.x,
            y,
            width: bounds.width,
            height: ROW * section.rows.len() as f32,
        };
        parts.cards.push(Panel {
            bounds: card,
            corner_radius: RADIUS,
            border_width: 1.0,
            tint: colors.card,
            border: colors.card_border,
        });
        for (position, item) in section.rows.iter().enumerate() {
            let area = Rect {
                y,
                height: ROW,
                ..card
            };
            if marked == Some(item.id) {
                let inner = Rect {
                    x: area.x + 4.0,
                    y: area.y + 3.0,
                    width: area.width - 8.0,
                    height: area.height - 6.0,
                };
                parts
                    .highlights
                    .push(flat(inner, RADIUS - 4.0, colors.hover));
            }
            if position > 0 {
                let line = Rect {
                    x: card.x + INSET,
                    y,
                    width: card.width - INSET * 2.0,
                    height: 1.0,
                };
                parts.lines.push(flat(line, 0.0, colors.divider));
            }
            row(theme, &mut parts, area, item);
            if let Some(visible) = seen(area, bounds) {
                parts.hits.push((visible, item.id));
            }
            y += ROW;
        }
        if !section.footer.is_empty() {
            let footer = fit(&section.footer, bounds.width - INSET * 2.0, 11.5);
            parts
                .texts
                .push(text(bounds.x + INSET, y + FOOTER / 2.0, footer, 11.5, soft));
            y += FOOTER;
        }
    }
    parts.content = y - start;
    parts
}
