//! La ayuda del Mac ("help tag"): una cajita de cristal con las esquinas
//! redondas y sin punta, debajo del control.

use dokka_scene::{Panel, Rect, Text, TextAlign};
use dokka_theme::Theme;

/// Cuánto hay que dejar el ratón quieto para que salga.
pub const HELP_DELAY: f32 = 0.9;
/// Tras salir de los controles, cuánto dura la "memoria" que hace salir la
/// siguiente sin esperar.
const WARM: f32 = 0.5;
/// Lo que tarda en aparecer del todo.
const FADE: f32 = 0.16;
const HEIGHT: f32 = 24.0;
const PADDING: f32 = 10.0;
const RADIUS: f32 = 8.0;
const TEXT_SIZE: f32 = 11.0;
/// Separación bajo el control y cuánto queda a la izquierda del cursor.
const GAP: f32 = 5.0;
const LEFT_OF_POINTER: f32 = 4.0;

/// La cajita y su texto.
#[derive(Debug, Clone)]
pub struct HelpTag {
    pub panel: Panel,
    pub text: Text,
}

/// `text_width` es lo que mide el texto a 11 de tamaño. Sale bajo
/// `control_bottom`, junto al cursor y sin pasarse de `screen_width`.
pub fn help_tag(
    theme: &Theme,
    content: &str,
    text_width: f32,
    pointer_x: f32,
    control_bottom: f32,
    screen_width: f32,
) -> HelpTag {
    let width = (text_width + PADDING * 2.0).ceil();
    let x = (pointer_x - LEFT_OF_POINTER)
        .min(screen_width - width)
        .max(0.0);
    let y = control_bottom + GAP;
    HelpTag {
        panel: Panel {
            bounds: Rect {
                x,
                y,
                width,
                height: HEIGHT,
            },
            corner_radius: RADIUS,
            border_width: 1.0,
            tint: theme.tooltip.tint,
            border: theme.tooltip.border,
        },
        text: Text {
            x: x + PADDING,
            center_y: y + HEIGHT / 2.0,
            content: content.to_owned(),
            size: TEXT_SIZE,
            is_bold: false,
            color: theme.tooltip.text,
            align: TextAlign::Left,
        },
    }
}

/// La espera: la primera ayuda tarda `HELP_DELAY`; mientras se pasa de un
/// control a otro, las siguientes salen al momento.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct HelpDelay {
    over: Option<usize>,
    waited: f32,
    away: f32,
    warm: bool,
    visible: f32,
}

impl HelpDelay {
    /// El cursor está sobre este control, o sobre ninguno.
    pub fn hover(&mut self, over: Option<usize>) {
        if over == self.over {
            return;
        }
        self.over = over;
        self.away = 0.0;
        self.waited = if self.warm { HELP_DELAY } else { 0.0 };
        // De un control a otro no se vuelve a fundir.
        self.visible = if self.warm { FADE } else { 0.0 };
    }

    /// El control cuya ayuda se ve ahora.
    pub fn shown(&self) -> Option<usize> {
        self.over.filter(|_| self.waited >= HELP_DELAY)
    }

    /// Opacidad de la ayuda, de 0 a 1: aparece fundiéndose.
    pub fn opacity(&self) -> f32 {
        self.visible / FADE
    }

    /// Avanza `seconds`; `true` mientras quede algo por pasar.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let seconds = seconds.clamp(0.0, 0.1);
        if self.over.is_some() {
            if self.waited >= HELP_DELAY {
                self.visible = (self.visible + seconds).min(FADE);
            }
            self.waited = (self.waited + seconds).min(HELP_DELAY);
            self.warm |= self.waited >= HELP_DELAY;
            return self.visible < FADE;
        }
        if !self.warm {
            return false;
        }
        self.away += seconds;
        self.warm = self.away < WARM;
        self.warm
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(delay: &mut HelpDelay, seconds: f32) {
        for _ in 0..(seconds * 20.0) as usize {
            delay.tick(0.05);
        }
    }

    #[test]
    fn the_next_one_does_not_wait_until_it_cools_down() {
        let mut delay = HelpDelay::default();
        delay.hover(Some(0));
        wait(&mut delay, 0.5);
        assert_eq!(delay.shown(), None);
        wait(&mut delay, 0.6);
        assert_eq!(delay.shown(), Some(0));
        delay.hover(Some(1));
        assert_eq!(delay.shown(), Some(1));
        delay.hover(None);
        wait(&mut delay, 1.0);
        delay.hover(Some(2));
        assert_eq!(delay.shown(), None);
    }
}
