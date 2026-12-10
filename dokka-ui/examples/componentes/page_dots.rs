use dokka_ui::page_dots::{PageDotsProps, page_dots};
use dokka_ui::scene::{Scene, Size};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = PageDotsProps {
        // Las medidas salen del tamaño de la pantalla (o ventana) donde van.
        screen: Size {
            width: 960.0,
            height: 680.0,
        },
        total: 5,
        current: 1,
    };
    scene.dots.extend(page_dots(theme, &props));
}
