use dokka_button::{ButtonProps, ButtonStyle, button};
use dokka_scene::{Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Size};
use dokka_theme::{Theme, update_card as measures};

use super::layout::{badge_rect, install_rect, later_rect};
use super::texts::{panel_texts, primary_label};
use super::{UpdateCardHit, UpdateCardIcons, UpdateCardProps};

/// Tamaño fijo de la tarjeta, como en la maqueta.
pub fn update_card_panel(
    theme: &Theme,
    icons: &UpdateCardIcons,
    bounds: Rect,
    props: &UpdateCardProps<'_>,
    hovered: Option<UpdateCardHit>,
) -> Overlay {
    let badge = badge_rect(bounds);
    let later = later_rect(bounds);
    let install = install_rect(bounds);
    let (later_pill, later_text) = button(
        theme,
        later,
        &ButtonProps {
            label: measures::LATER_LABEL,
            style: ButtonStyle::Muted,
            hovered: hovered == Some(UpdateCardHit::Later),
            ..ButtonProps::default()
        },
    );
    let (install_pill, install_text) = button(
        theme,
        install,
        &ButtonProps {
            label: primary_label(props),
            style: ButtonStyle::Accent,
            hovered: hovered == Some(UpdateCardHit::Install),
            ..ButtonProps::default()
        },
    );
    let mut texts = panel_texts(theme, bounds, props);
    texts.extend([later_text, install_text]);
    Overlay {
        panel: glass(theme, bounds),
        tiles: Vec::new(),
        panel_shadow: Some(dokka_scene::DROP_SHADOW),
        tile_shadow: None,
        lift_shadow: None,
        glass: Some(dokka_glass::presets::DROP),
        tile_glass: None,
        pill: None,
        highlight: None,
        flat_panels: vec![badge_panel(theme, badge), later_pill, install_pill],
        dividers: Vec::new(),
        cursors: Vec::new(),
        dots: Vec::new(),
        pointer: None,
        texts,
        icons: vec![Icon {
            x: badge.x + (badge.width - measures::BADGE_ICON_SIDE) / 2.0,
            y: badge.y + (badge.height - measures::BADGE_ICON_SIDE) / 2.0,
            side: measures::BADGE_ICON_SIDE,
            image: Some(IconImage::Drawing(std::sync::Arc::clone(icons.badge()))),
            placeholder: theme.tray.circle_active,
            placeholder_radius: 0.0,
        }],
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

/// Tamaño fijo de la tarjeta, como en la maqueta.
pub fn update_card_size() -> Size {
    Size {
        width: measures::PANEL_WIDTH,
        height: measures::PANEL_HEIGHT,
    }
}

/// Cristal único con borde fino y filo claro, como los demás paneles.
fn glass(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: capped(bounds, measures::PANEL_RADIUS),
        border_width: measures::PANEL_BORDER_WIDTH,
        tint: theme.tray.panel,
        border: theme.tray.panel_border,
    }
}

/// Fondo azul de la insignia con sus esquinas.
fn badge_panel(theme: &Theme, badge: Rect) -> Panel {
    Panel {
        bounds: badge,
        corner_radius: capped(badge, measures::BADGE_RADIUS),
        border_width: 0.0,
        tint: theme.tray.circle_active,
        border: theme.tray.circle_active,
    }
}

fn capped(tile: Rect, maximum: f32) -> f32 {
    if tile.width <= 0.0 || tile.height <= 0.0 {
        return 0.0;
    }
    maximum
        .min(tile.width / 2.0)
        .min(tile.height / 2.0)
        .max(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dokka_model::Version;

    #[test]
    fn primary_and_secondary_look_different() {
        let theme = dokka_theme::light();
        let size = update_card_size();
        let bounds = Rect {
            x: 0.0,
            y: 0.0,
            width: size.width,
            height: size.height,
        };
        let props = UpdateCardProps {
            app_name: "Mi app",
            version: Version {
                major: 1,
                minor: 0,
                patch: 0,
            },
            is_test: false,
        };
        let card = update_card_panel(&theme, &UpdateCardIcons::new(&theme), bounds, &props, None);
        assert_eq!(card.flat_panels[1].tint, theme.updates.muted);
        assert_eq!(card.flat_panels[2].tint, theme.updates.accent);
    }
}
