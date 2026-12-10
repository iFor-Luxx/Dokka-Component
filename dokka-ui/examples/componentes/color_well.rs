use dokka_ui::color_well::{Layer, WELL_HEIGHT, WELL_WIDTH, WellState, color_well};
use dokka_ui::scene::{Color, Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let state = WellState {
        active: false,
        hovered: false,
        target: false,
        chevron: true,
    };
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: WELL_WIDTH,
        height: WELL_HEIGHT,
    };
    for layer in color_well(theme, bounds, Color::rgba(0, 122, 255, 255), state) {
        match layer {
            Layer::Panel(panel) => scene.flat_panels.push(panel),
            Layer::Icon(icon) => scene.icons.push(icon),
            Layer::Text(text) => scene.texts.push(text),
            Layer::Clip { panels, .. } => scene.flat_panels.extend(panels),
        }
    }
}
