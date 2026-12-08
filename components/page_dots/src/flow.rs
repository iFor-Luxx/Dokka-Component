//! La gota líquida: la cabeza sale primero hacia la página nueva y la cola la
//! sigue, unidas por un cuello que se adelgaza hasta cortarse. Al juntarse,
//! la gota rebota.

use std::f32::consts::{FRAC_PI_2, PI};

use dokka_liquid::Bounce;
use dokka_theme::launchpad as measures;

use super::PageDotsProps;
use super::control::{along, pitch, places};

/// Lo que dura el viaje, en segundos.
const SECONDS: f32 = 0.55;
/// Parte del viaje que tarda la cabeza en llegar, y la que espera la cola.
const HEAD_ARRIVES: f32 = 0.65;
const TAIL_WAITS: f32 = 0.2;
/// Cuánto adelgaza la cola al alejarse de la cabeza.
const TAIL_THINS: f32 = 0.35;
/// El cuello se corta cuando es más fino que esta parte del radio.
const NECK_BREAKS: f32 = 0.18;
/// Tamaño extra al llegar, antes de rebotar.
const SPLASH: f32 = 0.3;
/// Puntos de cada media vuelta y de cada lado del cuello.
const STEPS: usize = 16;

/// Estado de la gota. Se mide en páginas: 1.5 es a medio camino entre la
/// segunda y la tercera.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DotFlow {
    /// Con `true` salta de golpe.
    pub reduced_motion: bool,
    from_head: f32,
    from_tail: f32,
    to: f32,
    time: f32,
    splash: Bounce,
}

impl DotFlow {
    /// Quieta en la página `page`.
    pub fn at(page: usize) -> Self {
        let page = page as f32;
        Self {
            reduced_motion: false,
            from_head: page,
            from_tail: page,
            to: page,
            time: SECONDS,
            splash: Bounce::at(0.0),
        }
    }

    /// Manda la gota a otra página, desde donde esté ahora.
    pub fn go(&mut self, page: usize) {
        let page = page as f32;
        if page == self.to {
            return;
        }
        (self.from_head, self.from_tail) = (self.head(), self.tail());
        self.to = page;
        self.time = if self.reduced_motion { SECONDS } else { 0.0 };
    }

    /// Avanza `seconds`; `true` mientras siga moviéndose.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let travelling = self.time < SECONDS;
        self.time = (self.time + seconds.clamp(0.0, 0.05)).min(SECONDS);
        let arrived = self.time >= SECONDS;
        if travelling && arrived {
            self.splash.nudge(SPLASH);
        }
        self.splash.reduced_motion = self.reduced_motion;
        let bouncing = self.splash.tick(seconds);
        !arrived || bouncing
    }

    fn head(&self) -> f32 {
        let part = (self.time / SECONDS / HEAD_ARRIVES).min(1.0);
        let eased = 1.0 - (1.0 - part).powi(3);
        self.from_head + (self.to - self.from_head) * eased
    }

    fn tail(&self) -> f32 {
        let part = ((self.time / SECONDS - TAIL_WAITS) / (1.0 - TAIL_WAITS)).clamp(0.0, 1.0);
        let eased = part * part * (3.0 - 2.0 * part);
        self.from_tail + (self.to - self.from_tail) * eased
    }
}

/// Contornos cerrados de la gota: uno mientras el cuello aguanta, dos si ya
/// se cortó. Quien pinta los rellena con el color del punto activo.
pub fn drop_outlines(props: &PageDotsProps, first: f32, flow: &DotFlow) -> Vec<Vec<(f32, f32)>> {
    let places = places(props, first);
    let pitch = pitch(props);
    let x = |page: f32| along(&places, page);
    let y = measures::dots_center_y(props.screen.height);
    let full = measures::dot_halo_diameter(props.screen.width) / 2.0;

    let (head, tail) = (x(flow.head()), x(flow.tail()));
    let apart = (head - tail).abs();
    let head_radius = full * (1.0 + flow.splash.value());
    let tail_radius = head_radius * (1.0 - TAIL_THINS * (apart / pitch).min(1.0));
    let (left, right) = if head >= tail {
        ((tail, tail_radius), (head, head_radius))
    } else {
        ((head, head_radius), (tail, tail_radius))
    };
    // Medio grosor del cuello en su punto más fino.
    let neck = full * (1.0 - apart / pitch);
    if apart > pitch / 4.0 && neck < full * NECK_BREAKS {
        return vec![circle(left.0, y, left.1), circle(right.0, y, right.1)];
    }

    let mut line = arc(left.0, y, left.1, FRAC_PI_2, PI);
    let middle = (left.1 + right.1) / 2.0;
    let pinch = (middle - neck.min(middle)).max(0.0) * (apart / pitch).min(1.0);
    let side = |step: usize| {
        let part = step as f32 / STEPS as f32;
        let across = left.0 + (right.0 - left.0) * part;
        let radius = left.1 + (right.1 - left.1) * part;
        (across, radius - pinch * (PI * part).sin().powi(2))
    };
    line.extend(
        (1..STEPS)
            .map(side)
            .map(|(across, half)| (across, y - half)),
    );
    line.extend(arc(right.0, y, right.1, -FRAC_PI_2, PI));
    line.extend(
        (1..STEPS)
            .rev()
            .map(side)
            .map(|(across, half)| (across, y + half)),
    );
    vec![line]
}

fn arc(x: f32, y: f32, radius: f32, from: f32, sweep: f32) -> Vec<(f32, f32)> {
    (0..=STEPS)
        .map(|step| from + sweep * step as f32 / STEPS as f32)
        .map(|angle| (x + radius * angle.cos(), y + radius * angle.sin()))
        .collect()
}

fn circle(x: f32, y: f32, radius: f32) -> Vec<(f32, f32)> {
    let mut line = arc(x, y, radius, 0.0, PI);
    line.extend(arc(x, y, radius, PI, PI));
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use dokka_scene::Size;

    #[test]
    fn stretches_splits_on_long_jumps_and_ends_round() {
        let props = PageDotsProps {
            screen: Size {
                width: 2560.0,
                height: 1440.0,
            },
            total: 5,
            current: 0,
        };
        let mut flow = DotFlow::at(0);
        flow.go(4);
        let mut most = 0;
        let mut frames = 0;
        while flow.tick(1.0 / 60.0) && frames < 600 {
            most = most.max(drop_outlines(&props, 0.0, &flow).len());
            frames += 1;
        }
        assert_eq!(most, 2, "en un salto largo el cuello se corta");
        assert!(frames < 600);
        assert_eq!(drop_outlines(&props, 0.0, &flow).len(), 1);
        assert_eq!(flow.head(), 4.0);
        assert_eq!(flow.tail(), 4.0);
    }
}
