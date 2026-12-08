use std::sync::Arc;

use dokka_icons::{
    network_ethernet_icon, network_offline_icon, network_other_icon, network_wifi_icon,
    tray_chevron_icon,
};
use dokka_scene::{Color, Drawing, Shape};
use dokka_theme::Theme;

use crate::NetworkType;

/// Dibujos del menú ya construidos con los colores de un tema.
/// Se reutilizan entre fotogramas: la plataforma solo repinta
/// cuando recibe otro dibujo.
#[derive(Debug)]
pub struct NetworkIcons {
    /// Sobre el círculo azul de la conexión activa: Wi-Fi, cable, VPN, enlace, aviso, sin red.
    pub(crate) active: [Arc<Drawing>; 6],
    /// Lo mismo sobre el círculo gris de las demás.
    pub(crate) idle: [Arc<Drawing>; 6],
    pub(crate) lock: Arc<Drawing>,
    pub(crate) chevron: Arc<Drawing>,
    pub(crate) chevron_down: Arc<Drawing>,
    bar: [Arc<Drawing>; 4],
}

pub(crate) const WIFI: usize = 0;
pub(crate) const CABLE: usize = 1;
pub(crate) const VPN: usize = 2;
pub(crate) const LINK: usize = 3;
pub(crate) const ALERT: usize = 4;
pub(crate) const OFFLINE: usize = 5;

impl NetworkIcons {
    pub fn new(theme: &Theme) -> Self {
        let set = |color| {
            [
                Arc::new(network_wifi_icon(color)),
                Arc::new(network_ethernet_icon(color)),
                Arc::new(network_other_icon(color)),
                Arc::new(link(color)),
                Arc::new(alert(color)),
                Arc::new(network_offline_icon(color)),
            ]
        };
        let bar = theme.menubar.text;
        Self {
            active: set(theme.settings.row_text_selected),
            idle: set(theme.tray.text),
            lock: Arc::new(lock(theme.tray.secondary)),
            chevron: Arc::new(tray_chevron_icon(theme.tray.secondary)),
            chevron_down: Arc::new(chevron_down(theme.tray.secondary)),
            bar: [
                Arc::new(network_offline_icon(bar)),
                Arc::new(network_ethernet_icon(bar)),
                Arc::new(network_wifi_icon(bar)),
                Arc::new(network_other_icon(bar)),
            ],
        }
    }

    /// Dibujo para la barra, según el tipo de red.
    pub fn for_bar(&self, kind: NetworkType) -> Arc<Drawing> {
        Arc::clone(
            &self.bar[match kind {
                NetworkType::Offline => 0,
                NetworkType::Ethernet => 1,
                NetworkType::Wifi => 2,
                NetworkType::Other => 3,
            }],
        )
    }
}

fn line(from: (f32, f32), to: (f32, f32), color: Color) -> Shape {
    Shape::Line {
        from,
        to,
        width: 8.0,
        color,
    }
}

/// Dos eslabones enlazados: el punto de acceso.
fn link(color: Color) -> Drawing {
    const RADIUS: f32 = 17.0;
    const STEPS: u8 = 8;
    let mut shapes = Vec::new();
    for (left, right) in [(22.0_f32, 42.0_f32), (58.0, 78.0)] {
        let arc = |center: f32, from: f32| {
            (0..=STEPS).map(move |step| {
                let angle = (from + 180.0 * f32::from(step) / f32::from(STEPS)).to_radians();
                (center + RADIUS * angle.cos(), 50.0 + RADIUS * angle.sin())
            })
        };
        let outline: Vec<_> = arc(right, -90.0).chain(arc(left, 90.0)).collect();
        let next = outline.iter().cycle().skip(1);
        shapes.extend(
            outline
                .iter()
                .zip(next)
                .map(|(&from, &to)| line(from, to, color)),
        );
    }
    Drawing { shapes }
}

/// Signo de exclamación: la conexión no llega a internet.
fn alert(color: Color) -> Drawing {
    Drawing {
        shapes: vec![
            Shape::RoundedRect {
                x: 43.0,
                y: 8.0,
                width: 14.0,
                height: 56.0,
                radius: 7.0,
                color,
            },
            Shape::Circle {
                x: 50.0,
                y: 84.0,
                radius: 9.0,
                color,
            },
        ],
    }
}

/// Candado relleno: cuerpo y arco.
fn lock(color: Color) -> Drawing {
    let mut shapes = vec![Shape::RoundedRect {
        x: 18.0,
        y: 44.0,
        width: 64.0,
        height: 48.0,
        radius: 10.0,
        color,
    }];
    let arch = [
        (32.0, 46.0),
        (32.0, 30.0),
        (37.0, 17.0),
        (50.0, 12.0),
        (63.0, 17.0),
        (68.0, 30.0),
        (68.0, 46.0),
    ];
    shapes.extend(
        arch.iter()
            .zip(arch.iter().skip(1))
            .map(|(&from, &to)| line(from, to, color)),
    );
    Drawing { shapes }
}

fn chevron_down(color: Color) -> Drawing {
    Drawing {
        shapes: vec![
            line((26.0, 38.0), (50.0, 62.0), color),
            line((50.0, 62.0), (74.0, 38.0), color),
        ],
    }
}
