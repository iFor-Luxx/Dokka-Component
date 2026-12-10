//! Un ejemplo de cada componente: cada archivo de esta carpeta añade el suyo a
//! la escena que se le da. `ventana.rs` muestra cómo abrir la ventana y pintarla.
//!
//! `cargo run -p dokka-ui --example componentes --features screens -- switch`
//! abre una ventana con ese ejemplo (Alt+F4 la cierra).

use dokka_ui::scene::{Color, Panel, Rect, Scene};
use dokka_ui::theme::{Theme, typography};
use dokka_ui::win::composition::{InstallerEntryData, InstallerPhoto, InstallerRenderer};
use dokka_ui::win::surface::{InstallerEvent, InstallerWindow};

const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 680.0;
const BACKGROUND: Color = Color::rgba(222, 226, 233, 255);
/// Estas piezas son blancas porque van sobre el escritorio: se muestran sobre oscuro.
const DARK: Color = Color::rgba(44, 52, 68, 255);
const OVER_DESKTOP: [&str; 5] = ["app_grid", "dock", "menubar", "page_dots", "search_field"];

mod alert;
mod app_grid;
mod app_tile;
mod background_panel;
mod battery_panel;
mod button;
mod calendar_panel;
mod checkbox;
mod color_well;
mod combo_box;
mod control_center_panel;
mod control_gallery;
mod date_picker;
mod disclosure;
mod dock;
mod dropdown_list;
mod dropdown_menu;
mod gradual_blur;
mod language_panel;
mod menu_panel;
mod menubar;
mod music_panel;
mod nav_pill;
mod network_panel;
mod notification;
mod page_dots;
mod page_header;
mod popover;
mod preview_card;
mod progress_bar;
mod search_field;
mod segmented_control;
mod settings_window;
mod setup_wizard;
mod sheet;
mod sidebar;
mod slider;
mod spotlight;
mod stepper;
mod storage_bar;
mod switch;
mod table;
mod tag;
mod text_field;
mod toolbar;
mod tooltip;
mod update_card;
mod update_window;
mod volume_hud;
mod volume_panel;
mod wheel_picker;
mod widgets;
mod window;
mod window_controls;

type Ejemplo = fn(&Theme, &mut Scene);

const EJEMPLOS: [(&str, Ejemplo); 54] = [
    ("alert", alert::ejemplo),
    ("app_grid", app_grid::ejemplo),
    ("app_tile", app_tile::ejemplo),
    ("background_panel", background_panel::ejemplo),
    ("battery_panel", battery_panel::ejemplo),
    ("button", button::ejemplo),
    ("calendar_panel", calendar_panel::ejemplo),
    ("checkbox", checkbox::ejemplo),
    ("color_well", color_well::ejemplo),
    ("combo_box", combo_box::ejemplo),
    ("control_center_panel", control_center_panel::ejemplo),
    ("control_gallery", control_gallery::ejemplo),
    ("date_picker", date_picker::ejemplo),
    ("disclosure", disclosure::ejemplo),
    ("dock", dock::ejemplo),
    ("dropdown_list", dropdown_list::ejemplo),
    ("dropdown_menu", dropdown_menu::ejemplo),
    ("gradual_blur", gradual_blur::ejemplo),
    ("language_panel", language_panel::ejemplo),
    ("menu_panel", menu_panel::ejemplo),
    ("menubar", menubar::ejemplo),
    ("music_panel", music_panel::ejemplo),
    ("nav_pill", nav_pill::ejemplo),
    ("network_panel", network_panel::ejemplo),
    ("notification", notification::ejemplo),
    ("page_dots", page_dots::ejemplo),
    ("page_header", page_header::ejemplo),
    ("popover", popover::ejemplo),
    ("preview_card", preview_card::ejemplo),
    ("progress_bar", progress_bar::ejemplo),
    ("search_field", search_field::ejemplo),
    ("segmented_control", segmented_control::ejemplo),
    ("settings_window", settings_window::ejemplo),
    ("setup_wizard", setup_wizard::ejemplo),
    ("sheet", sheet::ejemplo),
    ("sidebar", sidebar::ejemplo),
    ("slider", slider::ejemplo),
    ("spotlight", spotlight::ejemplo),
    ("stepper", stepper::ejemplo),
    ("storage_bar", storage_bar::ejemplo),
    ("switch", switch::ejemplo),
    ("table", table::ejemplo),
    ("tag", tag::ejemplo),
    ("text_field", text_field::ejemplo),
    ("toolbar", toolbar::ejemplo),
    ("tooltip", tooltip::ejemplo),
    ("update_card", update_card::ejemplo),
    ("update_window", update_window::ejemplo),
    ("volume_hud", volume_hud::ejemplo),
    ("volume_panel", volume_panel::ejemplo),
    ("wheel_picker", wheel_picker::ejemplo),
    ("widgets", widgets::ejemplo),
    ("window", window::ejemplo),
    ("window_controls", window_controls::ejemplo),
];

fn escena() -> Scene {
    let clear = Color::rgba(0, 0, 0, 0);
    Scene::new(Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: WIDTH,
            height: HEIGHT,
        },
        corner_radius: 0.0,
        border_width: 0.0,
        tint: clear,
        border: clear,
    })
}

/// Abre una ventana con el ejemplo pedido, como en `ventana.rs`.
fn show(nombre: &str, ejemplo: Ejemplo) -> Result<(), Box<dyn std::error::Error>> {
    let theme = dokka_ui::theme::light();
    let mut scene = escena();
    ejemplo(&theme, &mut scene);
    let background = if OVER_DESKTOP.contains(&nombre) {
        DARK
    } else {
        BACKGROUND
    };
    let mut window = InstallerWindow::create()?;
    window.set_title(nombre)?;
    window.place(WIDTH, HEIGHT, 0.0)?;
    window.show()?;
    let mut renderer = InstallerRenderer::attach(
        window.raw(),
        window.scale(),
        typography::FONT_FAMILY,
        dokka_ui::icons::LUCIDE_FONT_BYTES,
        &InstallerPhoto::solid(background, WIDTH, HEIGHT, 26.0),
        &InstallerEntryData::none(),
    )?;
    renderer.draw(&scene)?;
    window.run(0x8001, |window, event| {
        match event {
            InstallerEvent::Pressed { .. } => window.begin_drag(),
            InstallerEvent::Dismissed => window.close(),
            _ => {}
        }
        false
    })?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pedido = std::env::args().nth(1);
    match EJEMPLOS
        .iter()
        .find(|(nombre, _)| Some(*nombre) == pedido.as_deref())
    {
        Some(&(nombre, ejemplo)) => show(nombre, ejemplo)?,
        None => {
            for (nombre, _) in EJEMPLOS {
                println!("{nombre}");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_example_draws_something() {
        let theme = dokka_ui::theme::light();
        for (nombre, ejemplo) in EJEMPLOS {
            let mut scene = escena();
            ejemplo(&theme, &mut scene);
            assert!(scene != escena(), "{nombre} no dibuja nada");
        }
    }
}
