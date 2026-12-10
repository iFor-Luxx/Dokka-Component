use dokka_ui::scene::{Scene, Size};
use dokka_ui::search_field::{SearchFieldProps, search_cursor, search_label, search_panel};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = SearchFieldProps {
        // Las medidas salen del tamaño de la pantalla (o ventana) donde van.
        screen: Size {
            width: 960.0,
            height: 680.0,
        },
        query: "notas".to_owned(),
        focused: true,
        cursor_visible: true,
    };
    scene.flat_panels.push(search_panel(theme, &props));
    scene.texts.push(search_label(theme, &props));
    scene.cursors.push(search_cursor(theme, &props));
}
