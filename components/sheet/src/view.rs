//! La hoja. Medidas de la imagen de la guía de Apple: esquinas de 28, cápsulas
//! de 28 abajo a la derecha, y colgada cerca del borde superior de la ventana.

use dokka_checkbox::{checkbox, checkbox_hit, radio_button};
use dokka_dropdown_list::{DROPDOWN_LIST_HEIGHT, dropdown_list_button};
use dokka_scene::{Color, Icon, Overlay, Panel, Rect, Text, TextAlign};
use dokka_switch::{SwitchProps, switch_panels, switch_touch};
use dokka_text_field::{
    TextEdit, TextFieldHit, TextFieldParts, TextFieldProps, text_field, text_field_hit,
};
use dokka_theme::Theme;

use crate::wrap::wrap;
use crate::{Measure, SheetHit, SheetItem, SheetPlace, SheetProps, SheetRole};

pub const SHEET_WIDTH: f32 = 420.0;
pub const SHEET_RADIUS: f32 = 28.0;
/// Del borde superior de la ventana a la hoja.
const HANG: f32 = 34.0;
const EDGE: f32 = 28.0;
const BUTTON_EDGE: f32 = 18.0;
const LINE: f32 = 17.0;
const BUTTON: f32 = 28.0;
const BUTTON_MIN: f32 = 88.0;
const GAP: f32 = 8.0;
/// Columna de las etiquetas de campos y opciones.
const LABEL: f32 = 78.0;
const FIELD: f32 = 28.0;
const MARK_ROW: f32 = 26.0;
/// Columna del icono de una novedad.
const FEATURE: f32 = 48.0;
const SWITCH_ROW: f32 = 38.0;
/// La hoja de abajo: ancho, separación de los bordes y esquinas.
const BOTTOM_WIDTH: f32 = 520.0;
const BOTTOM_MARGIN: f32 = 10.0;
const BOTTOM_RADIUS: f32 = 38.0;
const ACCENT: Color = Color::rgba(0, 122, 255, 255);

/// Zona pulsable de una fila.
#[derive(Debug, Clone)]
enum Zone {
    Field(Rect, TextEdit),
    Choice(Rect),
    Mark(f32, f32, f32),
    Switch(Rect),
}

/// Lo que hay que pintar, en este orden.
#[derive(Debug, Clone)]
pub struct SheetParts {
    /// El oscurecido sobre la ventana.
    pub dim: Panel,
    pub glass: Panel,
    pub icons: Vec<Icon>,
    pub texts: Vec<Text>,
    pub fields: Vec<TextFieldParts>,
    pub choices: Vec<Overlay>,
    pub marks: Vec<(Panel, Option<Icon>, Text)>,
    pub buttons: Vec<(Panel, Text)>,
    /// Interruptores: su zona, y su pista y tirador.
    pub switches: Vec<(Rect, [Panel; 2])>,
    /// La barrita para jalar la hoja de abajo.
    pub grabber: Option<Panel>,
    /// Alto con todas las filas; `glass` mide el de reposo.
    pub full: f32,
    zones: Vec<(usize, Zone)>,
}

fn flat(bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: 0.0,
        tint,
        border: Color::rgba(0, 0, 0, 0),
    }
}

fn faded(color: Color, alpha: u8) -> Color {
    Color { alpha, ..color }
}

fn text(x: f32, center_y: f32, content: String, size: f32, is_bold: bool, color: Color) -> Text {
    Text {
        x,
        center_y,
        content,
        size,
        is_bold,
        color,
        align: TextAlign::Left,
    }
}

/// La hoja en `window`, con su alto de reposo: colgada de arriba o pegada abajo.
pub fn sheet(theme: &Theme, props: &SheetProps, window: Rect, measure: &Measure) -> SheetParts {
    match props.place {
        SheetPlace::Hanging => layout(theme, props, window, window.y + HANG, measure),
        // Primero se mide y luego se coloca desde el borde de abajo.
        SheetPlace::Bottom => {
            let rest = layout(theme, props, window, window.y, measure)
                .glass
                .bounds
                .height;
            let y = window.y + window.height - BOTTOM_MARGIN - rest;
            layout(theme, props, window, y, measure)
        }
    }
}

fn layout(
    theme: &Theme,
    props: &SheetProps,
    window: Rect,
    y: f32,
    measure: &Measure,
) -> SheetParts {
    let bottom = props.place == SheetPlace::Bottom;
    let ink = theme.menu.text;
    let width = if bottom {
        BOTTOM_WIDTH.min(window.width - BOTTOM_MARGIN * 2.0)
    } else {
        SHEET_WIDTH.min(window.width - 24.0)
    };
    let radius = if bottom { BOTTOM_RADIUS } else { SHEET_RADIUS };
    let x = (window.x + (window.width - width) / 2.0).round();
    let space = width - EDGE * 2.0;

    // Los controles toman sus colores del texto, así valen en claro y oscuro.
    let mut look = theme.clone();
    look.settings.row_text = ink;
    look.settings.card = faded(ink, 16);
    look.settings.card_border = faded(ink, 34);
    look.installer.text = ink;
    look.menu.background = faded(ink, 16);
    look.menu.border = faded(ink, 34);

    let mut parts = SheetParts {
        dim: flat(window, 0.0, Color::rgba(0, 0, 0, 52)),
        glass: flat(window, SHEET_RADIUS, theme.menu.background),
        icons: Vec::new(),
        texts: Vec::new(),
        fields: Vec::new(),
        choices: Vec::new(),
        marks: Vec::new(),
        buttons: Vec::new(),
        switches: Vec::new(),
        grabber: bottom.then(|| {
            let handle = Rect {
                x: x + width / 2.0 - 18.0,
                y: y + 9.0,
                width: 36.0,
                height: 5.0,
            };
            flat(handle, 2.5, faded(ink, 70))
        }),
        full: 0.0,
        zones: Vec::new(),
    };

    let mut top = y + if bottom { 30.0 } else { 22.0 };
    // Dónde acaban las filas que se ven en reposo.
    let mut fold = None;
    parts.texts.push(text(
        x + EDGE,
        top + 10.0,
        props.title.to_owned(),
        16.0,
        true,
        ink,
    ));
    top += 20.0;
    if !props.body.is_empty() {
        top += 6.0;
        for line in wrap(props.body, space, false, measure) {
            parts
                .texts
                .push(text(x + EDGE, top + LINE / 2.0, line, 13.0, false, ink));
            top += LINE;
        }
    }
    top += 18.0;

    for (index, item) in props.items.iter().enumerate() {
        if bottom && props.fold == Some(index) {
            fold = Some(top);
        }
        let control = Rect {
            x: x + EDGE + LABEL,
            y: top,
            width: space - LABEL,
            height: FIELD,
        };
        match item {
            SheetItem::Feature { icon, title, body } => {
                parts.icons.push(Icon {
                    x: x + EDGE,
                    y: top + 2.0,
                    side: 30.0,
                    image: Some(icon.clone()),
                    placeholder: faded(ink, 40),
                    placeholder_radius: 8.0,
                });
                let left = x + EDGE + FEATURE;
                parts.texts.push(text(
                    left,
                    top + LINE / 2.0,
                    (*title).to_owned(),
                    13.0,
                    true,
                    ink,
                ));
                top += LINE + 2.0;
                for line in wrap(body, space - FEATURE, false, measure) {
                    let soft = faded(ink, 190);
                    parts
                        .texts
                        .push(text(left, top + LINE / 2.0, line, 13.0, false, soft));
                    top += LINE;
                }
                top += 14.0;
            }
            SheetItem::Field {
                label,
                edit,
                placeholder,
            } => {
                parts
                    .texts
                    .push(row_label(x, top + FIELD / 2.0, label, ink));
                let options = TextFieldProps {
                    placeholder,
                    focused: props.focused == Some(index),
                    caret_visible: props.caret_visible,
                };
                let plain = |content: &str| measure(content, 14.0, false);
                parts
                    .fields
                    .push(text_field(&look, control, edit, &options, &plain));
                parts
                    .zones
                    .push((index, Zone::Field(control, (*edit).clone())));
                top += FIELD + 10.0;
            }
            SheetItem::Choice { label, value } => {
                let bounds = Rect {
                    height: DROPDOWN_LIST_HEIGHT,
                    ..control
                };
                parts
                    .texts
                    .push(row_label(x, top + bounds.height / 2.0, label, ink));
                let over = props.hovered == Some(SheetHit::Choice(index));
                parts
                    .choices
                    .push(dropdown_list_button(&look, bounds, value, over));
                parts.zones.push((index, Zone::Choice(bounds)));
                top += bounds.height + 10.0;
            }
            SheetItem::Radio { label, selected } => {
                let middle = top + MARK_ROW / 2.0;
                parts
                    .marks
                    .push(radio_button(&look, x + EDGE, middle, label, *selected));
                let wide = measure(label, 13.0, false);
                parts
                    .zones
                    .push((index, Zone::Mark(x + EDGE, middle, wide)));
                top += MARK_ROW;
            }
            SheetItem::Check { label, checked } => {
                let middle = top + MARK_ROW / 2.0;
                let state = (*checked).into();
                parts
                    .marks
                    .push(checkbox(&look, x + EDGE, middle, label, state));
                let wide = measure(label, 13.0, false);
                parts
                    .zones
                    .push((index, Zone::Mark(x + EDGE, middle, wide)));
                top += MARK_ROW;
            }
            SheetItem::Switch { label, on } => {
                let row = Rect {
                    x: x + EDGE,
                    y: top,
                    width: space,
                    height: SWITCH_ROW,
                };
                parts.texts.push(text(
                    row.x,
                    top + SWITCH_ROW / 2.0,
                    (*label).to_owned(),
                    14.0,
                    false,
                    ink,
                ));
                // `switch_touch` deja un margen a la derecha; aquí no hace falta.
                let mut touch = switch_touch(row);
                touch.x = row.x + row.width - touch.width;
                let panels = switch_panels(&look, touch, &SwitchProps { on: *on });
                parts.switches.push((touch, panels));
                parts.zones.push((index, Zone::Switch(touch)));
                top += SWITCH_ROW;
            }
        }
    }
    top += 14.0;

    // Sobre el cristal, los controles sin marcar necesitan un hilo que los dibuje.
    for (panel, mark, _) in &mut parts.marks {
        if mark.is_none() {
            panel.border_width = 1.0;
            panel.border = faded(ink, 90);
        }
    }

    // Los botones, de derecha a izquierda desde la esquina. Abajo se quedan en
    // el borde de la hoja aunque haya filas escondidas debajo de ellos.
    let hidden = fold.map_or(0.0, |fold| top - 14.0 - fold);
    let top = top - hidden;
    let mut right = x + width - BUTTON_EDGE;
    for (index, button) in props.buttons.iter().enumerate().rev() {
        let wide = (measure(button.label, 13.0, false) + 30.0).max(BUTTON_MIN);
        let bounds = Rect {
            x: right - wide,
            y: top,
            width: wide,
            height: BUTTON,
        };
        right -= wide + GAP;
        let over = button.enabled && props.hovered == Some(SheetHit::Button(index));
        let down = button.enabled && props.pressed == Some(index);
        let (tint, color) = if button.role == SheetRole::Default {
            let shade = match (button.enabled, down, over) {
                (false, _, _) => faded(ACCENT, 90),
                (_, true, _) => Color::rgba(0, 98, 214, 255),
                (_, _, true) => Color::rgba(0, 112, 238, 255),
                _ => ACCENT,
            };
            (shade, Color::rgba(255, 255, 255, 255))
        } else {
            let alpha = if down {
                58
            } else if over {
                38
            } else {
                24
            };
            (faded(ink, alpha), ink)
        };
        let label = Text {
            x: bounds.x + wide / 2.0,
            center_y: top + BUTTON / 2.0,
            content: button.label.to_owned(),
            size: 13.0,
            is_bold: false,
            color,
            align: TextAlign::Center,
        };
        parts
            .buttons
            .push((flat(bounds, BUTTON / 2.0, tint), label));
    }
    // Quedan en el orden de `props.buttons`.
    parts.buttons.reverse();

    parts.glass = Panel {
        bounds: Rect {
            x,
            y,
            width,
            height: top + BUTTON + BUTTON_EDGE - y,
        },
        corner_radius: radius,
        border_width: 1.0,
        tint: theme.menu.background,
        border: theme.menu.border,
    };
    parts.full = parts.glass.bounds.height + hidden;
    parts
}

/// La etiqueta de un campo, pegada a él por la derecha.
fn row_label(x: f32, center_y: f32, label: &str, color: Color) -> Text {
    Text {
        x: x + EDGE + LABEL - 10.0,
        center_y,
        content: label.to_owned(),
        size: 13.0,
        is_bold: false,
        color,
        align: TextAlign::Right,
    }
}

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// La casilla de opciones de la fila `item`, para colgar de ella su menú.
pub fn sheet_choice(parts: &SheetParts, item: usize) -> Option<Rect> {
    parts.zones.iter().find_map(|(index, zone)| match zone {
        Zone::Choice(bounds) if *index == item => Some(*bounds),
        _ => None,
    })
}

/// Qué hay bajo el punto. Los botones apagados no cuentan.
pub fn sheet_hit(parts: &SheetParts, props: &SheetProps, x: f32, y: f32) -> Option<SheetHit> {
    let button = parts
        .buttons
        .iter()
        .position(|(panel, _)| inside(panel.bounds, x, y));
    if let Some(index) = button {
        let enabled = props.buttons.get(index).is_some_and(|b| b.enabled);
        return enabled.then_some(SheetHit::Button(index));
    }
    parts.zones.iter().find_map(|(index, zone)| match zone {
        Zone::Field(bounds, edit) => Some(match text_field_hit(*bounds, edit, x, y)? {
            TextFieldHit::Clear => SheetHit::Clear(*index),
            TextFieldHit::Text => SheetHit::Field(*index),
        }),
        Zone::Choice(bounds) => inside(*bounds, x, y).then_some(SheetHit::Choice(*index)),
        Zone::Mark(left, middle, wide) => {
            checkbox_hit(*left, *middle, *wide, x, y).then_some(SheetHit::Mark(*index))
        }
        Zone::Switch(touch) => inside(*touch, x, y).then_some(SheetHit::Mark(*index)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SheetButton;

    const WINDOW: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 600.0,
        height: 400.0,
    };

    fn seven(content: &str, _: f32, _: bool) -> f32 {
        content.chars().count() as f32 * 7.0
    }

    #[test]
    fn the_default_button_sits_on_the_right_and_can_be_off() {
        let theme = dokka_theme::light();
        let mut save = SheetButton::new("Guardar", SheetRole::Default);
        save.enabled = false;
        let buttons = [SheetButton::new("Cancelar", SheetRole::Cancel), save];
        let props = SheetProps {
            title: "Guardar",
            buttons: &buttons,
            ..SheetProps::default()
        };
        let parts = sheet(&theme, &props, WINDOW, &seven);
        let (cancel, off) = (parts.buttons[0].0.bounds, parts.buttons[1].0.bounds);
        assert!(off.x > cancel.x);
        assert_eq!(
            sheet_hit(&parts, &props, cancel.x + 5.0, cancel.y + 5.0),
            Some(SheetHit::Button(0))
        );
        assert_eq!(sheet_hit(&parts, &props, off.x + 5.0, off.y + 5.0), None);
        assert_eq!(crate::sheet_key(&buttons, "Enter"), None);
        assert_eq!(crate::sheet_key(&buttons, "Escape"), Some(0));
    }
}
