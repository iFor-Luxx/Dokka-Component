// Catálogo escrito a mano hasta que exista el registry (JSON) que generará la herramienta de Rust.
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
  /** Muestra la insignia "Nuevo"; se quita en la siguiente tanda. */
  nuevo?: boolean
  /** Ruta de la demo interactiva (el componente real en WASM), si ya existe. */
  demo?: string
  /** Estilos que ofrece la demo, si tiene más de uno (el primero es el inicial). */
  estilos?: { id: string; nombre: string }[]
  props: Prop[]
}

const demo = (slug: string) => `/demos/${slug}/index.html`

export const componentes: Componente[] = [
  { slug: "button", nombre: "Button", descripcion: "Botón en forma de píldora: principal, secundario o destructivo.", disponible: true, nuevo: true, demo: demo("button"), estilos: [{ id: "principal", nombre: "Principal" }, { id: "secundario", nombre: "Secundario" }, { id: "peligro", nombre: "Peligro" }], props: [] },
  { slug: "round_button", nombre: "Round Button", descripcion: "Botón redondo para cerrar o volver.", disponible: true, nuevo: true, demo: demo("round_button"), props: [] },
  { slug: "link", nombre: "Link", descripcion: "Enlace discreto para la acción menos importante.", disponible: true, nuevo: true, demo: demo("link"), props: [] },
  { slug: "progress_bar", nombre: "Progress Bar", descripcion: "Barra de progreso fina.", disponible: true, nuevo: true, demo: demo("progress_bar"), props: [] },
  { slug: "status_badge", nombre: "Status Badge", descripcion: "Insignia de correcto o de aviso.", disponible: true, nuevo: true, demo: demo("status_badge"), props: [] },
  { slug: "dock", nombre: "Dock", descripcion: "Barra de apps con lupa, puntos, separador y etiquetas.", disponible: true, nuevo: true, demo: demo("dock"), props: [] },
  { slug: "dock_icon", nombre: "Dock Icon", descripcion: "Icono de una app en el dock.", disponible: true, nuevo: true, demo: demo("dock_icon"), props: [] },
  { slug: "running_dot", nombre: "Running Dot", descripcion: "Punto de app abierta.", disponible: true, nuevo: true, demo: demo("running_dot"), props: [] },
  { slug: "dock_separator", nombre: "Dock Separator", descripcion: "Línea que separa grupos en el dock.", disponible: true, nuevo: true, demo: demo("dock_separator"), props: [] },
  { slug: "window_thumbnail", nombre: "Window Thumbnail", descripcion: "Miniatura de una ventana minimizada.", disponible: true, nuevo: true, demo: demo("window_thumbnail"), props: [] },
  { slug: "home_line", nombre: "Home Line", descripcion: "Línea que queda al ocultarse el dock.", disponible: true, nuevo: true, demo: demo("home_line"), props: [] },
  { slug: "storage_bar", nombre: "Storage Bar", descripcion: "Barra de almacenamiento por categorías.", disponible: true, nuevo: true, demo: demo("storage_bar"), props: [] },
  { slug: "menubar", nombre: "Menubar", descripcion: "Barra superior con menú, iconos de estado y hora.", disponible: true, nuevo: true, demo: demo("menubar"), props: [] },
  { slug: "menubar_menu", nombre: "Menubar Menu", descripcion: "Logo del menú y nombre de la app.", disponible: true, nuevo: true, demo: demo("menubar_menu"), props: [] },
  { slug: "menubar_item", nombre: "Menubar Item", descripcion: "Icono de estado de la barra superior.", disponible: true, nuevo: true, demo: demo("menubar_item"), props: [] },
  { slug: "menubar_clock", nombre: "Menubar Clock", descripcion: "Hora de la barra superior.", disponible: true, nuevo: true, demo: demo("menubar_clock"), props: [] },
  { slug: "menubar_language", nombre: "Menubar Language", descripcion: "Código del idioma en la barra superior.", disponible: true, nuevo: true, demo: demo("menubar_language"), props: [] },
  { slug: "menubar_battery", nombre: "Menubar Battery", descripcion: "Batería de la barra, con porcentaje.", disponible: true, nuevo: true, demo: demo("menubar_battery"), props: [] },
  { slug: "menubar_update", nombre: "Menubar Update", descripcion: "Aviso de actualización en la barra.", disponible: true, nuevo: true, demo: demo("menubar_update"), props: [] },
  { slug: "update_window", nombre: "Update Window", descripcion: "Ventana de actualización: novedades, descarga, al día y error.", disponible: true, nuevo: true, demo: demo("update_window"), estilos: [{ id: "novedades", nombre: "Novedades" }, { id: "buscando", nombre: "Buscando" }, { id: "descarga", nombre: "Descarga" }, { id: "instalando", nombre: "Instalando" }, { id: "al-dia", nombre: "Al día" }, { id: "error", nombre: "Error" }], props: [] },
  { slug: "setup_wizard", nombre: "Setup Wizard", descripcion: "Asistente de instalación: bienvenida, opciones, progreso y final.", disponible: true, nuevo: true, demo: demo("setup_wizard"), estilos: [{ id: "bienvenida", nombre: "Bienvenida" }, { id: "opciones", nombre: "Opciones" }, { id: "instalando", nombre: "Instalando" }, { id: "listo", nombre: "Listo" }, { id: "error", nombre: "Error" }, { id: "desinstalar", nombre: "Desinstalar" }], props: [] },
  { slug: "window_footer", nombre: "Window Footer", descripcion: "Pie de ventana con aviso y botones.", disponible: true, nuevo: true, demo: demo("window_footer"), props: [] },
  { slug: "release_notes", nombre: "Release Notes", descripcion: "Tarjeta de novedades con desplazamiento.", disponible: true, nuevo: true, demo: demo("release_notes"), props: [] },
  { slug: "option_card", nombre: "Option Card", descripcion: "Tarjeta de opciones con interruptores.", disponible: true, nuevo: true, demo: demo("option_card"), props: [] },
  { slug: "checkbox", nombre: "Checkbox", descripcion: "Casilla de verificación con texto.", disponible: true, nuevo: true, demo: demo("checkbox"), props: [] },
  { slug: "tag", nombre: "Tag", descripcion: "Etiqueta pequeña de aviso.", disponible: true, nuevo: true, demo: demo("tag"), props: [] },
  { slug: "app_mark", nombre: "App Mark", descripcion: "Azulejo grande de la aplicación.", disponible: true, nuevo: true, demo: demo("app_mark"), props: [] },
  { slug: "logo_slot", nombre: "Logo Slot", descripcion: "Hueco para tu logo.", disponible: true, nuevo: true, demo: demo("logo_slot"), props: [] },
  { slug: "title_block", nombre: "Title Block", descripcion: "Título grande con subtítulo.", disponible: true, nuevo: true, demo: demo("title_block"), props: [] },
  { slug: "settings_window", nombre: "Settings Window", descripcion: "Ventana de ajustes completa: lista lateral, buscador y ocho páginas.", disponible: true, nuevo: true, demo: demo("settings_window"), estilos: [{ id: "general", nombre: "General" }, { id: "dock", nombre: "Dock" }, { id: "barra", nombre: "Barra superior" }, { id: "acerca", nombre: "Acerca de" }, { id: "actualizacion", nombre: "Actualización" }, { id: "almacenamiento", nombre: "Almacenamiento" }, { id: "fecha", nombre: "Fecha y hora" }, { id: "idioma", nombre: "Idioma" }], props: [] },
  { slug: "page_header", nombre: "Page Header", descripcion: "Cabecera de página con icono, título y ayuda.", disponible: true, nuevo: true, demo: demo("page_header"), props: [] },
  { slug: "navigation_list", nombre: "Navigation List", descripcion: "Filas con icono y flecha que abren otra página.", disponible: true, nuevo: true, demo: demo("navigation_list"), props: [] },
  { slug: "value_list", nombre: "Value List", descripcion: "Filas con nombre y valor, con icono opcional.", disponible: true, nuevo: true, demo: demo("value_list"), props: [] },
  { slug: "dropdown_list", nombre: "Dropdown List", descripcion: "Casilla que despliega una lista de opciones.", disponible: true, nuevo: true, demo: demo("dropdown_list"), props: [] },
  { slug: "inline_editor", nombre: "Inline Editor", descripcion: "Casilla editable con Aplicar y Cancelar.", disponible: true, nuevo: true, demo: demo("inline_editor"), props: [] },
  { slug: "date_stepper", nombre: "Date Stepper", descripcion: "Fecha y hora editables con botones de más y menos.", disponible: true, nuevo: true, demo: demo("date_stepper"), props: [] },
  { slug: "reorder_list", nombre: "Reorder List", descripcion: "Lista que se ordena arrastrando, con interruptores.", disponible: true, nuevo: true, demo: demo("reorder_list"), props: [] },
  { slug: "action_button", nombre: "Action Button", descripcion: "Botón discreto de una página de ajustes.", disponible: true, nuevo: true, demo: demo("action_button"), props: [] },
  { slug: "computer_art", nombre: "Computer Art", descripcion: "Dibujo de un equipo de sobremesa o portátil.", disponible: true, nuevo: true, demo: demo("computer_art"), props: [] },
  { slug: "switch", nombre: "Switch", descripcion: "Interruptor de encendido y apagado.", disponible: true, demo: demo("switch"), props: [] },
  { slug: "slider", nombre: "Slider", descripcion: "Deslizador con marca opcional del valor de fábrica.", disponible: true, demo: demo("slider"), props: [] },
  { slug: "segmented_control", nombre: "Segmented Control", descripcion: "Selector de una opción entre varias.", disponible: true, demo: demo("segmented_control"), props: [] },
  { slug: "page_dots", nombre: "Page Dots", descripcion: "Puntos para indicar y cambiar de página.", disponible: true, demo: demo("page_dots"), props: [] },
  { slug: "nav_pill", nombre: "Nav Pill", descripcion: "Botones de anterior y siguiente en una cápsula.", disponible: true, demo: demo("nav_pill"), props: [] },
  { slug: "window_controls", nombre: "Window Controls", descripcion: "Botones de cerrar, minimizar y ampliar la ventana.", disponible: true, demo: demo("window_controls"), props: [] },
  { slug: "tooltip", nombre: "Tooltip", descripcion: "Etiqueta flotante con una punta hacia lo que describe.", disponible: true, demo: demo("tooltip"), props: [] },
  { slug: "battery_panel", nombre: "Battery Panel", descripcion: "Batería de tus dispositivos, en lista o en anillos.", disponible: true, demo: demo("battery_panel"), estilos: [{ id: "lista", nombre: "Lista" }, { id: "anillos", nombre: "Anillos" }], props: [] },
  { slug: "network_panel", nombre: "Network Panel", descripcion: "Estado de la conexión, VPN y acceso a los ajustes.", disponible: true, demo: demo("network_panel"), estilos: [{ id: "wifi", nombre: "Wi-Fi" }, { id: "ethernet", nombre: "Ethernet" }, { id: "sin_conexion", nombre: "Sin conexión" }], props: [] },
  { slug: "language_panel", nombre: "Language Panel", descripcion: "Lista para cambiar de idioma.", disponible: true, demo: demo("language_panel"), props: [] },
  { slug: "music_panel", nombre: "Music Panel", descripcion: "Carátula, título y controles de la canción.", disponible: true, demo: demo("music_panel"), props: [] },
  { slug: "volume_panel", nombre: "Volume Panel", descripcion: "Volumen, silencio y salida de audio.", disponible: true, demo: demo("volume_panel"), props: [] },
  { slug: "update_card", nombre: "Update Card", descripcion: "Aviso de una nueva versión, para instalar o dejar para luego.", disponible: true, demo: demo("update_card"), estilos: [{ id: "estable", nombre: "Estable" }, { id: "prueba", nombre: "Prueba" }], props: [] },
  { slug: "background_panel", nombre: "Background Panel", descripcion: "Apps abiertas en segundo plano.", disponible: true, demo: demo("background_panel"), props: [] },
  { slug: "app_tile", nombre: "App Tile", descripcion: "Convierte cualquier icono en una baldosa cuadrada.", disponible: true, demo: demo("app_tile"), estilos: [{ id: "silueta", nombre: "Silueta" }, { id: "cuadrado", nombre: "Cuadrado" }], props: [] },
  { slug: "app_grid", nombre: "App Grid", descripcion: "Cuadrícula de apps a pantalla completa.", disponible: true, demo: demo("app_grid"), props: [] },
  { slug: "calendar_panel", nombre: "Calendar Panel", descripcion: "Calendario del mes con navegación.", disponible: true, demo: demo("calendar_panel"), props: [] },
  { slug: "control_center_panel", nombre: "Control Center Panel", descripcion: "Centro de control con red, música, brillo y sonido.", disponible: true, demo: demo("control_center_panel"), props: [] },
  { slug: "control_gallery", nombre: "Control Gallery", descripcion: "Ventana para elegir los controles del centro de control.", disponible: true, demo: demo("control_gallery"), props: [] },
  { slug: "gradual_blur", nombre: "Gradual Blur", descripcion: "Desenfoque progresivo en el borde de una lista o cabecera.", disponible: true, demo: demo("gradual_blur"), props: [] },
  { slug: "menu_panel", nombre: "Menu Panel", descripcion: "Menú contextual con submenús.", disponible: true, demo: demo("menu_panel"), props: [] },
  { slug: "popup_panel", nombre: "Popup Panel", descripcion: "Fondo de los paneles flotantes y su colocación.", disponible: true, demo: demo("popup_panel"), props: [] },
  { slug: "preview_card", nombre: "Preview Card", descripcion: "Miniaturas de las ventanas abiertas de una app.", disponible: true, demo: demo("preview_card"), props: [] },
  { slug: "search_field", nombre: "Search Field", descripcion: "Casilla de búsqueda.", disponible: true, demo: demo("search_field"), props: [] },
  { slug: "search_panel", nombre: "Search Panel", descripcion: "Buscador con resultados, tipo Spotlight.", disponible: true, demo: demo("search_panel"), props: [] },
  { slug: "settings_group", nombre: "Settings Group", descripcion: "Tarjeta de filas para una pantalla de ajustes.", disponible: true, demo: demo("settings_group"), props: [] },
  { slug: "settings_list", nombre: "Settings List", descripcion: "Barra lateral de una ventana de ajustes.", disponible: true, demo: demo("settings_list"), props: [] },
]
