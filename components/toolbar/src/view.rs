//! El dibujo: un cristal por grupo, con lo suyo encima.

use std::sync::Arc;

use dokka_dropdown_menu::IconBuilder;
use dokka_icons::search_field_icon;
use dokka_liquid::lens_panel;
use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Text, TextAlign};
use dokka_search_field::{search_clear, search_label_at};
use dokka_segmented_control::SegmentedGlide;
use dokka_theme::Theme;

use crate::blend::blend;
use crate::icons::{chevron, more};
use crate::layout::ITEM;
use crate::{
    ToolbarHit, ToolbarPress, ToolbarProps, ToolbarSearch, toolbar_button, toolbar_layout,
};

const ICON: f32 = 17.0;
const CHEVRON: f32 = 11.0;
/// Lo que gana el grupo al pulsarlo, de ancho y de alto.
const GROWTH: f32 = 6.0;
/// Cuánto se alarga hacia donde se jala, por cada unidad apartada.
const STRETCH: f32 = 0.55;
/// Lo que crece la lente respecto a la marca, de ancho y de alto.
const LENS: (f32, f32) = (12.0, 10.0);
const ACCENT: Color = Color::rgba(10, 122, 255, 255);
const WHITE: Color = Color::rgba(255, 255, 255, 255);

/// Un cristal de la barra con lo que lleva.
#[derive(Debug, Clone)]
pub struct ToolbarPiece {
    /// Grupo del que es; `None` para » y el buscador.
    pub group: Option<usize>,
    /// El cristal. Píntalo con desenfoque de lo de detrás.
    pub glass: Panel,
    /// Resaltados y marcas, planos.
    pub plates: Vec<Panel>,
    /// Dibujos.
    pub icons: Vec<Icon>,
    /// Letras.
    pub texts: Vec<Text>,
    /// La marca hecha lente: píntala encima de todo, con su sombra.
    pub lens: Option<Panel>,
    /// Opacidad de toda la pieza: baja mientras se funde en » o sale de él.
    pub opacity: f32,
    /// Opacidad de lo de dentro, además de la anterior.
    pub content: f32,
}

/// La barra lista para pintar.
#[derive(Debug, Clone, Default)]
pub struct ToolbarParts {
    /// Los cristales, de izquierda a derecha.
    pub pieces: Vec<ToolbarPiece>,
    /// Título y subtítulo, sueltos sobre el contenido.
    pub title: Vec<Text>,
    /// Dónde va el cursor del buscador, si toca: x, arriba y alto.
    pub cursor: Option<Rect>,
}

fn faded(color: Color, alpha: u8) -> Color {
    Color { alpha, ..color }
}

fn flat(bounds: Rect, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: bounds.height / 2.0,
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

fn glass(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: bounds.height / 2.0,
        border_width: 1.0,
        tint: theme.menu.background,
        border: theme.menu.border,
    }
}

fn icon(drawing: Drawing, center_x: f32, center_y: f32, side: f32) -> Icon {
    Icon {
        x: center_x - side / 2.0,
        y: center_y - side / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::new(drawing))),
        placeholder: faded(WHITE, 0),
        placeholder_radius: 0.0,
    }
}

/// Un botón: su marca o resaltado, su dibujo y la flecha.
fn button(theme: &Theme, piece: &mut ToolbarPiece, props: &ToolbarProps<'_>, hit: ToolbarHit) {
    let ToolbarHit::Button { group, index } = hit else {
        return;
    };
    let Some(button) = props.groups.get(group).and_then(|g| g.buttons.get(index)) else {
        return;
    };
    let Some(area) = toolbar_button(props, group, index) else {
        return;
    };
    let plate = Rect {
        x: area.x + 3.0,
        y: area.y + 3.0,
        width: area.width - 6.0,
        height: area.height - 6.0,
    };
    let text = theme.menu.text;
    if button.prominent {
        piece.plates.push(flat(plate, ACCENT));
    } else if button.selected {
        piece.plates.push(flat(plate, faded(text, 30)));
    } else if props.hovered == Some(hit) {
        piece.plates.push(flat(plate, faded(text, 18)));
    }
    if props.opened == Some(hit) {
        return;
    }
    let color = match (button.prominent, button.disabled) {
        (true, _) => WHITE,
        (false, true) => faded(text, 80),
        (false, false) => text,
    };
    let middle = area.y + area.height / 2.0;
    let mut center = area.x + area.width / 2.0;
    if button.menu {
        center -= CHEVRON / 2.0 + 1.0;
        let arrow = center + ICON / 2.0 + CHEVRON / 2.0 + 2.0;
        piece
            .icons
            .push(icon(chevron(faded(color, 170)), arrow, middle, CHEVRON));
    }
    let build: IconBuilder = button.icon;
    piece.icons.push(icon(build(color), center, middle, ICON));
}

fn piece(theme: &Theme, group: Option<usize>, bounds: Rect) -> ToolbarPiece {
    ToolbarPiece {
        group,
        glass: glass(theme, bounds),
        plates: Vec::new(),
        icons: Vec::new(),
        texts: Vec::new(),
        lens: None,
        opacity: 1.0,
        content: 1.0,
    }
}

/// La lupa, que al desplegarse es el buscador.
fn search(theme: &Theme, props: &ToolbarProps<'_>, area: Rect, parts: &mut ToolbarParts) {
    let Some(search) = props.search else {
        return;
    };
    let text = theme.menu.text;
    let middle = area.y + area.height / 2.0;
    let mut glass = piece(theme, None, area);
    let open = search.open.clamp(0.0, 1.0);
    // La lupa va del centro del círculo al principio del campo.
    let lens = area.x + ITEM / 2.0 - 3.0 * open;
    glass
        .icons
        .push(icon(search_field_icon(text), lens, middle, ICON));
    if open > 0.6 {
        let left = area.x + ITEM - 4.0;
        let (label, color) = if search.query.is_empty() {
            ("Buscar", faded(text, 120))
        } else {
            (search.query, text)
        };
        glass
            .texts
            .push(search_label_at(color, left, middle, label, 13.0));
        if let Some(clear) = search_clear(area, search.query) {
            glass.plates.push(clear.circle);
            glass.texts.push(clear.cross);
        }
        parts.cursor = search.cursor.then_some(Rect {
            x: left + search.query_width + 1.0,
            y: middle - 8.0,
            width: 1.5,
            height: 16.0,
        });
    }
    parts.pieces.push(glass);
}

/// La barra completa. Con el buscador a medio abrir, los grupos que dejan de
/// caber se funden en » poco a poco.
pub fn toolbar(theme: &Theme, props: &ToolbarProps<'_>) -> ToolbarParts {
    let now = arranged(theme, props);
    let Some(open) = props
        .search
        .map(|search| search.open)
        .filter(|&open| open > 0.0 && open < 1.0)
    else {
        return now;
    };
    let at = |open| ToolbarProps {
        search: props.search.map(|search| ToolbarSearch { open, ..search }),
        ..props.clone()
    };
    let (closed, opened) = (at(0.0), at(1.0));
    blend(
        now,
        &toolbar_layout(props),
        (arranged(theme, &closed), &toolbar_layout(&closed)),
        (arranged(theme, &opened), &toolbar_layout(&opened)),
        open,
    )
}

/// La barra tal como queda con este reparto.
fn arranged(theme: &Theme, props: &ToolbarProps<'_>) -> ToolbarParts {
    let layout = toolbar_layout(props);
    let mut parts = ToolbarParts::default();
    for (group, area) in layout.groups.iter().enumerate() {
        let (Some(area), Some(buttons)) = (area, props.groups.get(group)) else {
            continue;
        };
        let mut glass = piece(theme, Some(group), *area);
        for index in 0..buttons.buttons.len() {
            button(
                theme,
                &mut glass,
                props,
                ToolbarHit::Button { group, index },
            );
        }
        parts.pieces.push(glass);
    }
    if let Some(area) = layout.overflow {
        let mut glass = piece(theme, None, area);
        if props.hovered == Some(ToolbarHit::Overflow) {
            glass.plates.push(flat(area, faded(theme.menu.text, 18)));
        }
        if props.opened != Some(ToolbarHit::Overflow) {
            let center = (area.x + area.width / 2.0, area.y + area.height / 2.0);
            glass
                .icons
                .push(icon(more(theme.menu.text), center.0, center.1, ICON));
        }
        parts.pieces.push(glass);
    }
    if let Some(area) = layout.search {
        search(theme, props, area, &mut parts);
    }
    let middle = props.bounds.y + props.bounds.height / 2.0;
    let mut line = |content: &str, center_y, size, is_bold, alpha| {
        if !content.is_empty() {
            parts.title.push(Text {
                x: layout.title_x,
                center_y,
                content: content.to_owned(),
                size,
                is_bold,
                color: faded(theme.menu.text, alpha),
                align: TextAlign::Left,
            });
        }
    };
    let lift = if props.subtitle.is_empty() { 0.0 } else { 7.0 };
    line(props.title, middle - lift, 14.0, true, 255);
    line(props.subtitle, middle + 9.0, 11.0, false, 140);
    parts
}

/// El grupo pulsado se hincha, se ilumina y sigue un poco al cursor.
pub fn toolbar_press(piece: &mut ToolbarPiece, press: &ToolbarPress) {
    let lift = press.lift();
    let (pull_x, pull_y) = press.pull();
    let rest = piece.glass.bounds;
    if rest.width <= 0.0 || rest.height <= 0.0 {
        return;
    }
    let width = rest.width + GROWTH * lift + pull_x.abs() * STRETCH;
    let height = rest.height + GROWTH * lift + pull_y.abs() * STRETCH;
    let now = Rect {
        x: rest.x + (rest.width - width) / 2.0 + pull_x,
        y: rest.y + (rest.height - height) / 2.0 + pull_y,
        width,
        height,
    };
    let (sx, sy) = (now.width / rest.width, now.height / rest.height);
    let place = |x: f32, y: f32| (now.x + (x - rest.x) * sx, now.y + (y - rest.y) * sy);
    piece.glass.bounds = now;
    piece.glass.corner_radius = now.height / 2.0;
    let light = (lift * 70.0) as u8;
    piece.glass.tint.alpha = piece.glass.tint.alpha.saturating_add(light);
    let grown = 1.0 + GROWTH * lift / rest.height;
    for plate in piece.plates.iter_mut().chain(&mut piece.lens) {
        let b = plate.bounds;
        let (x, y) = place(b.x + b.width / 2.0, b.y + b.height / 2.0);
        let (width, height) = (b.width * grown, b.height * grown);
        plate.bounds = Rect {
            x: x - width / 2.0,
            y: y - height / 2.0,
            width,
            height,
        };
        plate.corner_radius = height / 2.0;
    }
    for drawing in &mut piece.icons {
        let half = drawing.side / 2.0;
        let (x, y) = place(drawing.x + half, drawing.y + half);
        drawing.side *= grown;
        drawing.x = x - drawing.side / 2.0;
        drawing.y = y - drawing.side / 2.0;
    }
    for text in &mut piece.texts {
        (text.x, text.center_y) = place(text.x, text.center_y);
    }
}

/// Pone en un grupo la lente donde diga `glide`: se alza sobre el botón pulsado
/// y se desliza a sus vecinos. Si el grupo tiene un botón marcado, la marca es
/// la propia lente en reposo. Llámala antes de [`toolbar_press`].
pub fn toolbar_slide(
    theme: &Theme,
    props: &ToolbarProps<'_>,
    piece: &mut ToolbarPiece,
    glide: &SegmentedGlide,
) {
    let Some(group) = piece.group else {
        return;
    };
    let Some(buttons) = props.groups.get(group).map(|g| &g.buttons) else {
        return;
    };
    let marked = buttons.iter().any(|b| b.selected);
    if !marked && glide.lift() <= 0.0 {
        return;
    }
    let Some(area) = toolbar_layout(props).groups.get(group).copied().flatten() else {
        return;
    };
    let shift = piece.glass.bounds.x - area.x;
    let position = glide.position().max(0.0);
    let before = toolbar_button(props, group, position.floor() as usize);
    let after = toolbar_button(props, group, position.ceil() as usize);
    let (Some(a), Some(b)) = (before, after) else {
        return;
    };
    let share = position.fract();
    let width = a.width + (b.width - a.width) * share;
    let rest = Rect {
        x: a.x + (b.x - a.x) * share + shift + 3.0,
        y: a.y + 3.0,
        width: width - 6.0,
        height: a.height - 6.0,
    };
    let color = faded(theme.menu.text, 30);
    piece.plates.clear();
    if glide.lift() <= 0.0 {
        piece.plates.push(flat(rest, color));
    } else {
        let grown = (rest.width + LENS.0, rest.height + LENS.1);
        piece.lens = Some(lens_panel(rest, grown, glide.lift(), color, WHITE));
    }
}
