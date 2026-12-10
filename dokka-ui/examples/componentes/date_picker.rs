use dokka_ui::date_picker::{ROW_HEIGHT, date_label, date_picker_card, date_picker_row};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let row = Rect {
        x: 20.0,
        y: 20.0,
        width: 340.0,
        height: ROW_HEIGHT,
    };
    scene.flat_panels.push(date_picker_card(theme, row));
    let value = date_label((2026, 12, 10));
    let parts = date_picker_row(theme, row, "Fecha", Some(&value), false);
    scene.flat_panels.extend(parts.panels);
    scene.icons.extend(parts.icons);
    scene.texts.extend(parts.texts);
}
