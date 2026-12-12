use dokka_ui::scene::{Rect, Scene};
use dokka_ui::sheet::{
    SheetButton, SheetItem, SheetPlace, SheetProps, SheetRole, sheet, sheet_glass,
};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let items = [SheetItem::Check {
        label: "Incluir las imágenes",
        checked: true,
    }];
    let buttons = [
        SheetButton::new("Cancelar", SheetRole::Cancel),
        SheetButton::new("Exportar", SheetRole::Default),
    ];
    let props = SheetProps {
        place: SheetPlace::Hanging,
        fold: None,
        title: "Exportar",
        body: "Elige qué se incluye.",
        items: &items,
        buttons: &buttons,
        focused: None,
        caret_visible: false,
        hovered: None,
        pressed: None,
    };
    let window = Rect {
        x: 0.0,
        y: 0.0,
        width: 620.0,
        height: 460.0,
    };
    let measure = |text: &str, size: f32, _bold: bool| text.chars().count() as f32 * size * 0.5;
    let parts = sheet(theme, &props, window, &measure);
    scene.panels.push(parts.dim);
    scene.glass.push(sheet_glass(&parts, false));
    scene.icons.extend(parts.icons);
    scene.texts.extend(parts.texts);
    for (panel, mark, text) in parts.marks {
        scene.flat_panels.push(panel);
        scene.icons.extend(mark);
        scene.texts.push(text);
    }
    for (panel, text) in parts.buttons {
        scene.flat_panels.push(panel);
        scene.texts.push(text);
    }
}
