use dokka_ui::model::Version;
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;
use dokka_ui::update_card::{
    UpdateCardIcons, UpdateCardProps, update_card_panel, update_card_size,
};

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = UpdateCardProps {
        app_name: "Mi app",
        version: Version {
            major: 1,
            minor: 2,
            patch: 0,
        },
        is_test: false,
    };
    let size = update_card_size();
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    let icons = UpdateCardIcons::new(theme);
    scene.overlay = Some(update_card_panel(theme, &icons, bounds, &props, None));
}
