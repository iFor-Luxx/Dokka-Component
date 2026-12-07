// Datos de marcador de posición. Se reemplazarán por el registry (JSON) que
// generará la herramienta de Rust cuando existan los componentes reales.
// Añadir un componente = añadir una entrada aquí; su página se genera sola.

export type Prop = {
  nombre: string
  tipo: string
  porDefecto: string
  descripcion: string
}

export type Componente = {
  slug: string
  nombre: string
  descripcion: string
  disponible: boolean
  /** Ruta de la demo interactiva (el componente real en WASM), si ya existe. */
  demo?: string
  /** Estilos que ofrece la demo, si tiene más de uno (el primero es el inicial). */
  estilos?: { id: string; nombre: string }[]
  props: Prop[]
}

const demo = (slug: string) => `/demos/${slug}/index.html`

export const componentes: Componente[] = [
  { slug: "switch", nombre: "Switch", descripcion: "Interruptor de dos estados.", disponible: true, demo: demo("switch"), props: [] },
  { slug: "slider", nombre: "Slider", descripcion: "Deslizador con marca de valor de fábrica.", disponible: true, demo: demo("slider"), props: [] },
  { slug: "segmented_control", nombre: "Segmented Control", descripcion: "Control segmentado de opciones excluyentes.", disponible: true, demo: demo("segmented_control"), props: [] },
  { slug: "page_dots", nombre: "Page Dots", descripcion: "Puntos de página del Launchpad.", disponible: true, demo: demo("page_dots"), props: [] },
  { slug: "nav_pill", nombre: "Nav Pill", descripcion: "Píldora de navegación anterior / siguiente.", disponible: true, demo: demo("nav_pill"), props: [] },
  { slug: "window_controls", nombre: "Window Controls", descripcion: "Semáforos de la ventana.", disponible: true, demo: demo("window_controls"), props: [] },
  { slug: "tooltip", nombre: "Tooltip", descripcion: "Etiqueta flotante de cristal con punta.", disponible: true, demo: demo("tooltip"), props: [] },
  { slug: "battery_panel", nombre: "Battery Panel", descripcion: "Panel de batería en lista o anillos.", disponible: true, demo: demo("battery_panel"), estilos: [{ id: "lista", nombre: "Lista" }, { id: "anillos", nombre: "Anillos" }], props: [] },
  { slug: "network_panel", nombre: "Network Panel", descripcion: "Panel de red con VPN y ajustes.", disponible: true, demo: demo("network_panel"), estilos: [{ id: "wifi", nombre: "Wi-Fi" }, { id: "ethernet", nombre: "Ethernet" }, { id: "sin_conexion", nombre: "Sin conexión" }], props: [] },
  { slug: "language_panel", nombre: "Language Panel", descripcion: "Panel para elegir el idioma.", disponible: true, demo: demo("language_panel"), props: [] },
  { slug: "music_panel", nombre: "Music Panel", descripcion: "Reproductor con anterior, pausa y siguiente.", disponible: true, demo: demo("music_panel"), props: [] },
  { slug: "volume_panel", nombre: "Volume Panel", descripcion: "Volumen, silencio y salida de audio.", disponible: true, demo: demo("volume_panel"), props: [] },
  { slug: "update_card", nombre: "Update Card", descripcion: "Tarjeta de actualización disponible.", disponible: true, demo: demo("update_card"), estilos: [{ id: "estable", nombre: "Estable" }, { id: "prueba", nombre: "Prueba" }], props: [] },
  { slug: "background_panel", nombre: "Background Panel", descripcion: "Apps en segundo plano.", disponible: true, demo: demo("background_panel"), props: [] },
  { slug: "app_tile", nombre: "App Tile", descripcion: "Baldosa uniforme de app: el icono sobre un cuadrado con sus colores.", disponible: true, demo: demo("app_tile"), estilos: [{ id: "silueta", nombre: "Silueta" }, { id: "cuadrado", nombre: "Cuadrado" }], props: [] },
  { slug: "app_grid", nombre: "App Grid", descripcion: "Cuadrícula de apps del Launchpad.", disponible: true, demo: demo("app_grid"), props: [] },
  { slug: "calendar_panel", nombre: "Calendar Panel", descripcion: "Calendario mensual.", disponible: true, demo: demo("calendar_panel"), props: [] },
  { slug: "control_center_panel", nombre: "Control Center Panel", descripcion: "Centro de control.", disponible: true, demo: demo("control_center_panel"), props: [] },
  { slug: "control_gallery", nombre: "Control Gallery", descripcion: "Galería de controles.", disponible: true, demo: demo("control_gallery"), props: [] },
  { slug: "gradual_blur", nombre: "Gradual Blur", descripcion: "Desenfoque gradual de borde.", disponible: true, demo: demo("gradual_blur"), props: [] },
  { slug: "menu_panel", nombre: "Menu Panel", descripcion: "Menú con submenús.", disponible: true, demo: demo("menu_panel"), props: [] },
  { slug: "popup_panel", nombre: "Popup Panel", descripcion: "Panel emergente base.", disponible: true, demo: demo("popup_panel"), props: [] },
  { slug: "preview_card", nombre: "Preview Card", descripcion: "Vista previa de ventana.", disponible: true, demo: demo("preview_card"), props: [] },
  { slug: "search_field", nombre: "Search Field", descripcion: "Campo de búsqueda.", disponible: true, demo: demo("search_field"), props: [] },
  { slug: "search_panel", nombre: "Search Panel", descripcion: "Panel de búsqueda.", disponible: true, demo: demo("search_panel"), props: [] },
  { slug: "settings_group", nombre: "Settings Group", descripcion: "Tarjeta de filas de ajustes.", disponible: true, demo: demo("settings_group"), props: [] },
  { slug: "settings_list", nombre: "Settings List", descripcion: "Lista lateral de ajustes.", disponible: true, demo: demo("settings_list"), props: [] },
]
