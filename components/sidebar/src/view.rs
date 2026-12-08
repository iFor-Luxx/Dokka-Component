//! La barra. El tamaño grande es la de la ventana de Ajustes; el compacto, el
//! de Finder y Notas.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

use crate::{SidebarHit, SidebarItem, SidebarPlace, SidebarProps, SidebarSize};

const COMPACT_ROW: f32 = 28.0;
const COMPACT_ICON: f32 = 16.0;
const HEADER: f32 = 28.0;
/// Sitio de la flecha de las filas con hijas y sangría de estas.
const DISCLOSURE: f32 = 14.0;
const INDENT: f32 = 16.0;
const CHEVRON: f32 = 10.0;

/// Lo que hay que pintar. Las filas (`highlights`, `icons` y `texts`) van
/// recortadas a `clip`.
#[derive(Debug, Clone)]
pub struct SidebarParts {
    pub panel: Panel,
    /// El fondo de la fila elegida y el de la que está bajo el cursor, en ese
    /// orden. Miden cero cuando no se ven.
    pub highlights: [Panel; 2],
    pub icons: Vec<Icon>,
    pub texts: Vec<Text>,
    pub hits: Vec<(Rect, SidebarHit)>,
    pub clip: Rect,
    /// Alto de todas las filas: sirve para saber cuánto se puede desplazar.
    pub content: f32,
}

/// El fondo de la barra en la columna izquierda de `window`, de ancho `width`.
pub fn sidebar_panel(theme: &Theme, window: Rect, width: f32, place: SidebarPlace) -> Panel {
    let floating = place == SidebarPlace::Floating;
    let inset = if floating {
        measures::SIDEBAR_INSET
    } else {
        0.0
    };
    Panel {
        bounds: Rect {
            x: window.x + inset,
            y: window.y + inset,
            width: width - inset,
            height: (window.height - inset * 2.0).max(0.0),
        },
        corner_radius: if floating {
            measures::SIDEBAR_RADIUS
        } else {
            0.0
        },
        border_width: measures::SIDEBAR_BORDER_WIDTH,
        tint: theme.settings.sidebar,
        border: theme.settings.sidebar_border,
    }
}

/// Sitio para una casilla de búsqueda bajo los botones de ventana.
pub fn sidebar_search_bounds(window: Rect, width: f32) -> Rect {
    Rect {
        x: window.x + measures::SIDEBAR_INSET + measures::SIDEBAR_MARGIN,
        y: window.y + measures::SEARCH_TOP,
        width: width - measures::SIDEBAR_INSET - measures::SIDEBAR_MARGIN * 2.0,
        height: measures::SEARCH_HEIGHT,
    }
}

fn faded(color: Color, alpha: u8) -> Color {
    Color { alpha, ..color }
}

fn flat(bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

fn icon(x: f32, middle: f32, side: f32, drawing: &Arc<Drawing>) -> Icon {
    Icon {
        x,
        y: middle - side / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::clone(drawing))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

/// La flecha: hacia la derecha cerrada y hacia abajo abierta.
fn chevron(x: f32, middle: f32, open: bool, color: Color) -> Icon {
    let points = if open {
        [(18.0, 34.0), (50.0, 68.0), (82.0, 34.0)]
    } else {
        [(34.0, 18.0), (68.0, 50.0), (34.0, 82.0)]
    };
    let [a, b, c] = points;
    let line = |from, to| Shape::Line {
        from,
        to,
        width: 13.0,
        color,
    };
    let drawing = Arc::new(Drawing {
        shapes: vec![line(a, b), line(b, c)],
    });
    icon(x, middle, CHEVRON, &drawing)
}

/// Lo que se va acumulando al bajar por la lista.
struct Rows<'a> {
    theme: &'a Theme,
    props: &'a SidebarProps<'a>,
    parts: SidebarParts,
    /// Borde izquierdo y ancho de las filas.
    left: f32,
    width: f32,
    /// Alguna fila tiene hijas: todas dejan el sitio de la flecha.
    nested: bool,
    y: f32,
}

impl Rows<'_> {
    fn large(&self) -> bool {
        self.props.size == SidebarSize::Large
    }

    /// Solo se puede pulsar lo que asoma por el recorte.
    fn hit(&mut self, area: Rect, hit: SidebarHit) {
        let clip = self.parts.clip;
        let top = area.y.max(clip.y);
        let bottom = (area.y + area.height).min(clip.y + clip.height);
        if bottom > top {
            let seen = Rect {
                y: top,
                height: bottom - top,
                ..area
            };
            self.parts.hits.push((seen, hit));
        }
    }

    fn header(&mut self, index: usize, title: &str, closed: bool) {
        let middle = self.y + HEADER / 2.0 + 2.0;
        let soft = faded(self.theme.settings.row_text, 130);
        self.parts.texts.push(Text {
            x: self.left + 8.0,
            center_y: middle,
            content: title.to_owned(),
            size: 11.0,
            is_bold: true,
            color: soft,
            align: TextAlign::Left,
        });
        let at = self.left + self.width - CHEVRON - 8.0;
        self.parts.icons.push(chevron(at, middle, !closed, soft));
        let area = Rect {
            x: self.left,
            y: self.y,
            width: self.width,
            height: HEADER,
        };
        self.hit(area, SidebarHit::Section(index));
        self.y += HEADER;
    }

    fn item(&mut self, item: &SidebarItem, depth: usize) {
        let large = self.large();
        let (pitch, height) = if large {
            (measures::ROW_PITCH, measures::ROW_HIGHLIGHT_HEIGHT)
        } else {
            (COMPACT_ROW, COMPACT_ROW)
        };
        let middle = self.y + pitch / 2.0;
        let area = Rect {
            x: self.left,
            y: middle - height / 2.0,
            width: self.width,
            height,
        };
        let radius = measures::row_highlight_radius();
        let selected = self.props.selected == Some(item.id);
        let over = matches!(
            self.props.hovered,
            Some(SidebarHit::Item(id) | SidebarHit::Disclosure(id)) if id == item.id
        );
        let colors = &self.theme.settings;
        if selected {
            self.parts.highlights[0] = flat(area, radius, colors.selection);
        } else if over {
            self.parts.highlights[1] = flat(area, radius, colors.hover);
        }
        let ink = if selected {
            colors.row_text_selected
        } else {
            colors.row_text
        };

        let mut x = self.left + 8.0 + depth as f32 * INDENT;
        if self.nested {
            if !item.children.is_empty() {
                let at = x - 3.0;
                let soft = faded(ink, 150);
                self.parts.icons.push(chevron(at, middle, item.open, soft));
                let zone = Rect {
                    x: at - 4.0,
                    width: CHEVRON + 8.0,
                    ..area
                };
                self.hit(zone, SidebarHit::Disclosure(item.id));
            }
            x += DISCLOSURE;
        }
        let glyph = if selected {
            item.selected_icon.as_ref().or(item.icon.as_ref())
        } else {
            item.icon.as_ref()
        };
        if let Some(badge) = &item.badge {
            let side = measures::BADGE_SIDE;
            self.parts.icons.push(icon(x, middle, side, badge));
            if let Some(glyph) = glyph {
                let inner = measures::ROW_ICON_SIDE;
                let at = x + (side - inner) / 2.0;
                self.parts.icons.push(icon(at, middle, inner, glyph));
            }
            x += side + measures::BADGE_TEXT_GAP;
        } else if let Some(glyph) = glyph {
            self.parts.icons.push(icon(x, middle, COMPACT_ICON, glyph));
            x += COMPACT_ICON + 8.0;
        }
        self.parts.texts.push(Text {
            x,
            center_y: middle,
            content: item.label.clone(),
            size: measures::ROW_TEXT_SIZE,
            is_bold: false,
            color: ink,
            align: TextAlign::Left,
        });
        if !item.count.is_empty() {
            self.parts.texts.push(Text {
                x: self.left + self.width - 10.0,
                center_y: middle,
                content: item.count.clone(),
                size: 12.0,
                is_bold: false,
                color: faded(ink, 150),
                align: TextAlign::Right,
            });
        }
        self.hit(area, SidebarHit::Item(item.id));
        self.y += pitch;
    }
}

/// La barra en la columna izquierda de `window`, de ancho `width`.
pub fn sidebar(theme: &Theme, window: Rect, width: f32, props: &SidebarProps) -> SidebarParts {
    // Las filas no se mueven al pasar de flotante a pegada al borde.
    let inner = width - measures::SIDEBAR_INSET;
    let top = window.y + props.top;
    let bottom = window.y + window.height - measures::SIDEBAR_INSET - 4.0;
    let clip = Rect {
        x: window.x,
        y: top,
        width,
        height: (bottom - top).max(0.0),
    };
    let hidden = |tint| {
        let nowhere = Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        };
        flat(nowhere, measures::row_highlight_radius(), tint)
    };
    let mut rows = Rows {
        theme,
        props,
        parts: SidebarParts {
            panel: sidebar_panel(theme, window, width, props.place),
            highlights: [
                hidden(theme.settings.selection),
                hidden(theme.settings.hover),
            ],
            icons: Vec::new(),
            texts: Vec::new(),
            // El primero que coincide gana: la flecha va antes que su fila.
            hits: Vec::new(),
            clip,
            content: 0.0,
        },
        left: window.x + measures::SIDEBAR_INSET + measures::ROW_HIGHLIGHT_MARGIN,
        width: inner - measures::ROW_HIGHLIGHT_MARGIN * 2.0,
        nested: props
            .sections
            .iter()
            .flat_map(|section| &section.items)
            .any(|item| !item.children.is_empty()),
        y: top - props.scroll,
    };
    let start = rows.y;
    for (index, section) in props.sections.iter().enumerate() {
        if !section.title.is_empty() {
            rows.header(index, &section.title, section.closed);
            if section.closed {
                continue;
            }
        }
        for item in &section.items {
            rows.item(item, 0);
            if item.open {
                for child in &item.children {
                    rows.item(child, 1);
                }
            }
        }
    }
    rows.parts.content = rows.y - start;
    if rows.parts.content <= 0.0 {
        rows.parts.texts.push(Text {
            x: window.x + measures::SIDEBAR_INSET + inner / 2.0,
            center_y: top + measures::ROW_PITCH / 2.0,
            content: props.empty.to_owned(),
            size: measures::EMPTY_TEXT_SIZE,
            is_bold: false,
            color: theme.settings.search_text,
            align: TextAlign::Center,
        });
    }
    rows.parts
}

/// Qué hay bajo el punto.
pub fn sidebar_hit(parts: &SidebarParts, x: f32, y: f32) -> Option<SidebarHit> {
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
    use crate::SidebarSection;

    const WINDOW: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 600.0,
        height: 400.0,
    };

    #[test]
    fn the_large_rows_sit_where_the_settings_list_had_them() {
        let theme = dokka_theme::light();
        let sections = [SidebarSection {
            items: (0..3)
                .map(|id| SidebarItem {
                    id,
                    ..SidebarItem::default()
                })
                .collect(),
            ..SidebarSection::default()
        }];
        let props = SidebarProps {
            sections: &sections,
            selected: Some(1),
            size: SidebarSize::Large,
            top: measures::ROWS_TOP,
            ..SidebarProps::default()
        };
        let parts = sidebar(&theme, WINDOW, measures::SIDEBAR_WIDTH, &props);
        let chosen = parts.highlights[0].bounds;
        assert_eq!(chosen.x, measures::row_highlight_left());
        assert_eq!(chosen.width, measures::row_highlight_width());
        assert_eq!(
            chosen.y,
            measures::row_middle(1) - measures::ROW_HIGHLIGHT_HEIGHT / 2.0
        );
        assert_eq!(
            sidebar_hit(&parts, chosen.x + 5.0, chosen.y + 5.0),
            Some(SidebarHit::Item(1))
        );
    }
}
