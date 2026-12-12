//! El tema de la librería con el modo del sitio: claro tal cual, u oscuro con los colores de las
//! ventanas (preferencias, actualización e instalador) pasados a gris oscuro y texto claro.

use std::ops::Deref;

use dokka_scene::Color;
use dokka_theme::Theme;

use crate::site_is_dark;

fn white(alpha: u8) -> Color {
    Color::rgba(255, 255, 255, alpha)
}

fn grey(level: u8) -> Color {
    Color::rgba(level, level, level + 4, 255)
}

/// Pasa a oscuro lo que las ventanas pintan con fondo claro. Lo que ya es de color (acentos,
/// semáforos, insignias) se queda.
pub fn darken(theme: &mut Theme) {
    let s = &mut theme.settings;
    s.window = grey(32);
    s.window_border = white(45);
    s.sidebar = grey(38);
    s.sidebar_border = white(28);
    s.search_background = white(20);
    s.search_border = white(32);
    s.search_text = white(225);
    s.search_icon = white(150);
    s.row_text = white(235);
    s.row_text_selected = white(255);
    s.selection = Color::rgba(10, 112, 235, 255);
    s.hover = white(20);
    s.title = white(240);
    s.nav = white(200);
    s.divider = white(30);
    s.card = white(26);
    s.card_border = white(36);
    s.card_text = white(235);
    s.switch_off = white(60);
    s.slider_track = white(45);
    s.slider_muted = white(70);
    s.slider_tick = white(100);
    s.segment_track = white(26);
    s.segment_selected = grey(88);
    s.traffic_inactive = white(60);

    let n = &mut theme.nav_pill;
    n.background = Color::rgba(58, 58, 66, 215);
    n.border = white(45);
    n.icon = white(235);
    n.icon_disabled = white(90);
    n.divider = white(50);
    n.hover = white(26);

    let t = &mut theme.tray;
    t.text = white(245);
    t.secondary = white(170);
    t.circle = white(30);
    t.circle_icon = white(245);
    t.track = white(60);
    t.tile = Color::rgba(34, 34, 42, 200);
    t.tile_translucent = Color::rgba(34, 34, 42, 190);
    t.tile_border = white(60);
    t.hover = white(24);
    t.panel = Color::rgba(30, 30, 36, 255);
    t.panel_border = white(40);
    t.separator = white(30);
    theme.menubar.text = white(255);

    let u = &mut theme.updates;
    u.window = grey(36);
    u.window_border = white(40);
    u.text = white(240);
    u.secondary = white(150);
    u.muted = grey(64);
    u.muted_hover = grey(76);
    u.muted_pressed = grey(54);
    u.card = white(14);
    u.card_border = white(32);
    u.bar_track = white(45);
    u.ring_track = grey(70);
    u.traffic_idle = grey(86);

    let i = &mut theme.installer;
    i.text = white(235);
    i.secondary = white(150);
    i.card = white(26);
    i.card_border = white(36);
    i.switch_off = white(60);
}

/// El tema con el modo actual del sitio.
pub fn site_theme() -> Theme {
    let mut theme = dokka_theme::light();
    if site_is_dark() {
        darken(&mut theme);
    }
    theme
}

/// El tema de una demo: se rehace solo cuando el sitio cambia de claro a oscuro. Se usa como un
/// `Theme` (`&demo.theme`); llama a `sync` al empezar a pintar.
pub struct SiteTheme {
    dark: bool,
    theme: Theme,
}

impl SiteTheme {
    pub fn new() -> Self {
        let dark = site_is_dark();
        Self {
            dark,
            theme: site_theme(),
        }
    }

    /// Lo rehace si el sitio cambió de modo; `true` si cambió.
    pub fn sync(&mut self) -> bool {
        let dark = site_is_dark();
        if dark == self.dark {
            return false;
        }
        self.dark = dark;
        self.theme = site_theme();
        true
    }
}

impl Default for SiteTheme {
    fn default() -> Self {
        Self::new()
    }
}

impl Deref for SiteTheme {
    type Target = Theme;

    fn deref(&self) -> &Theme {
        &self.theme
    }
}
