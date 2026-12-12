use std::sync::Arc;

use dokka_gradual_blur::{GradualBlurProps, gradual_blur};
use dokka_nav_pill::{
    NavHalf, NavPillIcons, NavPillProps, nav_pill_divider, nav_pill_highlight, nav_pill_icons,
    nav_pill_panel,
};
use dokka_scene::{
    BlurEdge, Color, DRAWING_SIDE, Drawing, HeaderVeil, Panel, Rect, Scene, Shadow, Shape, Size,
    Text, TextAlign,
};
use dokka_search_field::{
    search_clear, search_clear_bounds, search_magnifier_at, search_panel_at,
    settings_search_cursor, settings_search_text,
};
use dokka_sidebar::{
    SidebarHit, SidebarItem, SidebarProps, SidebarSection, SidebarSize, sidebar,
    sidebar_search_bounds,
};
use dokka_theme::{Theme, settings as measures};
use dokka_window_controls::{TrafficButtons, traffic_at, traffic_icons};

use crate::builder::Builder;
use crate::{SettingsControl, SettingsPage, SettingsWindowProps, pages, system_pages};

const SECTIONS: [&str; 8] = [
    "General",
    "Dock",
    "Launchpad",
    "Barra superior",
    "Apariencia",
    "Barra de tareas",
    "Atajos",
    "Acerca de",
];

/// La ventana ya colocada: la escena y lo que se puede pulsar.
#[derive(Debug, Clone)]
pub struct SettingsWindow {
    /// Lo que hay que pintar. Recórtalo a `bounds`.
    pub scene: Scene,
    /// Zona de la ventana.
    pub bounds: Rect,
    /// Mayor desplazamiento con sentido en esta página; 0 si cabe entera.
    pub max_scroll: f32,
    hits: Vec<(Rect, SettingsControl)>,
}

impl SettingsWindow {
    /// Control que hay en el punto.
    pub fn hit(&self, x: f32, y: f32) -> Option<SettingsControl> {
        let local = (x - self.bounds.x, y - self.bounds.y);
        if let Some(button) = traffic_at(local.0, local.1) {
            return Some(SettingsControl::Traffic(button));
        }
        self.hits
            .iter()
            .find(|(area, _)| {
                x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
            })
            .map(|(_, control)| *control)
    }

    /// Zona de un control visible; sirve para arrastrar los deslizadores.
    pub fn bounds_of(&self, control: SettingsControl) -> Option<Rect> {
        self.hits
            .iter()
            .find(|(_, known)| *known == control)
            .map(|(area, _)| *area)
    }
}

/// Medida de la ventana.
pub fn settings_window_size() -> Size {
    Size {
        width: measures::WIDTH,
        height: measures::HEIGHT,
    }
}

fn badge(color: Color) -> Drawing {
    Drawing {
        shapes: vec![Shape::RoundedRect {
            x: 0.0,
            y: 0.0,
            width: DRAWING_SIDE,
            height: DRAWING_SIDE,
            radius: measures::BADGE_CANVAS_RADIUS,
            color,
        }],
    }
}

fn section_glyph(index: usize, color: Color) -> Drawing {
    match index {
        0 => dokka_icons::settings_general_icon(color),
        1 => dokka_icons::settings_dock_icon(color),
        2 => dokka_icons::settings_launchpad_icon(color),
        3 => dokka_icons::settings_menubar_icon(color),
        4 => dokka_icons::settings_appearance_icon(color),
        5 => dokka_icons::settings_taskbar_icon(color),
        6 => dokka_icons::settings_shortcuts_icon(color),
        _ => dokka_icons::settings_about_icon(color),
    }
}

fn title(page: SettingsPage) -> &'static str {
    match page {
        SettingsPage::General => "General",
        SettingsPage::About => "Acerca de",
        SettingsPage::Update => "Actualización",
        SettingsPage::Storage => "Almacenamiento",
        SettingsPage::DateTime => "Fecha y hora",
        SettingsPage::Language => "Idioma y región",
        SettingsPage::Dock => "Dock",
        SettingsPage::Menubar => "Barra superior",
        SettingsPage::Empty(section) => SECTIONS.get(section).copied().unwrap_or(""),
    }
}

/// Las piezas de la página, ya sin lo que queda fuera de la ventana.
fn content<'a>(theme: &'a Theme, window: Rect, props: &SettingsWindowProps<'_>) -> Builder<'a> {
    // Las piezas de contenido esperan la columna en `CONTENT_LEFT`: se
    // construyen sin origen y al final se mueven con la ventana.
    let mut builder = Builder {
        theme,
        x: measures::CONTENT_LEFT,
        width: measures::CONTENT_WIDTH,
        y: measures::CARD_TOP - props.scroll,
        panels: Vec::new(),
        dividers: Vec::new(),
        icons: Vec::new(),
        texts: Vec::new(),
        hits: Vec::new(),
        swells: props.swells,
    };
    match props.page {
        SettingsPage::General => pages::general(&mut builder, props),
        SettingsPage::Dock => pages::dock(&mut builder, props),
        SettingsPage::Menubar => pages::menubar(&mut builder, props),
        SettingsPage::About => system_pages::about(&mut builder, props),
        SettingsPage::Update => system_pages::update(&mut builder, props),
        SettingsPage::Storage => system_pages::storage(&mut builder, props),
        SettingsPage::DateTime => system_pages::date_time(&mut builder, props),
        SettingsPage::Language => system_pages::language(&mut builder, props),
        SettingsPage::Empty(_) => {
            builder.group(&[""], &[measures::CARD_HEIGHT], &[false]);
            builder.texts.push(Text {
                x: builder.x + builder.width / 2.0,
                center_y: measures::CARD_TOP + measures::CARD_HEIGHT / 2.0,
                content: measures::CARD_TEXT.to_owned(),
                size: measures::CARD_TEXT_SIZE,
                is_bold: false,
                color: theme.settings.card_text,
                align: TextAlign::Center,
            });
        }
    }
    // Dónde acaba la página sin desplazar, más un margen abajo.
    builder.y += props.scroll + measures::GROUP_GAP;
    let (top, bottom) = (measures::CONTENT_TOP, window.height);
    let visible = |middle: f32| middle >= top && middle <= bottom;
    builder.panels.retain(|panel| {
        let area = panel.bounds;
        if area.height <= measures::CONTENT_ROW_HEIGHT {
            visible(area.y + area.height / 2.0)
        } else {
            area.y + area.height > top && area.y < bottom
        }
    });
    builder
        .dividers
        .retain(|line| visible(line.bounds.y + line.bounds.height / 2.0));
    builder
        .icons
        .retain(|icon| visible(icon.y + icon.side / 2.0));
    builder.texts.retain(|text| visible(text.center_y));
    builder
        .hits
        .retain(|(area, _)| visible(area.y + area.height / 2.0));
    for panel in &mut builder.panels {
        panel.bounds.x += window.x;
        panel.bounds.y += window.y;
    }
    for line in &mut builder.dividers {
        line.bounds.x += window.x;
        line.bounds.y += window.y;
    }
    for icon in &mut builder.icons {
        icon.x += window.x;
        icon.y += window.y;
    }
    for text in &mut builder.texts {
        text.x += window.x;
        text.center_y += window.y;
    }
    for (area, _) in &mut builder.hits {
        area.x += window.x;
        area.y += window.y;
    }
    builder
}

/// La ventana con su esquina en (`x`, `y`).
pub fn settings_window(
    theme: &Theme,
    x: f32,
    y: f32,
    props: &SettingsWindowProps<'_>,
) -> SettingsWindow {
    let size = settings_window_size();
    let window = Rect {
        x,
        y,
        width: size.width,
        height: size.height,
    };
    let query = props.query.to_lowercase();
    let order: Vec<usize> = (0..SECTIONS.len())
        .filter(|index| {
            SECTIONS
                .get(*index)
                .is_some_and(|name| name.to_lowercase().contains(&query))
        })
        .collect();
    let selected = props.page.section();
    let colors = theme.settings.badge;
    let white = theme.settings.row_text_selected;
    let rows = [SidebarSection {
        items: order
            .iter()
            .map(|&index| SidebarItem {
                id: index,
                label: SECTIONS.get(index).copied().unwrap_or_default().to_owned(),
                icon: Some(Arc::new(section_glyph(index, white))),
                badge: Some(Arc::new(badge(colors[index % colors.len()]))),
                ..SidebarItem::default()
            })
            .collect(),
        ..SidebarSection::default()
    }];
    let hovered_section = match props.hovered {
        Some(SettingsControl::Section(section)) => Some(section),
        _ => None,
    };

    // La lista lateral trabaja desde el origen: se construye y se mueve.
    let column = Rect {
        x: 0.0,
        y: 0.0,
        ..window
    };
    let search = sidebar_search_bounds(column, measures::SIDEBAR_WIDTH);
    let list = sidebar(
        theme,
        column,
        measures::SIDEBAR_WIDTH,
        &SidebarProps {
            sections: &rows,
            selected: Some(selected),
            hovered: hovered_section.map(SidebarHit::Item),
            size: SidebarSize::Large,
            top: measures::ROWS_TOP,
            empty: measures::EMPTY_TEXT,
            ..SidebarProps::default()
        },
    );
    let mut panel = list.panel;
    let mut flats = vec![search_panel_at(
        theme.settings.search_background,
        theme.settings.search_border,
        search,
        measures::SEARCH_RADIUS,
        measures::SEARCH_BORDER_WIDTH,
    )];
    flats.extend(list.highlights);
    let mut icons = list.icons;
    icons.push(search_magnifier_at(
        theme.settings.search_icon,
        search.x + measures::SEARCH_ICON_INSET,
        search.y + (search.height - measures::SEARCH_ICON_SIDE) / 2.0,
        measures::SEARCH_ICON_SIDE,
        &Arc::new(dokka_icons::search_icon(theme.settings.search_icon)),
    ));
    let over_traffic = matches!(props.hovered, Some(SettingsControl::Traffic(_)));
    icons.extend(traffic_icons(
        theme,
        &TrafficButtons::new(theme),
        true,
        over_traffic,
    ));
    let mut texts = list.texts;
    texts.push(settings_search_text(
        theme.settings.search_text,
        search,
        props.query,
    ));
    if let Some(clear) = search_clear(search, props.query) {
        flats.push(clear.circle);
        texts.push(clear.cross);
    }
    let mut cursor = settings_search_cursor(
        theme.settings.search_text,
        search,
        props.query,
        props.search_focused,
    );
    panel.bounds.x += x;
    panel.bounds.y += y;
    for panel in &mut flats {
        panel.bounds.x += x;
        panel.bounds.y += y;
    }
    for icon in &mut icons {
        icon.x += x;
        icon.y += y;
    }
    for text in &mut texts {
        text.x += x;
        text.center_y += y;
    }
    cursor.text_x += x;
    cursor.max_x += x;
    cursor.center_y += y;

    let page = content(theme, window, props);
    let max_scroll = (page.y - window.height).max(0.0);
    flats.extend(page.panels);
    icons.extend(page.icons);
    texts.extend(page.texts);
    let mut hits = page.hits;

    let search_area = Rect {
        x: search.x + x,
        y: search.y + y,
        ..search
    };
    // La ✕ va primero: gana sobre la casilla.
    if !props.query.is_empty() {
        hits.push((
            search_clear_bounds(search_area),
            SettingsControl::ClearSearch,
        ));
    }
    hits.push((search_area, SettingsControl::Search));
    for (area, hit) in list.hits {
        if let SidebarHit::Item(index) = hit {
            let area = Rect {
                x: area.x + x,
                y: area.y + y,
                ..area
            };
            hits.push((area, SettingsControl::Section(index)));
        }
    }

    let pill = NavPillProps {
        bounds: Rect {
            x: x + measures::NAV_LEFT,
            y: y + measures::NAV_TOP,
            width: measures::NAV_PILL_WIDTH,
            height: measures::NAV_PILL_HEIGHT,
        },
        can_previous: props.can_back,
        can_next: props.can_forward,
        hovered: match props.hovered {
            Some(SettingsControl::Back) => Some(NavHalf::Previous),
            Some(SettingsControl::Forward) => Some(NavHalf::Next),
            _ => None,
        },
        liquid: props.nav,
    };
    let half = Rect {
        width: pill.bounds.width / 2.0,
        ..pill.bounds
    };
    if props.can_back {
        hits.insert(0, (half, SettingsControl::Back));
    }
    if props.can_forward {
        let right = Rect {
            x: half.x + half.width,
            ..half
        };
        hits.insert(0, (right, SettingsControl::Forward));
    }
    let veil = HeaderVeil {
        blur: gradual_blur(GradualBlurProps {
            bounds: Rect {
                x: x + measures::HEADER_VEIL_LEFT,
                y: y + measures::HEADER_VEIL_TOP,
                width: measures::header_veil_width_for(window.width),
                height: measures::header_veil_height(),
            },
            edge: BlurEdge::Top,
            tint: theme.settings.window,
            strength: measures::header_veil_strength(props.scroll),
            radius: None,
        }),
        panels: vec![nav_pill_panel(theme, &pill)],
        flats: vec![nav_pill_highlight(theme, &pill)],
        dividers: vec![nav_pill_divider(theme, &pill)],
        icons: nav_pill_icons(theme, &NavPillIcons::new(theme), &pill),
        texts: vec![Text {
            x: x + measures::title_left(),
            center_y: y + measures::header_middle(),
            content: title(props.page).to_owned(),
            size: measures::TITLE_SIZE,
            is_bold: true,
            color: theme.settings.title,
            align: TextAlign::Left,
        }],
    };
    let scene = Scene {
        panel: Panel {
            bounds: window,
            corner_radius: measures::CORNER_RADIUS,
            border_width: measures::BORDER_WIDTH,
            tint: theme.settings.window,
            border: theme.settings.window_border,
        },
        panel_shadow: Some(Shadow {
            color: theme.tray.shadow,
            blur: measures::SHADOW_BLUR,
            offset: (0.0, measures::SHADOW_OFFSET_Y),
        }),
        panels: vec![panel],
        glass: Vec::new(),
        flat_panels: flats,
        highlight: None,
        dividers: page.dividers,
        cursors: vec![cursor],
        icons,
        dots: Vec::new(),
        texts,
        thumbnails: Vec::new(),
        labels: Vec::new(),
        opacity: 1.0,
        scale: 1.0,
        blur: 0.0,
        header_veil: Some(veil),
        overlay: None,
        submenu: None,
        lifted: Vec::new(),
        clipped: None,
        menu_drop: None,
    };
    SettingsWindow {
        scene,
        bounds: window,
        max_scroll,
        hits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SettingsValues;

    #[test]
    fn general_opens_its_pages_and_the_sidebar_filters() {
        let theme = dokka_theme::light();
        let values = SettingsValues::default();
        let mut props = SettingsWindowProps {
            app_name: "Mi app",
            page: SettingsPage::General,
            header: true,
            values: &values,
            query: "",
            search_focused: false,
            scroll: 0.0,
            hovered: None,
            can_back: false,
            can_forward: false,
            swells: Default::default(),
            nav: Default::default(),
            date_press: Default::default(),
        };
        let window = settings_window(&theme, 0.0, 0.0, &props);
        let about = SettingsControl::Open(SettingsPage::About);
        let area = window.bounds_of(about);
        assert!(area.is_some_and(|area| window.hit(area.x + 4.0, area.y + 4.0) == Some(about)));
        assert!(window.bounds_of(SettingsControl::Section(7)).is_some());
        props.query = "dock";
        let filtered = settings_window(&theme, 0.0, 0.0, &props);
        assert!(filtered.bounds_of(SettingsControl::Section(7)).is_none());
        assert!(filtered.bounds_of(SettingsControl::Section(1)).is_some());
    }
}
