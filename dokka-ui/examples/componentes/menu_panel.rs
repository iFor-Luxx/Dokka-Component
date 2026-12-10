use dokka_ui::menu_panel::{MenuChecks, MenuChevrons, MenuRow, menu_overlay, menu_size};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let rows = [
        MenuRow::checked("Ocultar automáticamente", true),
        MenuRow::Separator,
        MenuRow::item("Ajustes"),
    ];
    let size = menu_size(&rows);
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    scene.overlay = Some(menu_overlay(
        theme,
        &MenuChevrons::new(theme),
        &MenuChecks::new(theme),
        bounds,
        bounds.x + bounds.width / 2.0,
        &rows,
        None,
    ));
}
