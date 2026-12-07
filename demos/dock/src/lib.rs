//! Demo del dock: pasa el cursor para la lupa y la etiqueta, y pulsa para que salte.
//! El otro estilo es el dock oculto: queda una línea y, al acercar el cursor, sube.

mod spring;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use crate::spring::Spring;
use dokka_dock::{
    DockItem, DockProps, dock, dock_hit, dock_layout, home_line, home_line_bounds, home_line_touch,
};
use dokka_icons::trash_icon;
use dokka_model::DockPosition;
use dokka_scene::{Bitmap, Color, IconImage, Rect, Scene, Shadow};
use dokka_theme::{Theme, dock as measures};
use dokka_web_canvas::{
    Demo, Input, Response, backdrop_color, load_bitmap, paint_backdrop, paint_drop, paint_panel,
    paint_scene, paint_shadow, run,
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
/// Margen alrededor de la zona activa antes de dar la lupa por terminada.
const LEAVE_MARGIN: f32 = 12.0;
const BAR_SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 50),
    blur: 24.0,
    offset: (0.0, 8.0),
};

/// En claro, un cristal gris muy ligero: sobre el fondo liso de la demo, el blanco
/// del tema (pensado para un fondo de escritorio) no se distingue.
fn demo_theme() -> Theme {
    let mut theme = dokka_theme::light();
    if backdrop_color().red >= 128 {
        theme.dock.home_line = Color::rgba(0, 0, 0, 110);
        theme.dock.background = Color::rgba(110, 112, 128, 38);
        theme.dock.border = Color::rgba(255, 255, 255, 255);
        theme.dock.placeholder = Color::rgba(0, 0, 0, 30);
        theme.dock.divider = Color::rgba(0, 0, 0, 50);
        theme.dock.running_dot = Color::rgba(30, 30, 32, 210);
    }
    theme
}

type Images = Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>;

struct DockDemo {
    images: Images,
    /// Último punto sobre el dock; se conserva para que la lupa se encoja desde ahí.
    cursor: Option<(f32, f32)>,
    hovered: bool,
    /// Fuerza de la lupa, de 0 a 1.
    magnify: Spring,
    /// Fotograma anterior, mientras la lupa se mueva.
    magnified_at: Option<f64>,
    /// Icono que salta y cuándo empezó (`None` hasta el primer fotograma).
    bounce: Option<(usize, Option<f64>)>,
    now: f64,
    hide: Hide,
}

/// Ocultado con línea, como en la app: sube al acercarse y, al salir, espera un
/// momento antes de bajar.
#[derive(Default)]
struct Hide {
    enabled: bool,
    /// El cursor está en la zona que lo mantiene arriba.
    inside: bool,
    /// 0 a la vista, 1 escondido.
    progress: f32,
    /// Segundos que lleva fuera esperando para bajar.
    away: f32,
    /// Fotograma anterior, mientras haya movimiento.
    last: Option<f64>,
}

impl Hide {
    fn hidden(&self) -> bool {
        self.enabled && self.progress >= 0.999
    }

    /// Avanza la espera y el deslizamiento; `true` si queda movimiento.
    fn advance(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last
            .map_or(0.0, |last| ((now_ms - last) / 1000.0).min(0.05) as f32);
        let target: f32 = if self.enabled && !self.inside {
            1.0
        } else {
            0.0
        };
        let waiting =
            target > 0.5 && self.progress < 0.5 && self.away < measures::HIDE_DELAY_SECONDS;
        if waiting {
            self.away += seconds;
        } else if target > 0.5 {
            self.progress = (self.progress + seconds / measures::HIDE_MOVE_SECONDS).min(1.0);
        } else {
            self.away = 0.0;
            self.progress = (self.progress - seconds / measures::SHOW_MOVE_SECONDS).max(0.0);
        }
        let moving = (self.progress - target).abs() > 0.001;
        self.last = moving.then_some(now_ms);
        moving
    }

    /// Cuánto baja, de 0 a 1, suavizado dos veces como en la app.
    fn eased(&self) -> f32 {
        let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
        smooth(smooth(self.progress.clamp(0.0, 1.0)))
    }
}

/// El dock como en macOS: una barra de cristal que deja ver lo de detrás.
fn paint_dock(ctx: &CanvasRenderingContext2d, mut scene: Scene) -> Result<(), JsValue> {
    paint_shadow(ctx, &scene.panel, &BAR_SHADOW)?;
    paint_drop(ctx, &scene.panel)?;
    // La barra ya está pintada: la escena solo pone lo que va encima.
    scene.panel.tint.alpha = 0;
    scene.panel.border.alpha = 0;
    paint_scene(ctx, &scene)
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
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
                    Some((bouncing, Some(start))) if bouncing == index => {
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
            magnification: self.magnify.value(),
            cursor: self.cursor,
        }
    }

    /// Pantalla del dock. Oculto, su borde inferior es el de la demo.
    fn screen(&self, size: (f32, f32)) -> Rect {
        Rect {
            x: 0.0,
            y: 0.0,
            width: size.0,
            height: if self.hide.enabled {
                size.1
            } else {
                size.1 - 24.0
            },
        }
    }

    /// La pantalla desplazada lo que el dock lleve bajado.
    fn shifted_screen(&self, items: &[DockItem], size: (f32, f32)) -> Rect {
        let mut screen = self.screen(size);
        if self.hide.enabled {
            let bar = dock_layout(screen, &self.props(items, size)).bar;
            // Baja hasta dejar solo la zona sensible a la vista.
            let travel = size.1 - measures::HOME_LINE_TOUCH_THICKNESS - bar.y;
            screen.y += travel.max(0.0) * self.hide.eased();
        }
        screen
    }

    /// Si el cursor en ese punto mantiene arriba el dock oculto.
    fn holds(&self, size: (f32, f32), x: f32, y: f32) -> bool {
        let screen = self.screen(size);
        let touch = home_line_touch(screen, DockPosition::Bottom);
        if self.hide.hidden() {
            return contains(touch, x, y);
        }
        // Mientras sube, toda la franja del borde a la barra.
        if self.hide.inside && self.hide.progress > 0.001 {
            return x >= touch.x && x <= touch.x + touch.width;
        }
        let items = self.items();
        let bar = dock_layout(screen, &self.props(&items, size)).bar;
        x >= bar.x && x <= bar.x + bar.width && y >= bar.y - 40.0
    }

    fn set_hovered(&mut self, hovered: bool) {
        self.hovered = hovered;
        self.magnify.set_target(if hovered { 1.0 } else { 0.0 });
    }

    /// Si el punto activa la lupa. Ya dentro, la zona se amplía para alcanzar los
    /// iconos agrandados: así no se enciende y apaga en el borde.
    fn reaches(&self, size: (f32, f32), x: f32, y: f32) -> bool {
        let items = self.items();
        let props = self.props(&items, size);
        let bar = dock_layout(self.shifted_screen(&items, size), &props).bar;
        let (rise, side) = if self.hovered {
            let grown = measures::SLOT * props.scale * (measures::MAXIMUM_SCALE - 1.0);
            (grown + LEAVE_MARGIN, LEAVE_MARGIN)
        } else {
            (0.0, 0.0)
        };
        y >= bar.y - rise && x >= bar.x - side && x <= bar.x + bar.width + side
    }

    fn under(&self, size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        if self.hide.hidden() {
            return None;
        }
        let items = self.items();
        let screen = self.shifted_screen(&items, size);
        let layout = dock_layout(screen, &self.props(&items, size));
        dock_hit(&layout, x, y)
    }
}

impl Demo for DockDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(240.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        if self.hide.hidden() {
            let bounds = home_line_bounds(self.screen(size), DockPosition::Bottom);
            return paint_panel(ctx, &home_line(&demo_theme(), bounds));
        }
        let items = self.items();
        let props = self.props(&items, size);
        let layout = dock_layout(self.shifted_screen(&items, size), &props);
        let mut scene = dock(&demo_theme(), &props, &layout);
        // La etiqueta no acompaña a la lupa mientras se encoge.
        if !self.hovered {
            scene.labels.clear();
        }
        paint_dock(ctx, scene)
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        if self.hide.enabled {
            match input {
                Input::Move { x, y } | Input::Down { x, y } => {
                    let inside = self.holds(size, x, y);
                    let changed = inside != self.hide.inside;
                    self.hide.inside = inside;
                    if changed && !inside {
                        self.set_hovered(false);
                    }
                    // Un cambio arranca la animación; escondido no hay más que atender.
                    if changed || self.hide.hidden() {
                        return Response {
                            redraw: changed,
                            pointer: false,
                        };
                    }
                }
                Input::Leave => {
                    self.hide.inside = false;
                    self.set_hovered(false);
                    return Response {
                        redraw: true,
                        pointer: false,
                    };
                }
                _ => {}
            }
        }
        match input {
            Input::Move { x, y } => {
                let before = (self.cursor, self.hovered);
                let over = self.reaches(size, x, y);
                self.set_hovered(over);
                if over {
                    self.cursor = Some((x, y));
                }
                Response {
                    redraw: before != (self.cursor, self.hovered),
                    pointer: self.under(size, x, y).is_some(),
                }
            }
            Input::Down { x, y } => {
                let hit = self.under(size, x, y);
                self.bounce = hit.map(|index| (index, None));
                Response {
                    redraw: hit.is_some(),
                    pointer: hit.is_some(),
                }
            }
            Input::Leave => {
                let redraw = self.hovered;
                self.set_hovered(false);
                Response {
                    redraw,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }

    fn set_variant(&mut self, id: &str) -> bool {
        let enabled = match id {
            "dock" => false,
            "linea" => true,
            _ => return false,
        };
        self.hide = Hide {
            enabled,
            progress: if enabled { 1.0 } else { 0.0 },
            ..Hide::default()
        };
        self.cursor = None;
        self.hovered = false;
        self.magnify = Spring::default();
        self.bounce = None;
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.now = now_ms;
        // El reloj se para en reposo: el salto empieza en el primer fotograma.
        if let Some((_, start)) = &mut self.bounce
            && now_ms - *start.get_or_insert(now_ms) > BOUNCE_MS
        {
            self.bounce = None;
        }
        let sliding = self.hide.advance(now_ms);
        let seconds = self
            .magnified_at
            .map_or(0.0, |last| ((now_ms - last) / 1000.0).min(0.05) as f32);
        self.magnify.advance(seconds);
        let growing = !self.magnify.is_settled();
        self.magnified_at = growing.then_some(now_ms);
        // Sigue pintando mientras salta, se desliza o faltan imágenes.
        sliding
            || growing
            || self.bounce.is_some()
            || self.images.borrow().iter().any(Option::is_none)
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
        hovered: false,
        magnify: Spring::default(),
        magnified_at: None,
        bounce: None,
        now: 0.0,
        hide: Hide::default(),
    })
}
