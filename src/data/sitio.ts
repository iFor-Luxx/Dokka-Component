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
  { slug: "date_picker", estilo: "calendario", nombre: "Date Picker", clase: "h-[29rem] [zoom:0.75]" },
  { slug: "battery_panel", nombre: "Battery Panel", clase: "h-[29rem] [zoom:0.75]" },
]

export const caracteristicas = [
  { nombre: "Construida sobre un núcleo", descripcion: "Todos los componentes comparten la escena y el tema. Los iconos y los modelos de datos se suman solo donde hacen falta." },
  { nombre: "Escalable", descripcion: "Los componentes dependen del núcleo y nunca al revés. Cada uno va por separado: se suman nuevos sin tocar los que ya usas." },
  { nombre: "El diseño ya está resuelto", descripcion: "Cada componente define sus formas, colores y medidas al estilo macOS. Tu renderizador solo tiene que pintarlos." },
  { nombre: "De un interruptor a un panel entero", descripcion: "Controles como deslizadores y selectores, pero también centro de control, buscador y cuadrícula de apps." },
  { nombre: "Ligera", descripcion: "La única dependencia de terceros son los iconos de Lucide. Añades solo los componentes que usas." },
  { nombre: "Código estricto", descripcion: "Las reglas del proyecto prohíben unwrap, expect, panic y el código unsafe." },
]

export const nucleo = [
  { nombre: "dokka-scene", descripcion: "Los tipos con los que se describe un dibujo: rectángulo, panel, texto, icono, color y escena." },
  { nombre: "dokka-theme", descripcion: "Los colores, la tipografía y las medidas. Cambiar el aspecto empieza aquí." },
  { nombre: "dokka-model", descripcion: "Los datos que reciben algunos paneles: estado de la red, volumen, batería o canción." },
  { nombre: "dokka-liquid", descripcion: "El motor líquido: movimiento elástico y aspecto de cristal para cualquier pieza." },
  { nombre: "dokka-icons", descripcion: "Los iconos, dibujados con formas. Los de interfaz salen de Lucide." },
]

// Ventanas completas, armadas con varias piezas. Van aparte en la barra y en el catálogo.
export const pantallas = ["settings_window", "setup_wizard", "update_window", "control_gallery", "menubar", "app_grid"]

// Familias del catálogo, en el orden en que se muestran.
export const familias = [
  {
    nombre: "Pantallas",
    descripcion: "Ventanas completas, ya armadas con varias piezas.",
    slugs: pantallas,
  },
  {
    nombre: "Controles básicos",
    descripcion: "Las piezas pequeñas con las que se construye lo demás.",
    slugs: ["button", "progress_bar", "switch", "slider", "segmented_control", "page_dots", "nav_pill", "window_controls", "search_field", "text_field", "toolbar", "storage_bar", "checkbox", "tag"],
  },
  {
    nombre: "Widgets",
    descripcion: "Información a la vista sobre el escritorio.",
    slugs: ["widgets"],
  },
  {
    nombre: "Dock",
    descripcion: "La barra de apps y las piezas que la forman.",
    slugs: ["dock"],
  },
  {
    nombre: "Barra superior",
    descripcion: "La franja de arriba y lo que se despliega al pulsar sus iconos.",
    slugs: ["battery_panel", "network_panel", "language_panel", "music_panel", "volume_panel", "volume_hud", "update_card", "background_panel", "control_center_panel"],
  },
  {
    nombre: "Apps y búsqueda",
    descripcion: "Para encontrar y abrir aplicaciones.",
    slugs: ["app_tile", "spotlight"],
  },
  {
    nombre: "Flotantes",
    descripcion: "Aparecen por encima del resto cuando hacen falta.",
    slugs: ["alert", "sheet", "notification", "tooltip", "menu_panel", "dropdown_menu", "preview_card", "popover"],
  },
  {
    nombre: "Piezas de ventanas",
    descripcion: "Para construir ventanas de ajustes, instalación y actualización.",
    slugs: ["page_header", "dropdown_list", "date_picker", "wheel_picker", "window", "sidebar", "table", "stepper", "disclosure", "color_well", "combo_box", "gradual_blur"],
  },
]

// Recorrido de los datos en una aplicación.
export const flujo = ["Tu aplicación", "Componente", "Piezas", "Renderizador", "Pantalla"]

export const piezas = [
  { nombre: "Núcleo", conoce: "La escena, el tema, los iconos y los modelos de datos.", ignora: "El código de los componentes y tu aplicación." },
  { nombre: "Componente", conoce: "El núcleo y los datos que le pasas.", ignora: "Tu aplicación y quién lo dibuja." },
  { nombre: "Renderizador", conoce: "La escena y el tema.", ignora: "Qué componente está pintando." },
  { nombre: "Tu aplicación", conoce: "Los componentes que usa: guarda el estado y los conecta.", ignora: "Cómo calculan sus formas y medidas." },
]

export const ejemploProyecto = `use dokka_ui::scene::{Panel, Rect};
use dokka_ui::switch::{SwitchProps, switch_panels, switch_touch};

const FILA: Rect = Rect { x: 0.0, y: 0.0, width: 320.0, height: 44.0 };

/// El estado vive en tu aplicación, no en el componente.
pub struct Ajustes {
    pub wifi: bool,
}

impl Ajustes {
    pub fn dibujar(&self) -> [Panel; 2] {
        let tema = dokka_ui::theme::light();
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
  { nombre: "Proyectos nuevos o en marcha", descripcion: "Se añade como una dependencia, sin reorganizar tu código." },
  { nombre: "Escritorio o navegador", descripcion: "Los componentes no dependen de un sistema operativo y compilan a WebAssembly. El tema usa Segoe UI; fuera de Windows, tu renderizador elige la fuente." },
  { nombre: "Tu propio dibujo", descripcion: "Los componentes devuelven datos simples, que puedes traducir al renderizador que ya uses." },
  { nombre: "Tus colores", descripcion: "Incluye un tema claro; cambia sus colores sin tocar el código de ningún componente." },
  { nombre: "Solo lo que necesitas", descripcion: "Un interruptor suelto o los paneles completos: usas solo lo que importas." },
]

export const ejemploTema = `use dokka_ui::scene::{Color, Panel, Rect};
use dokka_ui::switch::{SwitchProps, switch_panels, switch_touch};

pub fn interruptor_violeta(fila: Rect) -> [Panel; 2] {
    let mut tema = dokka_ui::theme::light();
    tema.settings.switch_on = Color::rgba(139, 92, 246, 255);
    switch_panels(&tema, switch_touch(fila), &SwitchProps { on: true })
}`


export const motorLiquido = [
  { nombre: "hover", descripcion: "El cursor entra o sale: la pieza se enciende un poco." },
  { nombre: "press", descripcion: "Se pulsa: crece y se ilumina mientras se mantiene." },
  { nombre: "drag", descripcion: "El cursor se mueve con el botón pulsado: la pieza lo sigue unos píxeles y se estira." },
  { nombre: "release", descripcion: "Se suelta: vuelve rebotando. Devuelve true si cuenta como clic." },
  { nombre: "tick", descripcion: "Avanza un fotograma. Devuelve true mientras haga falta otro." },
  { nombre: "apply", descripcion: "Mueve y deforma el panel; apply_icon y apply_text llevan lo de dentro." },
  { nombre: "glass", descripcion: "Da al panel el tinte y el filo de luz del cristal." },
  { nombre: "reduced_motion", descripcion: "Quita rebote, crecimiento y arrastre para quien pide menos movimiento." },
  { nombre: "Bud", descripcion: "Aparte de Liquid: deja salir gotas de una cápsula, unidas por cuellos que se rompen (set_open, tick y budding). Espera 2 segundos antes de salir. Lo usa el buscador con sus accesos." },
  { nombre: "Lens", descripcion: "El tirador se hincha en una lente de cristal y cruza así (press, drag, release, tick). Lo usa el interruptor." },
  { nombre: "Swell", descripcion: "El tirador se abre en lente mientras se mantiene (press, release, tick y lens_panel). Lo usa el deslizador." },
  { nombre: "Unfold", descripcion: "Un botón se despliega en una tarjeta flotante y vuelve a plegarse (set, frame, content y tick). Lo usa el selector de fecha." },
  { nombre: "fuse", descripcion: "Fusión de fluido: las formas que se acercan se hinchan una hacia la otra, se unen en un solo contorno liso y se separan (fuse, fluid_blend y Liquid::flex). Lo usa el centro de control." },
  { nombre: "Glide", descripcion: "Lleva un valor hasta otro frenando, sin rebote (set_target, tick, value). Lo usan el buscador al crecer y encogerse y las piezas que se despliegan, como Disclosure." },
  { nombre: "Bounce", descripcion: "Lleva un valor hasta otro pasándose un poco y volviendo (set_target, tick, value). Lo usa el indicador de volumen al salir del borde." },
]

