use dokka_ui::combo_box::{COMBO_HEIGHT, ComboProps, combo_box};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::text_field::TextEdit;
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let edit = TextEdit::new("Madrid");
    let props = ComboProps {
        placeholder: "Ciudad",
        focused: false,
        caret_visible: false,
        open: false,
    };
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: 220.0,
        height: COMBO_HEIGHT,
    };
    let measure = |text: &str| text.chars().count() as f32 * 7.0;
    let parts = combo_box(theme, bounds, &edit, &props, &measure);
    scene.flat_panels.push(parts.field.panel);
    scene.flat_panels.push(parts.button);
    scene.texts.push(parts.field.text);
    scene.icons.push(parts.chevron);
}
