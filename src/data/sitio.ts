// Textos generales del sitio y de sus secciones.

export const creditos = [
  { texto: "Hecho por", nombre: "iFor-Luxx", href: "https://github.com/iFor-Luxx" },
  { texto: "Código fuente en", nombre: "GitHub", href: "https://github.com/iFor-Luxx/Dokka-Component", github: true },
]

// Demos que se muestran en la portada.
export const vitrina = [
  { slug: "app_grid", nombre: "App Grid", clase: "aspect-video sm:col-span-2" },
  { slug: "music_panel", nombre: "Music Panel", clase: "h-96 [zoom:0.9]" },
  { slug: "volume_panel", nombre: "Volume Panel", clase: "h-96 [zoom:0.9]" },
  { slug: "calendar_panel", nombre: "Calendar Panel", clase: "h-96 [zoom:0.9]" },
  { slug: "battery_panel", nombre: "Battery Panel", clase: "h-96 [zoom:0.9]" },
]

export const caracteristicas = [
  { nombre: "Construida sobre un núcleo", descripcion: "Escena, tema, iconos y modelos de datos viven en cuatro crates comunes que comparten todos los componentes." },
  { nombre: "Escalable", descripcion: "Los componentes dependen del núcleo y nunca al revés. Cada uno es un crate aparte: se suman nuevos sin tocar los que ya usas." },
  { nombre: "El diseño ya está hecho", descripcion: "Cristal, controles en cápsula y esquinas suaves al estilo macOS, sin dibujar nada desde cero." },
  { nombre: "De un botón a un panel entero", descripcion: "Interruptores y deslizadores, pero también centro de control, buscador y cuadrícula de apps." },
  { nombre: "Ligera", descripcion: "La única dependencia de terceros son los iconos de Lucide. Añades solo los componentes que usas." },
  { nombre: "Estable", descripcion: "El código prohíbe unwrap y panic, dos causas habituales de cierres inesperados en Rust." },
]

export const nucleo = [
  { nombre: "dokka-scene", descripcion: "Los tipos con los que se describe un dibujo: rectángulo, panel, texto, icono, color y escena." },
  { nombre: "dokka-theme", descripcion: "Los colores, la tipografía y las medidas. Cambiar el aspecto empieza aquí." },
  { nombre: "dokka-model", descripcion: "Los datos que reciben algunos paneles: estado de la red, volumen, batería o canción." },
  { nombre: "dokka-icons", descripcion: "Los iconos, dibujados con formas. Los de interfaz salen de Lucide." },
]

// Familias del catálogo, en el orden en que se muestran.
export const familias = [
  {
    nombre: "Controles básicos",
    descripcion: "Las piezas pequeñas con las que se construye lo demás.",
    slugs: ["switch", "slider", "segmented_control", "page_dots", "nav_pill", "window_controls", "search_field"],
  },
  {
    nombre: "Paneles de la barra superior",
    descripcion: "Lo que se despliega al pulsar un icono de la barra de arriba.",
    slugs: ["battery_panel", "network_panel", "language_panel", "music_panel", "volume_panel", "update_card", "background_panel", "control_center_panel", "control_gallery", "calendar_panel"],
  },
  {
    nombre: "Apps y búsqueda",
    descripcion: "Para encontrar y abrir aplicaciones.",
    slugs: ["app_tile", "app_grid", "search_panel"],
  },
  {
    nombre: "Flotantes",
    descripcion: "Aparecen por encima del resto cuando hacen falta.",
    slugs: ["tooltip", "menu_panel", "preview_card", "popup_panel"],
  },
  {
    nombre: "Ventanas y ajustes",
    descripcion: "Para construir una pantalla de preferencias.",
    slugs: ["settings_list", "settings_group", "gradual_blur"],
  },
]

export const ejemplo = `use dokka_scene::{Panel, Rect};
use dokka_switch::{SwitchProps, switch_panels, switch_touch};

pub fn interruptor(encendido: bool) -> [Panel; 2] {
    let tema = dokka_theme::light();
    let zona = switch_touch(Rect { x: 0.0, y: 0.0, width: 320.0, height: 44.0 });
    switch_panels(&tema, zona, &SwitchProps { on: encendido })
}`

// Recorrido de los datos en una aplicación.
export const flujo = ["Tu aplicación", "Componente", "Escena", "Renderizador", "Pantalla"]

export const piezas = [
  { nombre: "Núcleo", conoce: "La escena, el tema, los iconos y los modelos de datos.", ignora: "El código de los componentes y tu aplicación." },
  { nombre: "Componente", conoce: "El núcleo y los datos que le pasas.", ignora: "Tu aplicación y quién lo dibuja." },
  { nombre: "Renderizador", conoce: "La escena y el tema.", ignora: "Qué componente está pintando." },
  { nombre: "Tu aplicación", conoce: "Los componentes que usa: guarda el estado y los conecta.", ignora: "Cómo calculan sus formas y medidas." },
]

export const ejemploProyecto = `use dokka_scene::{Panel, Rect};
use dokka_switch::{SwitchProps, switch_panels, switch_touch};

const FILA: Rect = Rect { x: 0.0, y: 0.0, width: 320.0, height: 44.0 };

/// El estado vive en tu aplicación, no en el componente.
pub struct Ajustes {
    pub wifi: bool,
}

impl Ajustes {
    pub fn dibujar(&self) -> [Panel; 2] {
        let tema = dokka_theme::light();
        switch_panels(&tema, switch_touch(FILA), &SwitchProps { on: self.wifi })
    }

    pub fn clic(&mut self, x: f32, y: f32) {
        let zona = switch_touch(FILA);
        let dentro_x = x >= zona.x && x < zona.x + zona.width;
        let dentro_y = y >= zona.y && y < zona.y + zona.height;
        if dentro_x && dentro_y {
            self.wifi = !self.wifi;
        }
    }
}`

// Lo que permite adaptar la librería a un proyecto.
export const adaptaciones = [
  { nombre: "Proyectos nuevos o en marcha", descripcion: "Se suma como una dependencia más, sin reorganizar ni modificar tu código." },
  { nombre: "Escritorio o navegador", descripcion: "Los componentes no dependen de un sistema operativo y también compilan a WebAssembly." },
  { nombre: "Tu propio dibujo", descripcion: "Píntalos con el renderizador que ya uses; tú decides también cómo responden al teclado y a los lectores de pantalla." },
  { nombre: "Tus colores", descripcion: "Cambia el tema sin tocar el código de ningún componente." },
  { nombre: "Solo lo que necesitas", descripcion: "Un interruptor suelto o los paneles completos: cada componente se añade por separado." },
  { nombre: "Cambios a fondo", descripcion: "Copia el código a tu proyecto para ajustar medidas, forma o comportamiento." },
]

export const ejemploTema = `use dokka_scene::{Color, Panel, Rect};
use dokka_switch::{SwitchProps, switch_panels, switch_touch};

pub fn interruptor_violeta(fila: Rect) -> [Panel; 2] {
    let mut tema = dokka_theme::light();
    tema.settings.switch_on = Color::rgba(139, 92, 246, 255);
    switch_panels(&tema, switch_touch(fila), &SwitchProps { on: true })
}`
