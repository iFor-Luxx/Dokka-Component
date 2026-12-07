//! El motor líquido en una pieza cualquiera: tu app guarda un `Liquid` por pieza,
//! le avisa del ratón y en cada fotograma coloca con él lo que va a dibujar. Con
//! `fuse`, dos piezas que se acercan se funden como un fluido.

use dokka_liquid::{Liquid, fluid_blend, fuse};
use dokka_scene::{Color, Panel, Rect};

struct Piece {
    /// Zona de la pieza en reposo.
    rest: Rect,
    liquid: Liquid,
}

impl Piece {
    fn pointer_down(&mut self, x: f32, y: f32) {
        self.liquid.press(x, y);
    }

    fn pointer_move(&mut self, x: f32, y: f32, over: bool) {
        self.liquid.hover(over);
        self.liquid.drag(x, y);
    }

    /// `true` si fue un clic.
    fn pointer_up(&mut self, x: f32, y: f32) -> bool {
        self.liquid.release(self.rest, x, y)
    }

    /// Devuelve el panel de este fotograma y si hace falta otro.
    fn frame(&mut self, seconds: f32, mut panel: Panel) -> (Panel, bool) {
        let moving = self.liquid.tick(seconds);
        self.liquid.apply(self.rest, &mut panel);
        self.liquid.glass(&mut panel);
        (panel, moving)
    }
}

fn main() {
    let rest = Rect {
        x: 20.0,
        y: 20.0,
        width: 160.0,
        height: 48.0,
    };
    // El panel de tu componente, tal como lo devuelve.
    let panel = Panel {
        bounds: rest,
        corner_radius: 24.0,
        border_width: 1.0,
        tint: Color::rgba(255, 255, 255, 40),
        border: Color::rgba(255, 255, 255, 220),
    };
    let mut piece = Piece {
        rest,
        liquid: Liquid::default(),
    };

    piece.pointer_down(100.0, 44.0);
    piece.pointer_move(130.0, 44.0, true);
    let (held, _) = piece.frame(0.1, panel);
    println!("pulsada: {:?}", held.bounds);
    println!("clic: {}", piece.pointer_up(130.0, 44.0));

    // Otra pieza a 12 de distancia: al arrastrar la primera hacia ella, se unen.
    let neighbor = Panel {
        bounds: Rect { x: 192.0, ..rest },
        ..panel
    };
    piece.pointer_down(100.0, 44.0);
    piece.pointer_move(160.0, 44.0, true);
    let _ = piece.frame(0.1, panel);
    let moved = Panel {
        bounds: piece.liquid.flex(rest),
        ..panel
    };
    // `reach` menor que el hueco en reposo y `blend` según lo que se ha movido.
    let blend = fluid_blend(&[piece.liquid], 16.0);
    for group in fuse(&[moved, neighbor], 11.5, blend) {
        // Cada contorno es una lista de puntos: píntalo como un solo trazado.
        println!(
            "fundidas {:?}: {} contorno",
            group.members,
            group.outlines.len()
        );
    }
}
