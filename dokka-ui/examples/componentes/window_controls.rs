use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;
use dokka_ui::window_controls::{TrafficButtons, traffic_icons};

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    // Con foco y sin el cursor encima.
    scene.icons.extend(traffic_icons(
        theme,
        &TrafficButtons::new(theme),
        true,
        false,
    ));
}
