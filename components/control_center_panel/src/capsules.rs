//! Cápsulas del Centro de control: Red y Preferencias donde las ponga la
//! rejilla. Estadio totalmente redondo con círculo interior, título y
//! subtítulo. Lo oculto no se dibuja.

use dokka_model::{ControlItem, NetworkKind};
use dokka_scene::Rect;
use dokka_theme::{Theme, control_center as measures};

use super::ControlCenterProps;
use super::fit::fit;
use super::icons::ControlCenterIcons;
use super::layout::{ControlLayout, capsule_circle, capsule_text_x};
use super::paint::{Pieces, flat, picture, subtitle_sized, tile, title_sized};

/// Hueco hasta el borde redondo de la derecha.
const TEXT_MARGIN: f32 = 13.0;
/// Media distancia entre las dos líneas.
const LINE_HALF: f32 = 8.0;
const SMALLEST_TITLE: f32 = 11.0;
const SMALLEST_SUBTITLE: f32 = 10.0;

/// Suma las cápsulas visibles: cristal, círculo interior, textos e iconos.
pub(crate) fn add_capsules(
    pieces: &mut Pieces,
    theme: &Theme,
    layout: &ControlLayout,
    props: &ControlCenterProps,
    icons: &ControlCenterIcons,
) {
    if let Some(network) = layout.rect(ControlItem::Network) {
        add_network(pieces, theme, network, props, icons);
    }
    if let Some(prefs) = layout.rect(ControlItem::Settings) {
        add_prefs(pieces, theme, prefs, icons);
    }
}

fn add_network(
    pieces: &mut Pieces,
    theme: &Theme,
    network: Rect,
    props: &ControlCenterProps,
    icons: &ControlCenterIcons,
) {
    let connected = network_connected(props);
    pieces.push_tile(tile(theme, network, network.height / 2.0));
    pieces.push_flat(flat(
        capsule_circle(network),
        measures::CAPSULE_CIRCLE_SIDE / 2.0,
        circle_tint(theme, connected),
    ));
    add_lines(
        pieces,
        theme,
        network,
        &network_name(props),
        &network_status(props),
    );
    pieces.push_icon(picture(
        theme,
        icons.network_glyph(&props.network, connected),
        capsule_circle(network),
        measures::CIRCLE_ICON_SIDE,
    ));
}

fn add_prefs(pieces: &mut Pieces, theme: &Theme, prefs: Rect, icons: &ControlCenterIcons) {
    pieces.push_tile(tile(theme, prefs, prefs.height / 2.0));
    pieces.push_flat(flat(
        capsule_circle(prefs),
        measures::CAPSULE_CIRCLE_SIDE / 2.0,
        theme.tray.circle,
    ));
    add_lines(pieces, theme, prefs, "Preferencias", "Sistema");
    pieces.push_icon(picture(
        theme,
        &icons.preferences,
        capsule_circle(prefs),
        measures::CIRCLE_ICON_SIDE,
    ));
}

/// Título y subtítulo, juntos y centrados en la cápsula, con su margen a la derecha.
fn add_lines(pieces: &mut Pieces, theme: &Theme, capsule: Rect, title: &str, status: &str) {
    let x = capsule_text_x(capsule);
    let space = capsule.x + capsule.width - x - TEXT_MARGIN;
    let middle = capsule.y + capsule.height / 2.0;
    let (title, size) = fit(
        title,
        space,
        measures::CAPSULE_TITLE_SIZE,
        SMALLEST_TITLE,
        true,
    );
    pieces.push_text(title_sized(theme, x, middle - LINE_HALF, title, size));
    let (status, size) = fit(
        status,
        space,
        measures::CAPSULE_SUBTITLE_SIZE,
        SMALLEST_SUBTITLE,
        false,
    );
    pieces.push_text(subtitle_sized(theme, x, middle + LINE_HALF, status, size));
}

/// Tinte del círculo de la cápsula: blanco si hay red, cristal apagado si no.
fn circle_tint(theme: &Theme, connected: bool) -> dokka_scene::Color {
    if connected {
        theme.tray.fill
    } else {
        theme.tray.circle
    }
}

fn network_connected(props: &ControlCenterProps) -> bool {
    props.network.has_internet && !matches!(props.network.kind, NetworkKind::Offline)
}

fn network_name(props: &ControlCenterProps) -> String {
    if props.network.name.is_empty() {
        String::from("Sin conexión")
    } else {
        props.network.name.clone()
    }
}

fn network_status(props: &ControlCenterProps) -> String {
    match (props.network.kind, props.network.has_internet) {
        (NetworkKind::Offline, _) => String::from("Desconectada"),
        (_, false) => String::from("Sin internet"),
        (NetworkKind::Ethernet, true) => String::from("Ethernet"),
        (NetworkKind::Wifi, true) => String::from("Wi-Fi"),
        (NetworkKind::Other, true) => String::from("Conectada"),
    }
}
