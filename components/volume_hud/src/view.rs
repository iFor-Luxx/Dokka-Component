use dokka_scene::{Color, Overlay, Panel, PieceOwners, Rect, Size};
use dokka_theme::Theme;

use crate::{HudStyle, VOLUME_HUD_STEPS, VolumeHudProps, classic, golden_gate};

/// Distancia a la barra de menús y a los bordes.
const OFFSET: f32 = 8.0;
/// Distancia del cuadrado clásico al borde de abajo.
const CLASSIC_BOTTOM: f32 = 96.0;

/// Tamaño del indicador.
pub fn volume_hud_size(style: HudStyle) -> Size {
    match style {
        HudStyle::GoldenGate => Size {
            width: 292.0,
            height: 68.0,
        },
        HudStyle::Classic => Size {
            width: 200.0,
            height: 200.0,
        },
    }
}

/// Dónde va: centrado bajo `icon` (su icono en la barra de menús) si lo hay; si
/// no, arriba a la derecha. El clásico va siempre abajo en el centro. `screen`
/// es la zona libre bajo la barra.
pub fn volume_hud_bounds(style: HudStyle, screen: Rect, icon: Option<Rect>) -> Rect {
    let size = volume_hud_size(style);
    if style == HudStyle::Classic {
        return Rect {
            x: screen.x + (screen.width - size.width) / 2.0,
            y: (screen.y + screen.height - size.height - CLASSIC_BOTTOM).max(screen.y),
            width: size.width,
            height: size.height,
        };
    }
    let rightmost = screen.x + screen.width - size.width - OFFSET;
    let x = icon.map_or(rightmost, |icon| {
        (icon.x + icon.width / 2.0 - size.width / 2.0)
            .min(rightmost)
            .max(screen.x + OFFSET)
    });
    Rect {
        x,
        y: screen.y + OFFSET,
        width: size.width,
        height: size.height,
    }
}

/// El nivel tras una pulsación: un paso arriba o abajo.
pub fn volume_hud_step(level: f32, up: bool) -> f32 {
    let steps = f32::from(VOLUME_HUD_STEPS);
    let next = (level.clamp(0.0, 1.0) * steps).round() + if up { 1.0 } else { -1.0 };
    next.clamp(0.0, steps) / steps
}

/// El indicador listo para pintar en `bounds`.
pub fn volume_hud(theme: &Theme, bounds: Rect, props: &VolumeHudProps) -> Overlay {
    let (flat_panels, icons, texts) = match props.style {
        HudStyle::GoldenGate => golden_gate::content(theme, bounds, props),
        HudStyle::Classic => {
            let (panels, icons) = classic::content(theme, bounds, props);
            (panels, icons, Vec::new())
        }
    };
    Overlay {
        panel: Panel {
            bounds,
            corner_radius: match props.style {
                HudStyle::GoldenGate => 28.0,
                HudStyle::Classic => 42.0,
            },
            border_width: 1.0,
            // Liquid Glass: la mitad del tinte, para que se vea lo de detrás.
            tint: Color {
                alpha: theme.tray.panel.alpha / 2,
                ..theme.tray.panel
            },
            border: theme.tray.panel_border,
        },
        tiles: Vec::new(),
        panel_shadow: Some(dokka_scene::DROP_SHADOW),
        tile_shadow: None,
        lift_shadow: None,
        glass: Some(dokka_glass::presets::DROP),
        tile_glass: None,
        pill: None,
        highlight: None,
        flat_panels,
        dividers: Vec::new(),
        cursors: Vec::new(),
        dots: Vec::new(),
        pointer: None,
        texts,
        icons,
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
        liquid: Vec::new(),
        fused: Vec::new(),
        content_clip: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 30.0,
        width: 800.0,
        height: 500.0,
    };

    #[test]
    fn a_key_press_moves_one_step_and_stops_at_the_ends() {
        assert_eq!(volume_hud_step(0.5, true), 9.0 / 16.0);
        assert_eq!(volume_hud_step(1.0, true), 1.0);
        assert_eq!(volume_hud_step(0.0, false), 0.0);
    }

    #[test]
    fn it_goes_under_its_icon_or_top_right() {
        let icon = Rect {
            x: 390.0,
            y: 4.0,
            width: 20.0,
            height: 20.0,
        };
        let under = volume_hud_bounds(HudStyle::GoldenGate, SCREEN, Some(icon));
        assert_eq!(under.x + under.width / 2.0, 400.0);
        let corner = volume_hud_bounds(HudStyle::GoldenGate, SCREEN, None);
        assert_eq!(corner.x + corner.width, 800.0 - OFFSET);
    }

    #[test]
    fn muting_empties_the_bar() {
        let theme = dokka_theme::light();
        let bounds = volume_hud_bounds(HudStyle::GoldenGate, SCREEN, None);
        let mut props = VolumeHudProps {
            style: HudStyle::GoldenGate,
            level: 1.0,
            muted: false,
            device: "Altavoces",
        };
        let full = volume_hud(&theme, bounds, &props).flat_panels.len();
        props.muted = true;
        let muted = volume_hud(&theme, bounds, &props).flat_panels.len();
        // Solo desaparece el relleno.
        assert_eq!(full, muted + 1);
    }
}
