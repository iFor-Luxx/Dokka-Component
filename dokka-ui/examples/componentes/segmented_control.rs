use dokka_ui::scene::{Rect, Scene};
use dokka_ui::segmented_control::{
    SegmentedProps, SegmentedStyle, segmented_panels, segmented_texts, segmented_touch,
};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = SegmentedProps {
        options: vec!["Día".to_owned(), "Semana".to_owned(), "Mes".to_owned()],
        selected: 1,
        style: SegmentedStyle::Gray,
    };
    let touch = segmented_touch(Rect {
        x: 20.0,
        y: 20.0,
        width: 280.0,
        height: 44.0,
    });
    scene
        .flat_panels
        .extend(segmented_panels(theme, touch, &props));
    scene.texts.extend(segmented_texts(theme, touch, &props));
}
