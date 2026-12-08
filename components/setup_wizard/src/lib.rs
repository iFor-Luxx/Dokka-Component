//! Asistente de instalación: bienvenida, opciones, progreso, final, error y
//! desinstalación.
//!
//! Recibe la pantalla y el nombre de tu aplicación; no instala nada. El fondo
//! de la ventana es transparente: pon detrás tu imagen o tu color.

mod link;
mod logo_slot;
mod options;
mod props;
mod status_badge;
mod title_block;
mod view;

pub use dokka_switch::{Lens, switch_animate};
pub use options::OptionRow;
pub use props::{SetupControl, SetupScreen, SetupWizardProps};
pub use view::{setup_wizard, setup_wizard_hit, setup_wizard_size, setup_wizard_switch};
