use dokka_ui::dropdown_menu::{DropdownRow, DropdownStyle, dropdown_menu, dropdown_menu_size};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let rows = [
        DropdownRow::item("Duplicar"),
        DropdownRow::Separator,
        DropdownRow::item("Eliminar").destructive(),
    ];
    let size = dropdown_menu_size(DropdownStyle::Actions, &rows);
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: size.width,
        height: size.height,
    };
    scene.overlay = Some(dropdown_menu(
        theme,
        DropdownStyle::Actions,
        bounds,
        &rows,
        None,
    ));
}
