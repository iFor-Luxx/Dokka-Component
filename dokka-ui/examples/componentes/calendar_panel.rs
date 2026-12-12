use dokka_ui::calendar_panel::{CalendarProps, Liquid, NavPillIcons, calendar_panel};
use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let props = CalendarProps {
        shown: (2026, 12),
        selected: (2026, 12, 10),
        today: (2026, 12, 10),
        monday_first: true,
        wheels: None,
        opacity: 1.0,
        hovered: None,
        liquid: Liquid::default(),
        slide: None,
    };
    let calendar = calendar_panel(theme, &NavPillIcons::new(theme), 10.0, 10.0, &props);
    scene.flat_panels.push(calendar.card);
    scene.flat_panels.extend(calendar.parts.panels);
    scene.icons.extend(calendar.parts.icons);
    scene.texts.extend(calendar.parts.texts);
}
