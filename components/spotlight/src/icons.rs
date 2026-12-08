use std::sync::Arc;

use dokka_icons::{
    search_actions_icon, search_apps_icon, search_bar_icon, search_field_icon, search_files_icon,
    search_people_icon,
};
use dokka_scene::Drawing;
use dokka_theme::Theme;

use crate::SpotlightCategory;

/// Dibujos del buscador ya construidos con los colores del tema.
/// Se reutilizan entre fotogramas: la plataforma solo repinta
/// cuando recibe otro dibujo. Sin tema en caliente, basta con crearlos una vez.
#[derive(Debug, Clone)]
pub struct SpotlightIcons {
    field: Arc<Drawing>,
    bar: Arc<Drawing>,
    categories: [Arc<Drawing>; 4],
}

impl SpotlightIcons {
    pub fn new(theme: &Theme) -> Self {
        let ink = theme.tray.text;
        Self {
            field: Arc::new(search_field_icon(ink)),
            bar: Arc::new(search_bar_icon(theme.menubar.text)),
            categories: [
                search_apps_icon(ink),
                search_files_icon(ink),
                search_people_icon(ink),
                search_actions_icon(ink),
            ]
            .map(Arc::new),
        }
    }

    /// Lupa de la barra del buscador.
    pub fn field(&self) -> &Arc<Drawing> {
        &self.field
    }

    /// Lupa blanca de la barra superior para abrir el buscador.
    pub fn bar(&self) -> &Arc<Drawing> {
        &self.bar
    }

    /// Dibujo de una categoría.
    pub fn category(&self, category: SpotlightCategory) -> &Arc<Drawing> {
        let [apps, files, people, actions] = &self.categories;
        match category {
            SpotlightCategory::Apps => apps,
            SpotlightCategory::Files => files,
            SpotlightCategory::People => people,
            SpotlightCategory::Actions => actions,
        }
    }
}
