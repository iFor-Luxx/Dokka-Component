use std::sync::Arc;

use dokka_ui::page_header::{PageHeader, page_header};
use dokka_ui::scene::{Color, Drawing, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let header = PageHeader {
        color: Color::rgba(0, 122, 255, 255),
        glyph: Arc::new(Drawing { shapes: Vec::new() }),
        title: "General",
        help: ["Los ajustes básicos de la app.", ""],
        close: None,
    };
    let parts = page_header(theme, 20.0, 20.0, 440.0, &header);
    scene.flat_panels.extend(parts.panels);
    scene.icons.push(parts.icon);
    scene.texts.extend(parts.texts);
}
