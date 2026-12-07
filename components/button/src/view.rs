use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, installer, updates};

use crate::{ButtonProps, ButtonSize, ButtonStyle};

/// Alto que le corresponde a cada tamaño; el ancho lo eliges tú.
pub fn button_height(size: ButtonSize) -> f32 {
    match size {
        ButtonSize::Regular => updates::BUTTON_HEIGHT,
        ButtonSize::Large => installer::BUTTON_HEIGHT,
        ButtonSize::Alert => updates::ALERT_BUTTON_HEIGHT,
    }
}

/// El fondo y su etiqueta.
pub fn button(theme: &Theme, bounds: Rect, props: &ButtonProps<'_>) -> (Panel, Text) {
    let [idle, hover, press] = match props.style {
        ButtonStyle::Accent => [
            theme.updates.accent,
            theme.updates.accent_hover,
            theme.updates.accent_pressed,
        ],
        ButtonStyle::Muted => [
            theme.updates.muted,
            theme.updates.muted_hover,
            theme.updates.muted_pressed,
        ],
        ButtonStyle::Danger => [
            theme.installer.danger,
            theme.installer.danger_hover,
            theme.installer.danger_pressed,
        ],
    };
    let tint = if props.pressed {
        press
    } else if props.hovered {
        hover
    } else {
        idle
    };
    let panel = Panel {
        bounds,
        corner_radius: match props.size {
            ButtonSize::Regular => updates::BUTTON_RADIUS,
            ButtonSize::Large => installer::BUTTON_RADIUS,
            ButtonSize::Alert => bounds.height / 2.0,
        },
        border_width: 0.0,
        tint,
        border: tint,
    };
    let text = Text {
        x: bounds.x + bounds.width / 2.0,
        center_y: bounds.y + bounds.height / 2.0,
        content: props.label.to_owned(),
        size: match props.size {
            ButtonSize::Regular => updates::BUTTON_TEXT_SIZE,
            ButtonSize::Large => installer::BUTTON_TEXT_SIZE,
            ButtonSize::Alert => updates::ALERT_BUTTON_TEXT_SIZE,
        },
        is_bold: props.size != ButtonSize::Alert,
        color: match props.style {
            ButtonStyle::Muted => theme.updates.text,
            ButtonStyle::Accent | ButtonStyle::Danger => theme.menu.highlighted_text,
        },
        align: TextAlign::Center,
    };
    (panel, text)
}

/// `true` si el punto cae dentro del botón.
pub fn button_hit(bounds: Rect, x: f32, y: f32) -> bool {
    x >= bounds.x && x < bounds.x + bounds.width && y >= bounds.y && y < bounds.y + bounds.height
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pressed_wins_over_hover() {
        let theme = dokka_theme::light();
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: button_height(ButtonSize::Regular),
        };
        let props = ButtonProps {
            hovered: true,
            pressed: true,
            ..ButtonProps::default()
        };
        let (panel, _) = button(&theme, bounds, &props);
        assert_eq!(panel.tint, theme.updates.accent_pressed);
        assert!(button_hit(bounds, 10.0, 10.0));
        assert!(!button_hit(bounds, 200.0, 10.0));
    }
}
