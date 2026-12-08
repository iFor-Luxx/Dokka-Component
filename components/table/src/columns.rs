//! La tabla de columnas y, si hay hijas, el árbol.

use dokka_scene::{Icon, Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

use crate::draw::{DOWN, RIGHT, UP, faded, fit, flat, icon, seen, stroke};
use crate::{TableColumn, TableHit, TableProps, TableRow};

const HEADER: f32 = 28.0;
const ROW: f32 = 26.0;
const RADIUS: f32 = 7.0;
/// Aire a los lados de las filas y, dentro de ellas, antes del texto.
const SIDE: f32 = 10.0;
const PAD: f32 = 8.0;
const ICON: f32 = 16.0;
const INDENT: f32 = 18.0;
const TRIANGLE: f32 = 10.0;
/// Cuánto alcanza la línea entre columnas para arrastrarla.
const REACH: f32 = 5.0;
/// Ancho mínimo de una columna.
const NARROWEST: f32 = 60.0;

/// Lo que hay que pintar. De `backs` a `texts` va recortado a `clip`.
#[derive(Debug, Clone)]
pub struct TableParts {
    /// Líneas del encabezado.
    pub lines: Vec<Panel>,
    pub header: Vec<Text>,
    /// La flecha de la columna que ordena.
    pub header_icons: Vec<Icon>,
    /// Fondos alternos y filas elegidas.
    pub backs: Vec<Panel>,
    pub icons: Vec<Icon>,
    pub texts: Vec<Text>,
    pub hits: Vec<(Rect, TableHit)>,
    pub clip: Rect,
    /// Alto de todas las filas: sirve para saber cuánto se puede desplazar.
    pub content: f32,
}

/// Dónde empieza cada columna y cuánto mide.
fn spans(bounds: Rect, columns: &[TableColumn]) -> Vec<(f32, f32)> {
    let end = bounds.x + bounds.width - SIDE;
    let mut x = bounds.x + SIDE;
    let mut out = Vec::new();
    for (index, column) in columns.iter().enumerate() {
        let width = if index + 1 == columns.len() {
            end - x
        } else {
            column.width.min(end - x)
        };
        out.push((x, width.max(0.0)));
        x += width.max(0.0);
    }
    out
}

/// Cambia el ancho que separa la columna `divider` de la siguiente: lo que
/// gana una lo pierde la otra, así la tabla nunca se sale.
pub fn table_resize(columns: &mut [TableColumn], divider: usize, delta: f32) {
    let Some([left, right]) = columns
        .get_mut(divider..divider + 2)
        .and_then(|pair| <&mut [TableColumn; 2]>::try_from(pair).ok())
    else {
        return;
    };
    let delta = delta
        .max((NARROWEST - left.width).min(0.0))
        .min((right.width - NARROWEST).max(0.0));
    left.width += delta;
    right.width -= delta;
}

fn visible(rows: &[TableRow], depth: usize, out: &mut Vec<(usize, TableRow)>) {
    for row in rows {
        let mut shallow = TableRow {
            children: Vec::new(),
            ..row.clone()
        };
        // Basta saber si tiene hijas para dibujar el triángulo.
        if !row.children.is_empty() {
            shallow.children.push(TableRow::default());
        }
        out.push((depth, shallow));
        if row.open {
            visible(&row.children, depth + 1, out);
        }
    }
}

fn header(theme: &Theme, bounds: Rect, props: &TableProps, parts: &mut TableParts) {
    let colors = &theme.settings;
    let middle = bounds.y + HEADER / 2.0;
    let spans = spans(bounds, props.columns);
    for (index, (column, (x, width))) in props.columns.iter().zip(&spans).enumerate() {
        let sorted = props.sort.filter(|(by, _)| *by == index);
        let ink = faded(colors.row_text, if sorted.is_some() { 235 } else { 145 });
        let arrow = if sorted.is_some() { 14.0 } else { 0.0 };
        let (at, align, mark) = if column.end {
            let right = x + width - PAD;
            (right - arrow, TextAlign::Right, right - 9.0)
        } else {
            (x + PAD, TextAlign::Left, x + width - PAD - 9.0)
        };
        parts.header.push(Text {
            x: at,
            center_y: middle,
            content: fit(&column.title, width - PAD * 2.0 - arrow, 11.5),
            size: 11.5,
            is_bold: true,
            color: ink,
            align,
        });
        if let Some((_, ascending)) = sorted {
            let points = if ascending { UP } else { DOWN };
            parts
                .header_icons
                .push(stroke(mark, middle, 9.0, points, ink));
        }
        let edge = x + width;
        if index + 1 < props.columns.len() {
            let line = Rect {
                x: edge - 0.5,
                y: middle - 7.0,
                width: 1.0,
                height: 14.0,
            };
            parts.lines.push(flat(line, 0.0, colors.divider));
            let zone = Rect {
                x: edge - REACH,
                y: bounds.y,
                width: REACH * 2.0,
                height: HEADER,
            };
            parts.hits.push((zone, TableHit::Divider(index)));
        }
        let area = Rect {
            x: *x,
            y: bounds.y,
            width: *width,
            height: HEADER,
        };
        parts.hits.push((area, TableHit::Header(index)));
    }
    let under = Rect {
        x: bounds.x,
        y: bounds.y + HEADER - 1.0,
        width: bounds.width,
        height: 1.0,
    };
    parts.lines.push(flat(under, 0.0, colors.divider));
}

/// La tabla dentro de `bounds`, con el encabezado arriba.
pub fn table(theme: &Theme, bounds: Rect, props: &TableProps) -> TableParts {
    let colors = &theme.settings;
    let clip = Rect {
        y: bounds.y + HEADER,
        height: (bounds.height - HEADER).max(0.0),
        ..bounds
    };
    let mut parts = TableParts {
        lines: Vec::new(),
        header: Vec::new(),
        header_icons: Vec::new(),
        backs: Vec::new(),
        icons: Vec::new(),
        texts: Vec::new(),
        hits: Vec::new(),
        clip,
        content: 0.0,
    };
    header(theme, bounds, props, &mut parts);

    let mut rows = Vec::new();
    visible(props.rows, 0, &mut rows);
    let nested = props.rows.iter().any(|row| !row.children.is_empty());
    let spans = spans(bounds, props.columns);
    let start = clip.y + 4.0 - props.scroll;
    parts.content = ROW * rows.len() as f32 + 8.0;

    // Las bandas siguen hasta abajo aunque no haya más filas.
    let down = ((clip.y + clip.height - start) / ROW).ceil().max(0.0) as usize;
    for line in (1..down.max(rows.len())).step_by(2) {
        let band = Rect {
            x: bounds.x + SIDE,
            y: start + ROW * line as f32,
            width: bounds.width - SIDE * 2.0,
            height: ROW,
        };
        if seen(band, clip).is_some() {
            let tint = faded(colors.row_text, 10);
            parts.backs.push(flat(band, RADIUS, tint));
        }
    }

    let mut above = false;
    for (line, (depth, row)) in rows.iter().enumerate() {
        let area = Rect {
            x: bounds.x + SIDE,
            y: start + ROW * line as f32,
            width: bounds.width - SIDE * 2.0,
            height: ROW,
        };
        let selected = props.selected.contains(&row.id);
        let joined = selected && above;
        above = selected;
        let Some(shown) = seen(area, clip) else {
            continue;
        };
        if selected {
            parts.backs.push(flat(area, RADIUS, colors.selection));
            // Las elegidas seguidas forman un solo bloque.
            if joined {
                let seam = Rect {
                    y: area.y - RADIUS,
                    height: RADIUS * 2.0,
                    ..area
                };
                parts.backs.push(flat(seam, 0.0, colors.selection));
            }
        }
        let ink = if selected {
            colors.row_text_selected
        } else {
            colors.row_text
        };
        let middle = area.y + ROW / 2.0;
        for (index, (cell, (x, width))) in row.cells.iter().zip(&spans).enumerate() {
            let column = props.columns.get(index);
            let end = column.is_some_and(|column| column.end);
            let mut left = x + PAD;
            if index == 0 {
                left += *depth as f32 * INDENT;
                if nested {
                    if !row.children.is_empty() {
                        let points = if row.open { DOWN } else { RIGHT };
                        let soft = faded(ink, 160);
                        parts
                            .icons
                            .push(stroke(left - 2.0, middle, TRIANGLE, points, soft));
                        let zone = Rect {
                            x: left - 6.0,
                            width: TRIANGLE + 8.0,
                            ..shown
                        };
                        parts.hits.push((zone, TableHit::Disclosure(row.id)));
                    }
                    left += TRIANGLE + 6.0;
                }
                let drawing = if selected {
                    row.selected_icon.as_ref().or(row.icon.as_ref())
                } else {
                    row.icon.as_ref()
                };
                if let Some(drawing) = drawing {
                    parts.icons.push(icon(left, middle, ICON, drawing));
                    left += ICON + 7.0;
                }
            }
            // La primera columna manda; las demás van más apagadas.
            let color = if index == 0 || selected {
                ink
            } else {
                faded(ink, 165)
            };
            parts.texts.push(Text {
                x: if end { x + width - PAD } else { left },
                center_y: middle,
                content: fit(&cell.text, x + width - PAD - left, 12.5),
                size: 12.5,
                is_bold: false,
                color,
                align: if end {
                    TextAlign::Right
                } else {
                    TextAlign::Left
                },
            });
        }
        parts.hits.push((shown, TableHit::Row(row.id)));
    }
    parts
}

/// Qué hay bajo el punto.
pub fn table_hit(parts: &TableParts, x: f32, y: f32) -> Option<TableHit> {
    parts
        .hits
        .iter()
        .find(|(area, _)| {
            x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
        })
        .map(|(_, hit)| *hit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resizing_keeps_the_total() {
        let column = |width| TableColumn {
            width,
            ..TableColumn::default()
        };
        let mut columns = [column(200.0), column(100.0)];
        table_resize(&mut columns, 0, 500.0);
        assert_eq!((columns[0].width, columns[1].width), (240.0, 60.0));
        table_resize(&mut columns, 0, -500.0);
        assert_eq!((columns[0].width, columns[1].width), (60.0, 240.0));
        table_resize(&mut columns, 1, 10.0);
        assert_eq!(columns[1].width, 240.0);
    }
}
