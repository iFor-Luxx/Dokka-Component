//! Medidas de la ventana Apps, tomadas de la imagen de Apple de macOS Tahoe (ventana de 1366 de
//! ancho en la captura) y de una captura del usuario (864): todo es proporcional al ancho de la
//! ventana, así que sirve a cualquier tamaño. Las constantes están a la escala de 864.

use dokka_scene::Rect;
use dokka_tag::{CHIP_GAP, CHIP_HEIGHT, chip_width};

use crate::apps_props::{AppsHit, AppsItem, AppsProps, AppsView};

/// Ancho de la ventana de referencia: las medidas de abajo están en esa escala.
const BASE_WIDTH: f32 = 864.0;
const RADIUS: f32 = 30.0;
/// Centro vertical de la fila del título.
const TITLE_CENTER: f32 = 28.0;
const LOGO_CENTER_X: f32 = 35.0;
const TITLE_X: f32 = 65.0;
const TITLE_SIZE: f32 = 28.0;
const MORE_CENTER_X: f32 = 830.0;
const MORE_SIDE: f32 = 30.0;
const CHIP_TOP: f32 = 68.0;
const CHIP_SIZE: f32 = 15.0;
/// Línea sobre las píldoras (solo se ve con ellas).
const TOP_LINE: f32 = 58.0;
const SIDE_INSET: f32 = 20.0;
/// Línea bajo las píldoras, y bajo el título cuando no hay píldoras.
const SEPARATOR_WITH_CHIPS: f32 = 106.0;
const SEPARATOR_WITHOUT: f32 = 58.0;
/// De la línea al primer icono.
const GRID_GAP: f32 = 15.4;
pub(crate) const COLUMNS: usize = 7;
const COLUMN_PITCH: f32 = 117.5;
const FIRST_COLUMN_CENTER: f32 = 79.0;
const ICON: f32 = 62.0;
const ROW_PITCH: f32 = 104.4;
const NAME_SIZE: f32 = 13.0;
/// Del borde inferior del icono al centro del nombre.
const NAME_DROP: f32 = 16.5;
const NAME_WIDTH: f32 = 108.0;
const HIGHLIGHT_PAD: f32 = 6.0;
const LIST_ROW: f32 = 44.0;
const LIST_ICON: f32 = 32.0;
const LIST_NAME_X: f32 = 66.0;
const LIST_NAME_SIZE: f32 = 15.0;
/// De la fila de arriba (su icono) a la línea que separa dos bloques, al título y a la fila de abajo.
const BLOCK_LINE: f32 = 100.0;
const BLOCK_TITLE: f32 = 121.5;
const BLOCK_NEXT: f32 = 143.6;
/// Título del primer bloque, cuando no hay nada encima.
const FIRST_TITLE: f32 = 8.0;
const FIRST_NEXT: f32 = 30.0;
pub(crate) const SECTION_SIZE: f32 = 14.0;

/// Mide un texto: `(texto, tamaño, negrita) -> ancho`.
pub type Measure<'a> = &'a dyn Fn(&str, f32, bool) -> f32;

/// Medidas ya escaladas al ancho de la ventana.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Scale(pub f32);

impl Scale {
    pub(crate) fn of(bounds: Rect) -> Self {
        Self(bounds.width / BASE_WIDTH)
    }
    pub(crate) fn px(self, value: f32) -> f32 {
        value * self.0
    }
}

pub(crate) struct Metrics {
    pub scale: Scale,
    pub radius: f32,
    pub title_center: f32,
    pub logo_center_x: f32,
    pub title_x: f32,
    pub title_size: f32,
    pub more: Rect,
    pub chip_size: f32,
    /// Línea sobre las píldoras, si se ven.
    pub top_line: Option<f32>,
    pub name_size: f32,
    pub list_name_size: f32,
    pub icon: f32,
    pub list_icon: f32,
    pub separator_y: f32,
    pub side: f32,
    pub viewport: Rect,
}

impl Metrics {
    pub(crate) fn of(props: &AppsProps) -> Self {
        let scale = Scale::of(props.bounds);
        let b = props.bounds;
        let separator = scale.px(if props.category.is_some() {
            SEPARATOR_WITHOUT
        } else {
            SEPARATOR_WITH_CHIPS
        });
        let more_side = scale.px(MORE_SIDE);
        Self {
            scale,
            radius: scale.px(RADIUS),
            title_center: b.y + scale.px(TITLE_CENTER),
            logo_center_x: b.x + scale.px(LOGO_CENTER_X),
            title_x: b.x + scale.px(TITLE_X),
            title_size: scale.px(TITLE_SIZE),
            more: Rect {
                x: b.x + scale.px(MORE_CENTER_X) - more_side / 2.0,
                y: b.y + scale.px(TITLE_CENTER) - more_side / 2.0,
                width: more_side,
                height: more_side,
            },
            chip_size: scale.px(CHIP_SIZE),
            top_line: props.category.is_none().then(|| b.y + scale.px(TOP_LINE)),
            name_size: scale.px(NAME_SIZE),
            list_name_size: scale.px(LIST_NAME_SIZE),
            icon: scale.px(ICON),
            list_icon: scale.px(LIST_ICON),
            separator_y: b.y + separator,
            side: scale.px(SIDE_INSET),
            viewport: Rect {
                x: b.x,
                y: b.y + separator + 1.0,
                width: b.width,
                height: b.height - separator - 1.0,
            },
        }
    }

    /// Dónde empieza el primer icono, con el contenido sin desplazar.
    fn content_top(&self) -> f32 {
        self.separator_y + self.scale.px(GRID_GAP)
    }
}

/// Un grupo de apps que se reparte junto, con su título si lo lleva.
pub(crate) struct Block {
    pub title: Option<String>,
    /// Posiciones en `props.apps`.
    pub apps: Vec<usize>,
}

/// Apps que cumplen la categoría y la búsqueda actuales, en su orden (posiciones en `props.apps`).
fn matching(props: &AppsProps) -> Vec<usize> {
    let wanted = normalized(props.query);
    props
        .apps
        .iter()
        .enumerate()
        .filter(|(_, app)| {
            props
                .category
                .is_none_or(|category| app.category == category)
        })
        .filter(|(_, app)| wanted.is_empty() || normalized(&app.name).contains(&wanted))
        .map(|(index, _)| index)
        .collect()
}

/// Cómo se agrupan las apps visibles: en la vista por categorías, una fila de sugeridas (sin título)
/// y un bloque titulado por categoría; en las demás, un solo bloque.
pub(crate) fn blocks(props: &AppsProps) -> Vec<Block> {
    let all = matching(props);
    if props.view != AppsView::Categories || props.category.is_some() {
        return vec![Block {
            title: None,
            apps: all,
        }];
    }
    let mut blocks = Vec::new();
    if props.query.is_empty() {
        let suggested: Vec<usize> = all
            .iter()
            .copied()
            .filter(|&index| props.apps.get(index).is_some_and(|app| app.suggested))
            .take(COLUMNS)
            .collect();
        if !suggested.is_empty() {
            blocks.push(Block {
                title: None,
                apps: suggested,
            });
        }
    }
    for (category, name) in props.categories.iter().enumerate() {
        let apps: Vec<usize> = all
            .iter()
            .copied()
            .filter(|&index| {
                props
                    .apps
                    .get(index)
                    .is_some_and(|app| app.category == category)
            })
            .collect();
        if !apps.is_empty() {
            blocks.push(Block {
                title: Some((*name).to_owned()),
                apps,
            });
        }
    }
    blocks
}

/// Posiciones (en `props.apps`) de lo que se ve, en el orden en que se muestra. En la vista por
/// categorías una app sugerida sale dos veces: arriba y en su categoría.
pub fn apps_visible(props: &AppsProps) -> Vec<usize> {
    blocks(props)
        .into_iter()
        .flat_map(|block| block.apps)
        .collect()
}

/// Minúsculas y sin tildes, para comparar nombres.
pub(crate) fn normalized(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|letter| match letter {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// Dónde cae cada app visible, sin contar el desplazamiento: icono y zona de resaltado.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Slot {
    pub icon: Rect,
    pub highlight: Rect,
    /// Centro del nombre (cuadrícula) o inicio del nombre (lista).
    pub name_x: f32,
    pub name_y: f32,
}

/// Línea y título que abren un bloque.
#[derive(Debug, Clone)]
pub(crate) struct Header {
    /// Línea sobre el título (no la lleva el primer bloque).
    pub line_y: Option<f32>,
    pub title_y: f32,
    pub title: String,
}

/// Todo lo que ocupa el contenido, sin desplazar.
pub(crate) struct Layout {
    pub slots: Vec<Slot>,
    pub headers: Vec<Header>,
    /// Donde termina el contenido.
    pub end: f32,
}

pub(crate) fn layout(props: &AppsProps) -> Layout {
    let m = Metrics::of(props);
    let b = props.bounds;
    let s = m.scale;
    let mut slots = Vec::new();
    let mut headers = Vec::new();
    let mut top = m.content_top();
    let mut last_row_top: Option<f32> = None;
    for block in blocks(props) {
        let mut first_row = top;
        if let Some(title) = &block.title {
            match last_row_top {
                Some(last) => {
                    headers.push(Header {
                        line_y: Some(last + s.px(BLOCK_LINE)),
                        title_y: last + s.px(BLOCK_TITLE),
                        title: title.clone(),
                    });
                    first_row = last + s.px(BLOCK_NEXT);
                }
                None => {
                    headers.push(Header {
                        line_y: None,
                        title_y: top + s.px(FIRST_TITLE),
                        title: title.clone(),
                    });
                    first_row = top + s.px(FIRST_NEXT);
                }
            }
        } else if let Some(last) = last_row_top {
            first_row = last + s.px(BLOCK_NEXT);
        }
        for (index, _) in block.apps.iter().enumerate() {
            slots.push(match props.view {
                AppsView::List => {
                    let row = s.px(LIST_ROW);
                    let y = first_row + index as f32 * row;
                    last_row_top = Some(y);
                    Slot {
                        icon: Rect {
                            x: b.x + m.side + s.px(6.0),
                            y: y + (row - m.list_icon) / 2.0,
                            width: m.list_icon,
                            height: m.list_icon,
                        },
                        highlight: Rect {
                            x: b.x + m.side,
                            y,
                            width: b.width - m.side * 2.0,
                            height: row,
                        },
                        name_x: b.x + s.px(LIST_NAME_X),
                        name_y: y + row / 2.0,
                    }
                }
                _ => {
                    let column = index % COLUMNS;
                    let row = index / COLUMNS;
                    let center = b.x + s.px(FIRST_COLUMN_CENTER + column as f32 * COLUMN_PITCH);
                    let y = first_row + row as f32 * s.px(ROW_PITCH);
                    last_row_top = Some(y);
                    let pad = s.px(HIGHLIGHT_PAD);
                    Slot {
                        icon: Rect {
                            x: center - m.icon / 2.0,
                            y,
                            width: m.icon,
                            height: m.icon,
                        },
                        highlight: Rect {
                            x: center - s.px(COLUMN_PITCH) / 2.0 + pad,
                            y: y - pad,
                            width: s.px(COLUMN_PITCH) - pad * 2.0,
                            height: s.px(ROW_PITCH) - pad,
                        },
                        name_x: center,
                        name_y: y + m.icon + s.px(NAME_DROP),
                    }
                }
            });
        }
        top = first_row;
    }
    let end = match (props.view, last_row_top) {
        (AppsView::List, Some(last)) => last + s.px(LIST_ROW) + s.px(GRID_GAP),
        (_, Some(last)) => last + m.icon + s.px(NAME_DROP) + s.px(NAME_SIZE) + s.px(GRID_GAP),
        _ => m.content_top(),
    };
    Layout {
        slots,
        headers,
        end,
    }
}

/// Aplica el desplazamiento a todo lo que se coloca en el contenido.
pub(crate) fn scrolled(value: f32, props: &AppsProps) -> f32 {
    value - props.scroll
}

/// Cuánto se puede desplazar el contenido como máximo.
pub fn apps_max_scroll(props: &AppsProps) -> f32 {
    let bottom = props.bounds.y + props.bounds.height;
    (layout(props).end - bottom).max(0.0)
}

/// Anchos de las píldoras: reparten por igual todo el ancho; la que lo necesita por su texto, se
/// queda con el que pide y las demás se reparten el resto (así lo hace Apple).
fn chip_widths(props: &AppsProps, measure: Measure) -> Vec<f32> {
    let m = Metrics::of(props);
    let s = m.scale;
    let wanted: Vec<f32> = props
        .categories
        .iter()
        .map(|name| chip_width(measure(name, m.chip_size, false), s.0))
        .collect();
    let gap = s.px(CHIP_GAP);
    let available = props.bounds.width - m.side * 2.0 - gap * wanted.len().saturating_sub(1) as f32;
    let mut fixed = vec![false; wanted.len()];
    loop {
        let free = fixed.iter().filter(|&&is_fixed| !is_fixed).count();
        let taken: f32 = wanted
            .iter()
            .zip(&fixed)
            .filter(|(_, is_fixed)| **is_fixed)
            .map(|(width, _)| *width)
            .sum();
        let share = if free == 0 {
            0.0
        } else {
            (available - taken) / free as f32
        };
        let mut changed = false;
        for (index, width) in wanted.iter().enumerate() {
            if !fixed[index] && *width > share {
                fixed[index] = true;
                changed = true;
            }
        }
        if !changed {
            return wanted
                .iter()
                .zip(&fixed)
                .map(|(width, is_fixed)| if *is_fixed { *width } else { share })
                .collect();
        }
    }
}

/// Rectángulos de las píldoras, de izquierda a derecha, llenando el ancho de la ventana.
pub(crate) fn chip_rects(props: &AppsProps, measure: Measure) -> Vec<Rect> {
    let m = Metrics::of(props);
    let s = m.scale;
    let mut x = props.bounds.x + m.side;
    let y = props.bounds.y + s.px(CHIP_TOP);
    chip_widths(props, measure)
        .into_iter()
        .map(|width| {
            let rect = Rect {
                x,
                y,
                width,
                height: s.px(CHIP_HEIGHT),
            };
            x += width + s.px(CHIP_GAP);
            rect
        })
        .collect()
}

/// La ficha de la categoría elegida, dentro del campo de búsqueda.
pub(crate) fn token_rect(props: &AppsProps, measure: Measure) -> Option<Rect> {
    let name = props.categories.get(props.category?)?;
    let m = Metrics::of(props);
    let s = m.scale;
    Some(Rect {
        x: m.title_x - s.px(4.0),
        y: m.title_center - s.px(CHIP_HEIGHT) / 2.0,
        width: chip_width(measure(name, m.chip_size, false), s.0),
        height: s.px(CHIP_HEIGHT),
    })
}

/// Dónde va el botón ⋯ (esquina superior derecha), para que la app ponga ahí el botón del
/// Dropdown Menu compacto.
pub fn apps_more_bounds(props: &AppsProps) -> Rect {
    Metrics::of(props).more
}

fn inside(rect: Rect, x: f32, y: f32) -> bool {
    x >= rect.x && x < rect.x + rect.width && y >= rect.y && y < rect.y + rect.height
}

/// Qué hay bajo el punto, o `None` si es la ventana vacía o queda fuera de ella.
pub fn apps_hit(props: &AppsProps, measure: Measure, x: f32, y: f32) -> Option<AppsHit> {
    if !inside(props.bounds, x, y) {
        return None;
    }
    let m = Metrics::of(props);
    if inside(m.more, x, y) {
        return Some(AppsHit::More);
    }
    if let Some(token) = token_rect(props, measure)
        && inside(token, x, y)
    {
        return Some(AppsHit::Token);
    }
    if y < m.separator_y {
        if props.category.is_none() {
            for (index, chip) in chip_rects(props, measure).into_iter().enumerate() {
                if inside(chip, x, y) {
                    return Some(AppsHit::Chip(index));
                }
            }
        }
        if y < props.bounds.y + m.scale.px(TITLE_CENTER * 2.0) {
            return Some(AppsHit::Search);
        }
        return None;
    }
    layout(props)
        .slots
        .into_iter()
        .map(|slot| Rect {
            y: scrolled(slot.highlight.y, props),
            ..slot.highlight
        })
        .position(|rect| inside(rect, x, y) && inside(m.viewport, x, y))
        .map(AppsHit::App)
}

/// Si la app cae dentro de la zona visible del contenido.
pub(crate) fn is_on_screen(top: f32, height: f32, viewport: Rect) -> bool {
    top + height > viewport.y && top < viewport.y + viewport.height
}

/// Texto recortado con "…" hasta que quepa en el ancho de una celda.
pub(crate) fn fit_name(name: &str, size: f32, scale: Scale, measure: Measure) -> String {
    fit(name, size, scale.px(NAME_WIDTH), measure)
}

/// Texto recortado con "…" hasta que quepa en `width`.
pub(crate) fn fit(text: &str, size: f32, width: f32, measure: Measure) -> String {
    if measure(text, size, false) <= width {
        return text.to_owned();
    }
    let mut kept: Vec<char> = text.chars().collect();
    while kept.len() > 1 {
        kept.pop();
        let candidate: String = kept.iter().collect::<String>().trim_end().to_owned() + "…";
        if measure(&candidate, size, false) <= width {
            return candidate;
        }
    }
    "…".to_owned()
}

/// Las apps visibles, en su orden, para quien las necesite junto a su posición.
pub(crate) fn visible_items<'a>(props: &'a AppsProps) -> Vec<&'a AppsItem> {
    apps_visible(props)
        .into_iter()
        .filter_map(|index| props.apps.get(index))
        .collect()
}
