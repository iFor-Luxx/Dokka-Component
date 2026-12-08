//! Qué filas tiene el menú y en qué orden.

use crate::{NetworkHit, NetworkPanelData};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Row {
    /// "Wi-Fi" o "Ethernet", con el interruptor en el primero.
    Header,
    Line,
    Title(&'static str),
    Hotspot,
    Known(usize),
    OtherToggle,
    Other(usize),
    Cable,
    Vpn,
    /// No hay ninguna red a la que entrar.
    Empty,
    Settings,
}

impl Row {
    /// La fila es la conexión actual y no llega a internet: lleva un aviso.
    pub(crate) fn is_stranded(self, data: &NetworkPanelData) -> bool {
        let name = match self {
            Self::Hotspot => data.hotspot.map(|hotspot| hotspot.name),
            Self::Known(index) => data.known.get(index).map(|network| network.name),
            Self::Other(index) => data.others.get(index).map(|network| network.name),
            Self::Cable => return !data.has_internet,
            _ => None,
        };
        !data.has_internet && name == Some(data.name)
    }

    pub(crate) fn height(self, data: &NetworkPanelData) -> f32 {
        if self == Self::Empty || self.is_stranded(data) {
            return 44.0;
        }
        match self {
            Self::Header => 30.0,
            Self::Line => 12.0,
            Self::Title(_) => 22.0,
            Self::OtherToggle | Self::Settings => 28.0,
            _ => 32.0,
        }
    }

    /// Qué se pulsa en esta fila, si se puede.
    pub(crate) fn hit(self) -> Option<NetworkHit> {
        match self {
            Self::Hotspot => Some(NetworkHit::Hotspot),
            Self::Known(index) => Some(NetworkHit::Known(index)),
            Self::OtherToggle => Some(NetworkHit::OtherNetworks),
            Self::Other(index) => Some(NetworkHit::Other(index)),
            Self::Settings => Some(NetworkHit::Settings),
            _ => None,
        }
    }
}

pub(crate) fn rows(data: &NetworkPanelData) -> Vec<Row> {
    let mut rows = vec![Row::Header];
    if data.is_wired() {
        rows.extend([Row::Line, Row::Cable]);
    } else if data.wifi_on && data.is_empty() {
        rows.extend([Row::Line, Row::Empty]);
    } else if data.wifi_on {
        if data.hotspot.is_some() {
            rows.extend([
                Row::Line,
                Row::Title("Punto de acceso personal"),
                Row::Hotspot,
            ]);
        }
        if !data.known.is_empty() {
            rows.extend([Row::Line, Row::Title("Redes conocidas")]);
            rows.extend((0..data.known.len()).map(Row::Known));
        }
        rows.extend([Row::Line, Row::OtherToggle]);
        if data.expanded {
            rows.extend((0..data.others.len()).map(Row::Other));
        }
    }
    if data.vpn_name().is_some() {
        rows.extend([Row::Line, Row::Title("VPN"), Row::Vpn]);
    }
    rows.extend([Row::Line, Row::Settings]);
    rows
}
