use dokka_ui::checkbox::{CheckState, checkbox};
use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let (panel, mark, text) = checkbox(theme, 20.0, 30.0, "Abrir al iniciar", CheckState::On);
    scene.flat_panels.push(panel);
    scene.icons.extend(mark);
    scene.texts.push(text);
}
