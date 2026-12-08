//! Datos del panel de red, sin saber de dónde vienen.

/// Tipo de conexión (como `NetworkKind` del modelo).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum NetworkType {
    /// Sin conexión: se muestra el menú de Wi-Fi sin red marcada.
    Offline,
    /// Por cable.
    Ethernet,
    /// Inalámbrica.
    #[default]
    Wifi,
    /// Cualquier otra.
    Other,
}

/// Una red inalámbrica de la lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Network<'a> {
    /// Nombre.
    pub name: &'a str,
    /// Pide contraseña: lleva candado.
    pub secure: bool,
}

/// El punto de acceso de un teléfono.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hotspot<'a> {
    /// Nombre del teléfono.
    pub name: &'a str,
    /// Barras de cobertura, de 0 a 4.
    pub signal: u8,
    /// Tecnología móvil, como "5G".
    pub technology: &'a str,
    /// Batería del teléfono, de 0 a 1.
    pub battery: f32,
}

/// Fila elegible del panel de red.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetworkHit {
    /// El interruptor del Wi-Fi.
    Switch,
    /// El punto de acceso.
    Hotspot,
    /// Una red conocida, por su posición.
    Known(usize),
    /// Abrir o cerrar "Otras redes".
    OtherNetworks,
    /// Una de las otras redes, por su posición.
    Other(usize),
    /// Los ajustes de red.
    Settings,
}

/// Lo que pinta el panel.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct NetworkPanelData<'a> {
    /// Tipo de conexión actual.
    pub kind: NetworkType,
    /// Nombre de la red conectada; vacío si no hay ninguna.
    pub name: &'a str,
    /// La red conectada llega a internet.
    pub has_internet: bool,
    /// Wi-Fi encendido. Apagado, el menú se queda en el interruptor y los ajustes.
    pub wifi_on: bool,
    /// Punto de acceso a mano, si lo hay.
    pub hotspot: Option<Hotspot<'a>>,
    /// Redes conocidas.
    pub known: &'a [Network<'a>],
    /// El resto de redes.
    pub others: &'a [Network<'a>],
    /// "Otras redes" está desplegado.
    pub expanded: bool,
    /// Nombre de la VPN conectada; `None` o vacío es sin VPN.
    pub vpn: Option<&'a str>,
    /// Fila bajo el cursor.
    pub highlighted: Option<NetworkHit>,
}

impl<'a> NetworkPanelData<'a> {
    /// Nombre de la VPN, si hay una que mostrar.
    pub fn vpn_name(&self) -> Option<&'a str> {
        self.vpn.filter(|name| !name.trim().is_empty())
    }

    /// `true` si no hay ninguna red ni punto de acceso a mano.
    pub fn is_empty(&self) -> bool {
        self.hotspot.is_none() && self.known.is_empty() && self.others.is_empty()
    }

    /// `true` si toca el menú de cable en lugar del de Wi-Fi.
    pub fn is_wired(&self) -> bool {
        matches!(self.kind, NetworkType::Ethernet | NetworkType::Other)
    }
}
