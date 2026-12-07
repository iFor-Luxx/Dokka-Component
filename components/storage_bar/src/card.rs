//! La tarjeta de almacenamiento: disco, espacio usado, barra y leyenda.

use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

use crate::view::{StorageSegment, segment_bounds, storage_bar};

const PADDING: f32 = 18.0;
const HEADER_HEIGHT: f32 = 30.0;
const BAR_HEIGHT: f32 = 20.0;
const LEGEND_GAP: f32 = 16.0;
/// Alto de una entrada de la leyenda (nombre y tamaño) y aire entre filas.
const ITEM_HEIGHT: f32 = 32.0;
const ROW_GAP: f32 = 8.0;
/// Ancho mínimo de una columna de la leyenda.
const COLUMN_WIDTH: f32 = 120.0;
const DOT: f32 = 9.0;
const CARD_RADIUS: f32 = 14.0;
const TITLE_SIZE: f32 = 15.0;
const LABEL_SIZE: f32 = 13.0;
const DETAIL_SIZE: f32 = 11.5;
/// Cuánto se aclaran los tramos que no se están señalando.
const FADE: f32 = 0.6;

/// Una categoría de la tarjeta.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StorageCategory<'a> {
    /// Nombre, como "Fotos".
    pub name: &'a str,
    /// Tamaño ya formateado, como "52 GB".
    pub size: &'a str,
    /// Parte del disco y color.
    pub segment: StorageSegment,
}

/// Lo que muestra la tarjeta.
#[derive(Debug, Clone, Copy)]
pub struct StorageCardProps<'a> {
    /// Nombre del disco.
    pub title: &'a str,
    /// Uso en una frase, como "288 GB de 512 GB usados".
    pub summary: &'a str,
    /// Categorías, en el orden de la barra.
    pub categories: &'a [StorageCategory<'a>],
    /// Espacio libre ya formateado.
    pub free: &'a str,
    /// Categoría señalada; `categories.len()` es el espacio libre.
    pub hovered: Option<usize>,
}

/// La tarjeta lista para pintar: fondo, formas, textos y zonas señalables.
#[derive(Debug, Clone, PartialEq)]
pub struct StorageCard {
    /// Fondo de la tarjeta.
    pub panel: Panel,
    /// Barra y puntos de la leyenda.
    pub panels: Vec<Panel>,
    pub texts: Vec<Text>,
    hits: Vec<(usize, Rect)>,
}

impl StorageCard {
    /// La categoría bajo el punto, en la barra o en la leyenda.
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        self.hits
            .iter()
            .find(|(_, a)| x >= a.x && x < a.x + a.width && y >= a.y && y < a.y + a.height)
            .map(|(index, _)| *index)
    }
}

/// El color aclarado. Sigue siendo igual de opaco: las puntas de la barra se
/// pintan con dos formas encimadas y la transparencia las delataría.
fn faded(color: Color) -> Color {
    if color.alpha < 255 {
        return color;
    }
    let light = |value: u8| (f32::from(value) + (255.0 - f32::from(value)) * FADE) as u8;
    Color::rgba(light(color.red), light(color.green), light(color.blue), 255)
}

/// Columnas y filas de la leyenda (categorías más el espacio libre).
fn grid(width: f32, categories: usize) -> (usize, usize) {
    let columns = (((width - PADDING * 2.0) / COLUMN_WIDTH) as usize).clamp(1, 6);
    (columns, (categories + 1).div_ceil(columns))
}

/// Alto que ocupa la tarjeta con ese ancho y ese número de categorías.
pub fn storage_card_height(width: f32, categories: usize) -> f32 {
    let (_, rows) = grid(width, categories);
    let rows = rows as f32;
    PADDING * 2.0
        + HEADER_HEIGHT
        + BAR_HEIGHT
        + LEGEND_GAP
        + rows * ITEM_HEIGHT
        + (rows - 1.0) * ROW_GAP
}

/// La tarjeta con su esquina superior izquierda en (`x`, `y`).
pub fn storage_card(
    theme: &Theme,
    x: f32,
    y: f32,
    width: f32,
    props: &StorageCardProps<'_>,
) -> StorageCard {
    let (columns, _) = grid(width, props.categories.len());
    let left = x + PADDING;
    let inner = width - PADDING * 2.0;
    let dimmed = |index: usize, color: Color| match props.hovered {
        Some(hovered) if hovered != index => faded(color),
        _ => color,
    };
    let text = |x, center_y, content: &str, size, is_bold, color, align| Text {
        x,
        center_y,
        content: content.to_owned(),
        size,
        is_bold,
        color,
        align,
    };

    // Al señalar una categoría, la frase de arriba pasa a ser la suya.
    let summary = match props.hovered {
        Some(index) => props.categories.get(index).map_or_else(
            || format!("Libre: {}", props.free),
            |category| format!("{}: {}", category.name, category.size),
        ),
        None => props.summary.to_owned(),
    };
    let header = y + PADDING + HEADER_HEIGHT / 2.0 - 6.0;
    let mut texts = vec![
        text(
            left,
            header,
            props.title,
            TITLE_SIZE,
            true,
            theme.settings.row_text,
            TextAlign::Left,
        ),
        text(
            left + inner,
            header,
            &summary,
            LABEL_SIZE,
            false,
            theme.settings.card_text,
            TextAlign::Right,
        ),
    ];

    let bar = Rect {
        x: left,
        y: y + PADDING + HEADER_HEIGHT,
        width: inner,
        height: BAR_HEIGHT,
    };
    let segments: Vec<StorageSegment> = props
        .categories
        .iter()
        .enumerate()
        .map(|(index, category)| StorageSegment {
            color: dimmed(index, category.segment.color),
            ..category.segment
        })
        .collect();
    let mut panels = storage_bar(theme, bar, &segments);
    let areas = segment_bounds(bar, &segments);
    let used = areas.iter().map(|area| area.width).sum::<f32>();
    let mut hits: Vec<(usize, Rect)> = areas.into_iter().enumerate().collect();
    hits.push((
        props.categories.len(),
        Rect {
            x: left + used,
            width: inner - used,
            ..bar
        },
    ));

    let entries = props
        .categories
        .iter()
        .map(|c| (c.name, c.size, c.segment.color))
        .chain([("Libre", props.free, theme.settings.slider_track)]);
    let column = inner / columns as f32;
    let top = bar.y + bar.height + LEGEND_GAP;
    for (index, (name, size, color)) in entries.enumerate() {
        let area = Rect {
            x: left + (index % columns) as f32 * column,
            y: top + (index / columns) as f32 * (ITEM_HEIGHT + ROW_GAP),
            width: column,
            height: ITEM_HEIGHT,
        };
        let color = dimmed(index, color);
        panels.push(Panel {
            bounds: Rect {
                x: area.x,
                y: area.y + 8.0 - DOT / 2.0,
                width: DOT,
                height: DOT,
            },
            corner_radius: DOT / 2.0,
            border_width: 0.0,
            tint: color,
            border: color,
        });
        let text_x = area.x + DOT + 7.0;
        texts.push(text(
            text_x,
            area.y + 8.0,
            name,
            LABEL_SIZE,
            false,
            theme.settings.row_text,
            TextAlign::Left,
        ));
        texts.push(text(
            text_x,
            area.y + 24.0,
            size,
            DETAIL_SIZE,
            false,
            theme.settings.card_text,
            TextAlign::Left,
        ));
        hits.push((index, area));
    }

    StorageCard {
        panel: Panel {
            bounds: Rect {
                x,
                y,
                width,
                height: storage_card_height(width, props.categories.len()),
            },
            corner_radius: CARD_RADIUS,
            border_width: 1.0,
            tint: theme.settings.sidebar,
            border: theme.settings.sidebar_border,
        },
        panels,
        texts,
        hits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage_color;

    #[test]
    fn bar_and_legend_point_to_the_same_category() {
        let theme = dokka_theme::light();
        let categories = [StorageCategory {
            name: "Fotos",
            size: "256 GB",
            segment: StorageSegment {
                fraction: 0.5,
                color: storage_color(&theme, 3),
            },
        }];
        let props = StorageCardProps {
            title: "Disco (C:)",
            summary: "256 GB de 512 GB usados",
            categories: &categories,
            free: "256 GB",
            hovered: None,
        };
        let card = storage_card(&theme, 0.0, 0.0, 436.0, &props);
        let bar_y = PADDING + HEADER_HEIGHT + 1.0;
        let legend_y = bar_y + BAR_HEIGHT + LEGEND_GAP;
        assert_eq!(card.hit(PADDING + 10.0, bar_y), Some(0));
        assert_eq!(card.hit(436.0 - PADDING - 10.0, bar_y), Some(1));
        assert_eq!(card.hit(PADDING + 2.0, legend_y), Some(0));
        assert_eq!(card.hit(1.0, 1.0), None);
    }
}
