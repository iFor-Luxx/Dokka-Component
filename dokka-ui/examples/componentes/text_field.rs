use dokka_ui::scene::{Rect, Scene};
use dokka_ui::text_field::{TextEdit, TextFieldProps, text_field};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    // La app guarda el `TextEdit` y le pasa las teclas.
    let edit = TextEdit::new("Hola");
    let props = TextFieldProps {
        placeholder: "Nombre",
        focused: false,
        caret_visible: false,
    };
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: 240.0,
        height: 28.0,
    };
    let measure = |text: &str| text.chars().count() as f32 * 7.0;
    let parts = text_field(theme, bounds, &edit, &props, &measure);
    scene.flat_panels.push(parts.panel);
    scene.texts.push(parts.text);
}
