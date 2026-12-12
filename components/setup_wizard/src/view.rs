use crate::logo_slot::logo_slot;
use crate::title_block::title_block;
use dokka_button::{ButtonProps, ButtonSize, ButtonStyle, button, button_hit};
use dokka_button::{RoundButtonProps, RoundGlyph, round_button, round_button_hit};
use dokka_checkbox::checkbox;
use dokka_progress_bar::progress_bar;
use dokka_scene::{Panel, Rect, Scene, Shadow, Size, Text, TextAlign};
use dokka_theme::{Theme, installer as measures};

use crate::link::link;
use crate::options::{option_card, option_card_hit, switch_bounds};
use crate::status_badge::{StatusKind, status_badge, status_badge_side};
use crate::{SetupControl, SetupScreen, SetupWizardProps};

const TITLE_TOP: f32 = 200.0;
/// Medio ancho de la fila de la casilla.
const CHECK_HALF: f32 = 91.0;

/// Medida de la ventana.
pub fn setup_wizard_size() -> Size {
    Size {
        width: measures::WIDTH,
        height: measures::HEIGHT,
    }
}

fn rect(window: Rect, (x, y, width, height): (f32, f32, f32, f32)) -> Rect {
    Rect {
        x: window.x + x,
        y: window.y + y,
        width,
        height,
    }
}

fn has_round(screen: SetupScreen<'_>) -> bool {
    matches!(
        screen,
        SetupScreen::Welcome | SetupScreen::Options { .. } | SetupScreen::Error { .. }
    )
}

fn primary_label(screen: SetupScreen<'_>, app: &str) -> Option<String> {
    match screen {
        SetupScreen::Welcome => Some("Instalar".to_owned()),
        SetupScreen::Options { .. } => Some("Listo".to_owned()),
        SetupScreen::Installing { .. } => None,
        SetupScreen::Done => Some(format!("Abrir {app}")),
        SetupScreen::Error { .. } => Some("Reintentar".to_owned()),
        SetupScreen::ConfirmUninstall { .. } => Some("Desinstalar".to_owned()),
    }
}

fn link_label(screen: SetupScreen<'_>) -> Option<&'static str> {
    match screen {
        SetupScreen::Welcome => Some("Opciones"),
        SetupScreen::Error { .. } => Some("Salir"),
        SetupScreen::ConfirmUninstall { .. } => Some("Cancelar"),
        SetupScreen::Options { .. } | SetupScreen::Installing { .. } | SetupScreen::Done => None,
    }
}

fn link_center(window: Rect) -> (f32, f32) {
    let (_, top, _, height) = measures::button_rect();
    (
        window.x + measures::center_x(),
        window.y + top + height + measures::LINK_GAP + measures::LINK_TEXT_SIZE / 2.0,
    )
}

fn inside(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Zona del interruptor de la opción `index`, con la ventana en (`left`, `top`).
pub fn setup_wizard_switch(left: f32, top: f32, index: usize) -> Rect {
    let (card_x, card_y, _, _) = measures::card_rect();
    switch_bounds(left + card_x, top + card_y, index)
}

/// Control que hay en el punto, con la ventana en (`left`, `top`).
pub fn setup_wizard_hit(
    left: f32,
    top: f32,
    props: &SetupWizardProps<'_>,
    x: f32,
    y: f32,
) -> Option<SetupControl> {
    let window = Rect {
        x: left,
        y: top,
        width: measures::WIDTH,
        height: measures::HEIGHT,
    };
    let screen = props.screen;
    if has_round(screen) && round_button_hit(rect(window, measures::round_rect()), x, y) {
        return Some(SetupControl::Round);
    }
    if primary_label(screen, "").is_some()
        && button_hit(rect(window, measures::button_rect()), x, y)
    {
        return Some(SetupControl::Primary);
    }
    let (center_x, center_y) = link_center(window);
    let half_height = measures::LINK_TEXT_SIZE / 2.0 + measures::LINK_HIT_PAD;
    if link_label(screen).is_some()
        && (x - center_x).abs() <= 120.0
        && (y - center_y).abs() <= half_height
    {
        return Some(SetupControl::Link);
    }
    match screen {
        SetupScreen::Options { rows } => {
            let (card_x, card_y, _, _) = measures::card_rect();
            option_card_hit(window.x + card_x, window.y + card_y, rows.len(), x, y)
                .map(SetupControl::Option)
        }
        SetupScreen::ConfirmUninstall { .. } => {
            let area = rect(
                window,
                (
                    measures::center_x() - 170.0,
                    measures::CHECK_TOP - 4.0,
                    340.0,
                    measures::CHECK_TEXT_SIZE + 16.0,
                ),
            );
            inside(area, x, y).then_some(SetupControl::Check)
        }
        _ => None,
    }
}

fn base(theme: &Theme, window: Rect) -> Scene {
    Scene {
        panel: Panel {
            bounds: window,
            corner_radius: measures::CORNER_RADIUS,
            border_width: measures::BORDER_WIDTH,
            tint: theme.tray.clear,
            border: theme.installer.card_border,
        },
        panel_shadow: Some(Shadow {
            color: theme.tray.shadow,
            blur: measures::SHADOW_BLUR,
            offset: (0.0, measures::SHADOW_OFFSET_Y),
        }),
        panels: Vec::new(),
        glass: Vec::new(),
        flat_panels: Vec::new(),
        highlight: None,
        dividers: Vec::new(),
        cursors: Vec::new(),
        icons: Vec::new(),
        dots: Vec::new(),
        texts: Vec::new(),
        thumbnails: Vec::new(),
        labels: Vec::new(),
        opacity: 1.0,
        scale: 1.0,
        blur: 0.0,
        header_veil: None,
        overlay: None,
        submenu: None,
        lifted: Vec::new(),
        clipped: None,
        menu_drop: None,
    }
}

fn logo(theme: &Theme, window: Rect, top: f32, side: f32, scene: &mut Scene) {
    let bounds = rect(window, (measures::center_x() - side / 2.0, top, side, side));
    let (panel, text) = logo_slot(theme, bounds, "Tu logo");
    scene.flat_panels.push(panel);
    scene.texts.push(text);
}

fn title(theme: &Theme, window: Rect, top: f32, title: &str, subtitle: &str, scene: &mut Scene) {
    scene.texts.extend(title_block(
        theme,
        window.x + measures::center_x(),
        window.y + top,
        title,
        subtitle,
    ));
}

/// Título más pequeño de las pantallas de opciones y de error.
fn heading(
    theme: &Theme,
    window: Rect,
    top: f32,
    size: f32,
    content: [&str; 2],
    scene: &mut Scene,
) {
    let x = window.x + measures::center_x();
    let [first, second] = content;
    let line = |content: &str, center_y, size, is_bold, color| Text {
        x,
        center_y,
        content: content.to_owned(),
        size,
        is_bold,
        color,
        align: TextAlign::Center,
    };
    let top = window.y + top;
    scene.texts.push(line(
        first,
        top + measures::TITLE_SIZE / 2.0,
        size,
        true,
        theme.installer.text,
    ));
    scene.texts.push(line(
        second,
        top + size + measures::TITLE_GAP + measures::SUBTITLE_SIZE / 2.0,
        if size > 32.0 {
            15.0
        } else {
            measures::SUBTITLE_SIZE
        },
        false,
        theme.installer.secondary,
    ));
}

fn badge(theme: &Theme, window: Rect, kind: StatusKind, scene: &mut Scene) {
    let side = status_badge_side();
    scene.icons.push(status_badge(
        theme,
        window.x + measures::center_x() - side / 2.0,
        window.y + measures::BADGE_TOP,
        side,
        kind,
    ));
}

fn controls(theme: &Theme, window: Rect, props: &SetupWizardProps<'_>, scene: &mut Scene) {
    let screen = props.screen;
    let state = |control| {
        (
            props.hovered == Some(control),
            props.pressed == Some(control),
        )
    };
    if has_round(screen) {
        let (hovered, pressed) = state(SetupControl::Round);
        let glyph = if matches!(screen, SetupScreen::Options { .. }) {
            RoundGlyph::Back
        } else {
            RoundGlyph::Close
        };
        let (panel, icon) = round_button(
            theme,
            rect(window, measures::round_rect()),
            &RoundButtonProps {
                glyph,
                hovered,
                pressed,
            },
        );
        scene.flat_panels.push(panel);
        scene.icons.push(icon);
    }
    if let Some(label) = primary_label(screen, props.app_name) {
        let (hovered, pressed) = state(SetupControl::Primary);
        let danger = matches!(screen, SetupScreen::ConfirmUninstall { .. });
        let (panel, text) = button(
            theme,
            rect(window, measures::button_rect()),
            &ButtonProps {
                label: &label,
                style: if danger {
                    ButtonStyle::Danger
                } else {
                    ButtonStyle::Accent
                },
                size: ButtonSize::Alert,
                hovered,
                pressed,
            },
        );
        scene.flat_panels.push(panel);
        scene.texts.push(text);
    }
    if let Some(label) = link_label(screen) {
        let (x, y) = link_center(window);
        scene.texts.push(link(theme, x, y, label));
    }
}

/// La ventana con su esquina en (`x`, `y`).
pub fn setup_wizard(theme: &Theme, x: f32, y: f32, props: &SetupWizardProps<'_>) -> Scene {
    let size = setup_wizard_size();
    let window = Rect {
        x,
        y,
        width: size.width,
        height: size.height,
    };
    let mut scene = base(theme, window);
    let app = props.app_name;
    match props.screen {
        SetupScreen::Welcome => {
            logo(
                theme,
                window,
                measures::LOGO_TOP,
                measures::LOGO_SIDE,
                &mut scene,
            );
            title(theme, window, TITLE_TOP, app, props.tagline, &mut scene);
        }
        SetupScreen::Options { rows } => {
            heading(
                theme,
                window,
                96.0,
                32.0,
                ["Opciones", "Podrás cambiarlas cuando quieras."],
                &mut scene,
            );
            let (card_x, card_y, _, _) = measures::card_rect();
            let (panels, texts, dividers) =
                option_card(theme, window.x + card_x, window.y + card_y, rows);
            scene.flat_panels.extend(panels);
            scene.texts.extend(texts);
            scene.dividers.extend(dividers);
        }
        SetupScreen::Installing { fraction, step } => {
            logo(
                theme,
                window,
                measures::LOGO_TOP,
                measures::LOGO_SIDE,
                &mut scene,
            );
            let heading_text = format!("Instalando {app}");
            title(
                theme,
                window,
                TITLE_TOP,
                &heading_text,
                "Solo tardará un momento.",
                &mut scene,
            );
            let bounds = rect(window, measures::bar_rect());
            let mut bar = progress_bar(theme, bounds, fraction);
            let colors = [theme.installer.card, theme.installer.accent];
            for (panel, color) in bar.iter_mut().zip(colors) {
                (panel.tint, panel.border) = (color, color);
            }
            scene.flat_panels.extend(bar);
            scene.texts.push(Text {
                x: window.x + measures::center_x(),
                center_y: bounds.y
                    + bounds.height
                    + measures::STEP_GAP
                    + measures::STEP_TEXT_SIZE / 2.0,
                content: step.to_owned(),
                size: measures::STEP_TEXT_SIZE,
                is_bold: false,
                color: theme.installer.secondary,
                align: TextAlign::Center,
            });
        }
        SetupScreen::Done => {
            badge(theme, window, StatusKind::Success, &mut scene);
            let subtitle = format!("{app} ya está en tu equipo.");
            title(
                theme,
                window,
                TITLE_TOP,
                "Todo listo",
                &subtitle,
                &mut scene,
            );
        }
        SetupScreen::Error { detail } => {
            badge(theme, window, StatusKind::Warning, &mut scene);
            heading(
                theme,
                window,
                TITLE_TOP,
                36.0,
                ["No se pudo instalar", detail],
                &mut scene,
            );
        }
        SetupScreen::ConfirmUninstall { remove_settings } => {
            logo(
                theme,
                window,
                70.0,
                measures::UNINSTALL_LOGO_SIDE,
                &mut scene,
            );
            let question = format!("¿Desinstalar {app}?");
            title(
                theme,
                window,
                178.0,
                &question,
                "Todo volverá a verse como antes.",
                &mut scene,
            );
            let (panel, mark, text) = checkbox(
                theme,
                window.x + measures::center_x() - CHECK_HALF,
                window.y + measures::CHECK_TOP + measures::CHECK_TEXT_SIZE / 2.0,
                "Borrar también mis ajustes",
                remove_settings.into(),
            );
            scene.flat_panels.push(panel);
            scene.icons.extend(mark);
            scene.texts.push(text);
        }
    }
    controls(theme, window, props, &mut scene);
    scene
}
