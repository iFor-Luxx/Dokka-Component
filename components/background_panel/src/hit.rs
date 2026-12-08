use dokka_scene::Rect;
use dokka_theme::background as measures;

use crate::layout::{close_rect, row_rect};
use crate::{BackgroundApp, BackgroundHit};

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// La fila o la X que hay en el punto.
pub fn background_hit(
    bounds: Rect,
    x: f32,
    y: f32,
    apps: &[BackgroundApp],
) -> Option<BackgroundHit> {
    let visible = measures::visible_rows(apps.len());
    apps.iter()
        .take(visible)
        .enumerate()
        .find_map(|(index, app)| {
            let row = row_rect(bounds, index);
            if !inside(row, x, y) {
                None
            } else if inside(close_rect(row), x, y) {
                Some(BackgroundHit::Quit(app.id))
            } else {
                Some(BackgroundHit::Row(app.id))
            }
        })
}

/// La fila siguiente (`step` 1) o anterior (-1) a la señalada, para el teclado.
pub fn background_next(
    apps: &[BackgroundApp],
    current: Option<BackgroundHit>,
    step: isize,
) -> Option<BackgroundHit> {
    let count = measures::visible_rows(apps.len()) as isize;
    let at = current.and_then(|hit| {
        let (BackgroundHit::Row(id) | BackgroundHit::Quit(id)) = hit;
        apps.iter().position(|app| app.id == id)
    });
    let next = match at {
        Some(at) => at as isize + step,
        None if step < 0 => count - 1,
        None => 0,
    };
    apps.get(next.rem_euclid(count.max(1)) as usize)
        .map(|app| BackgroundHit::Row(app.id))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::background_size;
    use dokka_model::TrayItemId;

    #[test]
    fn the_right_edge_quits_and_the_rest_opens() {
        let apps = [BackgroundApp::new(TrayItemId(7), "Una", None)];
        let size = background_size(apps.len());
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: size.width,
            height: size.height,
        };
        let y = size.height - 20.0;
        let open = background_hit(bounds, 40.0, y, &apps);
        assert_eq!(open, Some(BackgroundHit::Row(TrayItemId(7))));
        let quit = background_hit(bounds, size.width - 24.0, y, &apps);
        assert_eq!(quit, Some(BackgroundHit::Quit(TrayItemId(7))));
        assert_eq!(background_next(&[], None, 1), None);
    }
}
