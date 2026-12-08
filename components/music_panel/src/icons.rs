//! Los dibujos de los controles, en lienzos de 100×100.

use std::sync::Arc;

use dokka_scene::{Color, Drawing, Shape};
use dokka_theme::Theme;

/// Botones de un mismo color.
#[derive(Debug)]
pub(crate) struct Set {
    pub(crate) previous: Arc<Drawing>,
    pub(crate) play: Arc<Drawing>,
    pub(crate) pause: Arc<Drawing>,
    pub(crate) next: Arc<Drawing>,
    pub(crate) shuffle: Arc<Drawing>,
    pub(crate) repeat: Arc<Drawing>,
}

impl Set {
    fn new(color: Color) -> Self {
        Self {
            previous: Arc::new(skip(color, false)),
            play: Arc::new(play(color)),
            pause: Arc::new(pause(color)),
            next: Arc::new(skip(color, true)),
            shuffle: Arc::new(shuffle(color)),
            repeat: Arc::new(repeat(color)),
        }
    }
}

/// Botones ya construidos con los colores del tema. Se reutilizan entre
/// fotogramas: la plataforma solo repinta cuando recibe otro dibujo.
#[derive(Debug)]
pub struct MusicPanelIcons {
    /// Sobre el cristal: normales y atenuados.
    pub(crate) strong: Set,
    pub(crate) soft: Set,
    /// Sobre la carátula: siempre blancos.
    pub(crate) white: Set,
    pub(crate) white_soft: Set,
}

impl MusicPanelIcons {
    pub fn new(theme: &Theme) -> Self {
        Self {
            strong: Set::new(theme.tray.text),
            soft: Set::new(theme.tray.secondary),
            white: Set::new(Color::rgba(255, 255, 255, 255)),
            white_soft: Set::new(Color::rgba(255, 255, 255, 170)),
        }
    }
}

fn triangle(points: [(f32, f32); 3], color: Color) -> Shape {
    Shape::Triangle { points, color }
}

fn play(color: Color) -> Drawing {
    Drawing {
        shapes: vec![triangle([(24.0, 12.0), (90.0, 50.0), (24.0, 88.0)], color)],
    }
}

fn pause(color: Color) -> Drawing {
    let bar = |x| Shape::RoundedRect {
        x,
        y: 12.0,
        width: 22.0,
        height: 76.0,
        radius: 6.0,
        color,
    };
    Drawing {
        shapes: vec![bar(21.0), bar(57.0)],
    }
}

/// Dos triángulos; `forward` los apunta a la derecha.
fn skip(color: Color, forward: bool) -> Drawing {
    let shapes = [4.0, 48.0]
        .into_iter()
        .map(|x| {
            let (base, tip) = if forward {
                (x, x + 48.0)
            } else {
                (x + 48.0, x)
            };
            triangle([(base, 22.0), (tip, 50.0), (base, 78.0)], color)
        })
        .collect();
    Drawing { shapes }
}

fn path(points: &[(f32, f32)], color: Color) -> impl Iterator<Item = Shape> + '_ {
    points
        .iter()
        .zip(points.iter().skip(1))
        .map(move |(&from, &to)| Shape::Line {
            from,
            to,
            width: 9.0,
            color,
        })
}

/// Dos caminos que se cruzan, con su punta.
fn shuffle(color: Color) -> Drawing {
    let mut shapes = Vec::new();
    for (from, to) in [(30.0, 70.0), (70.0, 30.0)] {
        let points = [(8.0, from), (28.0, from), (58.0, to), (78.0, to)];
        shapes.extend(path(&points, color));
        shapes.push(triangle(
            [(74.0, to - 14.0), (96.0, to), (74.0, to + 14.0)],
            color,
        ));
    }
    Drawing { shapes }
}

/// Un circuito con dos flechas.
fn repeat(color: Color) -> Drawing {
    let top = [(14.0, 50.0), (14.0, 40.0), (24.0, 30.0), (68.0, 30.0)];
    let bottom = [(86.0, 50.0), (86.0, 60.0), (76.0, 70.0), (32.0, 70.0)];
    let mut shapes: Vec<_> = path(&top, color).chain(path(&bottom, color)).collect();
    shapes.push(triangle([(66.0, 15.0), (90.0, 30.0), (66.0, 45.0)], color));
    shapes.push(triangle([(34.0, 55.0), (10.0, 70.0), (34.0, 85.0)], color));
    Drawing { shapes }
}
