use dokka_ui::preview_card::{PreviewWindow, WindowButtonIcons, preview_card, preview_size};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    // `window` es el identificador de la ventana de la que se muestra la miniatura.
    let windows = [PreviewWindow {
        window: 1,
        title: "Documento".to_owned(),
    }];
    let size = preview_size(windows.len(), false);
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    let icons = WindowButtonIcons::new(theme);
    scene.overlay = Some(preview_card(theme, &icons, bounds, &windows, None, None));
}
