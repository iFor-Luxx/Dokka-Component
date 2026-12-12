//! Demo del asistente de instalación: se recorre pulsando, como en la realidad.

use dokka_scene::{Color, Panel, Rect};
use dokka_setup_wizard::OptionRow;
use dokka_setup_wizard::{
    Lens, SetupControl, SetupScreen, SetupWizardProps, setup_wizard, setup_wizard_hit,
    setup_wizard_size, setup_wizard_switch, switch_animate,
};
use dokka_web_canvas::{
    Demo, Input, Response, paint_backdrop, paint_lifted, paint_panel, paint_scene, run,
};
use dokka_web_canvas::{SiteTheme, site_is_dark};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const MARGIN: f32 = 24.0;
/// Lo que tarda la instalación de muestra.
const INSTALL_MS: f64 = 3500.0;
const LABELS: [&str; 2] = ["Abrir al iniciar sesión", "Crear acceso directo"];

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Welcome,
    Options,
    Installing,
    Done,
    Error,
    Uninstall,
}

struct SetupDemo {
    theme: SiteTheme,
    screen: Screen,
    switches: [Lens; 2],
    last_frame: Option<f64>,
    remove_settings: bool,
    hovered: Option<SetupControl>,
    pressed: Option<SetupControl>,
    started: Option<f64>,
    fraction: f32,
}

impl SetupDemo {
    fn scale(width: f32) -> f32 {
        (width / (setup_wizard_size().width + MARGIN * 2.0)).min(1.0)
    }

    fn origin(size: (f32, f32)) -> (f32, f32) {
        let k = Self::scale(size.0);
        ((size.0 / k - setup_wizard_size().width) / 2.0, MARGIN)
    }

    fn rows(&self) -> [OptionRow<'static>; 2] {
        let [first, second] = LABELS;
        let [a, b] = self.switches.map(|lens| lens.is_on());
        [
            OptionRow {
                label: first,
                on: a,
            },
            OptionRow {
                label: second,
                on: b,
            },
        ]
    }

    fn props<'a>(&self, rows: &'a [OptionRow<'a>]) -> SetupWizardProps<'a> {
        let screen = match self.screen {
            Screen::Welcome => SetupScreen::Welcome,
            Screen::Options => SetupScreen::Options { rows },
            Screen::Installing => SetupScreen::Installing {
                fraction: self.fraction,
                step: "Copiando archivos…",
            },
            Screen::Done => SetupScreen::Done,
            Screen::Error => SetupScreen::Error {
                detail: "No queda espacio en el disco.",
            },
            Screen::Uninstall => SetupScreen::ConfirmUninstall {
                remove_settings: self.remove_settings,
            },
        };
        SetupWizardProps {
            app_name: "Mi app",
            tagline: "Todo en su sitio.",
            screen,
            hovered: self.hovered,
            pressed: self.pressed,
        }
    }

    fn under(&self, size: (f32, f32), x: f32, y: f32) -> Option<SetupControl> {
        let (left, top) = Self::origin(size);
        let k = Self::scale(size.0);
        setup_wizard_hit(left, top, &self.props(&self.rows()), x / k, y / k)
    }

    /// Suelta el interruptor pulsado: cambia de lado.
    fn release_switches(&mut self) -> bool {
        let mut released = false;
        for lens in &mut self.switches {
            if lens.is_pressed() {
                lens.release();
                released = true;
            }
        }
        released
    }

    fn go(&mut self, screen: Screen) {
        self.screen = screen;
        self.started = None;
        self.fraction = 0.0;
        self.hovered = None;
    }

    fn click(&mut self, control: SetupControl) {
        match (self.screen, control) {
            (Screen::Welcome, SetupControl::Primary) => self.go(Screen::Installing),
            (Screen::Welcome, SetupControl::Link) => self.go(Screen::Options),
            (Screen::Options, SetupControl::Primary | SetupControl::Round) => {
                self.go(Screen::Welcome);
            }
            (Screen::Done, SetupControl::Primary) => self.go(Screen::Welcome),
            (Screen::Error, SetupControl::Primary) => self.go(Screen::Installing),
            (Screen::Error, _) => self.go(Screen::Welcome),
            (Screen::Uninstall, SetupControl::Check) => {
                self.remove_settings = !self.remove_settings;
            }
            (Screen::Uninstall, _) => self.go(Screen::Welcome),
            _ => {}
        }
    }
}

impl Demo for SetupDemo {
    fn preferred_height(&self, width: f32) -> Option<f32> {
        Some((setup_wizard_size().height + MARGIN * 2.0) * Self::scale(width))
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        self.theme.sync();
        paint_backdrop(ctx, size.0, size.1);
        let (left, top) = Self::origin(size);
        let k = f64::from(Self::scale(size.0));
        let window = setup_wizard_size();
        ctx.save();
        ctx.scale(k, k)?;
        // La ventana es transparente: aquí va el fondo de tu aplicación.
        let sky = if site_is_dark() {
            Color::rgba(34, 38, 52, 255)
        } else {
            Color::rgba(222, 234, 248, 255)
        };
        paint_panel(
            ctx,
            &Panel {
                bounds: Rect {
                    x: left,
                    y: top,
                    width: window.width,
                    height: window.height,
                },
                corner_radius: 26.0,
                border_width: 0.0,
                tint: sky,
                border: sky,
            },
        )?;
        let rows = self.rows();
        let mut scene = setup_wizard(&self.theme, left, top, &self.props(&rows));
        if site_is_dark() {
            // El cristal claro de la ventana aclararía el fondo oscuro de la app.
            scene.panel.border.alpha = 0;
        }
        let mut lenses = Vec::new();
        if self.screen == Screen::Options {
            for (index, lens) in self.switches.iter().enumerate() {
                let touch = setup_wizard_switch(left, top, index);
                if let Some(knob) = switch_animate(&self.theme, &mut scene.flat_panels, touch, lens)
                {
                    lenses.push((knob, lens.lift()));
                }
            }
        }
        let painted = paint_scene(ctx, &scene).and_then(|()| {
            lenses
                .iter()
                .try_for_each(|(knob, lift)| paint_lifted(ctx, knob, *lift))
        });
        ctx.restore();
        painted
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = (self.hovered, self.pressed);
        let mut changed = false;
        match input {
            Input::Move { x, y } => self.hovered = self.under(size, x, y),
            Input::Down { x, y } => {
                self.pressed = self.under(size, x, y);
                if let Some(SetupControl::Option(index)) = self.pressed
                    && let Some(lens) = self.switches.get_mut(index)
                {
                    lens.press();
                }
            }
            Input::Up { x, y } => {
                changed |= self.release_switches();
                if let Some(control) = self.pressed.take()
                    && self.under(size, x, y) == Some(control)
                {
                    self.click(control);
                    changed = true;
                }
            }
            Input::Leave => {
                changed |= self.release_switches();
                (self.hovered, self.pressed) = (None, None);
            }
            _ => {}
        }
        Response {
            redraw: changed || before != (self.hovered, self.pressed),
            pointer: self.hovered.is_some(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32);
        self.last_frame = Some(now_ms);
        if self.screen != Screen::Installing {
            let [first, second] = &mut self.switches;
            let moved = first.tick(seconds);
            return second.tick(seconds) || moved;
        }
        let start = *self.started.get_or_insert(now_ms);
        self.fraction = ((now_ms - start) / INSTALL_MS).min(1.0) as f32;
        if self.fraction >= 1.0 {
            self.go(Screen::Done);
        }
        true
    }

    fn set_variant(&mut self, id: &str) -> bool {
        let screen = match id {
            "bienvenida" => Screen::Welcome,
            "opciones" => Screen::Options,
            "instalando" => Screen::Installing,
            "listo" => Screen::Done,
            "error" => Screen::Error,
            "desinstalar" => Screen::Uninstall,
            _ => return false,
        };
        self.go(screen);
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(SetupDemo {
        theme: SiteTheme::new(),
        screen: Screen::Welcome,
        switches: [Lens::at(true), Lens::at(false)],
        last_frame: None,
        remove_settings: false,
        hovered: None,
        pressed: None,
        started: None,
        fraction: 0.0,
    })
}
