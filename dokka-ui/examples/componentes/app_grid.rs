use dokka_ui::app_grid::{
    AppGridItem, AppGridProps, AppsItem, AppsProps, AppsView, app_highlight, app_icons, app_texts,
    apps_window,
};
use dokka_ui::scene::{Rect, Scene, Size};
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
    ejemplo_apps(theme, scene);
}

/// La ventana Apps (estilo Tahoe): cristal con título, categorías y las apps ordenadas.
pub(crate) fn ejemplo_apps(theme: &Theme, scene: &mut Scene) {
    let categories = ["Utilidades", "Productividad", "Ocio"];
    let apps: Vec<AppsItem> = [
        ("Calculadora", 0),
        ("Correo", 1),
        ("Música", 2),
        ("Notas", 1),
        ("Reloj", 0),
    ]
    .map(|(name, category)| AppsItem {
        name: name.to_owned(),
        image: None,
        category,
        suggested: category == 1,
    })
    .to_vec();
    let props = AppsProps {
        apps: &apps,
        categories: &categories,
        category: None,
        query: "",
        caret_visible: false,
        view: AppsView::Categories,
        dark: false,
        draw_more: true,
        highlighted: Some(1),
        hovered_chip: None,
        scroll: 0.0,
        bounds: Rect {
            x: 20.0,
            y: 160.0,
            width: 760.0,
            height: 420.0,
        },
    };
    let measure = |text: &str, size: f32, _bold: bool| text.chars().count() as f32 * size * 0.5;
    let parts = apps_window(theme, &props, &measure);
    scene.overlay = Some(parts.frame);
    scene.submenu = Some(parts.content);
}
