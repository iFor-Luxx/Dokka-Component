//! Los paneles que cuelgan de la barra: las mismas demos de sus páginas.

use dokka_menubar::MenubarHit;
use dokka_web_canvas::Demo;
use wasm_bindgen::JsValue;

use crate::app_menu::AppMenu;

/// Lo que hay en cada hueco de la fila, en el orden de la demo.
pub(crate) const SEARCH: MenubarHit = MenubarHit::Entry(5);

pub(crate) struct Panels(Vec<(MenubarHit, Box<dyn Demo>)>);

impl Panels {
    pub(crate) fn new() -> Result<Self, JsValue> {
        let mut music = dokka_demo_music_panel::demo()?;
        music.set_variant("centro");
        let mut calendar = dokka_demo_date_picker::demo()?;
        calendar.set_variant("calendario");
        let entry = MenubarHit::Entry;
        Ok(Self(vec![
            (MenubarHit::Menu, Box::new(AppMenu::new())),
            (
                MenubarHit::Update,
                Box::new(dokka_demo_update_card::demo()?),
            ),
            (entry(0), Box::new(dokka_demo_battery_panel::demo()?)),
            (entry(1), Box::new(dokka_demo_volume_panel::demo()?)),
            (entry(2), Box::new(dokka_demo_network_panel::demo()?)),
            (entry(3), Box::new(music)),
            (entry(4), Box::new(dokka_demo_language_panel::demo()?)),
            (SEARCH, Box::new(dokka_demo_spotlight::demo()?)),
            (entry(6), Box::new(dokka_demo_control_center_panel::demo()?)),
            (MenubarHit::Clock, Box::new(calendar)),
        ]))
    }

    pub(crate) fn get(&self, hit: MenubarHit) -> Option<&dyn Demo> {
        self.0
            .iter()
            .find(|(key, _)| *key == hit)
            .map(|(_, demo)| demo.as_ref())
    }

    pub(crate) fn get_mut(&mut self, hit: MenubarHit) -> Option<&mut Box<dyn Demo>> {
        self.0
            .iter_mut()
            .find(|(key, _)| *key == hit)
            .map(|(_, demo)| demo)
    }
}
