use dokka_ui::popover::{POPOVER_WIDTH, popover_detached, popover_panel};
use dokka_ui::scene::{Scene, Size};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let size = Size {
        width: POPOVER_WIDTH,
        height: 160.0,
    };
    let popover = popover_detached(size, 20.0, 20.0);
    scene.panels.push(popover_panel(theme, popover.bounds));
}
