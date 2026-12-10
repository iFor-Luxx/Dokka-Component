use dokka_ui::dropdown_list::{DROPDOWN_LIST_HEIGHT, dropdown_list_button};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: 200.0,
        height: DROPDOWN_LIST_HEIGHT,
    };
    scene.overlay = Some(dropdown_list_button(theme, bounds, "Automático", false));
}
