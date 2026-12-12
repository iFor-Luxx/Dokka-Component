use dokka_ui::scene::{Rect, Scene};
use dokka_ui::spotlight::{SpotlightIcons, SpotlightProps, spotlight_panel, spotlight_size};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = SpotlightProps {
        query: String::new(),
        results: Vec::new(),
        highlighted: None,
        category: None,
        hovered: None,
        buttons: Default::default(),
        height: 0.0,
        cursor_visible: true,
        query_width: 0.0,
        completion_width: 0.0,
        intro: false,
        intro_hovered: false,
    };
    let size = spotlight_size(&props);
    let bounds = Rect {
        x: 20.0,
        y: 20.0,
        width: size.width,
        height: size.height,
    };
    scene.overlay = Some(spotlight_panel(
        theme,
        &SpotlightIcons::new(theme),
        bounds,
        &props,
    ));
}
