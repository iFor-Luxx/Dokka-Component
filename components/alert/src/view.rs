//! La alerta. Medidas de la imagen de la guía de Apple: 260 de ancho, esquinas
//! de 30 concéntricas con las cápsulas de 28, que van a 16 del borde.

use dokka_checkbox::{checkbox, checkbox_hit};
use dokka_scene::{Color, Icon, Panel, Rect, Text, TextAlign};
use dokka_text_field::{
    TextEdit, TextFieldHit, TextFieldParts, TextFieldProps, text_field, text_field_hit,
};
use dokka_theme::Theme;

use crate::icons::caution;
use crate::wrap::wrap;
use crate::{AlertButton, AlertHit, AlertProps, AlertRole, Measure};

pub const ALERT_WIDTH: f32 = 260.0;
pub const ALERT_RADIUS: f32 = 30.0;
/// Margen de los botones y del campo, y margen del texto.
const EDGE: f32 = 16.0;
const TEXT_EDGE: f32 = 22.0;
const ICON: f32 = 56.0;
const LINE: f32 = 17.0;
const BUTTON: f32 = 28.0;
const STACK_GAP: f32 = 6.0;
const ROW_GAP: f32 = 8.0;
const FIELD: f32 = 28.0;
const CHECK: f32 = 20.0;
const ACCENT: Color = Color::rgba(0, 122, 255, 255);
const RED: Color = Color::rgba(255, 56, 48, 255);
/// Sobre cristal oscuro hace falta más claro.
const RED_ON_DARK: Color = Color::rgba(255, 112, 104, 255);

/// Lo que hay que pintar, en este orden.
#[derive(Debug, Clone)]
pub struct AlertParts {
    /// El oscurecido sobre la ventana.
    pub dim: Panel,
    pub glass: Panel,
    /// El icono de la app, o el triángulo y el icono pequeño.
    pub icons: Vec<Icon>,
    pub texts: Vec<Text>,
    pub field: Option<TextFieldParts>,
    pub check: Option<(Panel, Option<Icon>, Text)>,
    pub buttons: Vec<(Panel, Text)>,
    /// Zona de la casilla con su texto.
    check_at: Option<(f32, f32, f32)>,
    /// El campo y lo que se ve en él.
    field_at: Option<(Rect, TextEdit)>,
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

/// Lo escrito en forma de puntos, con el mismo cursor y selección.
fn hidden(edit: &TextEdit) -> TextEdit {
    let mut dots = TextEdit::new("•".repeat(edit.text().chars().count()));
    match edit.selection() {
        Some((from, to)) => {
            let (anchor, caret) = if edit.caret() == from {
                (to, from)
            } else {
                (from, to)
            };
            dots.place(anchor, false);
            dots.place(caret, true);
        }
        None => dots.place(edit.caret(), false),
    }
    dots
}

/// Los botones desde `top`: dos en fila si caben, si no apilados.
fn row(
    theme: &Theme,
    props: &AlertProps,
    buttons: &[AlertButton],
    side_by_side: bool,
    x: f32,
    top: f32,
) -> Vec<(Panel, Text)> {
    let ink = theme.menu.text;
    let half = (ALERT_WIDTH - EDGE * 2.0 - ROW_GAP) / 2.0;
    buttons
        .iter()
        .enumerate()
        .map(|(index, button)| {
            let bounds = if side_by_side {
                Rect {
                    x: x + EDGE + (half + ROW_GAP) * index as f32,
                    y: top,
                    width: half,
                    height: BUTTON,
                }
            } else {
                // Apiladas, el último queda arriba.
                let place = (buttons.len() - 1 - index) as f32;
                Rect {
                    x: x + EDGE,
                    y: top + (BUTTON + STACK_GAP) * place,
                    width: ALERT_WIDTH - EDGE * 2.0,
                    height: BUTTON,
                }
            };
            let over = props.hovered == Some(index);
            let down = props.pressed == Some(index);
            let destructive = button.role == AlertRole::Destructive;
            let (tint, color) = if button.role == AlertRole::Default {
                let shade = if down {
                    Color::rgba(0, 98, 214, 255)
                } else if over {
                    Color::rgba(0, 112, 238, 255)
                } else {
                    ACCENT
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
                let red = if ink.red > 128 { RED_ON_DARK } else { RED };
                (faded(ink, alpha), if destructive { red } else { ink })
            };
            let label = Text {
                x: bounds.x + bounds.width / 2.0,
                center_y: bounds.y + BUTTON / 2.0,
                content: button.label.to_owned(),
                size: 13.0,
                is_bold: destructive,
                color,
                align: TextAlign::Center,
            };
            (flat(bounds, BUTTON / 2.0, tint), label)
        })
        .collect()
}

/// La alerta centrada en `window`, corrida `shift` a los lados (al sacudirse).
pub fn alert(
    theme: &Theme,
    props: &AlertProps,
    window: Rect,
    shift: f32,
    measure: &Measure,
) -> AlertParts {
    let ink = theme.menu.text;
    let space = ALERT_WIDTH - TEXT_EDGE * 2.0;
    let title = wrap(props.title, space, true, measure);
    let body = wrap(props.body, space, false, measure);
    let buttons = &props.buttons[..props.buttons.len().min(3)];
    let half = (ALERT_WIDTH - EDGE * 2.0 - ROW_GAP) / 2.0;
    let side_by_side = buttons.len() == 2
        && buttons
            .iter()
            .all(|button| measure(button.label, 13.0, false) + 20.0 <= half);
    let rows = if side_by_side { 1 } else { buttons.len() };

    let mut height = 20.0 + ICON + 12.0 + title.len() as f32 * LINE;
    if !body.is_empty() {
        height += 8.0 + body.len() as f32 * LINE;
    }
    if props.field.is_some() {
        height += 12.0 + FIELD;
    }
    if !props.check.is_empty() {
        height += 12.0 + CHECK;
    }
    height += 16.0 + rows as f32 * (BUTTON + STACK_GAP) - STACK_GAP + EDGE;

    let x = (window.x + (window.width - ALERT_WIDTH) / 2.0 + shift).round();
    let y = (window.y + (window.height - height) / 2.0).round();

    let app = Icon {
        x: x + TEXT_EDGE - 4.0,
        y: y + 20.0,
        side: ICON,
        image: props.icon.clone(),
        placeholder: faded(ink, 40),
        placeholder_radius: 13.0,
    };
    let icons = if props.caution {
        let small = Icon {
            x: app.x + ICON * 0.58,
            y: app.y + ICON * 0.54,
            side: ICON * 0.46,
            ..app.clone()
        };
        vec![caution(app.x, app.y, ICON), small]
    } else {
        vec![app]
    };

    let mut top = y + 20.0 + ICON + 12.0;
    let mut texts = Vec::new();
    let mut write = |lines: Vec<String>, is_bold: bool, top: &mut f32| {
        for content in lines {
            texts.push(Text {
                x: x + TEXT_EDGE,
                center_y: *top + LINE / 2.0,
                content,
                size: 13.0,
                is_bold,
                color: ink,
                align: TextAlign::Left,
            });
            *top += LINE;
        }
    };
    write(title, true, &mut top);
    if !body.is_empty() {
        top += 8.0;
        write(body, false, &mut top);
    }

    let mut look = theme.clone();
    look.settings.row_text = ink;
    look.settings.card = faded(ink, 16);
    look.settings.card_border = faded(ink, 34);
    look.installer.text = ink;

    let mut field = None;
    let mut field_at = None;
    if let Some(edit) = props.field {
        top += 12.0;
        let bounds = Rect {
            x: x + EDGE,
            y: top,
            width: ALERT_WIDTH - EDGE * 2.0,
            height: FIELD,
        };
        let shown = if props.secure {
            hidden(edit)
        } else {
            edit.clone()
        };
        let options = TextFieldProps {
            placeholder: props.placeholder,
            focused: true,
            caret_visible: props.caret_visible,
        };
        let plain = |text: &str| measure(text, 14.0, false);
        field = Some(text_field(&look, bounds, &shown, &options, &plain));
        field_at = Some((bounds, shown));
        top += FIELD;
    }
    let mut check = None;
    let mut check_at = None;
    if !props.check.is_empty() {
        top += 12.0;
        let (left, middle) = (x + TEXT_EDGE, top + CHECK / 2.0);
        let state = props.checked.into();
        check = Some(checkbox(&look, left, middle, props.check, state));
        check_at = Some((left, middle, measure(props.check, 13.0, false)));
        top += CHECK;
    }
    top += 16.0;

    AlertParts {
        dim: flat(window, 0.0, Color::rgba(0, 0, 0, 58)),
        glass: Panel {
            bounds: Rect {
                x,
                y,
                width: ALERT_WIDTH,
                height,
            },
            corner_radius: ALERT_RADIUS,
            border_width: 1.0,
            tint: theme.menu.background,
            border: theme.menu.border,
        },
        icons,
        texts,
        field,
        check,
        buttons: row(theme, props, buttons, side_by_side, x, top),
        check_at,
        field_at,
    }
}

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Qué hay bajo el punto.
pub fn alert_hit(parts: &AlertParts, x: f32, y: f32) -> Option<AlertHit> {
    if let Some(index) = parts
        .buttons
        .iter()
        .position(|(panel, _)| inside(panel.bounds, x, y))
    {
        return Some(AlertHit::Button(index));
    }
    if let Some((left, middle, width)) = parts.check_at
        && checkbox_hit(left, middle, width, x, y)
    {
        return Some(AlertHit::Check);
    }
    let (bounds, shown) = parts.field_at.as_ref()?;
    Some(match text_field_hit(*bounds, shown, x, y)? {
        TextFieldHit::Clear => AlertHit::Clear,
        TextFieldHit::Text => AlertHit::Field,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 600.0,
        height: 400.0,
    };

    fn seven(text: &str, _: f32, _: bool) -> f32 {
        text.chars().count() as f32 * 7.0
    }

    #[test]
    fn two_short_buttons_share_a_row_and_three_stack() {
        let theme = dokka_theme::light();
        let two = [
            AlertButton::new("Cancelar", AlertRole::Cancel),
            AlertButton::new("Guardar", AlertRole::Default),
        ];
        let mut props = AlertProps {
            title: "¿Guardar?",
            buttons: &two,
            ..AlertProps::default()
        };
        let parts = alert(&theme, &props, WINDOW, 0.0, &seven);
        assert_eq!(parts.buttons[0].0.bounds.y, parts.buttons[1].0.bounds.y);
        let three = [two[0], two[0], two[1]];
        props.buttons = &three;
        let parts = alert(&theme, &props, WINDOW, 0.0, &seven);
        assert!(parts.buttons[2].0.bounds.y < parts.buttons[0].0.bounds.y);
        let first = parts.buttons[2].0.bounds;
        assert_eq!(
            alert_hit(&parts, first.x + 5.0, first.y + 5.0),
            Some(AlertHit::Button(2))
        );
    }

    #[test]
    fn a_password_never_shows_what_was_typed() {
        let theme = dokka_theme::light();
        let edit = TextEdit::new("secreto");
        let props = AlertProps {
            title: "Contraseña",
            field: Some(&edit),
            secure: true,
            ..AlertProps::default()
        };
        let parts = alert(&theme, &props, WINDOW, 0.0, &seven);
        let shown = parts.field.map(|field| field.text.content);
        assert_eq!(shown.as_deref(), Some("•••••••"));
    }
}
