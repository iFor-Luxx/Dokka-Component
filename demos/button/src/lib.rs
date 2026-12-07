//! Demo del botón: responde al pasar y al pulsar; el sitio elige entre el
//! normal, el redondo y el de aviso. El redondo es de cristal y se puede
//! arrastrar un poco; su movimiento es el del propio componente.

use dokka_button::{
    ButtonProps, ButtonSize, ButtonStyle, Liquid, RoundButtonProps, RoundGlyph, button,
    button_height, button_hit, round_button, round_button_hit, round_button_side,
};
use dokka_scene::{Color, Rect, Shadow, Size};
use dokka_theme::Theme;
use dokka_web_canvas::{
    Demo, Input, Response, backdrop_color, centered, paint_backdrop, paint_drop, paint_icon,
    paint_panel, paint_shadow, paint_text, run,
};
use wasm_bindgen::prelude::*;
use web_sys::CanvasRenderingContext2d;

const WIDTH: f32 = 116.0;
const GAP: f32 = 14.0;
/// Los tres tipos, de arriba abajo, con su texto de ejemplo.
const TYPES: [(ButtonStyle, &str); 3] = [
    (ButtonStyle::Danger, "Eliminar"),
    (ButtonStyle::Muted, "Cancelar"),
    (ButtonStyle::Accent, "Continuar"),
];
const ALERT_WIDTH: f32 = 280.0;
const ALERT_GAP: f32 = 8.0;
/// Los dos de un aviso: la acción principal arriba.
const ALERT: [(ButtonStyle, &str); 2] = [
    (ButtonStyle::Accent, "Aceptar"),
    (ButtonStyle::Muted, "Cancelar"),
];
const ROUND_GAP: f32 = 56.0;
const DROP_SHADOW: Shadow = Shadow {
    color: Color::rgba(0, 0, 0, 55),
    blur: 18.0,
    offset: (0.0, 5.0),
};
const GLYPHS: [RoundGlyph; 2] = [RoundGlyph::Back, RoundGlyph::Close];

/// Qué versión del botón se muestra.
#[derive(Clone, Copy, PartialEq)]
enum View {
    Normal,
    Round,
    Alert,
}

struct ButtonDemo {
    theme: Theme,
    view: View,
    hovered: Option<usize>,
    pressed: Option<usize>,
    motions: [Liquid; 2],
    /// Momento del fotograma anterior, mientras haya movimiento.
    last_frame: Option<f64>,
}

impl ButtonDemo {
    /// Los botones de píldora o normales de la vista, uno encima del otro.
    fn buttons(&self, size: (f32, f32)) -> Vec<(Rect, ButtonProps<'static>)> {
        let (types, kind, width, gap): (&[_], _, _, _) = match self.view {
            View::Alert => (&ALERT, ButtonSize::Alert, ALERT_WIDTH, ALERT_GAP),
            _ => (&TYPES, ButtonSize::Regular, WIDTH, GAP),
        };
        let height = button_height(kind);
        let count = types.len() as f32;
        let all = centered(
            Size {
                width,
                height: height * count + gap * (count - 1.0),
            },
            size,
        );
        types
            .iter()
            .enumerate()
            .map(|(index, &(style, label))| {
                let bounds = Rect {
                    y: all.y + index as f32 * (height + gap),
                    height,
                    ..all
                };
                let props = ButtonProps {
                    label,
                    style,
                    size: kind,
                    hovered: self.hovered == Some(index),
                    pressed: self.pressed == Some(index),
                };
                (bounds, props)
            })
            .collect()
    }

    /// Volver y cerrar, uno al lado del otro.
    fn round_bounds(size: (f32, f32)) -> [Rect; 2] {
        let side = round_button_side();
        let all = centered(
            Size {
                width: side * 2.0 + ROUND_GAP,
                height: side,
            },
            size,
        );
        let left = Rect { width: side, ..all };
        [
            left,
            Rect {
                x: left.x + side + ROUND_GAP,
                ..left
            },
        ]
    }

    fn under(&self, size: (f32, f32), x: f32, y: f32) -> Option<usize> {
        if self.view == View::Round {
            Self::round_bounds(size)
                .iter()
                .position(|bounds| round_button_hit(*bounds, x, y))
        } else {
            self.buttons(size)
                .iter()
                .position(|(bounds, _)| button_hit(*bounds, x, y))
        }
    }
}

impl ButtonDemo {
    /// El ratón sobre los redondos: pasar, mantener, arrastrar y soltar.
    fn round_input(&mut self, input: Input, size: (f32, f32)) -> Response {
        let before = self.motions;
        let rests = Self::round_bounds(size);
        match input {
            Input::Move { x, y } => {
                self.hovered = self.under(size, x, y);
                for (index, motion) in self.motions.iter_mut().enumerate() {
                    motion.hover(self.hovered == Some(index));
                    motion.drag(x, y);
                }
            }
            Input::Down { x, y } => {
                if let Some(index) = self.under(size, x, y) {
                    self.motions[index].press(x, y);
                }
            }
            Input::Up { x, y } => {
                for (motion, rest) in self.motions.iter_mut().zip(rests) {
                    motion.release(rest, x, y);
                }
            }
            Input::Leave => {
                self.hovered = None;
                for (motion, rest) in self.motions.iter_mut().zip(rests) {
                    motion.release(rest, f32::MIN, f32::MIN);
                    motion.hover(false);
                }
            }
            _ => {}
        }
        Response {
            redraw: before != self.motions,
            pointer: self.hovered.is_some() || self.motions.iter().any(Liquid::is_held),
        }
    }
}

impl Demo for ButtonDemo {
    fn preferred_height(&self, _width: f32) -> Option<f32> {
        Some(240.0)
    }

    fn draw(&mut self, ctx: &CanvasRenderingContext2d, size: (f32, f32)) -> Result<(), JsValue> {
        paint_backdrop(ctx, size.0, size.1);
        if self.view == View::Round {
            let rests = Self::round_bounds(size);
            for (index, (rest, motion)) in rests.into_iter().zip(&self.motions).enumerate() {
                let props = RoundButtonProps {
                    glyph: GLYPHS[index],
                    ..RoundButtonProps::default()
                };
                // Sobre el fondo oscuro el dibujo va en blanco, salvo cuando el
                // cristal está encendido y claro.
                let mut theme = self.theme.clone();
                if backdrop_color().red < 128 && motion.glow() < 0.6 {
                    theme.installer.text = Color::rgba(255, 255, 255, 255);
                }
                let (mut panel, mut icon) = round_button(&theme, rest, &props);
                motion.apply(rest, &mut panel);
                motion.apply_icon(rest, &mut icon);
                motion.glass(&mut panel);
                // Sin sombra, el cristal claro se pierde sobre el fondo del sitio.
                paint_shadow(ctx, &panel, &DROP_SHADOW)?;
                paint_drop(ctx, &panel)?;
                paint_icon(ctx, &icon)?;
            }
            return Ok(());
        }
        for (bounds, props) in self.buttons(size) {
            let (panel, text) = button(&self.theme, bounds, &props);
            paint_panel(ctx, &panel)?;
            paint_text(ctx, &text)?;
        }
        Ok(())
    }

    fn input(&mut self, input: Input, size: (f32, f32)) -> Response {
        if self.view == View::Round {
            return self.round_input(input, size);
        }
        let before = (self.hovered, self.pressed);
        match input {
            Input::Move { x, y } => self.hovered = self.under(size, x, y),
            Input::Down { x, y } => self.pressed = self.under(size, x, y),
            Input::Up { .. } => self.pressed = None,
            Input::Leave => (self.hovered, self.pressed) = (None, None),
            _ => {}
        }
        Response {
            redraw: before != (self.hovered, self.pressed),
            pointer: self.hovered.is_some(),
        }
    }

    fn tick(&mut self, now_ms: f64) -> bool {
        let seconds = self
            .last_frame
            .map_or(0.0, |last| ((now_ms - last) / 1000.0) as f32)
            .min(0.05);
        let mut moving = false;
        for motion in &mut self.motions {
            moving |= motion.tick(seconds);
        }
        self.last_frame = moving.then_some(now_ms);
        moving
    }

    fn set_variant(&mut self, id: &str) -> bool {
        self.view = match id {
            "button" => View::Normal,
            "round" => View::Round,
            "alerta" => View::Alert,
            _ => return false,
        };
        (self.hovered, self.pressed) = (None, None);
        self.motions = [Liquid::default(); 2];
        true
    }
}

#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    run(ButtonDemo {
        theme: dokka_theme::light(),
        view: View::Normal,
        hovered: None,
        pressed: None,
        motions: [Liquid::default(); 2],
        last_frame: None,
    })
}
