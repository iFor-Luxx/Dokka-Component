use dokka_ui::disclosure::disclosure_triangle;
use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    // `open` va de 0 (cerrado) a 1 (abierto).
    let (arrow, text) = disclosure_triangle(theme, 20.0, 30.0, "Opciones avanzadas", 0.0);
    scene.icons.push(arrow);
    scene.texts.push(text);
}
