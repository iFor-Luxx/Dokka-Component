use dokka_ui::scene::{Rect, Scene};
use dokka_ui::theme::Theme;
use dokka_ui::toolbar::{
    TOOLBAR_HEIGHT, ToolbarButton, ToolbarGroup, ToolbarProps, ToolbarSide, toolbar,
};

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let groups = [ToolbarGroup {
        side: ToolbarSide::Trailing,
        buttons: vec![ToolbarButton::new(
            "Compartir",
            dokka_ui::icons::battery_mouse_icon,
        )],
    }];
    let props = ToolbarProps {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 560.0,
            height: TOOLBAR_HEIGHT,
        },
        title: "Documentos",
        subtitle: "12 elementos",
        groups: &groups,
        search: None,
        hovered: None,
        opened: None,
    };
    let parts = toolbar(theme, &props);
    scene.texts.extend(parts.title);
    for piece in parts.pieces {
        scene.flat_panels.push(piece.glass);
        scene.flat_panels.extend(piece.plates);
        scene.icons.extend(piece.icons);
        scene.texts.extend(piece.texts);
    }
}
