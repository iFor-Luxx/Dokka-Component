use dokka_ui::dock::{DockItem, DockProps, dock, dock_layout};
use dokka_ui::model::DockPosition;
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let items = ["Correo", "Notas", "Fotos"].map(|label| DockItem {
        image: None,
        label: label.to_owned(),
        running: label == "Correo",
        minimized: None,
        lift: 0.0,
    });
    let props = DockProps {
        items: &items,
        separator_after: None,
        position: DockPosition::Bottom,
        scale: 1.0,
        magnification: 0.5,
        cursor: None,
    };
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        width: 800.0,
        height: 600.0,
    };
    // El dock devuelve la escena entera.
    *scene = dock(theme, &props, &dock_layout(screen, &props));
}
