//! Demo del dock: pasa el cursor para la lupa y la etiqueta, y pulsa para que salte.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use dokka_dock::{DockItem, DockProps, dock, dock_hit, dock_layout};
use dokka_icons::trash_icon;
use dokka_model::DockPosition;
use dokka_scene::{Bitmap, Color, IconImage, Rect};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, backdrop_color, load_bitmap, paint_backdrop, paint_scene, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// (archivo en `public/demos/iconos/`, nombre, abierta).
const APPS: [(&str, &str, bool); 6] = [
    ("google-chrome", "Chrome", true),
    ("spotify", "Spotify", true),
    ("figma", "Figma", false),
    ("visual-studio-code", "VS Code", true),
    ("telegram", "Telegram", false),
    ("slack", "Slack", false),
];
/// Cuánto dura el salto y cuánto sube.
const BOUNCE_MS: f64 = 600.0;
const BOUNCE_HEIGHT: f32 = 26.0;

/// En claro los blancos translúcidos del dock no se ven sobre el fondo de la demo.
fn demo_theme() -> Theme {
    let mut theme = dokka_theme::light();
    if backdrop_color().red >= 128 {
        theme.dock.home_line = Color::rgba(0, 0, 0, 110);
        theme.dock.background = Color::rgba(255, 255, 255, 170);
        theme.dock.border = Color::rgba(0, 0, 0, 28);
        theme.dock.placeholder = Color::rgba(0, 0, 0, 30);
        theme.dock.divider = Color::rgba(0, 0, 0, 50);
        theme.dock.running_dot = Color::rgba(30, 30, 32, 210);
    }
    theme
}

type Images = Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>;

struct DockDemo {
    images: Images,
    cursor: Option<(f32, f32)>,
    /// Icono que salta, cuándo empezó y cuánto lleva subido.
    bounce: Option<(usize, f64)>,
    now: f64,
}

impl DockDemo {
    fn items(&self) -> Vec<DockItem> {
        let images = self.images.borrow();
        let mut items: Vec<DockItem> = APPS
            .iter()
            .enumerate()
            .map(|(index, (_, name, running))| DockItem {
                image: images
                    .get(index)
                    .and_then(Clone::clone)
                    .map(IconImage::Pixels),
                label: (*name).to_owned(),
                running: *running,
                minimized: None,
                lift: match self.bounce {
                    Some((bouncing, start)) if bouncing == index => {
                        let progress = ((self.now - start) / BOUNCE_MS).clamp(0.0, 1.0);
                        (progress * std::f64::consts::PI).sin() as f32 * BOUNCE_HEIGHT
                    }
                    _ => 0.0,
                },
            })
            .collect();
        // Tras el separador: una ventana minimizada de la primera app y la papelera.
        items.push(DockItem {
            image: images.first().and_then(Clone::clone).map(IconImage::Pixels),
            label: "Chrome".to_owned(),
            minimized: Some(1),
            ..DockItem::default()
        });
        items.push(DockItem {
            image: Some(IconImage::Drawing(Arc::new(trash_icon(
                &demo_theme().icons,
                false,
            )))),
            label: "Papelera".to_owned(),
            ..DockItem::default()
        });
        items
    }

    fn props<'a>(&self, items: &'a [DockItem], size: (f32, f32)) -> DockProps<'a> {
        DockProps {
            items,
            separator_after: Some(APPS.len()),
            position: DockPosition::Bottom,
            // En marcos estrechos el dock entero se encoge para caber.
            scale: (size.0 / 700.0).min(1.0),
            magnification: 1.0,
            cursor: self.cursor,
        }
    }

    fn screen(size: (f32, f32)) -> Rect {
        Rect {
            x: 0.0,
            y: 0.0,
            width: size.0,
            height: size.1 - 24.0,
        }
    }

    fn under(&self, size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        let items = self.items();
        let layout = dock_layout(Self::screen(size), &self.props(&items, size));
        dock_hit(&layout, x, y)
    }
}

impl Demo for DockDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(240.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        let items = self.items();
        let props = self.props(&items, size);
        let layout = dock_layout(Self::screen(size), &props);
        paint_scene(ctx, &dock(&demo_theme(), &props, &layout))
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        match input {
            Input::Move { x, y } => {
                let items = self.items();
                let bar = dock_layout(Self::screen(size), &self.props(&items, size)).bar;
                // Un margen por arriba: los iconos ampliados sobresalen de la barra.
                let over = x >= bar.x && x <= bar.x + bar.width && y >= bar.y - 40.0;
                let before = self.cursor;
                self.cursor = over.then_some((x, y));
                Response {
                    redraw: before != self.cursor,
                    pointer: self.under(size, x, y).is_some(),
                }
            }
            Input::Down { x, y } => {
                let hit = self.under(size, x, y);
                self.bounce = hit.map(|index| (index, self.now));
                Response {
                    redraw: hit.is_some(),
                    pointer: hit.is_some(),
                }
            }
            Input::Leave => Response {
                redraw: self.cursor.take().is_some(),
                pointer: false,
            },
            _ => Response::default(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.now = now_ms;
        if let Some((_, start)) = self.bounce
            && now_ms - start > BOUNCE_MS
        {
            self.bounce = None;
        }
        // Sigue pintando mientras salta o faltan imágenes.
        self.bounce.is_some() || self.images.borrow().iter().any(Option::is_none)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let images: Images = Rc::new(RefCell::new(vec![None; APPS.len()]));
    for (index, (file, _, _)) in APPS.iter().enumerate() {
        let images = Rc::clone(&images);
        load_bitmap(&format!("../iconos/{file}.svg"), 192, move |bitmap| {
            if let Some(slot) = images.borrow_mut().get_mut(index) {
                *slot = Some(bitmap);
            }
        })?;
    }
    run(DockDemo {
        images,
        cursor: None,
        bounce: None,
        now: 0.0,
    })
}
