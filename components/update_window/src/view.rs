use std::sync::Arc;

use crate::app_mark::app_mark;
use crate::footer::{FooterProps, window_footer};
use crate::notes::release_notes;
use dokka_progress_bar::progress_bar;
use dokka_scene::{Icon, IconImage, Panel, Rect, Scene, Shadow, Size, Text, TextAlign};
use dokka_tag::{NOTICE_HEIGHT, NoticeKind, notice, notice_width};
use dokka_theme::{Theme, updates as measures};

use crate::texts::{TEST_WARNING, footer};
use crate::{UpdateState, UpdateWindowProps};

/// Avance fijo de la barra mientras instala: no hay dato real.
const INSTALLING_FRACTION: f32 = 0.8;

/// Medida de la ventana.
pub fn update_window_size() -> Size {
    Size {
        width: measures::WIDTH,
        height: measures::HEIGHT,
    }
}

/// Botones del pie del estado actual, para saber qué se pulsa con
/// `window_footer_hit`.
pub fn update_window_footer<'a>(props: &UpdateWindowProps<'a>) -> FooterProps<'a> {
    footer(props)
}

fn base(theme: &Theme, bounds: Rect) -> Scene {
    Scene {
        panel: Panel {
            bounds,
            corner_radius: measures::CORNER_RADIUS,
            border_width: measures::BORDER_WIDTH,
            tint: theme.updates.window,
            border: theme.updates.window_border,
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

/// Los tres semáforos; solo el rojo responde.
fn traffic(theme: &Theme, window: Rect, hovered: bool) -> impl Iterator<Item = Icon> {
    let red = if hovered {
        dokka_icons::traffic_close_dot(theme.updates.traffic_close, theme.updates.traffic_symbol)
    } else {
        dokka_icons::traffic_dot(theme.updates.traffic_close)
    };
    let idle = dokka_icons::traffic_dot(theme.updates.traffic_idle);
    let (x, y) = (window.x, window.y);
    let placeholder = theme.updates.traffic_idle;
    [red, idle.clone(), idle]
        .into_iter()
        .enumerate()
        .map(move |(index, drawing)| Icon {
            x: x + measures::TRAFFIC_LEFT + index as f32 * measures::TRAFFIC_PITCH,
            y: y + measures::TRAFFIC_TOP,
            side: measures::TRAFFIC_DIAMETER,
            image: Some(IconImage::Drawing(Arc::new(drawing))),
            placeholder,
            placeholder_radius: 0.0,
        })
}

fn text(x: f32, center_y: f32, content: String, size: f32, is_bold: bool, theme: &Theme) -> Text {
    Text {
        x,
        center_y,
        content,
        size,
        is_bold,
        color: if is_bold {
            theme.updates.text
        } else {
            theme.updates.secondary
        },
        align: TextAlign::Center,
    }
}

/// Cabecera con icono, título y subtítulo, y la tarjeta de novedades.
fn available(theme: &Theme, window: Rect, props: &UpdateWindowProps<'_>, scene: &mut Scene) {
    let UpdateState::Available {
        version,
        size,
        notes,
        is_test,
    } = props.state
    else {
        return;
    };
    let top = window.y + measures::HEADER_TOP;
    let left = window.x + measures::HEADER_LEFT;
    scene
        .icons
        .push(app_mark(theme, left, top, measures::ICON_SIDE));
    let x = left + measures::ICON_SIDE + measures::HEADER_GAP;
    let title_center = top + measures::TITLE_CENTER_OFFSET;
    let title = if is_test {
        format!("{} {version} de prueba", props.app_name)
    } else {
        format!("{} {version} está disponible", props.app_name)
    };
    let subtitle_center = title_center
        + measures::TITLE_SIZE / 2.0
        + measures::TITLE_GAP
        + measures::SUBTITLE_SIZE / 2.0;
    for (center_y, content, text_size, is_bold) in [
        (title_center, title, measures::TITLE_SIZE, true),
        (
            subtitle_center,
            format!("Tienes la {} · {size}", props.current),
            measures::SUBTITLE_SIZE,
            false,
        ),
    ] {
        scene.texts.push(Text {
            align: TextAlign::Left,
            ..text(x, center_y, content, text_size, is_bold, theme)
        });
    }
    if is_test {
        let bounds = Rect {
            x,
            y: subtitle_center + measures::SUBTITLE_SIZE / 2.0 + measures::TEST_GAP,
            width: notice_width(TEST_TAG_TEXT),
            height: NOTICE_HEIGHT,
        };
        let tag = notice(bounds, "Versión de prueba", NoticeKind::Test, false);
        scene.flat_panels.extend([tag.panel, tag.dot]);
        scene.texts.push(tag.text);
    }
    let card = Rect {
        x: window.x + measures::CARD_LEFT,
        y: window.y + measures::CARD_TOP,
        width: measures::card_width(),
        height: measures::card_height(),
    };
    let footnote = is_test.then_some(TEST_WARNING);
    let (panel, lines) = release_notes(theme, card, notes, footnote, props.scroll);
    scene.flat_panels.push(panel);
    scene.texts.extend(lines);
}

/// Lo que mide "Versión de prueba" en negrita a 12.
const TEST_TAG_TEXT: f32 = 104.0;

/// Icono arriba, título y líneas de detalle centrados; devuelve el borde inferior.
fn centered(
    theme: &Theme,
    window: Rect,
    title: String,
    details: &[String],
    scene: &mut Scene,
) -> f32 {
    let x = window.x + window.width / 2.0;
    let top = window.y + measures::BADGE_TOP + measures::BADGE_SIDE.max(measures::STATUS_SIDE);
    let title_center = top + measures::CENTER_TITLE_GAP + measures::CENTER_TITLE_SIZE / 2.0;
    scene.texts.push(text(
        x,
        title_center,
        title,
        measures::CENTER_TITLE_SIZE,
        true,
        theme,
    ));
    let mut bottom = top + measures::CENTER_TITLE_GAP + measures::CENTER_TITLE_SIZE;
    for detail in details {
        scene.texts.push(text(
            x,
            bottom + measures::CENTER_DETAIL_SIZE / 2.0,
            detail.clone(),
            measures::CENTER_DETAIL_SIZE,
            false,
            theme,
        ));
        bottom += measures::CENTER_DETAIL_SIZE;
    }
    bottom
}

fn status_icon(theme: &Theme, window: Rect, ok: bool) -> Icon {
    let (drawing, placeholder) = if ok {
        (
            dokka_icons::status_ok(theme.updates.ok, theme.updates.app_ink),
            theme.updates.ok,
        )
    } else {
        (
            dokka_icons::status_error(theme.updates.danger, theme.updates.app_ink),
            theme.updates.danger,
        )
    };
    Icon {
        x: window.x + (window.width - measures::STATUS_SIDE) / 2.0,
        y: window.y + measures::BADGE_TOP,
        side: measures::STATUS_SIDE,
        image: Some(IconImage::Drawing(Arc::new(drawing))),
        placeholder,
        placeholder_radius: 0.0,
    }
}

fn working(theme: &Theme, window: Rect, scene: &mut Scene) {
    scene.icons.push(app_mark(
        theme,
        window.x + (window.width - measures::BADGE_SIDE) / 2.0,
        window.y + measures::BADGE_TOP,
        measures::BADGE_SIDE,
    ));
}

fn bar(theme: &Theme, window: Rect, top: f32, fraction: f32, scene: &mut Scene) {
    let bounds = Rect {
        x: window.x + (window.width - measures::BAR_WIDTH) / 2.0,
        y: top + measures::BAR_GAP,
        width: measures::BAR_WIDTH,
        height: measures::BAR_HEIGHT,
    };
    scene
        .flat_panels
        .extend(progress_bar(theme, bounds, fraction));
}

/// La ventana con su esquina en (`x`, `y`).
pub fn update_window(theme: &Theme, x: f32, y: f32, props: &UpdateWindowProps<'_>) -> Scene {
    let size = update_window_size();
    let window = Rect {
        x,
        y,
        width: size.width,
        height: size.height,
    };
    let mut scene = base(theme, window);
    scene
        .icons
        .extend(traffic(theme, window, props.close_hovered));
    let app = props.app_name;
    let current = props.current;
    match props.state {
        UpdateState::Available { .. } => available(theme, window, props, &mut scene),
        UpdateState::Checking => scene.texts.push(text(
            window.x + window.width / 2.0,
            window.y + window.height / 2.0,
            "Buscando actualizaciones…".to_owned(),
            measures::CENTER_TITLE_SIZE,
            true,
            theme,
        )),
        UpdateState::Downloading {
            version,
            detail,
            fraction,
        } => {
            working(theme, window, &mut scene);
            let title = format!("Descargando {app} {version}");
            let bottom = centered(theme, window, title, &[detail.to_owned()], &mut scene);
            bar(theme, window, bottom, fraction, &mut scene);
        }
        UpdateState::Installing => {
            working(theme, window, &mut scene);
            let details = [
                "Descarga comprobada. Si se pide permiso, acéptalo.".to_owned(),
                format!("{app} se cerrará y volverá a abrirse solo."),
            ];
            let bottom = centered(theme, window, "Instalando".to_owned(), &details, &mut scene);
            bar(theme, window, bottom, INSTALLING_FRACTION, &mut scene);
        }
        UpdateState::UpToDate => {
            scene.icons.push(status_icon(theme, window, true));
            let details = [format!("Tienes la versión {current}, la más reciente.")];
            centered(
                theme,
                window,
                format!("{app} está al día"),
                &details,
                &mut scene,
            );
        }
        UpdateState::Failed { reason } => {
            scene.icons.push(status_icon(theme, window, false));
            let details = [
                reason.to_owned(),
                format!("No se cambió nada: sigues en la {current}."),
            ];
            centered(
                theme,
                window,
                "No se pudo actualizar".to_owned(),
                &details,
                &mut scene,
            );
        }
    }
    let (panels, texts) = window_footer(theme, window, &footer(props));
    scene.flat_panels.extend(panels);
    scene.texts.extend(texts);
    scene
}
