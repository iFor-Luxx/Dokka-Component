//! Demo de la ventana de actualización: el sitio elige el estado y los botones
//! recorren el proceso.

use dokka_model::NoteLine;
use dokka_update_window::{FooterControl, window_footer_hit};
use dokka_update_window::{
    UpdateState, UpdateWindowProps, update_window, update_window_footer, update_window_size,
};
use dokka_web_canvas::SiteTheme;
use dokka_web_canvas::{Demo, Input, Response, paint_backdrop, paint_scene, run};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const MARGIN: f32 = 24.0;
/// Lo que tarda la descarga de muestra.
const DOWNLOAD_MS: f64 = 4000.0;

fn notes() -> Vec<NoteLine> {
    let mut notes = vec![NoteLine::Heading("Novedades".to_owned())];
    notes.extend(
        [
            "Nuevo selector de idioma",
            "El buscador responde antes",
            "Iconos más nítidos",
            "Menos memoria en reposo",
        ]
        .map(|line| NoteLine::Item(line.to_owned())),
    );
    notes.push(NoteLine::Heading("Correcciones".to_owned()));
    notes.extend(
        [
            "El calendario ya recuerda el mes",
            "Arreglado el volumen al silenciar",
            "La ventana no se corta en pantallas pequeñas",
        ]
        .map(|line| NoteLine::Item(line.to_owned())),
    );
    notes
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Checking,
    Available,
    Downloading,
    Installing,
    UpToDate,
    Failed,
}

struct UpdateDemo {
    theme: SiteTheme,
    notes: Vec<NoteLine>,
    screen: Screen,
    hovered: Option<FooterControl>,
    pressed: Option<FooterControl>,
    /// Comienzo de la descarga y avance de 0 a 1.
    started: Option<f64>,
    fraction: f32,
}

impl UpdateDemo {
    fn scale(width: f32) -> f32 {
        (width / (update_window_size().width + MARGIN * 2.0)).min(1.0)
    }

    fn origin(size: (f32, f32)) -> (f32, f32) {
        let k = Self::scale(size.0);
        ((size.0 / k - update_window_size().width) / 2.0, MARGIN)
    }

    fn props<'a>(&'a self, detail: &'a str) -> UpdateWindowProps<'a> {
        let state = match self.screen {
            Screen::Checking => UpdateState::Checking,
            Screen::Available => UpdateState::Available {
                version: "2.0",
                size: "8,8 MB",
                notes: &self.notes,
                is_test: false,
            },
            Screen::Downloading => UpdateState::Downloading {
                version: "2.0",
                detail,
                fraction: self.fraction,
            },
            Screen::Installing => UpdateState::Installing,
            Screen::UpToDate => UpdateState::UpToDate,
            Screen::Failed => UpdateState::Failed {
                reason: "No hay conexión a la red.",
            },
        };
        UpdateWindowProps {
            app_name: "Mi app",
            current: "1.4",
            state,
            scroll: 0.0,
            close_hovered: false,
            hovered: self.hovered,
            pressed: self.pressed,
        }
    }

    fn under(&self, size: (f32, f32), x: f32, y: f32) -> Option<FooterControl> {
        let (left, top) = Self::origin(size);
        let k = Self::scale(size.0);
        let window = update_window_size();
        window_footer_hit(
            dokka_scene::Rect {
                x: left,
                y: top,
                width: window.width,
                height: window.height,
            },
            &update_window_footer(&self.props("")),
            x / k,
            y / k,
        )
    }

    fn click(&mut self, control: FooterControl) {
        self.screen = match (self.screen, control) {
            (Screen::Available | Screen::Failed, FooterControl::Primary) => Screen::Downloading,
            (Screen::Downloading, FooterControl::Primary) => Screen::Available,
            (Screen::UpToDate, _) => Screen::Available,
            (screen, _) => screen,
        };
        self.started = None;
        self.fraction = 0.0;
    }
}

impl Demo for UpdateDemo {
    fn preferred_height(&self, width: f32) -> Option<f32> {
        Some((update_window_size().height + MARGIN * 2.0) * Self::scale(width))
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        paint_backdrop(ctx, size.0, size.1);
        let (left, top) = Self::origin(size);
        let k = f64::from(Self::scale(size.0));
        let done = format!("{:.1} MB de 8,8 MB", self.fraction * 8.8).replace('.', ",");
        ctx.save();
        ctx.scale(k, k)?;
        let painted = paint_scene(
            ctx,
            &update_window(&self.theme, left, top, &self.props(&done)),
        );
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = (self.hovered, self.pressed);
        let mut changed = false;
        match input {
            Input::Move { x, y } => self.hovered = self.under(size, x, y),
            Input::Down { x, y } => self.pressed = self.under(size, x, y),
            Input::Up { x, y } => {
                if let Some(control) = self.pressed.take()
                    && self.under(size, x, y) == Some(control)
                {
                    self.click(control);
                    changed = true;
                }
            }
            Input::Leave => (self.hovered, self.pressed) = (None, None),
            _ => {}
        }
        Response {
            redraw: changed || before != (self.hovered, self.pressed),
            pointer: self.hovered.is_some(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        if self.screen != Screen::Downloading {
            return false;
        }
        let start = *self.started.get_or_insert(now_ms);
        self.fraction = ((now_ms - start) / DOWNLOAD_MS).min(1.0) as f32;
        if self.fraction >= 1.0 {
            self.screen = Screen::Installing;
        }
        true
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.screen = match id {
            "novedades" => Screen::Available,
            "buscando" => Screen::Checking,
            "descarga" => Screen::Downloading,
            "instalando" => Screen::Installing,
            "al-dia" => Screen::UpToDate,
            "error" => Screen::Failed,
            _ => return false,
        };
        self.started = None;
        self.fraction = 0.0;
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(UpdateDemo {
        theme: SiteTheme::new(),
        notes: notes(),
        screen: Screen::Available,
        hovered: None,
        pressed: None,
        started: None,
        fraction: 0.0,
    })
}
