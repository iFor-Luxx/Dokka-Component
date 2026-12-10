//! Una ventana de Windows con un interruptor.
//! El fondo arrastra la ventana y Alt+F4 la cierra.

use dokka_ui::scene::{Color, Panel, Rect, Scene};
use dokka_ui::switch::{SwitchProps, switch_panels, switch_touch};
use dokka_ui::theme::{Theme, typography};
use dokka_ui::win::composition::{InstallerEntryData, InstallerPhoto, InstallerRenderer};
use dokka_ui::win::surface::{InstallerEvent, InstallerWindow};

const WIDTH: f32 = 320.0;
const HEIGHT: f32 = 120.0;
const RADIUS: f32 = 26.0;
const BACKGROUND: Color = Color::rgba(245, 245, 247, 255);
/// La fila donde va el interruptor, pegado a su derecha.
const ROW: Rect = Rect {
    x: 24.0,
    y: 38.0,
    width: WIDTH - 48.0,
    height: 44.0,
};

/// La escena entera, a partir del estado de la app.
fn scene(theme: &Theme, on: bool) -> Scene {
    let mut scene = Scene::new(Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: WIDTH,
            height: HEIGHT,
        },
        corner_radius: RADIUS,
        border_width: 0.0,
        tint: theme.tray.clear,
        border: theme.tray.clear,
    });
    // El componente devuelve sus paneles; la app los coloca en la escena.
    scene
        .flat_panels
        .extend(switch_panels(theme, switch_touch(ROW), &SwitchProps { on }));
    scene
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let theme = dokka_ui::theme::light();
    let mut on = false;

    let mut window = InstallerWindow::create()?;
    window.set_title("Mi app")?;
    window.place(WIDTH, HEIGHT, 0.0)?;
    window.show()?;
    let mut renderer = InstallerRenderer::attach(
        window.raw(),
        window.scale(),
        typography::FONT_FAMILY,
        dokka_ui::icons::LUCIDE_FONT_BYTES,
        &InstallerPhoto::solid(BACKGROUND, WIDTH, HEIGHT, RADIUS),
        &InstallerEntryData::none(),
    )?;
    renderer.draw(&scene(&theme, on))?;

    // El número es el mensaje de Windows con el que la app pediría `Refresh`.
    window.run(0x8001, |window, event| {
        match event {
            InstallerEvent::Pressed { x, y } if !contains(switch_touch(ROW), x, y) => {
                window.begin_drag();
            }
            InstallerEvent::Clicked { x, y } if contains(switch_touch(ROW), x, y) => {
                on = !on;
                if let Err(error) = renderer.draw(&scene(&theme, on)) {
                    eprintln!("no se pudo dibujar: {error:?}");
                }
            }
            InstallerEvent::Dismissed => window.close(),
            _ => {}
        }
        // `true` pediría fotogramas para animar; este interruptor no se anima.
        false
    })?;
    Ok(())
}
