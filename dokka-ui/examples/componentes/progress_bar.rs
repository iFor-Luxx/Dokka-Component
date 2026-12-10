use dokka_ui::progress_bar::{progress_bar, progress_bar_size};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let size = progress_bar_size();
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: size.width,
        height: size.height,
    };
    scene.flat_panels.extend(progress_bar(theme, bounds, 0.6));
}
