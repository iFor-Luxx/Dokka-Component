//! El puente: lo único que conoce la lógica y la interfaz.

mod app_core;
mod ui;

use app_core::Settings;
use dokka_ui::theme::typography;
use dokka_ui::win::composition::{InstallerEntryData, InstallerPhoto, InstallerRenderer};
use dokka_ui::win::surface::{InstallerEvent, InstallerWindow};
use ui::{Action, View};

/// De los datos de la lógica a lo que la pantalla muestra.
fn view(settings: &Settings) -> View {
    View {
        wifi_on: settings.wifi(),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let theme = dokka_ui::theme::light();
    let mut settings = Settings::default();

    let mut window = InstallerWindow::create()?;
    window.set_title("Mi app")?;
    window.place(ui::WIDTH, ui::HEIGHT, 0.0)?;
    window.show()?;
    let mut renderer = InstallerRenderer::attach(
        window.raw(),
        window.scale(),
        typography::FONT_FAMILY,
        dokka_ui::icons::LUCIDE_FONT_BYTES,
        &InstallerPhoto::solid(ui::BACKGROUND, ui::WIDTH, ui::HEIGHT, ui::RADIUS),
        &InstallerEntryData::none(),
    )?;
    renderer.draw(&ui::scene(&theme, &view(&settings)))?;

    window.run(0x8001, |window, event| {
        match event {
            InstallerEvent::Pressed { x, y } if ui::action_at(x, y).is_none() => {
                window.begin_drag();
            }
            InstallerEvent::Clicked { x, y } => {
                if let Some(Action::ToggleWifi) = ui::action_at(x, y) {
                    settings.toggle_wifi();
                    if let Err(error) = renderer.draw(&ui::scene(&theme, &view(&settings))) {
                        eprintln!("no se pudo dibujar: {error:?}");
                    }
                }
            }
            InstallerEvent::Dismissed => window.close(),
            _ => {}
        }
        false
    })?;
    Ok(())
}
