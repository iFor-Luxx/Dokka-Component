//! El menú compacto que brota de su botón, con el pintor de Windows.
//!
//! Pulsa el botón redondo: se encoge en una gota, cae y se asienta convertido en menú. Pulsa
//! fuera para cerrarlo. La app solo guarda el estado y pide fotogramas mientras algo se mueva;
//! el contorno, el cristal y las acciones salen del componente.
//!
//! `cargo run -p dokka-ui --example gota`

use std::sync::Arc;

use dokka_ui::dropdown_menu::{
    DropdownDrop, DropdownRow, DropdownStyle, dropdown_menu, dropdown_menu_bounds,
    dropdown_menu_hit, dropdown_morph,
};
use dokka_ui::icons::{
    LUCIDE_FONT_BYTES, action_delete_icon, action_duplicate_icon, action_more_icon,
    action_rename_icon, action_share_icon,
};
use dokka_ui::scene::{Color, Icon, IconImage, Panel, Rect, Scene};
use dokka_ui::theme::{Theme, typography};
use dokka_ui::win::composition::{InstallerEntryData, InstallerPhoto, InstallerRenderer};
use dokka_ui::win::surface::{InstallerEvent, InstallerWindow};

const WIDTH: f32 = 420.0;
const HEIGHT: f32 = 300.0;
const RADIUS: f32 = 26.0;
const BACKGROUND: Color = Color::rgba(236, 232, 240, 255);
const TRIGGER: Rect = Rect {
    x: 330.0,
    y: 28.0,
    width: 44.0,
    height: 44.0,
};

fn rows() -> Vec<DropdownRow> {
    vec![
        DropdownRow::item("Renombrar").icon(action_rename_icon),
        DropdownRow::item("Duplicar").icon(action_duplicate_icon),
        DropdownRow::item("Compartir").icon(action_share_icon),
        DropdownRow::Separator,
        DropdownRow::item("Eliminar")
            .icon(action_delete_icon)
            .destructive(),
    ]
}

/// El botón redondo con sus tres puntos.
fn trigger(theme: &Theme, scene: &mut Scene, opacity: f32) {
    if opacity <= 0.01 {
        return;
    }
    let fade = |mut color: Color| {
        color.alpha = (f32::from(color.alpha) * opacity) as u8;
        color
    };
    scene.panels.push(Panel {
        bounds: TRIGGER,
        corner_radius: TRIGGER.height / 2.0,
        border_width: 1.0,
        tint: fade(theme.menu.background),
        border: fade(theme.menu.border),
    });
    let ink = fade(theme.menu.text);
    scene.icons.push(Icon {
        x: TRIGGER.x + 12.0,
        y: TRIGGER.y + 12.0,
        side: 20.0,
        image: Some(IconImage::Drawing(Arc::new(action_more_icon(ink)))),
        placeholder: Color::rgba(0, 0, 0, 0),
        placeholder_radius: 0.0,
    });
}

fn scene(theme: &Theme, drop: &DropdownDrop, hovered: Option<usize>) -> Scene {
    let mut scene = Scene::new(Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: WIDTH,
            height: HEIGHT,
        },
        corner_radius: RADIUS,
        border_width: 0.0,
        tint: theme.tray.clear,
        border: theme.tray.clear,
    });
    let rows = rows();
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        width: WIDTH,
        height: HEIGHT,
    };
    let bounds = dropdown_menu_bounds(DropdownStyle::Compact, TRIGGER, &rows, screen);
    let menu = dropdown_menu(theme, DropdownStyle::Compact, bounds, &rows, hovered);
    if !drop.is_visible() {
        trigger(theme, &mut scene, 1.0);
    } else if drop.is_settled() {
        scene.overlay = Some(menu);
    } else {
        let frame = drop.frame(TRIGGER, bounds);
        trigger(theme, &mut scene, 1.0 - frame.glass_opacity);
        let morph = dropdown_morph(&menu, &frame);
        scene.overlay = Some(morph.glass);
        scene.submenu = Some(morph.content);
    }
    scene
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let theme = dokka_ui::theme::light();
    let mut drop = DropdownDrop::default();
    let mut hovered: Option<usize> = None;
    let rows = rows();
    let screen = Rect {
        x: 0.0,
        y: 0.0,
        width: WIDTH,
        height: HEIGHT,
    };
    let bounds = dropdown_menu_bounds(DropdownStyle::Compact, TRIGGER, &rows, screen);

    let mut window = InstallerWindow::create()?;
    window.set_title("Menú compacto")?;
    window.place(WIDTH, HEIGHT, 0.0)?;
    window.show()?;
    let mut renderer = InstallerRenderer::attach(
        window.raw(),
        window.scale(),
        typography::FONT_FAMILY,
        LUCIDE_FONT_BYTES,
        &InstallerPhoto::solid(BACKGROUND, WIDTH, HEIGHT, RADIUS),
        &InstallerEntryData::none(),
    )?;
    renderer.draw(&scene(&theme, &drop, hovered))?;

    window.run(0x8001, |window, event| {
        let mut redraw = false;
        match event {
            InstallerEvent::Pressed { x, y } if !contains(TRIGGER, x, y) && !drop.is_open() => {
                window.begin_drag();
            }
            InstallerEvent::Clicked { x, y } => {
                if drop.is_open() {
                    drop.set(false);
                } else if contains(TRIGGER, x, y) {
                    drop.set(true);
                }
                redraw = true;
            }
            InstallerEvent::PointerMoved { x, y } if drop.is_settled() => {
                let next = dropdown_menu_hit(DropdownStyle::Compact, &rows, bounds, x, y);
                if next != hovered {
                    hovered = next;
                    redraw = true;
                }
            }
            InstallerEvent::Dismissed => window.close(),
            _ => {}
        }
        let moving = match event {
            InstallerEvent::Frame { seconds } => drop.tick(seconds),
            _ => false,
        };
        if (redraw || moving)
            && let Err(error) = renderer.draw(&scene(&theme, &drop, hovered))
        {
            eprintln!("no se pudo dibujar: {error:?}");
        }
        // Hay fotogramas mientras la gota se mueva; quieto, la ventana duerme.
        redraw || moving || !drop.is_settled()
    })?;
    Ok(())
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}
