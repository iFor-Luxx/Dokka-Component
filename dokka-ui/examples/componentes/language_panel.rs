use dokka_ui::language_panel::{LanguageEntry, LanguageIcons, language_panel, language_size};
use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let languages = [
        LanguageEntry {
            id: 1,
            name: "Español".to_owned(),
            is_active: true,
        },
        LanguageEntry {
            id: 2,
            name: "English".to_owned(),
            is_active: false,
        },
    ];
    let size = language_size(&languages);
    let bounds = Rect {
        x: 10.0,
        y: 10.0,
        width: size.width,
        height: size.height,
    };
    let icons = LanguageIcons::new(theme);
    scene.overlay = Some(language_panel(theme, &icons, bounds, &languages, None));
}
