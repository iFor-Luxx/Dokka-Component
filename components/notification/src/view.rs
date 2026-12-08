//! El banner. Medidas: esquinas de 20, icono a 10 del borde, texto desde 58.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Icon, IconImage, Panel, Rect, Shape, Text, TextAlign};
use dokka_text_field::{TextFieldParts, TextFieldProps, text_field};
use dokka_theme::Theme;

use crate::wrap::wrap;
use crate::{Measure, NotificationHit, NotificationProps};

pub const NOTIFICATION_WIDTH: f32 = 344.0;
pub const NOTIFICATION_RADIUS: f32 = 20.0;
const ICON: f32 = 38.0;
const ICON_X: f32 = 10.0;
const TEXT_X: f32 = 58.0;
const TOP: f32 = 12.0;
const BOTTOM: f32 = 13.0;
const TRAILING: f32 = 14.0;
const LINE: f32 = 17.0;
const SIZE: f32 = 13.0;
const MIN_HEIGHT: f32 = 62.0;
/// La fila de acciones o de respuesta, con su margen de abajo.
const ROW: f32 = 40.0;
const BUTTON: f32 = 30.0;
const SIDE: f32 = 10.0;
const CLOSE: f32 = 22.0;
const CLEAR_ALL: f32 = 92.0;
const ACCENT: Color = Color::rgba(0, 122, 255, 255);

/// La ✕ de la esquina, que puede abrirse en "Borrar todo".
#[derive(Debug, Clone)]
pub struct NotificationClose {
    pub glass: Panel,
    /// El aspa, mientras no se haya abierto.
    pub icon: Icon,
    pub icon_opacity: f32,
    pub label: Text,
    pub label_opacity: f32,
    /// Opacidad de todo el botón.
    pub opacity: f32,
}

/// Lo que hay que pintar, en este orden.
#[derive(Debug, Clone)]
pub struct NotificationParts {
    pub glass: Panel,
    pub icon: Icon,
    pub texts: Vec<Text>,
    /// Botones de las acciones.
    pub actions: Vec<(Panel, Text)>,
    /// La casilla de la respuesta.
    pub reply: Option<TextFieldParts>,
    /// El botón de enviar, con su flecha.
    pub send: Option<(Panel, Icon)>,
    /// Opacidad de las acciones; se recortan al cristal.
    pub row_opacity: f32,
    pub close: Option<NotificationClose>,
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

type Stroke = ((f32, f32), (f32, f32));

fn drawn(x: f32, y: f32, side: f32, lines: &[Stroke], color: Color) -> Icon {
    let shapes = lines
        .iter()
        .map(|&(from, to)| Shape::Line {
            from,
            to,
            width: 10.0,
            color,
        })
        .collect();
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(Arc::new(Drawing { shapes }))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    }
}

/// La notificación con su esquina superior izquierda en (`x`, `y`). Su alto
/// sale en `glass.bounds`.
pub fn notification(
    theme: &Theme,
    props: &NotificationProps,
    x: f32,
    y: f32,
    measure: &Measure,
) -> NotificationParts {
    let ink = theme.menu.text;
    let width = NOTIFICATION_WIDTH;
    let space = width - TEXT_X - TRAILING;
    let mut lines = Vec::new();
    for (text, most, bold) in [
        (props.title, 2, true),
        (props.subtitle, 1, true),
        (props.body, 3, false),
    ] {
        for line in wrap(text, space, most, SIZE, bold, measure) {
            lines.push((line, bold));
        }
    }
    let block = lines.len() as f32 * LINE;
    let base = (TOP + block + BOTTOM).max(MIN_HEIGHT);
    let start = y + (base - block) / 2.0;
    let texts = lines
        .into_iter()
        .enumerate()
        .map(|(index, (content, is_bold))| Text {
            x: x + TEXT_X,
            center_y: start + LINE * (index as f32 + 0.5),
            content,
            size: SIZE,
            is_bold,
            color: ink,
            align: TextAlign::Left,
        })
        .collect();

    let replying = props.reply.is_some();
    let reveal = props.reveal.clamp(0.0, 1.0);
    let grown = if replying || !props.actions.is_empty() {
        ROW * reveal
    } else {
        0.0
    };
    let row_y = y + base - 2.0;

    let mut actions = Vec::new();
    let mut reply = None;
    let mut send = None;
    if let Some(edit) = props.reply {
        let field = Rect {
            x: x + SIDE,
            y: row_y,
            width: width - SIDE * 2.0 - BUTTON - 8.0,
            height: BUTTON,
        };
        let mut look = theme.clone();
        look.settings.row_text = ink;
        look.settings.card = faded(ink, 18);
        look.settings.card_border = faded(ink, 30);
        let props = TextFieldProps {
            placeholder: "Responder…",
            focused: true,
            caret_visible: props.caret_visible,
        };
        let plain = |text: &str| measure(text, 14.0, false);
        reply = Some(text_field(&look, field, edit, &props, &plain));
        let button = Rect {
            x: x + width - SIDE - BUTTON,
            y: row_y,
            width: BUTTON,
            height: BUTTON,
        };
        let ready = !edit.text().is_empty();
        let white = Color::rgba(255, 255, 255, 255);
        let arrow = drawn(
            button.x + 7.0,
            button.y + 7.0,
            16.0,
            &[
                ((50.0, 90.0), (50.0, 12.0)),
                ((50.0, 12.0), (18.0, 44.0)),
                ((50.0, 12.0), (82.0, 44.0)),
            ],
            if ready { white } else { faded(ink, 120) },
        );
        let tint = if ready { ACCENT } else { faded(ink, 22) };
        send = Some((flat(button, BUTTON / 2.0, tint), arrow));
    } else if !props.actions.is_empty() {
        let count = props.actions.len() as f32;
        let each = (width - SIDE * 2.0 - 8.0 * (count - 1.0)) / count;
        for (index, label) in props.actions.iter().enumerate() {
            let bounds = Rect {
                x: x + SIDE + (each + 8.0) * index as f32,
                y: row_y,
                width: each,
                height: BUTTON,
            };
            let alpha = if props.hovered_action == Some(index) {
                46
            } else {
                24
            };
            let text = Text {
                x: bounds.x + each / 2.0,
                center_y: row_y + BUTTON / 2.0,
                content: (*label).to_owned(),
                size: SIZE,
                is_bold: false,
                color: ink,
                align: TextAlign::Center,
            };
            actions.push((flat(bounds, BUTTON / 2.0, faded(ink, alpha)), text));
        }
    }

    let glass = Panel {
        bounds: Rect {
            x,
            y,
            width,
            height: base + grown,
        },
        corner_radius: NOTIFICATION_RADIUS,
        border_width: 1.0,
        tint: theme.menu.background,
        border: theme.menu.border,
    };
    NotificationParts {
        glass,
        icon: Icon {
            x: x + ICON_X,
            y: y + (base - ICON) / 2.0,
            side: ICON,
            image: props.icon.clone(),
            placeholder: faded(ink, 40),
            placeholder_radius: 9.0,
        },
        texts,
        actions,
        reply,
        send,
        row_opacity: reveal,
        close: (reveal > 0.01).then(|| close(theme, props, x, y)),
    }
}

/// La ✕ montada en la esquina; con `clear_all` se alarga hacia dentro.
fn close(theme: &Theme, props: &NotificationProps, x: f32, y: f32) -> NotificationClose {
    let open = props.clear_all.clamp(0.0, 1.0);
    let bounds = Rect {
        x: x - 6.0,
        y: y - 6.0,
        width: CLOSE + (CLEAR_ALL - CLOSE) * open,
        height: CLOSE,
    };
    let ink = theme.menu.text;
    let mut tint = theme.menu.background;
    tint.alpha = 235;
    NotificationClose {
        glass: Panel {
            bounds,
            corner_radius: CLOSE / 2.0,
            border_width: 1.0,
            tint,
            border: theme.menu.border,
        },
        icon: drawn(
            bounds.x + 7.0,
            bounds.y + 7.0,
            8.0,
            &[((5.0, 5.0), (95.0, 95.0)), ((95.0, 5.0), (5.0, 95.0))],
            ink,
        ),
        icon_opacity: (1.0 - open * 2.0).max(0.0),
        label: Text {
            x: bounds.x + bounds.width / 2.0,
            center_y: bounds.y + CLOSE / 2.0,
            content: "Borrar todo".to_owned(),
            size: 11.0,
            is_bold: true,
            color: ink,
            align: TextAlign::Center,
        },
        label_opacity: (open * 2.0 - 1.0).max(0.0),
        opacity: props.reveal.clamp(0.0, 1.0),
    }
}

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Qué hay bajo el punto en la notificación ya dibujada.
pub fn notification_hit(parts: &NotificationParts, x: f32, y: f32) -> Option<NotificationHit> {
    if let Some(close) = &parts.close
        && inside(close.glass.bounds, x, y)
    {
        return Some(NotificationHit::Close);
    }
    if !inside(parts.glass.bounds, x, y) {
        return None;
    }
    if parts.row_opacity > 0.5 {
        if let Some(index) = parts
            .actions
            .iter()
            .position(|(panel, _)| inside(panel.bounds, x, y))
        {
            return Some(NotificationHit::Action(index));
        }
        if let Some((panel, _)) = &parts.send
            && inside(panel.bounds, x, y)
        {
            return Some(NotificationHit::Send);
        }
        if let Some(field) = &parts.reply
            && inside(field.panel.bounds, x, y)
        {
            return Some(NotificationHit::Field);
        }
    }
    Some(NotificationHit::Body)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ten(text: &str, _: f32, _: bool) -> f32 {
        text.chars().count() as f32 * 7.0
    }

    #[test]
    fn it_grows_only_when_the_actions_show() {
        let theme = dokka_theme::light();
        let mut props = NotificationProps {
            title: "Mensajes",
            body: "Hola",
            actions: &["Responder"],
            ..NotificationProps::default()
        };
        let still = notification(&theme, &props, 0.0, 0.0, &ten);
        assert_eq!(still.glass.bounds.height, MIN_HEIGHT);
        assert!(still.close.is_none());
        props.reveal = 1.0;
        let open = notification(&theme, &props, 0.0, 0.0, &ten);
        assert_eq!(open.glass.bounds.height, MIN_HEIGHT + ROW);
        let (button, _) = &open.actions[0];
        let hit = notification_hit(&open, button.bounds.x + 4.0, button.bounds.y + 4.0);
        assert_eq!(hit, Some(NotificationHit::Action(0)));
    }
}
