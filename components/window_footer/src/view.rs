use dokka_button::{ButtonProps, ButtonSize, ButtonStyle, button, button_hit};
use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

use crate::{FooterControl, FooterProps};

/// Alto del pie, medido desde el borde inferior de la ventana.
pub fn window_footer_height() -> f32 {
    measures::FOOTER_HEIGHT
}

fn button_bounds(window: Rect, control: FooterControl) -> Rect {
    let primary = Rect {
        x: window.x + window.width - measures::FOOTER_MARGIN - measures::PRIMARY_WIDTH,
        y: window.y + window.height - measures::FOOTER_HEIGHT + measures::FOOTER_GAP,
        width: measures::PRIMARY_WIDTH,
        height: measures::BUTTON_HEIGHT,
    };
    match control {
        FooterControl::Primary => primary,
        FooterControl::Secondary => Rect {
            x: primary.x - measures::BUTTON_GAP - measures::SECONDARY_WIDTH,
            width: measures::SECONDARY_WIDTH,
            ..primary
        },
    }
}

/// Botón del pie que hay en el punto, para una ventana que ocupa `window`.
pub fn window_footer_hit(
    window: Rect,
    props: &FooterProps<'_>,
    x: f32,
    y: f32,
) -> Option<FooterControl> {
    [
        (FooterControl::Primary, props.primary),
        (FooterControl::Secondary, props.secondary),
    ]
    .into_iter()
    .find(|(control, label)| label.is_some() && button_hit(button_bounds(window, *control), x, y))
    .map(|(control, _)| control)
}

/// Fondos y textos del pie.
pub fn window_footer(
    theme: &Theme,
    window: Rect,
    props: &FooterProps<'_>,
) -> (Vec<Panel>, Vec<Text>) {
    let mut panels = Vec::new();
    let mut texts = Vec::new();
    let primary = button_bounds(window, FooterControl::Primary);
    if !props.hint.is_empty() {
        texts.push(Text {
            x: window.x + measures::FOOTER_MARGIN + 8.0,
            center_y: primary.y + primary.height / 2.0,
            content: props.hint.to_owned(),
            size: measures::HINT_SIZE,
            is_bold: false,
            color: theme.updates.secondary,
            align: TextAlign::Left,
        });
    }
    for (control, label, style) in [
        (
            FooterControl::Secondary,
            props.secondary,
            ButtonStyle::Muted,
        ),
        (FooterControl::Primary, props.primary, props.primary_style),
    ] {
        let Some(label) = label else {
            continue;
        };
        let (panel, text) = button(
            theme,
            button_bounds(window, control),
            &ButtonProps {
                label,
                style,
                size: ButtonSize::Regular,
                hovered: props.hovered == Some(control),
                pressed: props.pressed == Some(control),
            },
        );
        panels.push(panel);
        texts.push(text);
    }
    (panels, texts)
}
