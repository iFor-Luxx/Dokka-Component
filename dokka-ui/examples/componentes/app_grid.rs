use dokka_ui::app_grid::{AppGridItem, AppGridProps, app_highlight, app_icons, app_texts};
use dokka_ui::scene::{Scene, Size};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = AppGridProps {
        apps: ["Correo", "Notas", "Fotos"]
            .map(|name| AppGridItem {
                name: name.to_owned(),
                image: None,
            })
            .to_vec(),
        highlighted: Some(0),
        screen: Size {
            width: 800.0,
            height: 600.0,
        },
    };
    scene.flat_panels.push(app_highlight(theme, &props));
    scene.icons.extend(app_icons(theme, &props));
    scene.texts.extend(app_texts(theme, &props));
}
