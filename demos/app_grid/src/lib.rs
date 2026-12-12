//! Demo del Launchpad: la cuadrícula de apps con su casilla de búsqueda y sus puntos de página.
//!
//! Compone la escena igual que la isla del Launchpad de Dokka: velo de fondo, casilla de
//! búsqueda, resaltado, iconos, nombres y puntos. Pasa el cursor por una app, escribe para
//! filtrar, y cambia de página con los puntos, la rueda o las flechas.
//!
//! Todo es proporcional a la pantalla, así que se compone sobre una pantalla virtual de 1920 px
//! de ancho y se escala al marco.

mod apps;

use std::cell::RefCell;
use std::f32::consts::PI;
use std::rc::Rc;
use std::sync::Arc;

use dokka_app_grid::{
    AppGridItem, AppGridProps, app_at, app_highlight, app_icons, app_texts, empty_label,
    page_capacity,
};
use dokka_app_tile::app_tile;
use dokka_icons::search_field_icon;
use dokka_page_dots::{PageDotsProps, dot_at, dot_halo, page_dots};
use dokka_scene::{Bitmap, Color, Drawing, IconImage, Size};
use dokka_search_field::{
    SearchFieldProps, search_contains, search_cursor, search_label, search_magnifier, search_panel,
};
use dokka_theme::{Theme, launchpad as measures};
use dokka_web_canvas::{
    Demo, Input, Response, backdrop_color, load_bitmap, paint_backdrop, paint_cursor, paint_dot,
    paint_icon, paint_panel, paint_text, paint_veil, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

/// Nombre para mostrar y archivo del logo (SVG en `public/demos/iconos/`), por orden alfabético.
const APPS: [(&str, &str); 31] = [
    ("Android Studio", "android-studio"),
    ("Asana", "asana"),
    ("Blender", "blender"),
    ("Chrome", "google-chrome"),
    ("Discord", "discord"),
    ("Docker", "docker"),
    ("Dropbox", "dropbox"),
    ("Figma", "figma"),
    ("Firefox", "firefox"),
    ("Gmail", "gmail"),
    ("GitLab", "gitlab"),
    ("Google Drive", "google-drive"),
    ("Google Maps", "google-maps"),
    ("Illustrator", "adobe-illustrator"),
    ("Jira", "jira"),
    ("MongoDB", "mongodb"),
    ("Photoshop", "adobe-photoshop"),
    ("Postman", "postman"),
    ("Python", "python"),
    ("Skype", "skype"),
    ("Slack", "slack"),
    ("Spotify", "spotify"),
    ("Telegram", "telegram"),
    ("Trello", "trello"),
    ("Twitch", "twitch"),
    ("VLC", "vlc"),
    ("VS Code", "visual-studio-code"),
    ("Vue", "vue"),
    ("WhatsApp", "whatsapp"),
    ("YouTube", "youtube"),
    ("Zoom", "zoom"),
];

/// Ancho de la pantalla virtual (una pantalla Full HD); el alto sale de la proporción del marco.
/// Las medidas fijas (texto de 13 y 15, lupa de 20) solo caben bien en una pantalla de este tamaño.
const SCREEN_WIDTH: f32 = 1920.0;
/// Colores de la demo según el tema del sitio. En oscuro son los del Launchpad; en claro
/// se sustituyen por tonos oscuros, porque su texto blanco no se leería sobre el fondo claro.
fn demo_theme(dark: bool) -> Theme {
    let mut theme = dokka_theme::light();
    if dark {
        return theme;
    }
    let ink = Color::rgba(30, 30, 32, 255);
    let colors = &mut theme.launchpad;
    colors.background = Color::rgba(0, 0, 0, 0);
    colors.text = ink;
    colors.highlight = Color::rgba(0, 0, 0, 20);
    colors.search_background = Color::rgba(255, 255, 255, 200);
    colors.search_border = Color::rgba(0, 0, 0, 40);
    colors.search_text = Color::rgba(0, 0, 0, 170);
    colors.search_placeholder = Color::rgba(0, 0, 0, 110);
    colors.dot_active = ink;
    colors.dot_inactive = Color::rgba(0, 0, 0, 70);
    theme
}

/// Cada cuánto parpadea el cursor, en milisegundos.
const BLINK_MS: f64 = 530.0;
const SLIDE_MS: f64 = measures::PAGE_SLIDE_SECONDS as f64 * 1000.0;

/// Iconos que van llegando (el SVG se descarga y rasteriza de forma asíncrona).
type Loaded = Rc<RefCell<Vec<Option<Arc<Bitmap>>>>>;

/// Transición de página en curso.
#[derive(Clone, Copy)]
enum Motion {
    Idle,
    Slide {
        from: usize,
        to: usize,
    },
    /// Cede hacia un lado en un extremo y vuelve.
    Nudge {
        side: f32,
    },
}

struct LaunchpadDemo {
    /// Si se muestra la ventana Apps en vez del Launchpad.
    apps_style: bool,
    apps: apps::AppsDemo,
    /// Tema del sitio con el que se armaron `theme` y `magnifier`.
    dark: bool,
    theme: Theme,
    magnifier: Arc<Drawing>,
    loaded: Loaded,
    query: String,
    focused: bool,
    cursor_visible: bool,
    last_blink: f64,
    page: usize,
    highlighted: Option<usize>,
    motion: Motion,
    motion_start: Option<f64>,
    now: f64,
}

/// Minúsculas sin tildes para comparar nombres.
fn normalized(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|letter| match letter {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

impl LaunchpadDemo {
    /// Escala que lleva la pantalla virtual al marco, y tamaño virtual resultante.
    fn view(size: (f32, f32)) -> (f32, Size) {
        let scale = (size.0 / SCREEN_WIDTH).max(0.1);
        (
            scale,
            Size {
                width: SCREEN_WIDTH,
                height: size.1 / scale,
            },
        )
    }

    /// Índices (en `APPS`) de las apps que cumplen la búsqueda.
    fn filtered(&self) -> Vec<usize> {
        let wanted = normalized(&self.query);
        (0..APPS.len())
            .filter(|&index| wanted.is_empty() || normalized(APPS[index].0).contains(&wanted))
            .collect()
    }

    fn per_page(screen: Size) -> usize {
        page_capacity(screen).max(1)
    }

    fn page_count(&self, screen: Size) -> usize {
        self.filtered()
            .len()
            .div_ceil(Self::per_page(screen))
            .max(1)
    }

    fn current_page(&self, screen: Size) -> usize {
        self.page.min(self.page_count(screen) - 1)
    }

    fn grid(&self, screen: Size) -> AppGridProps {
        let per_page = Self::per_page(screen);
        let start = self.current_page(screen) * per_page;
        let loaded = self.loaded.borrow();
        let apps = self
            .filtered()
            .into_iter()
            .skip(start)
            .take(per_page)
            .map(|index| AppGridItem {
                name: APPS[index].0.to_string(),
                image: loaded
                    .get(index)
                    .and_then(Option::as_ref)
                    .map(|bitmap| IconImage::Pixels(Arc::clone(bitmap))),
            })
            .collect();
        AppGridProps {
            apps,
            highlighted: self.highlighted,
            screen,
        }
    }

    fn search(&self, screen: Size) -> SearchFieldProps {
        SearchFieldProps {
            screen,
            query: self.query.clone(),
            focused: self.focused,
            cursor_visible: self.cursor_visible,
        }
    }

    fn dots(&self, screen: Size) -> PageDotsProps {
        PageDotsProps {
            screen,
            total: self.page_count(screen),
            current: self.current_page(screen),
        }
    }

    /// Desplazamiento horizontal de la cuadrícula durante la transición.
    fn offset(&self, screen_width: f32) -> f32 {
        let Some(start) = self.motion_start else {
            return 0.0;
        };
        let progress = (((self.now - start) / SLIDE_MS) as f32).clamp(0.0, 1.0);
        match self.motion {
            Motion::Idle => 0.0,
            Motion::Slide { from, to } => {
                let eased = 1.0 - (1.0 - progress).powi(3);
                let distance = screen_width * (1.0 - eased);
                if to > from { distance } else { -distance }
            }
            Motion::Nudge { side } => {
                side * (PI * progress).sin() * measures::page_nudge_distance(screen_width)
            }
        }
    }

    fn is_moving(&self) -> bool {
        !matches!(self.motion, Motion::Idle)
    }

    fn show_page(&mut self, screen: Size, target: usize) -> bool {
        let current = self.current_page(screen);
        if self.is_moving() || target == current || target >= self.page_count(screen) {
            return false;
        }
        self.page = target;
        self.highlighted = None;
        self.motion = Motion::Slide {
            from: current,
            to: target,
        };
        self.motion_start = None;
        true
    }

    /// Una página hacia un lado; en los extremos solo cede (`nudge`).
    fn step(&mut self, screen: Size, direction: i32, nudge: bool) -> bool {
        if self.is_moving() {
            return false;
        }
        let current = self.current_page(screen) as i32;
        let target = current + direction;
        if target < 0 || target >= self.page_count(screen) as i32 {
            if nudge {
                self.motion = Motion::Nudge {
                    side: direction as f32,
                };
                self.motion_start = None;
                return true;
            }
            return false;
        }
        self.show_page(screen, target as usize)
    }
}

impl Demo for LaunchpadDemo {
    fn preferred_height(&self, width: f32) -> Option<f32> {
        // El Launchpad es a pantalla completa: el marco toma su proporción 16:9.
        Some(width * 9.0 / 16.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        let dark = backdrop_color().red < 128;
        if self.apps_style {
            return self.apps.draw(ctx, size, dark, &self.loaded.borrow());
        }
        if dark != self.dark {
            self.dark = dark;
            self.theme = demo_theme(dark);
            self.magnifier = Arc::new(search_field_icon(self.theme.launchpad.search_text));
        }
        paint_backdrop(ctx, size.0, size.1);
        let (scale, screen) = Self::view(size);
        ctx.scale(f64::from(scale), f64::from(scale))?;

        let grid = self.grid(screen);
        let search = self.search(screen);
        let dots = self.dots(screen);
        let offset = self.offset(screen.width);

        // Capas en el orden de la escena: fondo, paneles, resaltado, puntos, iconos,
        // cursores y textos.
        let veil = dokka_scene::Panel {
            bounds: dokka_scene::Rect {
                x: 0.0,
                y: 0.0,
                width: screen.width,
                height: screen.height,
            },
            corner_radius: 0.0,
            border_width: 0.0,
            tint: self.theme.launchpad.background,
            border: self.theme.launchpad.background,
        };
        // En claro no hay velo: desenfocaría la cuadrícula que comparten las demás demos.
        if dark {
            paint_veil(ctx, &veil)?;
        }
        paint_veil(ctx, &search_panel(&self.theme, &search))?;
        paint_veil(ctx, &dot_halo(&self.theme, &dots))?;

        let mut highlight = app_highlight(&self.theme, &grid);
        highlight.bounds.x += offset;
        paint_panel(ctx, &highlight)?;
        for dot in page_dots(&self.theme, &dots) {
            paint_dot(ctx, &dot)?;
        }
        for mut icon in app_icons(&self.theme, &grid) {
            icon.x += offset;
            paint_icon(ctx, &icon)?;
        }
        paint_icon(
            ctx,
            &search_magnifier(&self.theme, &search, &self.magnifier),
        )?;
        if self.focused {
            paint_cursor(ctx, &search_cursor(&self.theme, &search))?;
        }
        for mut text in app_texts(&self.theme, &grid) {
            text.x += offset;
            paint_text(ctx, &text)?;
        }
        if grid.apps.is_empty() {
            paint_text(ctx, &empty_label(&self.theme, screen))?;
        }
        paint_text(ctx, &search_label(&self.theme, &search))
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        if self.apps_style {
            return self.apps.input(
                input,
                size,
                backdrop_color().red < 128,
                &self.loaded.borrow(),
            );
        }
        let (scale, screen) = Self::view(size);
        match input {
            Input::Move { x, y } => {
                let (x, y) = (x / scale, y / scale);
                let grid = self.grid(screen);
                let hit = app_at(&grid, x, y);
                let changed = hit != self.highlighted;
                self.highlighted = hit;
                Response {
                    redraw: changed,
                    pointer: hit.is_some()
                        || search_contains(&self.search(screen), x, y)
                        || dot_at(&self.dots(screen), x, y).is_some(),
                }
            }
            Input::Leave => Response {
                redraw: self.highlighted.take().is_some(),
                pointer: false,
            },
            Input::Down { x, y } => {
                let (x, y) = (x / scale, y / scale);
                if search_contains(&self.search(screen), x, y) {
                    self.focused = true;
                    self.cursor_visible = true;
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                if let Some(page) = dot_at(&self.dots(screen), x, y) {
                    self.show_page(screen, page);
                    return Response {
                        redraw: true,
                        pointer: true,
                    };
                }
                let was_focused = std::mem::take(&mut self.focused);
                Response {
                    redraw: was_focused,
                    pointer: false,
                }
            }
            // La rueda cambia de página; en los extremos deja pasar el desplazamiento de la página.
            Input::Wheel { delta, .. } => {
                let direction = if delta > 0.0 { 1 } else { -1 };
                Response {
                    redraw: self.step(screen, direction, false),
                    pointer: false,
                }
            }
            Input::Key { key } => {
                match key.as_str() {
                    "ArrowRight" => {
                        self.step(screen, 1, true);
                    }
                    "ArrowLeft" => {
                        self.step(screen, -1, true);
                    }
                    "Escape" => {
                        self.query.clear();
                        self.focused = false;
                        self.page = 0;
                    }
                    "Backspace" => {
                        self.query.pop();
                        self.page = 0;
                    }
                    other => {
                        let mut chars = other.chars();
                        match (chars.next(), chars.next()) {
                            (Some(letter), None)
                                if !letter.is_control()
                                    && self.query.chars().count()
                                        < measures::SEARCH_MAX_CHARACTERS =>
                            {
                                self.query.push(letter);
                                self.focused = true;
                                self.cursor_visible = true;
                                self.page = 0;
                            }
                            _ => return Response::default(),
                        }
                    }
                }
                self.highlighted = None;
                Response {
                    redraw: true,
                    pointer: false,
                }
            }
            _ => Response::default(),
        }
    }

    fn set_variant(&mut self, id: &str) -> bool {
        match id {
            "launchpad" => self.apps_style = false,
            "apps" => {
                self.apps_style = true;
                self.apps.reset();
            }
            _ => return false,
        }
        true
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        self.now = now_ms;
        if self.apps_style {
            return self.apps.tick(now_ms) || self.loaded.borrow().iter().any(Option::is_none);
        }
        if self.is_moving() {
            let start = *self.motion_start.get_or_insert(now_ms);
            if now_ms - start >= SLIDE_MS {
                self.motion = Motion::Idle;
                self.motion_start = None;
            }
        }
        if self.focused && now_ms - self.last_blink >= BLINK_MS {
            self.cursor_visible = !self.cursor_visible;
            self.last_blink = now_ms;
        }
        self.is_moving() || self.focused || self.loaded.borrow().iter().any(Option::is_none)
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    let loaded: Loaded = Rc::new(RefCell::new(vec![None; APPS.len()]));
    for (index, (_, file)) in APPS.iter().enumerate() {
        let loaded = Rc::clone(&loaded);
        load_bitmap(&format!("../iconos/{file}.svg"), 192, move |bitmap| {
            // Como la isla del Launchpad: cada icono pasa a la baldosa uniforme (cuadrado
            // redondeado; las siluetas van sobre un degradado de sus propios colores).
            let tile = app_tile(&bitmap, &dokka_theme::light()).map_or(bitmap, Arc::new);
            if let Some(slot) = loaded.borrow_mut().get_mut(index) {
                *slot = Some(tile);
            }
        })?;
    }
    let dark = backdrop_color().red < 128;
    let theme = demo_theme(dark);
    run(LaunchpadDemo {
        apps_style: false,
        apps: apps::AppsDemo::new(),
        dark,
        magnifier: Arc::new(search_field_icon(theme.launchpad.search_text)),
        theme,
        loaded,
        query: String::new(),
        focused: false,
        cursor_visible: true,
        last_blink: 0.0,
        page: 0,
        highlighted: None,
        motion: Motion::Idle,
        motion_start: None,
        now: 0.0,
    })
}
