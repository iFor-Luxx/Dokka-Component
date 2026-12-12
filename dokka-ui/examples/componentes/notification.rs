use dokka_ui::notification::{NotificationProps, notification, notification_glass};
use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = NotificationProps {
        title: "Copia terminada",
        subtitle: "",
        body: "Se copiaron 24 archivos.",
        icon: None,
        actions: &[],
        reply: None,
        caret_visible: false,
        reveal: 0.0,
        clear_all: 0.0,
        hovered_action: None,
    };
    let measure = |text: &str, size: f32, _bold: bool| text.chars().count() as f32 * size * 0.5;
    let parts = notification(theme, &props, 10.0, 10.0, &measure);
    scene.glass.push(notification_glass(&parts));
    scene.icons.push(parts.icon);
    scene.texts.extend(parts.texts);
}
