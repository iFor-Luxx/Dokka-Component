//! Demo de la vista previa del Dock. Pasa por un icono y la tarjeta brota de
//! él; con varias ventanas, pásalas con los puntos, la rueda, las flechas o
//! arrastrando. Al pasar por la tarjeta salen cerrar y fijar; al salir, se
//! recoge en el icono.

mod apps;
mod card;
mod layer;
mod windows;

use apps::{App, apps, windows_of};
use dokka_preview_card::{
    MediaIcons, NowPlaying, StackMotion, WindowButtonIcons, stack_bounds, stack_buttons,
    stack_dot_at, stack_media,
};
use dokka_scene::{Color, Panel, Rect, Shadow, Text, TextAlign};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, contains, paint_drop, paint_panel, paint_shadow, paint_text,
    paint_wallpaper, run, site_is_dark,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const ICON: f32 = 46.0;
const ICON_GAP: f32 = 12.0;
const DOCK_PADDING: f32 = 10.0;
/// Aire entre la tarjeta y el Dock.
const CARD_GAP: f32 = 10.0;
/// Lo que se espera antes de cerrar al salir el cursor.
const LINGER: f32 = 0.1;
/// Hueco alrededor de la tarjeta para su sombra.
const MARGIN: f32 = 60.0;
/// Arrastre a partir del cual se pasa de ventana.
const SWIPE: f32 = 36.0;

struct PreviewDemo {
    theme: Theme,
    buttons: WindowButtonIcons,
    media_icons: MediaIcons,
    apps: Vec<App>,
    /// La app de la tarjeta.
    app: usize,
    page: usize,
    motion: StackMotion,
    /// Donde se compone la tarjeta mientras crece o se recoge.
    growing: layer::Layer,
    /// El fondo y el Dock, pintados una vez, y con qué tema.
    backdrop: layer::Layer,
    backdrop_dark: bool,
    /// Las ventanas ya difuminadas.
    baked: Vec<(u64, layer::Layer)>,
    pinned: Vec<u64>,
    playing: bool,
    over_card: bool,
    /// Donde empezó a arrastrarse la tarjeta.
    grabbed: Option<f32>,
    /// Segundos que faltan para cerrar.
    leaving: Option<f32>,
    /// `false` hasta saber el tamaño y abrir la primera tarjeta.
    started: bool,
    last_frame: Option<f64>,
}

fn dock(size: (f32, f32), count: usize) -> Rect {
    let width = count as f32 * (ICON + ICON_GAP) - ICON_GAP + DOCK_PADDING * 2.0;
    Rect {
        x: ((size.0 - width) / 2.0).round(),
        y: size.1 - ICON - DOCK_PADDING * 2.0 - 16.0,
        width,
        height: ICON + DOCK_PADDING * 2.0,
    }
}

fn icon(size: (f32, f32), count: usize, index: usize) -> Rect {
    let bar = dock(size, count);
    Rect {
        x: bar.x + DOCK_PADDING + index as f32 * (ICON + ICON_GAP),
        y: bar.y + DOCK_PADDING,
        width: ICON,
        height: ICON,
    }
}

/// Prepara las ventanas de las tres apps de una vez.
fn bake_all() -> Result<Vec<(u64, layer::Layer)>, JsValue> {
    let mut sharp = layer::Layer::new()?;
    (0..3)
        .flat_map(windows_of)
        .map(|window| {
            let mut done = layer::Layer::new()?;
            card::bake(&mut sharp, &mut done, window.window)?;
            Ok((window.window, done))
        })
        .collect()
}

impl PreviewDemo {
    fn center_of(&self, size: (f32, f32), app: usize) -> f32 {
        icon(size, self.apps.len(), app).x + ICON / 2.0
    }

    /// Sitio de la tarjeta ya abierta.
    fn card(&self, size: (f32, f32), center: f32) -> Rect {
        stack_bounds(center, dock(size, self.apps.len()).y - CARD_GAP, size.0)
    }

    fn count(&self) -> usize {
        self.apps.get(self.app).map_or(0, |app| app.windows.len())
    }

    fn open(&mut self, size: (f32, f32), app: usize) {
        self.leaving = None;
        if self.motion.is_shown() && self.app == app {
            return;
        }
        // Si se cerraron todas sus ventanas, vuelven: es una demo.
        if let Some(entry) = self.apps.get_mut(app)
            && entry.windows.is_empty()
        {
            entry.windows = windows_of(app);
        }
        self.app = app;
        self.page = 0;
        let center = self.center_of(size, app);
        self.motion.open(center, 0);
    }

    fn close(&mut self) {
        self.motion.close();
        self.leaving = None;
        self.over_card = false;
        self.grabbed = None;
    }

    fn turn(&mut self, page: usize) {
        self.page = page.min(self.count().saturating_sub(1));
        self.motion.go(self.page);
    }

    fn front(&self) -> Option<u64> {
        let app = self.apps.get(self.app)?;
        app.windows.get(self.page).map(|window| window.window)
    }

    /// Un clic dentro de la tarjeta.
    fn press(&mut self, card: Rect, x: f32, y: f32) {
        let count = self.count();
        let [close, pin] = stack_buttons(card);
        if contains(&close, x, y) {
            if let Some(app) = self.apps.get_mut(self.app)
                && self.page < app.windows.len()
            {
                app.windows.remove(self.page);
            }
            // Como en Windows: al cerrar una ventana se cierra la vista.
            self.close();
        } else if contains(&pin, x, y) {
            if let Some(window) = self.front() {
                if self.pinned.contains(&window) {
                    self.pinned.retain(|known| *known != window);
                } else {
                    self.pinned.push(window);
                }
            }
        } else if let Some(page) = stack_dot_at(card, count, x, y) {
            self.turn(page);
        } else if self.apps.get(self.app).is_some_and(|app| app.has_music)
            && stack_media(card, count)
                .iter()
                .any(|area| contains(area, x, y))
        {
            if contains(&stack_media(card, count)[1], x, y) {
                self.playing = !self.playing;
            }
        } else {
            self.grabbed = Some(x);
        }
    }

    /// El fondo y el Dock: solo cambian con el tamaño o el tema.
    fn paint_backdrop(&self, size: (f32, f32), dark: bool) -> Result<(), JsValue> {
        let ctx = &self.backdrop.ctx;
        paint_wallpaper(ctx, size.0, size.1, dark)?;
        let bar = dock(size, self.apps.len());
        let glass = Panel {
            bounds: bar,
            corner_radius: ICON * 0.23 + DOCK_PADDING,
            border_width: 1.0,
            tint: if dark {
                Color::rgba(40, 38, 46, 140)
            } else {
                Color::rgba(255, 255, 255, 110)
            },
            border: Color::rgba(255, 255, 255, if dark { 70 } else { 200 }),
        };
        paint_drop(ctx, &glass)?;
        for (index, app) in self.apps.iter().enumerate() {
            let at = icon(size, self.apps.len(), index);
            let color = Color::rgba(app.color.0, app.color.1, app.color.2, 255);
            let tile = Panel {
                bounds: at,
                corner_radius: ICON * 0.23,
                border_width: 0.0,
                tint: color,
                border: color,
            };
            paint_shadow(
                ctx,
                &tile,
                &Shadow {
                    color: Color::rgba(0, 0, 0, 50),
                    blur: 10.0,
                    offset: (0.0, 3.0),
                },
            )?;
            paint_panel(ctx, &tile)?;
            paint_text(
                ctx,
                &Text {
                    x: at.x + ICON / 2.0,
                    center_y: at.y + ICON / 2.0,
                    content: app.letter.to_owned(),
                    size: 19.0,
                    is_bold: true,
                    color: Color::rgba(255, 255, 255, 255),
                    align: TextAlign::Center,
                },
            )?;
        }
        Ok(())
    }

    fn paint_card(
        &mut self,
        ctx: &CanvasRenderingContext2d,
        size: (f32, f32),
    ) -> Result<(), JsValue> {
        let Some(app) = self.apps.get(self.app) else {
            return Ok(());
        };
        if !self.motion.is_visible() {
            return Ok(());
        }
        let bounds = self.card(size, self.motion.center_x());
        let bar = dock(size, self.apps.len());
        // Crece desde el icono.
        let origin = (
            f64::from(self.motion.center_x()),
            f64::from(bar.y + DOCK_PADDING),
        );
        let scale = f64::from(self.motion.scale());
        let front = self.front();
        let card = card::Card {
            theme: &self.theme,
            buttons: &self.buttons,
            media_icons: &self.media_icons,
            bounds,
            windows: &app.windows,
            baked: &self.baked,
            page: self.motion.page(),
            media: app.has_music.then_some(NowPlaying {
                is_playing: self.playing,
            }),
            hovered: self
                .over_card
                .then(|| front.is_some_and(|window| self.pinned.contains(&window))),
        };
        // Abierta del todo se pinta directamente.
        if self.motion.progress() >= 0.995 {
            return card.paint(ctx);
        }
        // Mientras crece: compuesta aparte y colocada de una vez.
        let whole = (bounds.width + MARGIN * 2.0, bounds.height + MARGIN * 2.0);
        let left = bounds.x - MARGIN;
        let top = bounds.y - MARGIN;
        self.growing.clear(whole)?;
        self.growing
            .ctx
            .translate(f64::from(-left), f64::from(-top))?;
        card.paint(&self.growing.ctx)?;
        ctx.save();
        ctx.set_global_alpha(f64::from(self.motion.opacity()));
        let blur = self.motion.blur();
        if blur > 0.5 {
            ctx.set_filter(&format!("blur({blur:.0}px)"));
        }
        let painted = ctx
            .translate(origin.0, origin.1)
            .and_then(|()| ctx.scale(scale, scale))
            .and_then(|()| ctx.translate(-origin.0, -origin.1))
            .and_then(|()| self.growing.blit(ctx, left, top));
        ctx.restore();
        painted
    }
}

impl Demo for PreviewDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(340.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        // Abierta de entrada, para que se vea sin tocar nada.
        if !self.started && size.0 > 0.0 {
            self.started = true;
            self.open(size, 0);
        }
        let dark = site_is_dark();
        if !self.backdrop.fits(size) || self.backdrop_dark != dark {
            self.backdrop.clear(size)?;
            self.backdrop_dark = dark;
            self.paint_backdrop(size, dark)?;
        }
        self.backdrop.blit(ctx, 0.0, 0.0)?;
        self.paint_card(ctx, size)
    }
    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let count = self.apps.len();
        let on_icon = |x, y| (0..count).find(|&index| contains(&icon(size, count, index), x, y));
        let card = self.card(size, self.center_of(size, self.app));
        // La tarjeta y el hueco hasta el Dock cuentan como dentro.
        let reach = Rect {
            height: card.height + CARD_GAP + DOCK_PADDING,
            ..card
        };
        let shown = self.motion.is_shown();
        let redraw = |pointer| Response {
            redraw: true,
            pointer,
        };
        match input {
            Input::Move { x, y } => {
                if self.grabbed.is_some() {
                    return redraw(true);
                }
                let app = on_icon(x, y);
                // La espera para cerrar también cuenta: sin repintar no avanzaría.
                let state = |demo: &Self| {
                    (
                        demo.over_card,
                        demo.app,
                        demo.motion.is_shown(),
                        demo.leaving.is_some(),
                    )
                };
                let before = state(self);
                self.over_card = shown && contains(&card, x, y);
                if let Some(app) = app {
                    self.open(size, app);
                } else if shown && contains(&reach, x, y) {
                    self.leaving = None;
                } else if shown && self.leaving.is_none() {
                    self.leaving = Some(LINGER);
                }
                Response {
                    redraw: before != state(self),
                    pointer: app.is_some() || self.over_card,
                }
            }
            Input::Down { x, y } => {
                if shown && contains(&card, x, y) {
                    self.over_card = true;
                    self.press(card, x, y);
                } else if let Some(app) = on_icon(x, y) {
                    self.open(size, app);
                } else {
                    self.close();
                }
                redraw(true)
            }
            Input::Up { x, y } => {
                if let Some(from) = self.grabbed.take() {
                    if x - from > SWIPE {
                        self.turn(self.page.saturating_sub(1));
                    } else if from - x > SWIPE {
                        self.turn(self.page + 1);
                    } else if contains(&card, x, y) {
                        // Un clic en la imagen lleva a esa ventana.
                        self.close();
                    }
                }
                redraw(false)
            }
            Input::Wheel { delta, .. } => {
                if !self.over_card {
                    return Response::default();
                }
                if delta > 0.0 {
                    self.turn(self.page + 1);
                } else {
                    self.turn(self.page.saturating_sub(1));
                }
                redraw(false)
            }
            Input::Key { key } => {
                match key.as_str() {
                    "ArrowLeft" => self.turn(self.page.saturating_sub(1)),
                    "ArrowRight" => self.turn(self.page + 1),
                    "Escape" => self.close(),
                    _ => return Response::default(),
                }
                redraw(false)
            }
            Input::Leave => {
                self.over_card = false;
                self.grabbed = None;
                if shown {
                    self.leaving = Some(LINGER);
                }
                redraw(false)
            }
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(1.0 / 60.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        let mut waiting = false;
        if let Some(left) = &mut self.leaving {
            *left -= seconds;
            if *left <= 0.0 {
                self.close();
            } else {
                waiting = true;
            }
        }
        let moving = self.motion.tick(seconds) || waiting;
        self.last_frame = moving.then_some(now_ms);
        moving
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    // Sobre la imagen, los botones van en claro.
    let mut theme = dokka_theme::light();
    theme.media.icon = Color::rgba(255, 255, 255, 255);
    theme.panel.text = Color::rgba(255, 255, 255, 255);
    theme.panel.highlight = Color::rgba(20, 20, 26, 170);
    theme.panel.background = Color::rgba(0, 122, 255, 255);
    theme.panel.border = Color::rgba(255, 255, 255, 110);
    run(PreviewDemo {
        buttons: WindowButtonIcons::new(&theme),
        media_icons: MediaIcons::new(&theme),
        theme,
        apps: apps(),
        app: 0,
        page: 0,
        motion: StackMotion::default(),
        growing: layer::Layer::new()?,
        backdrop: layer::Layer::new()?,
        backdrop_dark: false,
        baked: bake_all()?,
        pinned: Vec::new(),
        playing: true,
        over_card: false,
        grabbed: None,
        leaving: None,
        started: false,
        last_frame: None,
    })
}
