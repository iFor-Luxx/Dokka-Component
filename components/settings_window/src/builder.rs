//! Acumula las piezas de una página, de arriba abajo.

use dokka_scene::{Divider, Icon, Panel, Rect, Text, TextAlign};
use dokka_segmented_control::{
    SegmentedProps, segment_bounds, segmented_panels, segmented_texts, segmented_touch,
};
use dokka_settings_group::{
    SettingsGroupProps, group_dividers, group_labels, group_panel, row_bounds_for,
};
use dokka_slider::{SliderColors, SliderProps, slider_panels, slider_track_bounds};
use dokka_switch::{SwitchProps, switch_panels, switch_touch};
use dokka_theme::{Theme, settings as measures};

use crate::SettingsControl;

/// Filas de un grupo ya colocado.
pub(crate) struct Group {
    pub(crate) top: f32,
    pub(crate) heights: Vec<f32>,
}

pub(crate) struct Builder<'a> {
    pub(crate) theme: &'a Theme,
    pub(crate) x: f32,
    pub(crate) width: f32,
    /// Altura donde irá lo siguiente.
    pub(crate) y: f32,
    pub(crate) panels: Vec<Panel>,
    pub(crate) dividers: Vec<Divider>,
    pub(crate) icons: Vec<Icon>,
    pub(crate) texts: Vec<Text>,
    pub(crate) hits: Vec<(Rect, SettingsControl)>,
}

impl Builder<'_> {
    pub(crate) fn gap(&mut self) {
        self.y += measures::GROUP_GAP;
    }

    /// Título gris de una sección.
    pub(crate) fn section(&mut self, title: &str) {
        self.texts.push(Text {
            x: self.x + measures::CONTENT_PADDING,
            center_y: self.y + measures::ABOUT_SECTION_TITLE_HEIGHT / 2.0,
            content: title.to_owned(),
            size: measures::ABOUT_SECTION_TITLE_SIZE,
            is_bold: false,
            color: self.theme.settings.card_text,
            align: TextAlign::Left,
        });
        self.y += measures::ABOUT_SECTION_TITLE_HEIGHT;
    }

    /// Tarjeta con una fila por etiqueta; `dim` atenúa filas.
    pub(crate) fn group(&mut self, labels: &[&str], heights: &[f32], dim: &[bool]) -> Group {
        let props = SettingsGroupProps {
            top: self.y,
            rows: labels.iter().map(|label| (*label).to_owned()).collect(),
            heights: heights.to_vec(),
            width: self.width,
        };
        self.panels.push(group_panel(self.theme, &props));
        self.dividers.extend(group_dividers(self.theme, &props));
        self.texts.extend(group_labels(self.theme, &props, dim));
        let group = Group {
            top: self.y,
            heights: heights.to_vec(),
        };
        self.y += heights.iter().sum::<f32>();
        group
    }

    /// Tarjeta de filas iguales sin atenuar.
    pub(crate) fn rows(&mut self, labels: &[&str]) -> Group {
        let heights = vec![measures::CONTENT_ROW_HEIGHT; labels.len()];
        let dim = vec![false; labels.len()];
        self.group(labels, &heights, &dim)
    }

    pub(crate) fn row(&self, group: &Group, index: usize) -> Rect {
        row_bounds_for(group.top, &group.heights, index, self.width)
    }

    pub(crate) fn switch(
        &mut self,
        group: &Group,
        index: usize,
        on: bool,
        control: SettingsControl,
    ) {
        let touch = switch_touch(self.row(group, index));
        self.panels
            .extend(switch_panels(self.theme, touch, &SwitchProps { on }));
        self.hits.push((touch, control));
    }

    /// Texto atenuado a la derecha de una fila; la fila entera es pulsable.
    pub(crate) fn value(
        &mut self,
        group: &Group,
        index: usize,
        content: &str,
        control: Option<SettingsControl>,
    ) {
        let row = self.row(group, index);
        self.texts.push(Text {
            x: row.x + row.width - measures::CONTENT_PADDING,
            center_y: row.y + row.height / 2.0,
            content: content.to_owned(),
            size: measures::CONTENT_LABEL_SIZE,
            is_bold: false,
            color: self.theme.settings.card_text,
            align: TextAlign::Right,
        });
        if let Some(control) = control {
            self.hits.push((row, control));
        }
    }

    /// Frase pequeña bajo una tarjeta.
    pub(crate) fn note(&mut self, content: &str) {
        self.texts.push(Text {
            x: self.x + measures::CONTENT_PADDING,
            center_y: self.y + measures::REORDER_HINT_GAP + measures::REORDER_HINT_SIZE / 2.0,
            content: content.to_owned(),
            size: measures::REORDER_HINT_SIZE,
            is_bold: false,
            color: self.theme.settings.card_text,
            align: TextAlign::Left,
        });
        self.y += measures::REORDER_HINT_GAP + measures::REORDER_HINT_SIZE;
    }

    pub(crate) fn segmented(
        &mut self,
        group: &Group,
        index: usize,
        options: &[&str],
        selected: usize,
        control: fn(usize) -> SettingsControl,
    ) {
        let touch = segmented_touch(self.row(group, index));
        let props = SegmentedProps {
            options: options.iter().map(|option| (*option).to_owned()).collect(),
            selected,
        };
        self.panels
            .extend(segmented_panels(self.theme, touch, &props));
        self.texts
            .extend(segmented_texts(self.theme, touch, &props));
        for option in 0..options.len() {
            self.hits.push((
                segment_bounds(touch, option, options.len()),
                control(option),
            ));
        }
    }

    /// Deslizador de la fila con sus letreros "Pequeño" y "Grande".
    pub(crate) fn slider(
        &mut self,
        group: &Group,
        index: usize,
        props: &SliderProps,
        control: SettingsControl,
    ) {
        let row = self.row(group, index);
        let area = Rect {
            x: row.x + row.width - measures::CONTENT_PADDING - measures::SLIDER_WIDTH,
            y: row.y + measures::SLIDER_AREA_TOP,
            width: measures::SLIDER_WIDTH,
            height: measures::SLIDER_TOUCH_HEIGHT,
        };
        let track = slider_track_bounds(area);
        let settings = self.theme.settings;
        let colors = SliderColors {
            track: settings.slider_track,
            fill: settings.slider_fill,
            muted: settings.slider_muted,
            tick: settings.slider_tick,
            knob: settings.switch_knob,
            knob_border: settings.card_border,
        };
        self.panels.extend(slider_panels(track, props, &colors));
        let middle = track.y
            + track.height
            + measures::SLIDER_CAPTION_GAP
            + measures::SLIDER_CAPTION_SIZE / 2.0;
        for (x, content) in [
            (area.x, "Pequeño"),
            (
                area.x + area.width - measures::SLIDER_CAPTION_RIGHT_WIDTH,
                "Grande",
            ),
        ] {
            self.texts.push(Text {
                x,
                center_y: middle,
                content: content.to_owned(),
                size: measures::SLIDER_CAPTION_SIZE,
                is_bold: false,
                color: settings.card_text,
                align: TextAlign::Left,
            });
        }
        self.hits.push((area, control));
    }
}
