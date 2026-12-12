use dokka_ui::alert::{AlertButton, AlertProps, AlertRole, alert, alert_glass};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let buttons = [
        AlertButton::new("Cancelar", AlertRole::Cancel),
        AlertButton::new("Eliminar", AlertRole::Destructive),
    ];
    let props = AlertProps {
        title: "Eliminar la nota",
        body: "No se puede deshacer.",
        icon: None,
        caution: true,
        buttons: &buttons,
        check: "",
        checked: false,
        field: None,
        secure: false,
        placeholder: "",
        caret_visible: false,
        hovered: None,
        pressed: None,
    };
    let window = Rect {
        x: 0.0,
        y: 0.0,
        width: 520.0,
        height: 380.0,
    };
    // El ancho de cada texto lo sabe quien pinta; aquí va una estimación.
    let measure = |text: &str, size: f32, _bold: bool| text.chars().count() as f32 * size * 0.5;
    let parts = alert(theme, &props, window, 0.0, &measure);
    // El oscurecido va antes que el cristal; el cristal es del motor, no un panel plano.
    scene.panels.push(parts.dim);
    scene.glass.push(alert_glass(&parts, false));
    scene.icons.extend(parts.icons);
    scene.texts.extend(parts.texts);
    for (panel, text) in parts.buttons {
        scene.flat_panels.push(panel);
        scene.texts.push(text);
    }
}
