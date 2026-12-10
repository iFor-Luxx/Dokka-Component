//! La lógica de tu app. No sabe que existe una interfaz: aquí no se importa
//! nada de `dokka_ui`.

#[derive(Default)]
pub(crate) struct Settings {
    wifi: bool,
}

impl Settings {
    pub(crate) fn wifi(&self) -> bool {
        self.wifi
    }

    pub(crate) fn toggle_wifi(&mut self) {
        // Aquí va lo que de verdad hace tu app: guardar, conectar, avisar...
        self.wifi = !self.wifi;
    }
}
