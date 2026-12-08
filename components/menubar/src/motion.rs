//! Cómo aparecen los paneles: brotan de su icono, borrosos, y se aclaran; al
//! pasar a otro icono el mismo cristal se desliza y cambia de tamaño; al
//! cerrar se recogen. Todo ágil y sin rebote.

use dokka_liquid::Glide;
use dokka_scene::Rect;

use crate::MenubarHit;

/// Cuánto más rápido que `Glide` a su paso normal.
const OPENING_SPEED: f32 = 3.0;
const CLOSING_SPEED: f32 = 4.2;
const MORPHING_SPEED: f32 = 3.6;
/// `Glide` se detiene cerca de su meta en unidades grandes.
const FULL: f32 = 100.0;
/// Tamaño del que parte un panel al brotar.
const FROM_SCALE: f32 = 0.8;
const FROM_BLUR: f32 = 7.0;

/// Avanza `seconds` en pasos que `Glide` no recorte.
fn advance(glide: &mut Glide, seconds: f32) -> bool {
    let mut left = seconds;
    let mut moving = glide.tick(left.min(0.05));
    while left > 0.05 {
        left -= 0.05;
        moving = glide.tick(left.min(0.05));
    }
    moving
}

/// El movimiento del panel abierto.
#[derive(Debug, Clone, Copy)]
pub struct MenubarMotion {
    open: Glide,
    mix: Glide,
    /// x, y, ancho y alto del cristal.
    place: [Glide; 4],
    current: Option<MenubarHit>,
    previous: Option<MenubarHit>,
    shown: bool,
}

impl Default for MenubarMotion {
    fn default() -> Self {
        Self {
            open: Glide::at(0.0),
            mix: Glide::at(FULL),
            place: [Glide::at(0.0); 4],
            current: None,
            previous: None,
            shown: false,
        }
    }
}

fn parts(rect: Rect) -> [f32; 4] {
    [rect.x, rect.y, rect.width, rect.height]
}

impl MenubarMotion {
    /// Dile qué panel está abierto y dónde va. `morph` indica que el anterior y
    /// este son tarjetas y el cristal puede pasar de una a otra.
    pub fn follow(&mut self, open: Option<(MenubarHit, Rect)>, morph: bool) {
        let Some((hit, rect)) = open else {
            self.shown = false;
            self.previous = None;
            self.open.set_target(0.0);
            return;
        };
        let same = self.current == Some(hit);
        if self.shown && !same && morph {
            self.previous = self.current;
            for (glide, value) in self.place.iter_mut().zip(parts(rect)) {
                glide.set_target(value);
            }
            self.mix = Glide::at(0.0);
            self.mix.set_target(FULL);
        } else if self.shown && same && self.previous.is_some() {
            for (glide, value) in self.place.iter_mut().zip(parts(rect)) {
                glide.set_target(value);
            }
        } else {
            // Ya en su sitio: nuevo, o el mismo que ha cambiado de tamaño.
            self.place = parts(rect).map(Glide::at);
            if !same || (!self.shown && self.open.value() <= 0.5) {
                self.open = Glide::at(0.0);
                self.mix = Glide::at(FULL);
                self.previous = None;
            }
        }
        self.open.set_target(FULL);
        self.current = Some(hit);
        self.shown = true;
    }

    /// El panel que hay que pintar, también mientras se recoge.
    pub fn panel(&self) -> Option<MenubarHit> {
        self.current
            .filter(|_| self.shown || self.open.value() > 1.0)
    }

    /// El panel que se está yendo mientras el cristal cambia.
    pub fn previous(&self) -> Option<MenubarHit> {
        self.previous
    }

    /// Dónde está ahora el cristal.
    pub fn bounds(&self) -> Rect {
        let [x, y, width, height] = self.place.map(|glide| glide.value());
        Rect {
            x,
            y,
            width,
            height,
        }
    }

    /// De 0 (recogido) a 1 (abierto): vale como opacidad.
    pub fn opening(&self) -> f32 {
        (self.open.value() / FULL).clamp(0.0, 1.0)
    }

    /// De 0 (el anterior) a 1 (el nuevo) mientras el cristal cambia.
    pub fn mix(&self) -> f32 {
        (self.mix.value() / FULL).clamp(0.0, 1.0)
    }

    /// Tamaño con el que se pinta, desde su icono.
    pub fn scale(&self) -> f32 {
        FROM_SCALE + (1.0 - FROM_SCALE) * self.opening()
    }

    /// Desenfoque que le queda por aclarar.
    pub fn blur(&self) -> f32 {
        FROM_BLUR * (1.0 - self.opening())
    }

    /// Avanza; `true` mientras algo se mueva.
    pub fn tick(&mut self, seconds: f32) -> bool {
        let speed = if self.shown {
            OPENING_SPEED
        } else {
            CLOSING_SPEED
        };
        let opening = advance(&mut self.open, seconds * speed);
        let mut moving = advance(&mut self.mix, seconds * MORPHING_SPEED);
        for glide in &mut self.place {
            moving |= advance(glide, seconds * MORPHING_SPEED);
        }
        if !moving {
            self.previous = None;
        }
        opening || moving
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opens_morphs_and_closes_quickly() {
        let rect = |x| Rect {
            x,
            y: 38.0,
            width: 200.0,
            height: 100.0,
        };
        let mut motion = MenubarMotion::default();
        let run = |motion: &mut MenubarMotion| {
            let mut frames = 0;
            while motion.tick(1.0 / 60.0) && frames < 120 {
                frames += 1;
            }
            frames
        };
        motion.follow(Some((MenubarHit::Menu, rect(8.0))), false);
        assert!(run(&mut motion) <= 24);
        motion.follow(Some((MenubarHit::Clock, rect(300.0))), true);
        assert_eq!(motion.previous(), Some(MenubarHit::Menu));
        run(&mut motion);
        assert_eq!(motion.previous(), None);
        assert!((motion.bounds().x - 300.0).abs() < 1.0);
        motion.follow(None, false);
        run(&mut motion);
        assert_eq!(motion.panel(), None);
    }
}
