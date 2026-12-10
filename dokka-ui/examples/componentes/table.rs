use dokka_ui::scene::{Rect, Scene};
use dokka_ui::table::{Accessory, ListRow, ListSection, grouped_list};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let sections = [ListSection {
        header: "Red".to_owned(),
        footer: String::new(),
        rows: vec![ListRow {
            id: 1,
            label: "Wi-Fi".to_owned(),
            icon: None,
            accessory: Accessory::Value("Casa".to_owned()),
        }],
    }];
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: 360.0,
        height: 240.0,
    };
    let parts = grouped_list(theme, bounds, &sections, None, 0.0);
    scene.flat_panels.extend(parts.cards);
    scene.flat_panels.extend(parts.highlights);
    scene.flat_panels.extend(parts.lines);
    scene.icons.extend(parts.icons);
    scene.texts.extend(parts.texts);
}
