use dokka_ui::button::{ButtonProps, ButtonSize, ButtonStyle, button, button_height};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = ButtonProps {
        label: "Guardar",
        style: ButtonStyle::Accent,
        size: ButtonSize::Large,
        hovered: false,
        pressed: false,
    };
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: 120.0,
        height: button_height(props.size),
    };
    let (panel, text) = button(theme, bounds, &props);
    scene.flat_panels.push(panel);
    scene.texts.push(text);
}
