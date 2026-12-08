//! General, Dock y Barra superior.

use std::sync::Arc;

use crate::navigation_list::{NavigationRow, navigation_list, navigation_list_height};
use crate::reorder_list::{ReorderDrag, ReorderRow, reorder_list, reorder_list_height};
use dokka_model::{DOCK_ICON_SCALE_RANGE, DOCK_MAGNIFICATION_RANGE, DockPosition};
use dokka_page_header::{
    PageHeader, RoundButtonProps, page_header, page_header_close_bounds, page_header_height,
};
use dokka_scene::Rect;
use dokka_slider::SliderProps;
use dokka_switch::switch_touch;
use dokka_theme::settings as measures;

use crate::builder::Builder;
use crate::{SettingsControl, SettingsPage, SettingsWindowProps};

pub(crate) fn general(builder: &mut Builder<'_>, props: &SettingsWindowProps<'_>) {
    let theme = builder.theme;
    let white = theme.settings.row_text_selected;
    let badge = theme.settings.badge;
    if props.header {
        let first_help = format!("Ajustes generales de tu equipo y de {}:", props.app_name);
        let header = PageHeader {
            color: badge[0],
            glyph: Arc::new(dokka_icons::settings_general_icon(white)),
            title: "General",
            help: [
                &first_help,
                "actualizaciones, almacenamiento, fecha, idioma y más.",
            ],
            close: Some(RoundButtonProps {
                hovered: props.hovered == Some(SettingsControl::CloseHeader),
                ..RoundButtonProps::default()
            }),
        };
        let parts = page_header(theme, builder.x, builder.y, builder.width, &header);
        builder.panels.extend(parts.panels);
        builder.icons.push(parts.icon);
        builder.texts.extend(parts.texts);
        if let Some((panel, icon)) = parts.close {
            let area = page_header_close_bounds(builder.x, builder.y, builder.width);
            builder.panels.push(panel);
            builder.icons.push(icon);
            builder.hits.push((area, SettingsControl::CloseHeader));
        }
        builder.y += page_header_height();
        builder.gap();
    }

    let update = format!("Actualización de {}", props.app_name);
    let entry = |label, color, drawing| NavigationRow {
        label,
        color,
        glyph: Arc::new(drawing),
    };
    let groups = [
        vec![
            (
                SettingsPage::About,
                entry(
                    "Acerca de este equipo",
                    badge[0],
                    dokka_icons::general_about_icon(white),
                ),
            ),
            (
                SettingsPage::Update,
                entry(
                    update.as_str(),
                    badge[1],
                    dokka_icons::general_update_icon(white),
                ),
            ),
            (
                SettingsPage::Storage,
                entry(
                    "Almacenamiento",
                    badge[3],
                    dokka_icons::general_storage_icon(white),
                ),
            ),
        ],
        vec![
            (
                SettingsPage::DateTime,
                entry(
                    "Fecha y hora",
                    badge[4],
                    dokka_icons::general_datetime_icon(white),
                ),
            ),
            (
                SettingsPage::Language,
                entry(
                    "Idioma y región",
                    badge[2],
                    dokka_icons::general_language_icon(white),
                ),
            ),
        ],
    ];
    for group in groups {
        let (pages, rows): (Vec<_>, Vec<_>) = group.into_iter().unzip();
        let hovered = pages
            .iter()
            .position(|page| props.hovered == Some(SettingsControl::Open(*page)));
        let list = navigation_list(theme, builder.x, builder.y, builder.width, &rows, hovered);
        builder.panels.extend(list.panels);
        builder.dividers.extend(list.dividers);
        builder.icons.extend(list.icons);
        builder.texts.extend(list.texts);
        let height = measures::CONTENT_ROW_HEIGHT;
        for (index, page) in pages.into_iter().enumerate() {
            let row = Rect {
                x: builder.x,
                y: builder.y + index as f32 * height,
                width: builder.width,
                height,
            };
            builder.hits.push((row, SettingsControl::Open(page)));
        }
        builder.y += navigation_list_height(rows.len());
        builder.gap();
    }
}

/// Posición de `value` dentro de su intervalo, de 0 a 1.
fn within(value: f32, (low, high): (f32, f32)) -> f32 {
    ((value - low) / (high - low)).clamp(0.0, 1.0)
}

pub(crate) fn dock(builder: &mut Builder<'_>, props: &SettingsWindowProps<'_>) {
    let dock = &props.values.dock;
    let tall = measures::CONTENT_SLIDER_ROW_HEIGHT;
    let short = measures::CONTENT_ROW_HEIGHT;
    let off = !dock.magnification;
    let first = builder.group(
        &[
            "Tamaño de los iconos",
            "Ampliación",
            "Cantidad de ampliación",
        ],
        &[tall, short, tall],
        &[false, false, off],
    );
    builder.slider(
        &first,
        0,
        &SliderProps {
            value: within(dock.icon_scale, DOCK_ICON_SCALE_RANGE),
            neutral: Some(within(1.0, DOCK_ICON_SCALE_RANGE)),
            active: true,
        },
        SettingsControl::IconScale,
    );
    builder.switch(
        &first,
        1,
        dock.magnification,
        SettingsControl::Magnification,
    );
    builder.slider(
        &first,
        2,
        &SliderProps {
            value: within(dock.magnification_strength, DOCK_MAGNIFICATION_RANGE),
            neutral: Some(within(1.0, DOCK_MAGNIFICATION_RANGE)),
            active: !off,
        },
        SettingsControl::Strength,
    );
    builder.gap();
    let second = builder.rows(&[
        "Posición en pantalla",
        "Ocultar con apps a pantalla completa",
    ]);
    let selected = match dock.position {
        DockPosition::Left => 0,
        DockPosition::Bottom => 1,
        DockPosition::Right => 2,
    };
    builder.segmented(
        &second,
        0,
        &["Izquierda", "Abajo", "Derecha"],
        selected,
        SettingsControl::Position,
    );
    builder.switch(&second, 1, dock.auto_hide, SettingsControl::AutoHide);
    builder.gap();
    let third = builder.rows(&[
        "Animar al abrir apps",
        "Mostrar indicadores de apps abiertas",
        "Vistas previas de ventanas",
    ]);
    builder.switch(
        &third,
        0,
        dock.animate_launch,
        SettingsControl::AnimateLaunch,
    );
    builder.switch(&third, 1, dock.show_indicators, SettingsControl::Indicators);
    builder.switch(&third, 2, dock.previews, SettingsControl::Previews);
}

pub(crate) fn menubar(builder: &mut Builder<'_>, props: &SettingsWindowProps<'_>) {
    let rows: Vec<ReorderRow<'_>> = props
        .values
        .menubar
        .iter()
        .map(|(label, on)| ReorderRow { label, on: *on })
        .collect();
    let drag = props
        .values
        .drag
        .map(|(index, pointer_y)| ReorderDrag { index, pointer_y });
    let parts = reorder_list(
        builder.theme,
        builder.x,
        builder.y,
        builder.width,
        &rows,
        drag,
    );
    builder.panels.extend(parts.panels);
    builder.dividers.extend(parts.dividers);
    builder.icons.extend(parts.icons);
    builder.texts.extend(parts.texts);
    let height = measures::CONTENT_ROW_HEIGHT;
    for index in 0..rows.len() {
        let row = Rect {
            x: builder.x,
            y: builder.y + index as f32 * height,
            width: builder.width,
            height,
        };
        // El interruptor va primero: gana sobre su fila.
        builder
            .hits
            .push((switch_touch(row), SettingsControl::MenubarSwitch(index)));
        builder.hits.push((row, SettingsControl::MenubarRow(index)));
    }
    builder.y += reorder_list_height(rows.len());
    builder.gap();
    let battery = builder.rows(&["Batería en la barra"]);
    builder.segmented(
        &battery,
        0,
        &["Solo icono", "Con porcentaje"],
        props.values.battery_style,
        SettingsControl::BatteryStyle,
    );
    builder.note("Arrastra para cambiar el orden. La fila de arriba queda a la izquierda.");
}
