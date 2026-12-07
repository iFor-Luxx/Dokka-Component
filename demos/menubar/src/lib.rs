//! Demo de la barra superior: resalta lo que hay bajo el cursor.

use std::sync::Arc;

use dokka_battery_panel::BatteryPanelIcons;
use dokka_icons::{TrayIcons, menubar_icon, update_tray_icon};
use dokka_menubar::{MenubarEntry, MenubarHit, MenubarProps, menubar, menubar_hit};
use dokka_scene::{Color, IconImage, Panel, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{Demo, Input, Response, paint_panel, paint_scene, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

struct MenubarDemo {
    theme: Theme,
    entries: Vec<MenubarEntry>,
    mark: IconImage,
    update: IconImage,
    active: Option<MenubarHit>,
}

impl MenubarDemo {
    fn props(&self, width: f32) -> MenubarProps<'_> {
        // En marcos estrechos se quitan elementos por la izquierda de la fila.
        let skip = if width < 460.0 { 3 } else { 0 };
        MenubarProps {
            mark: Some(self.mark.clone()),
            app_name: "Archivos",
            entries: self.entries.get(skip..).unwrap_or_default(),
            update: Some(self.update.clone()),
            clock: "10:09",
            active: self.active,
        }
    }
}

impl Demo for MenubarDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(160.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        // La barra es blanca sobre el fondo de pantalla: aquí, un azul oscuro.
        let wallpaper = Color::rgba(46, 62, 96, 255);
        paint_panel(
            ctx,
            &Panel {
                bounds: Rect {
                    x: 0.0,
                    y: 0.0,
                    width: size.0,
                    height: size.1,
                },
                corner_radius: 0.0,
                border_width: 0.0,
                tint: wallpaper,
                border: wallpaper,
            },
        )?;
        paint_scene(ctx, &menubar(&self.theme, size.0, &self.props(size.0)))
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = self.active;
        match input {
            Input::Move { x, y } => {
                self.active = menubar_hit(size.0, &self.props(size.0), x, y);
            }
            Input::Leave => self.active = None,
            _ => {}
        }
        Response {
            redraw: before != self.active,
            pointer: self.active.is_some(),
        }
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let theme = dokka_theme::light();
    let tray = TrayIcons::new(&theme);
    let icon = |drawing| MenubarEntry::Icon(Some(IconImage::Drawing(drawing)));
    let entries = vec![
        MenubarEntry::Battery {
            image: Some(IconImage::Drawing(
                BatteryPanelIcons::new(&theme).menubar(82, false),
            )),
            percent: Some(82),
        },
        icon(Arc::clone(&tray.volume)),
        icon(Arc::clone(&tray.network)),
        icon(Arc::clone(&tray.music)),
        MenubarEntry::Language("ES".to_owned()),
        icon(Arc::clone(&tray.search)),
        icon(Arc::clone(&tray.control)),
    ];
    run(MenubarDemo {
        mark: IconImage::Drawing(Arc::new(menubar_icon(theme.menubar.text))),
        update: IconImage::Drawing(Arc::new(update_tray_icon(theme.menubar.text))),
        theme,
        entries,
        active: None,
    })
}
