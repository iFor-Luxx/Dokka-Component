use dokka_ui::scene::{Rect, Scene};
use dokka_ui::sidebar::{
    SidebarItem, SidebarPlace, SidebarProps, SidebarSection, SidebarSize, sidebar, sidebar_glass,
};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let items = vec![SidebarItem {
        id: 1,
        label: "Documentos".to_owned(),
        icon: None,
        selected_icon: None,
        badge: None,
        count: "12".to_owned(),
        children: Vec::new(),
        open: false,
    }];
    let sections = [SidebarSection {
        title: "Favoritos".to_owned(),
        closed: false,
        items,
    }];
    let props = SidebarProps {
        sections: &sections,
        selected: Some(1),
        hovered: None,
        size: SidebarSize::Compact,
        place: SidebarPlace::Edge,
        top: 16.0,
        scroll: 0.0,
        empty: "Sin resultados",
    };
    let window = Rect {
        x: 0.0,
        y: 0.0,
        width: 600.0,
        height: 400.0,
    };
    let parts = sidebar(theme, window, 220.0, &props);
    scene
        .glass
        .push(sidebar_glass(&parts, SidebarPlace::Edge, false));
    scene.flat_panels.extend(parts.highlights);
    scene.icons.extend(parts.icons);
    scene.texts.extend(parts.texts);
}
