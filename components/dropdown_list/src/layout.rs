use dokka_scene::Rect;

/// Alto de la casilla y de cada opción.
pub const DROPDOWN_LIST_HEIGHT: f32 = 32.0;
/// Radio de las esquinas del menú.
pub const DROPDOWN_LIST_RADIUS: f32 = 14.0;
pub(crate) const PADDING: f32 = 5.0;
/// Columna de la marca de la opción elegida.
pub(crate) const CHECK_COLUMN: f32 = 18.0;

/// Dónde se abre el menú: con la opción `selected` justo encima de la casilla
/// `button` y su texto sin moverse. Si así se saliera de `screen`, se corre lo
/// necesario.
pub fn dropdown_list_menu_bounds(
    button: Rect,
    count: usize,
    selected: usize,
    screen: Rect,
) -> Rect {
    let width = button.width + CHECK_COLUMN;
    let height = count as f32 * DROPDOWN_LIST_HEIGHT + PADDING * 2.0;
    let x = button.x - CHECK_COLUMN;
    let y = button.y - PADDING - selected as f32 * DROPDOWN_LIST_HEIGHT;
    Rect {
        x: x.min(screen.x + screen.width - width).max(screen.x),
        y: y.min(screen.y + screen.height - height).max(screen.y),
        width,
        height,
    }
}

/// La opción bajo el punto, en un menú de `count` opciones.
pub fn dropdown_list_hit(menu: Rect, count: usize, x: f32, y: f32) -> Option<usize> {
    let top = menu.y + PADDING;
    if x < menu.x + PADDING || x > menu.x + menu.width - PADDING || y < top {
        return None;
    }
    let index = ((y - top) / DROPDOWN_LIST_HEIGHT) as usize;
    (index < count).then_some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 600.0,
        height: 400.0,
    };
    const BUTTON: Rect = Rect {
        x: 200.0,
        y: 180.0,
        width: 220.0,
        height: DROPDOWN_LIST_HEIGHT,
    };

    #[test]
    fn the_selected_option_lands_on_the_button() {
        let menu = dropdown_list_menu_bounds(BUTTON, 5, 3, SCREEN);
        let middle = BUTTON.y + BUTTON.height / 2.0;
        assert_eq!(dropdown_list_hit(menu, 5, BUTTON.x + 10.0, middle), Some(3));
    }

    #[test]
    fn it_stays_inside_the_screen() {
        let menu = dropdown_list_menu_bounds(BUTTON, 10, 9, SCREEN);
        assert_eq!(menu.y, 0.0);
        let menu = dropdown_list_menu_bounds(BUTTON, 10, 0, SCREEN);
        assert_eq!(menu.y + menu.height, SCREEN.height);
    }
}
