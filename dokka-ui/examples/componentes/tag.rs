use dokka_ui::scene::{Rect, Scene};
use dokka_ui::tag::{NOTICE_HEIGHT, NoticeKind, notice, notice_width};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(_theme: &Theme, scene: &mut Scene) {
    // Se le pasa el ancho del texto, medido por la app.
    let width = notice_width(48.0);
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width,
        height: NOTICE_HEIGHT,
    };
    let tag = notice(bounds, "Nuevo", NoticeKind::New, false);
    scene.flat_panels.push(tag.panel);
    scene.flat_panels.push(tag.dot);
    scene.texts.push(tag.text);
}
