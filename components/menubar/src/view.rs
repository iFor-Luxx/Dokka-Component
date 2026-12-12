use dokka_scene::{Color, Panel, Rect, Scene, Size};
use dokka_theme::{Theme, menubar as measures, menubar_tray};

use crate::battery::{menubar_battery, menubar_battery_size};
use crate::clock::{menubar_clock, menubar_clock_size};
use crate::item::{menubar_item, menubar_item_size};
use crate::language::{menubar_language, menubar_language_size};
use crate::menu::{menubar_menu, menubar_menu_hit};
use crate::update::menubar_update;
use crate::{MenubarEntry, MenubarHit, MenubarProps};

/// Medida de la barra para un ancho de pantalla.
pub fn menubar_size(width: f32) -> Size {
    Size {
        width,
        height: measures::HEIGHT,
    }
}

fn bar_bounds(width: f32) -> Rect {
    Rect {
        x: 0.0,
        y: 0.0,
        width,
        height: measures::HEIGHT,
    }
}

fn clock_cell(width: f32) -> Rect {
    let size = menubar_clock_size();
    Rect {
        x: width - measures::SIDE_PADDING - size.width,
        y: 0.0,
        width: size.width,
        height: size.height,
    }
}

fn entry_width(entry: &MenubarEntry) -> f32 {
    match entry {
        MenubarEntry::Icon(_) => menubar_item_size().width,
        MenubarEntry::Battery { percent, .. } => menubar_battery_size(percent.is_some()).width,
        MenubarEntry::Language(_) => menubar_language_size().width,
    }
}

/// Huecos de la fila derecha, en el orden de `entries`, y el del aviso de
/// actualización. Se colocan desde la hora hacia la izquierda, sin dejar sitios.
pub fn menubar_cells(width: f32, props: &MenubarProps<'_>) -> (Vec<Rect>, Option<Rect>) {
    let mut right = clock_cell(width).x - menubar_tray::CLOCK_GAP;
    let mut place = |cell_width: f32| {
        right -= cell_width;
        Rect {
            x: right,
            y: 0.0,
            width: cell_width,
            height: measures::HEIGHT,
        }
    };
    let mut cells: Vec<Rect> = props
        .entries
        .iter()
        .rev()
        .map(|entry| place(entry_width(entry)))
        .collect();
    cells.reverse();
    let update = props
        .update
        .as_ref()
        .map(|_| place(menubar_item_size().width));
    (cells, update)
}

/// El hueco de lo que haya en `hit`.
pub fn menubar_cell(width: f32, props: &MenubarProps<'_>, hit: MenubarHit) -> Option<Rect> {
    let (cells, update) = menubar_cells(width, props);
    match hit {
        MenubarHit::Menu => Some(Rect {
            x: measures::SIDE_PADDING,
            ..bar_bounds(width)
        }),
        MenubarHit::Clock => Some(clock_cell(width)),
        MenubarHit::Update => update,
        MenubarHit::Entry(index) => cells.get(index).copied(),
    }
}

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Qué hay bajo el punto.
pub fn menubar_hit(width: f32, props: &MenubarProps<'_>, x: f32, y: f32) -> Option<MenubarHit> {
    if menubar_menu_hit(bar_bounds(width), x, y) {
        return Some(MenubarHit::Menu);
    }
    if inside(clock_cell(width), x, y) {
        return Some(MenubarHit::Clock);
    }
    let (cells, update) = menubar_cells(width, props);
    if update.is_some_and(|cell| inside(cell, x, y)) {
        return Some(MenubarHit::Update);
    }
    cells
        .iter()
        .position(|cell| inside(*cell, x, y))
        .map(MenubarHit::Entry)
}

/// La escena de la barra.
pub fn menubar(theme: &Theme, width: f32, props: &MenubarProps<'_>) -> Scene {
    let is = |hit| props.active == Some(hit);
    let (mark_hover, mark, name) = menubar_menu(
        theme,
        bar_bounds(width),
        props.mark.clone(),
        props.app_name,
        is(MenubarHit::Menu),
    );
    let (clock_hover, clock) =
        menubar_clock(theme, clock_cell(width), props.clock, is(MenubarHit::Clock));
    let mut flat_panels = vec![mark_hover, clock_hover];
    let mut icons = vec![mark];
    let mut texts: Vec<_> = name.into_iter().collect();
    let mut dots = Vec::new();
    texts.push(clock);

    let (cells, update_cell) = menubar_cells(width, props);
    for (index, (entry, cell)) in props.entries.iter().zip(cells).enumerate() {
        let active = is(MenubarHit::Entry(index));
        match entry {
            MenubarEntry::Icon(image) => {
                let (hover, icon) = menubar_item(theme, cell, image.clone(), active);
                flat_panels.push(hover);
                icons.push(icon);
            }
            MenubarEntry::Battery { image, percent } => {
                let (hover, icon, text) =
                    menubar_battery(theme, cell, image.clone(), *percent, active);
                flat_panels.push(hover);
                icons.push(icon);
                texts.extend(text);
            }
            MenubarEntry::Language(code) => {
                let (panels, text) = menubar_language(theme, cell, code, active);
                flat_panels.extend(panels);
                texts.push(text);
            }
        }
    }
    if let Some(cell) = update_cell {
        let (hover, icon, dot) =
            menubar_update(theme, cell, props.update.clone(), is(MenubarHit::Update));
        flat_panels.push(hover);
        icons.push(icon);
        dots.push(dot);
    }

    Scene {
        panel: Panel {
            bounds: bar_bounds(width),
            corner_radius: 0.0,
            border_width: measures::BORDER_WIDTH,
            // Transparente, como en macOS Tahoe: se ve el fondo de pantalla.
            tint: Color {
                alpha: 0,
                ..theme.menubar.background
            },
            border: Color {
                alpha: 0,
                ..theme.menubar.border
            },
        },
        panel_shadow: None,
        panels: Vec::new(),
        glass: Vec::new(),
        flat_panels,
        icons,
        dots,
        dividers: Vec::new(),
        cursors: Vec::new(),
        thumbnails: Vec::new(),
        labels: Vec::new(),
        texts,
        highlight: None,
        overlay: None,
        submenu: None,
        lifted: Vec::new(),
        clipped: None,
        menu_drop: None,
        opacity: 1.0,
        scale: 1.0,
        blur: 0.0,
        header_veil: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_sit_left_of_the_clock_in_order() {
        let entries = [
            MenubarEntry::Icon(None),
            MenubarEntry::Language("ES".to_owned()),
        ];
        let props = MenubarProps {
            entries: &entries,
            ..MenubarProps::default()
        };
        let (cells, update) = menubar_cells(600.0, &props);
        assert!(update.is_none());
        assert!(cells[0].x < cells[1].x);
        assert!(cells[1].x + cells[1].width <= clock_cell(600.0).x);
        let x = cells[1].x + 1.0;
        assert_eq!(
            menubar_hit(600.0, &props, x, 15.0),
            Some(MenubarHit::Entry(1))
        );
    }
}
