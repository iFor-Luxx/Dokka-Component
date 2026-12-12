//! Prueba en Windows del botón redondo de cristal.
//!
//! `cargo run -p dokka-win-composition --example round_button`
//!
//! Pasa el cursor, mantén pulsado, arrastra y suelta. La X cierra; el fondo
//! arrastra la ventana.

use dokka_button::{Liquid, RoundButtonProps, RoundGlyph, round_button, round_button_side};
use dokka_scene::{Icon, Panel, Rect, Scene};
use dokka_theme::{Theme, typography};
use dokka_win_composition::{InstallerEntryData, InstallerPhoto, InstallerRenderer};
use dokka_win_surface::{InstallerEvent, InstallerWindow};

const WIDTH: u32 = 420;
const HEIGHT: u32 = 260;
const RADIUS: f32 = 26.0;
const GAP: f32 = 56.0;
const GLYPHS: [RoundGlyph; 2] = [RoundGlyph::Back, RoundGlyph::Close];

struct Demo {
    theme: Theme,
    renderer: InstallerRenderer,
    motions: [Liquid; 2],
}

/// Dónde descansa cada botón.
fn rest(index: usize) -> Rect {
    let side = round_button_side();
    let left = (WIDTH as f32 - side * 2.0 - GAP) / 2.0;
    Rect {
        x: left + index as f32 * (side + GAP),
        y: (HEIGHT as f32 - side) / 2.0,
        width: side,
        height: side,
    }
}

fn under(x: f32, y: f32) -> Option<usize> {
    (0..GLYPHS.len()).find(|&index| dokka_button::round_button_hit(rest(index), x, y))
}

impl Demo {
    fn drop(&self, index: usize) -> (Panel, Icon) {
        let motion = &self.motions[index];
        let props = RoundButtonProps {
            glyph: GLYPHS[index],
            ..RoundButtonProps::default()
        };
        let (mut panel, mut icon) = round_button(&self.theme, rest(index), &props);
        motion.apply(rest(index), &mut panel);
        motion.apply_icon(rest(index), &mut icon);
        motion.glass(&mut panel);
        (panel, icon)
    }

    fn draw(&mut self) {
        let drops = [self.drop(0), self.drop(1)];
        if let Err(error) = self.renderer.draw_drops(&drops) {
            eprintln!("no se pudo dibujar: {error:?}");
        }
    }
}

/// Fondo de colores hecho en memoria, como BMP: franjas y círculos con bordes
/// marcados para que se note el desenfoque.
fn background() -> Vec<u8> {
    let size = WIDTH * HEIGHT * 4;
    let mut bytes = Vec::with_capacity(54 + size as usize);
    bytes.extend_from_slice(b"BM");
    for value in [54 + size, 0, 54, 40, WIDTH] {
        bytes.extend_from_slice(&value.to_le_bytes());
    }
    // Alto negativo: las filas van de arriba abajo.
    bytes.extend_from_slice(&(-(HEIGHT as i32)).to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&32u16.to_le_bytes());
    for value in [0, size, 2835, 2835, 0, 0] {
        bytes.extend_from_slice(&u32::to_le_bytes(value));
    }
    let circles: [(f32, f32, f32, [u8; 3]); 4] = [
        (128.0, 108.0, 46.0, [255, 196, 0]),
        (292.0, 156.0, 54.0, [0, 190, 160]),
        (214.0, 40.0, 38.0, [255, 70, 130]),
        (60.0, 214.0, 52.0, [90, 90, 235]),
    ];
    for y in 0..HEIGHT {
        for x in 0..WIDTH {
            let (px, py) = (x as f32, y as f32);
            let mix = (px / WIDTH as f32 + py / HEIGHT as f32) / 2.0;
            let mut color = [
                (250.0 - 110.0 * mix) as u8,
                (150.0 - 20.0 * mix) as u8,
                (110.0 + 130.0 * mix) as u8,
            ];
            if (x + y) % 36 < 8 {
                color = color.map(|channel| channel.saturating_add(55));
            }
            for (cx, cy, radius, fill) in circles {
                if (px - cx).hypot(py - cy) < radius {
                    color = fill;
                }
            }
            bytes.extend_from_slice(&[color[2], color[1], color[0], 255]);
        }
    }
    bytes
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let theme = dokka_theme::light();
    let mut window = InstallerWindow::create()?;
    window.place(WIDTH as f32, HEIGHT as f32, 0.0)?;
    window.show()?;
    let image = background();
    let photo = InstallerPhoto {
        bytes: &image,
        fallback: theme.installer.card,
        width: WIDTH as f32,
        height: HEIGHT as f32,
        margin: 0.0,
        radius: RADIUS,
    };
    // Sin animación de entrada: todo a cero.
    let entry = InstallerEntryData {
        fondo: &[],
        izquierda: &[],
        derecha: &[],
        travel: 0.0,
        blur_max: 0.0,
        mountains_seconds: 0.0,
        photo_fade_seconds: 0.0,
        content_delay_seconds: 0.0,
        content_seconds: 0.0,
        rise: 0.0,
        ease_x1: 0.0,
        ease_y1: 0.0,
        ease_x2: 1.0,
        ease_y2: 1.0,
    };
    let mut renderer = InstallerRenderer::attach(
        window.raw(),
        window.scale(),
        typography::FONT_FAMILY,
        dokka_icons::LUCIDE_FONT_BYTES,
        &photo,
        &entry,
    )?;
    renderer.draw(&empty_scene(&theme))?;
    let mut demo = Demo {
        theme,
        renderer,
        motions: [Liquid::default(); 2],
    };
    demo.draw();

    window.run(0x8010, |window, event| {
        match event {
            InstallerEvent::PointerMoved { x, y } => {
                for (index, motion) in demo.motions.iter_mut().enumerate() {
                    motion.hover(under(x, y) == Some(index));
                    motion.drag(x, y);
                }
            }
            InstallerEvent::PointerLeft => {
                for motion in &mut demo.motions {
                    motion.hover(false);
                }
            }
            InstallerEvent::Pressed { x, y } => match under(x, y) {
                Some(index) => demo.motions[index].press(x, y),
                None => window.begin_drag(),
            },
            InstallerEvent::Clicked { x, y } => {
                for (index, motion) in demo.motions.iter_mut().enumerate() {
                    if motion.release(rest(index), x, y) && GLYPHS[index] == RoundGlyph::Close {
                        window.close();
                    }
                    motion.hover(under(x, y) == Some(index));
                }
            }
            InstallerEvent::Dismissed => window.close(),
            InstallerEvent::Frame { seconds } => {
                let mut moving = false;
                for motion in &mut demo.motions {
                    moving |= motion.tick(seconds);
                }
                demo.draw();
                return moving;
            }
            InstallerEvent::Refresh | InstallerEvent::Tick => return false,
        }
        // Algo cambió: pide fotogramas.
        true
    })?;
    Ok(())
}

/// Escena sin nada: solo sostiene la foto de fondo.
fn empty_scene(theme: &Theme) -> Scene {
    Scene {
        panel: Panel {
            bounds: Rect {
                x: 0.0,
                y: 0.0,
                width: WIDTH as f32,
                height: HEIGHT as f32,
            },
            corner_radius: RADIUS,
            border_width: 0.0,
            tint: theme.tray.clear,
            border: theme.tray.clear,
        },
        panel_shadow: None,
        panels: Vec::new(),
        glass: Vec::new(),
        flat_panels: Vec::new(),
        icons: Vec::new(),
        dots: Vec::new(),
        dividers: Vec::new(),
        cursors: Vec::new(),
        thumbnails: Vec::new(),
        labels: Vec::new(),
        texts: Vec::new(),
        highlight: None,
        overlay: None,
        submenu: None,
        lifted: Vec::new(),
        clipped: None,
        menu_drop: None,
        opacity: 1.0,
        scale: 1.0,
        blur: 0.0,
        header_veil: None,
    }
}
