use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;
use dokka_ui::update_window::{UpdateState, UpdateWindowProps, update_window};

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = UpdateWindowProps {
        app_name: "Mi app",
        current: "1.0.0",
        state: UpdateState::UpToDate,
        scroll: 0.0,
        close_hovered: false,
        hovered: None,
        pressed: None,
    };
    *scene = update_window(theme, 0.0, 0.0, &props);
}
