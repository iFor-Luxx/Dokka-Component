// Textos generales del sitio y de sus secciones.

export const creditos = [
  { texto: "Hecho por", nombre: "iFor-Luxx", href: "https://github.com/iFor-Luxx" },
  { texto: "Código fuente en", nombre: "GitHub", href: "https://github.com/iFor-Luxx/Dokka-Component" },
]

export const glosario = [
  { nombre: "Componente", descripcion: "Una pieza de interfaz: un interruptor, un panel de batería, un buscador." },
  { nombre: "Rust", descripcion: "El lenguaje de programación en el que está escrito todo." },
  { nombre: "Crate", descripcion: "Un paquete de Rust. Cada componente es un crate independiente." },
  { nombre: "Escena", descripcion: "La lista de lo que hay que dibujar: rectángulos redondeados, textos, iconos y sus colores." },
  { nombre: "Renderizador", descripcion: "El código que convierte esa lista en píxeles en la pantalla." },
  { nombre: "Demo", descripcion: "La vista previa interactiva de cada componente." },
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

export const carpetas = [
  { nombre: "core/", descripcion: "Las cuatro bases que comparten todos los componentes." },
  { nombre: "components/", descripcion: "Un crate por componente. Es lo que te llevas a tu proyecto." },
  { nombre: "render/", descripcion: "El renderizador para web que usan las vistas previas." },
  { nombre: "demos/", descripcion: "Un programa pequeño por componente que lo muestra y lo hace interactivo." },
  { nombre: "src/ y public/", descripcion: "Este sitio web." },
]

export const nucleo = [
  { nombre: "dokka-scene", descripcion: "Los tipos con los que se describe un dibujo: rectángulo, panel, texto, icono, color y escena." },
  { nombre: "dokka-theme", descripcion: "Los colores, la tipografía y las medidas. Cambiar el aspecto empieza aquí." },
  { nombre: "dokka-model", descripcion: "Los datos que reciben algunos paneles: estado de la red, volumen, batería o canción." },
  { nombre: "dokka-icons", descripcion: "Los iconos, dibujados con formas. Los de interfaz salen de Lucide." },
]

export const recorrido = [
  { nombre: "1. Reúnes datos", descripcion: "Tu aplicación averigua lo que hay que mostrar, por ejemplo si el interruptor está encendido." },
  { nombre: "2. Eliges el sitio", descripcion: "Le das al componente el rectángulo donde debe aparecer." },
  { nombre: "3. Pides el dibujo", descripcion: "El componente devuelve paneles, textos e iconos. Aún no se dibuja nada." },
  { nombre: "4. Lo pintas", descripcion: "Tu renderizador recorre esa lista y la dibuja." },
  { nombre: "5. Llega un clic", descripcion: "Preguntas qué hay en ese punto, cambias tus datos y vuelves al paso 3." },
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

/// Dibuja el interruptor dentro de una fila de ajustes.
pub fn dibujar(encendido: bool) -> [Panel; 2] {
    // Colores y medidas del tema.
    let tema = dokka_theme::light();
    // La fila donde va; el interruptor se alinea a su derecha.
    let fila = Rect { x: 0.0, y: 0.0, width: 320.0, height: 44.0 };
    let zona = switch_touch(fila);
    // Devuelve dos paneles: la pista y el tirador. Tu renderizador los dibuja.
    switch_panels(&tema, zona, &SwitchProps { on: encendido })
}

/// Al hacer clic, cambia el estado si el punto cae sobre el interruptor.
pub fn al_pulsar(encendido: &mut bool, x: f32, y: f32) {
    let zona = switch_touch(Rect { x: 0.0, y: 0.0, width: 320.0, height: 44.0 });
    let dentro = x >= zona.x && x < zona.x + zona.width
        && y >= zona.y && y < zona.y + zona.height;
    if dentro {
        *encendido = !*encendido;
    }
}`
