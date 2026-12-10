use dokka_ui::scene::{Rect, Scene};
use dokka_ui::storage_bar::{StorageSegment, storage_bar, storage_bar_height, storage_color};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let segments = [
        StorageSegment {
            fraction: 0.4,
            color: storage_color(theme, 0),
        },
        StorageSegment {
            fraction: 0.2,
            color: storage_color(theme, 1),
        },
    ];
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: 320.0,
        height: storage_bar_height(),
    };
    scene
        .flat_panels
        .extend(storage_bar(theme, bounds, &segments));
}
