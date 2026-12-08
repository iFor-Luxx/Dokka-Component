//! Menú de red que cuelga de la barra, como el de macOS Tahoe.
//!
//! Con Wi-Fi: interruptor, punto de acceso personal, redes conocidas con su
//! candado, "Otras redes" (que se despliega) y los ajustes. Con cable: la
//! conexión y los ajustes. La VPN, si la hay, va en su propio apartado. La red
//! conectada lleva el círculo azul.
//!
//! No guarda estado ni conecta nada: recibe las redes y devuelve qué se pulsó.

mod hit;
mod icons;
mod layout;
mod props;
mod rows;
mod view;

pub use dokka_switch::Lens;
pub use hit::{network_hit, network_next};
pub use icons::NetworkIcons;
pub use layout::{NETWORK_PANEL_RADIUS, network_size, network_switch_touch};
pub use props::{Hotspot, Network, NetworkHit, NetworkPanelData, NetworkType};
pub use view::{network_animate_switch, network_panel};
