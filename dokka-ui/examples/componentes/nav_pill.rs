use dokka_ui::nav_pill::{
    NavPillIcons, NavPillProps, nav_pill_divider, nav_pill_icons, nav_pill_panel,
};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = NavPillProps {
        bounds: Rect {
            x: 20.0,
            y: 20.0,
            width: 72.0,
            height: 32.0,
        },
        can_previous: true,
        can_next: false,
        hovered: None,
        liquid: Default::default(),
    };
    scene.flat_panels.push(nav_pill_panel(theme, &props));
    scene.dividers.push(nav_pill_divider(theme, &props));
    scene
        .icons
        .extend(nav_pill_icons(theme, &NavPillIcons::new(theme), &props));
}
