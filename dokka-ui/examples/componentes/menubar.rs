use dokka_ui::menubar::{MenubarEntry, MenubarProps, menubar};
use dokka_ui::scene::Scene;
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let entries = [
        MenubarEntry::Language("ES".to_owned()),
        MenubarEntry::Icon(None),
    ];
    let props = MenubarProps {
        mark: None,
        app_name: "Mi app",
        entries: &entries,
        update: None,
        clock: "jue 10 dic  9:41",
        active: None,
    };
    // La barra devuelve la escena entera, del ancho que se le pida.
    *scene = menubar(theme, 800.0, &props);
}
