use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;
use dokka_ui::window::{WindowCorner, WindowProps, WindowStyle, window};
use dokka_ui::window_controls::TrafficButtons;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = WindowProps {
        title: "Documento",
        style: WindowStyle::Toolbar,
        corner: WindowCorner::Tahoe,
        active: true,
        over_controls: false,
    };
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: 480.0,
        height: 320.0,
    };
    let parts = window(theme, &TrafficButtons::new(theme), bounds, &props);
    scene.panels.push(parts.frame);
    scene.icons.extend(parts.controls);
    scene.texts.push(parts.title);
}
