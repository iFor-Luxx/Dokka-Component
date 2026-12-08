//! Acerca de, Actualización, Almacenamiento, Fecha y hora e Idioma.

use std::sync::Arc;

use crate::inline_editor::{inline_editor, inline_editor_height};
use dokka_button::{ButtonProps, ButtonStyle, button, button_height};
use dokka_computer_art::{computer_art, computer_art_side};
use dokka_date_stepper::{DateStepperProps, date_stepper, date_stepper_arrows, date_stepper_field};
use dokka_dropdown_list::{
    DropdownProps, dropdown_list, dropdown_list_height, dropdown_list_visible,
};
use dokka_scene::{Color, Panel, Rect, Text, TextAlign};
use dokka_storage_bar::{StorageSegment, storage_bar, storage_bar_height, storage_color};
use dokka_theme::settings as measures;
use dokka_value_list::{ValueRow, value_list, value_list_height};

use crate::builder::Builder;
use crate::{SettingsControl, SettingsWindowProps};

fn page_button(
    builder: &mut Builder<'_>,
    props: &SettingsWindowProps<'_>,
    label: &str,
    control: SettingsControl,
) {
    let look = ButtonProps {
        label,
        style: ButtonStyle::Muted,
        hovered: props.hovered == Some(control),
        ..ButtonProps::default()
    };
    let width = measures::ABOUT_BUTTON_WIDTH;
    let height = button_height(look.size);
    let bounds = Rect {
        x: builder.x + (builder.width - width) / 2.0,
        y: builder.y,
        width,
        height,
    };
    let (panel, text) = button(builder.theme, bounds, &look);
    builder.panels.push(panel);
    builder.texts.push(text);
    builder.hits.push((bounds, control));
    builder.y += height;
}

fn values(builder: &mut Builder<'_>, rows: &[ValueRow<'_>]) {
    let parts = value_list(builder.theme, builder.x, builder.y, builder.width, rows);
    builder.panels.push(parts.panel);
    builder.dividers.extend(parts.dividers);
    builder.icons.extend(parts.icons);
    builder.texts.extend(parts.texts);
    builder.y += value_list_height(rows.len());
}

fn pairs(list: &[(String, String)]) -> Vec<ValueRow<'_>> {
    list.iter()
        .map(|(label, value)| ValueRow {
            label,
            value,
            badge: None,
        })
        .collect()
}

fn text(
    builder: &mut Builder<'_>,
    x: f32,
    center_y: f32,
    content: &str,
    size: f32,
    color: Color,
    align: TextAlign,
) {
    builder.texts.push(Text {
        x,
        center_y,
        content: content.to_owned(),
        size,
        is_bold: false,
        color,
        align,
    });
}

/// Tarjeta vacía de un alto dado; devuelve su zona.
fn card(builder: &mut Builder<'_>, height: f32) -> Rect {
    let group = builder.group(&[""], &[height], &[false]);
    builder.row(&group, 0)
}

/// Fila resaltable de texto centrado que se puede pulsar.
fn pressable_card(
    builder: &mut Builder<'_>,
    props: &SettingsWindowProps<'_>,
    label: &str,
    color: Color,
    control: Option<SettingsControl>,
) {
    let row = card(builder, measures::CONTENT_ROW_HEIGHT);
    if control.is_some() && props.hovered == control {
        let hover = builder.theme.settings.hover;
        builder.panels.push(Panel {
            bounds: row,
            corner_radius: measures::REORDER_HIGHLIGHT_RADIUS,
            border_width: 0.0,
            tint: hover,
            border: hover,
        });
    }
    text(
        builder,
        row.x + row.width / 2.0,
        row.y + row.height / 2.0,
        label,
        measures::CONTENT_LABEL_SIZE,
        color,
        TextAlign::Center,
    );
    if let Some(control) = control {
        builder.hits.push((row, control));
    }
}

pub(crate) fn about(builder: &mut Builder<'_>, props: &SettingsWindowProps<'_>) {
    let values_of = props.values;
    let theme = builder.theme;
    let top = builder.y;
    let center = builder.x + builder.width / 2.0;
    let side = computer_art_side();
    let art_y = top + measures::ABOUT_HERO_PC_TOP_GAP;
    builder.icons.push(computer_art(
        theme,
        center - side / 2.0,
        art_y,
        side,
        values_of.portable,
    ));
    let model_y = art_y + side + measures::ABOUT_HERO_MODEL_GAP + measures::ABOUT_MODEL_SIZE / 2.0;
    builder.texts.push(Text {
        x: center,
        center_y: model_y,
        content: values_of.device.clone(),
        size: measures::ABOUT_MODEL_SIZE,
        is_bold: true,
        color: theme.settings.row_text,
        align: TextAlign::Center,
    });
    text(
        builder,
        center,
        model_y
            + measures::ABOUT_MODEL_SIZE / 2.0
            + measures::ABOUT_HERO_LINE_GAP
            + measures::CONTENT_LABEL_SIZE / 2.0,
        &values_of.resolution,
        measures::CONTENT_LABEL_SIZE,
        theme.settings.card_text,
        TextAlign::Center,
    );
    builder.y = top + measures::ABOUT_HERO_HEIGHT;
    builder.gap();
    values(builder, &pairs(&values_of.specs));
    builder.gap();

    builder.section("Sistema");
    let glyph = dokka_icons::general_about_icon(theme.settings.row_text_selected);
    values(
        builder,
        &[ValueRow {
            label: &values_of.os_name,
            value: &values_of.os_version,
            badge: Some((theme.settings.badge[1], Arc::new(glyph))),
        }],
    );
    builder.gap();

    builder.section("Pantalla");
    values(
        builder,
        &[
            ValueRow {
                label: "Nombre",
                value: &values_of.display_name,
                badge: None,
            },
            ValueRow {
                label: "Resolución",
                value: &values_of.resolution,
                badge: None,
            },
        ],
    );
    builder.y += measures::ABOUT_BUTTON_GAP;
    page_button(
        builder,
        props,
        "Ajustes de pantalla…",
        SettingsControl::DisplaySettings,
    );
    builder.gap();

    builder.section("Almacenamiento");
    values(
        builder,
        &[ValueRow {
            label: "Disco del sistema",
            value: &values_of.disk_free,
            badge: None,
        }],
    );
    builder.y += measures::ABOUT_BUTTON_GAP;
    page_button(
        builder,
        props,
        "Ajustes de almacenamiento…",
        SettingsControl::StorageSettings,
    );
    builder.gap();
    page_button(
        builder,
        props,
        "Informe del sistema…",
        SettingsControl::SystemReport,
    );
}

/// Fila de dos líneas: título y, debajo, una nota gris.
fn two_lines(builder: &mut Builder<'_>, row: Rect, title: &str, note: &str) {
    let x = row.x + measures::CONTENT_PADDING;
    let middle = row.y + row.height / 2.0;
    let settings = builder.theme.settings;
    text(
        builder,
        x,
        middle - measures::UPDATE_LINE_OFFSET,
        title,
        measures::CONTENT_LABEL_SIZE,
        settings.row_text,
        TextAlign::Left,
    );
    text(
        builder,
        x,
        middle + measures::UPDATE_LINE_OFFSET,
        note,
        measures::UPDATE_NOTE_SIZE,
        settings.card_text,
        TextAlign::Left,
    );
}

pub(crate) fn update(builder: &mut Builder<'_>, props: &SettingsWindowProps<'_>) {
    let values_of = props.values;
    let settings = builder.theme.settings;
    let status = card(builder, measures::UPDATE_STATUS_ROW_HEIGHT);
    let title = format!("{} {}", props.app_name, values_of.version);
    two_lines(builder, status, &title, &values_of.update_status);
    if values_of.new_version {
        let pill = Rect {
            x: status.x + status.width - measures::CONTENT_PADDING - measures::UPDATE_VIEW_WIDTH,
            y: status.y + (status.height - measures::UPDATE_VIEW_HEIGHT) / 2.0,
            width: measures::UPDATE_VIEW_WIDTH,
            height: measures::UPDATE_VIEW_HEIGHT,
        };
        builder.panels.push(Panel {
            bounds: pill,
            corner_radius: measures::UPDATE_VIEW_RADIUS,
            border_width: 0.0,
            tint: settings.switch_on,
            border: settings.switch_on,
        });
        text(
            builder,
            pill.x + pill.width / 2.0,
            pill.y + pill.height / 2.0,
            measures::UPDATE_VIEW_LABEL,
            measures::CONTENT_LABEL_SIZE,
            settings.switch_knob,
            TextAlign::Center,
        );
        builder.hits.push((pill, SettingsControl::ViewUpdate));
    }
    builder.gap();

    let heights = [measures::UPDATE_SWITCH_ROW_HEIGHT; 2];
    let habits = builder.group(&["", ""], &heights, &[false; 2]);
    let note = format!("Al abrir {} y una vez al día", props.app_name);
    let first = builder.row(&habits, 0);
    two_lines(builder, first, "Buscar automáticamente", &note);
    builder.switch(
        &habits,
        0,
        values_of.auto_update,
        SettingsControl::AutoUpdate,
    );
    let second = builder.row(&habits, 1);
    two_lines(
        builder,
        second,
        "Recibir versiones de prueba",
        "Llegan antes y pueden fallar",
    );
    builder.switch(
        &habits,
        1,
        values_of.test_versions,
        SettingsControl::TestVersions,
    );
    builder.gap();
    pressable_card(
        builder,
        props,
        measures::UPDATE_CHECK_LABEL,
        settings.row_text,
        Some(SettingsControl::CheckUpdates),
    );
    builder.gap();
    let footnote = format!(
        "Para buscar, {} consulta sus publicaciones.",
        props.app_name
    );
    builder.section(&footnote);
    builder.gap();
    let color = if values_of.can_uninstall {
        settings.danger
    } else {
        settings.card_text
    };
    let uninstall = format!("Desinstalar {}…", props.app_name);
    pressable_card(
        builder,
        props,
        &uninstall,
        color,
        values_of
            .can_uninstall
            .then_some(SettingsControl::Uninstall),
    );
    if !values_of.can_uninstall {
        builder.y += measures::UNINSTALL_NOTE_GAP;
        builder.section(measures::UNINSTALL_DISABLED_NOTE);
    }
}

pub(crate) fn storage(builder: &mut Builder<'_>, props: &SettingsWindowProps<'_>) {
    let values_of = props.values;
    let theme = builder.theme;
    let row = measures::CONTENT_ROW_HEIGHT;
    let header = builder.group(
        &["", "", ""],
        &[row, row, measures::STORAGE_BAR_ROW_HEIGHT],
        &[false; 3],
    );
    let left = builder.x + measures::CONTENT_PADDING;
    let right = builder.x + builder.width - measures::CONTENT_PADDING;
    builder.texts.push(Text {
        x: left,
        center_y: header.top + row / 2.0,
        content: values_of.drive.clone(),
        size: measures::CONTENT_LABEL_SIZE,
        is_bold: true,
        color: theme.settings.row_text,
        align: TextAlign::Left,
    });
    text(
        builder,
        right,
        header.top + row / 2.0,
        &values_of.drive_total,
        measures::CONTENT_LABEL_SIZE,
        theme.settings.card_text,
        TextAlign::Right,
    );
    text(
        builder,
        left,
        header.top + row * 1.5,
        &values_of.storage_summary,
        measures::CONTENT_LABEL_SIZE,
        theme.settings.card_text,
        TextAlign::Left,
    );
    let segments: Vec<StorageSegment> = values_of
        .storage
        .iter()
        .enumerate()
        .map(|(index, item)| StorageSegment {
            fraction: item.fraction,
            color: storage_color(theme, index),
        })
        .collect();
    let track = Rect {
        x: left,
        y: header.top + row * 2.0 + measures::STORAGE_BAR_TOP_GAP,
        width: right - left,
        height: storage_bar_height(),
    };
    builder.panels.extend(storage_bar(theme, track, &segments));
    builder.gap();
    builder.section("Cada color de la barra es una categoría de la lista.");
    let white = theme.settings.row_text_selected;
    let glyphs = [
        dokka_icons::storage_apps_icon(white),
        dokka_icons::storage_documents_icon(white),
        dokka_icons::storage_images_icon(white),
        dokka_icons::storage_music_icon(white),
        dokka_icons::storage_videos_icon(white),
        dokka_icons::storage_downloads_icon(white),
        dokka_icons::storage_trash_icon(white),
        dokka_icons::storage_windows_icon(white),
        dokka_icons::storage_other_icon(white),
    ]
    .map(Arc::new);
    let rows: Vec<ValueRow<'_>> = values_of
        .storage
        .iter()
        .enumerate()
        .map(|(index, item)| ValueRow {
            label: &item.name,
            value: &item.size,
            badge: glyphs
                .get(index % glyphs.len())
                .map(|glyph| (storage_color(theme, index), Arc::clone(glyph))),
        })
        .collect();
    values(builder, &rows);
    if !values_of.other_disks.is_empty() {
        builder.gap();
        builder.section("Otros discos");
        values(builder, &pairs(&values_of.other_disks));
    }
    builder.gap();
    page_button(
        builder,
        props,
        "Vaciar papelera",
        SettingsControl::EmptyTrash,
    );
    builder.y += measures::ABOUT_BUTTON_GAP;
    page_button(
        builder,
        props,
        "Ajustes de almacenamiento…",
        SettingsControl::StorageSettings,
    );
}

/// Casilla con lista: añade sus piezas y lo que se puede pulsar.
fn dropdown(
    builder: &mut Builder<'_>,
    list: &DropdownProps<'_>,
    toggle: Option<SettingsControl>,
    option: fn(usize) -> SettingsControl,
) {
    let parts = dropdown_list(builder.theme, builder.x, builder.y, builder.width, list);
    builder.panels.push(parts.panel);
    builder.dividers.extend(parts.dividers);
    builder.texts.extend(parts.texts);
    let height = measures::CONTENT_ROW_HEIGHT;
    let row = Rect {
        x: builder.x,
        y: builder.y,
        width: builder.width,
        height,
    };
    if let Some(control) = toggle {
        builder.hits.push((row, control));
    }
    if list.open {
        let shown = list.options.len().saturating_sub(list.first);
        for slot in 0..shown.min(dropdown_list_visible()) {
            let bounds = Rect {
                y: builder.y + (slot + 1) as f32 * height,
                ..row
            };
            builder.hits.push((bounds, option(list.first + slot)));
        }
    }
    builder.y += dropdown_list_height(list);
}

fn editor(builder: &mut Builder<'_>, draft: &str) {
    let parts = inline_editor(builder.theme, builder.x, builder.y, builder.width, draft);
    builder.panels.push(parts.panel);
    builder.dividers.extend(parts.dividers);
    builder.texts.extend(parts.texts);
    let half = Rect {
        x: builder.x,
        y: builder.y + measures::CONTENT_ROW_HEIGHT,
        width: builder.width / 2.0,
        height: measures::CONTENT_ROW_HEIGHT,
    };
    builder.hits.push((half, SettingsControl::ApplyServer));
    builder.hits.push((
        Rect {
            x: half.x + half.width,
            ..half
        },
        SettingsControl::CancelServer,
    ));
    builder.y += inline_editor_height();
}

pub(crate) fn date_time(builder: &mut Builder<'_>, props: &SettingsWindowProps<'_>) {
    let values = props.values;
    let first = builder.rows(&["Fecha y hora automáticas", "Servidor"]);
    builder.switch(&first, 0, values.auto_time, SettingsControl::AutoTime);
    builder.value(
        &first,
        1,
        &format!("{} · Cambiar…", values.server),
        Some(SettingsControl::EditServer),
    );
    if let Some(draft) = &values.server_draft {
        builder.gap();
        editor(builder, draft);
    }
    builder.gap();

    let second = builder.rows(&["Fecha y hora", "Formato de 24 horas"]);
    let change = (!values.auto_time).then_some(SettingsControl::EditDate);
    let now = if change.is_some() && values.manual.is_none() {
        format!("{} · Cambiar…", values.now)
    } else {
        values.now.clone()
    };
    builder.value(&second, 0, &now, change);
    builder.switch(&second, 1, values.hour_24, SettingsControl::Hour24);
    if let Some(date) = values.manual {
        builder.gap();
        let card = builder.group(
            &["Ajustar"],
            &[measures::CONTENT_SLIDER_ROW_HEIGHT],
            &[false],
        );
        let row = builder.row(&card, 0);
        let parts = date_stepper(
            builder.theme,
            row,
            &DateStepperProps {
                values: date,
                selected: Some(values.date_editor.field),
                held: values.date_editor.held(),
                liquid: props.date_press,
            },
        );
        builder.panels.extend(parts.panels);
        builder.dividers.push(parts.divider);
        builder.icons.extend(parts.icons);
        builder.texts.extend(parts.texts);
        for (area, step) in date_stepper_arrows(row).into_iter().zip([1, -1]) {
            builder.hits.push((area, SettingsControl::DateStep(step)));
        }
        for field in 0..date.len() {
            let area = date_stepper_field(row, field);
            builder.hits.push((area, SettingsControl::DateField(field)));
        }
    }
    builder.gap();

    let third = builder.rows(&["Zona horaria automática"]);
    builder.switch(&third, 0, values.auto_zone, SettingsControl::AutoZone);
    builder.gap();
    let zones: Vec<&str> = values.zones.iter().map(String::as_str).collect();
    let list = DropdownProps {
        label: "Zona horaria",
        options: &zones,
        selected: values.zone,
        open: values.zone_open,
        first: values.zone_first,
    };
    dropdown(
        builder,
        &list,
        Some(SettingsControl::ZoneList),
        SettingsControl::Zone,
    );
    if values.needs_admin {
        builder.note("Requiere permisos de administrador");
    }
    builder.y += measures::ABOUT_BUTTON_GAP;
    page_button(
        builder,
        props,
        "Ajustes de fecha y hora…",
        SettingsControl::DateSettings,
    );
}

pub(crate) fn language(builder: &mut Builder<'_>, props: &SettingsWindowProps<'_>) {
    let values_of = props.values;
    let languages: Vec<ValueRow<'_>> = values_of
        .languages
        .iter()
        .enumerate()
        .map(|(index, name)| ValueRow {
            label: name,
            value: if index == 0 { "(principal)" } else { "" },
            badge: None,
        })
        .collect();
    values(builder, &languages);
    builder.gap();
    let height = measures::ABOUT_SECTION_TITLE_HEIGHT;
    let color = builder.theme.settings.row_text;
    text(
        builder,
        builder.x + builder.width / 2.0,
        builder.y + height / 2.0,
        &values_of.language_example,
        measures::CONTENT_LABEL_SIZE,
        color,
        TextAlign::Center,
    );
    builder.y += height;
    builder.gap();
    values(builder, &pairs(&values_of.formats));
    builder.gap();
    let week = builder.rows(&["Primer día de la semana"]);
    builder.segmented(
        &week,
        0,
        &["Domingo", "Lunes"],
        usize::from(values_of.monday),
        SettingsControl::WeekStart,
    );
    builder.y += measures::ABOUT_BUTTON_GAP;
    page_button(
        builder,
        props,
        "Ajustes de idioma y región…",
        SettingsControl::LanguageSettings,
    );
}
