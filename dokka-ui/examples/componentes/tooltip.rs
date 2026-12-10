use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;
use dokka_ui::tooltip::help_tag;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    // Texto, ancho del texto, cursor, borde inferior del control y ancho de pantalla.
    let tag = help_tag(theme, "Guardar los cambios", 130.0, 120.0, 40.0, 800.0);
    scene.flat_panels.push(tag.panel);
    scene.texts.push(tag.text);
}
