use dokka_ui::scene::Scene;
use dokka_ui::settings_window::{
    SettingsPage, SettingsValues, SettingsWindowProps, settings_window,
};
use dokka_ui::theme::Theme;

pub(crate) fn ejemplo(theme: &Theme, scene: &mut Scene) {
    let values = SettingsValues {
        dock: Default::default(),
        menubar: vec![("Batería".to_owned(), true)],
        drag: None,
        battery_style: 0,
        auto_time: true,
        hour_24: false,
        auto_zone: true,
        server: "time.windows.com".to_owned(),
        server_draft: None,
        now: "10 dic 2026, 9:41".to_owned(),
        manual: None,
        date_editor: Default::default(),
        zones: vec!["Madrid".to_owned()],
        zone: 0,
        zone_open: false,
        zone_first: 0,
        languages: vec!["Español".to_owned()],
        language_example: "jueves, 10 de diciembre".to_owned(),
        formats: Vec::new(),
        monday: true,
        needs_admin: false,
        drive: "C:".to_owned(),
        drive_total: "512 GB".to_owned(),
        storage_summary: "200 GB libres".to_owned(),
        storage: Vec::new(),
        other_disks: Vec::new(),
        device: "Equipo".to_owned(),
        portable: true,
        specs: Vec::new(),
        os_name: "Windows".to_owned(),
        os_version: "11".to_owned(),
        display_name: "Pantalla".to_owned(),
        resolution: "1920 × 1080".to_owned(),
        disk_free: "200 GB".to_owned(),
        version: "1.0.0".to_owned(),
        update_status: "Al día".to_owned(),
        new_version: false,
        auto_update: true,
        test_versions: false,
        can_uninstall: false,
    };
    let props = SettingsWindowProps {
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
    // La ventana devuelve la escena entera.
    *scene = settings_window(theme, 0.0, 0.0, &props).scene;
}
