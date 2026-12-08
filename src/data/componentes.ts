// Catálogo escrito a mano hasta que exista el registry (JSON) que generará la herramienta de Rust.
// Añadir un componente = añadir una entrada aquí; su página se genera sola.

export type Prop = {
  nombre: string
  tipo: string
  porDefecto: string
  descripcion: string
}

export type Ajuste = {
  nombre: string
  opciones: { id: string; nombre: string }[]
  /** Solo se muestra mientras esté elegido ese botón de otro grupo. */
  visibleCon?: string
  /** Se esconde mientras esté elegido ese botón de otro grupo. */
  ocultoCon?: string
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
  /** Más grupos de botones, independientes entre sí (el primero de cada uno es el inicial). */
  ajustes?: Ajuste[]
  props: Prop[]
}

const demo = (slug: string) => `/demos/${slug}/index.html`

const ajustesWidget: Ajuste[] = [
  { nombre: "Tamaño", ocultoCon: "todos", opciones: [{ id: "pequeno", nombre: "Pequeño" }, { id: "mediano", nombre: "Mediano" }, { id: "grande", nombre: "Grande" }] },
  { nombre: "Estilo", opciones: [{ id: "color", nombre: "Color" }, { id: "claro", nombre: "Transparente" }, { id: "tintado", nombre: "Tintado" }] },
  { nombre: "Tinte", visibleCon: "tintado", opciones: [{ id: "morado", nombre: "Morado" }, { id: "azul", nombre: "Azul" }, { id: "verde", nombre: "Verde" }, { id: "naranja", nombre: "Naranja" }] },
]

export const componentes: Componente[] = [
  { slug: "widgets", nombre: "Widgets", descripcion: "Widgets de escritorio: calendario, reloj, baterías, tiempo, música y recordatorios, en tres tamaños y tres estilos.", disponible: true, nuevo: true, demo: demo("widgets"), estilos: [{ id: "todos", nombre: "Todos" }, { id: "calendario", nombre: "Calendario" }, { id: "reloj", nombre: "Reloj" }, { id: "bateria", nombre: "Batería" }, { id: "tiempo", nombre: "Tiempo" }, { id: "musica", nombre: "Música" }, { id: "recordatorios", nombre: "Recordatorios" }], ajustes: ajustesWidget, props: [] },
  { slug: "button", nombre: "Button", descripcion: "Botón compacto (principal, secundario o destructivo), en píldora para avisos y redondo para cerrar o volver.", disponible: true, demo: demo("button"), estilos: [{ id: "button", nombre: "Button" }, { id: "round", nombre: "Round Button" }, { id: "alerta", nombre: "Alert Button" }], props: [] },
  { slug: "progress_bar", nombre: "Progress Bar", descripcion: "Progreso en barra, en aro y el indicador giratorio de macOS.", disponible: true, demo: demo("progress_bar"), estilos: [{ id: "barra", nombre: "Progress Bar" }, { id: "circular", nombre: "Circle Progress" }, { id: "macos", nombre: "macOS" }], props: [] },
  { slug: "dock", nombre: "Dock", descripcion: "Barra de apps con lupa, puntos, separador y etiquetas, y la línea que queda al ocultarse.", disponible: true, demo: demo("dock"), estilos: [{ id: "dock", nombre: "Dock" }, { id: "linea", nombre: "Home Line" }], props: [] },
  { slug: "storage_bar", nombre: "Storage Bar", descripcion: "Almacenamiento de un disco: espacio usado, barra por categorías y leyenda.", disponible: true, demo: demo("storage_bar"), props: [] },
  { slug: "menubar", nombre: "Menubar", descripcion: "Barra superior con menú, iconos de estado y hora.", disponible: true, demo: demo("menubar"), props: [] },
  { slug: "update_window", nombre: "Update Window", descripcion: "Ventana de actualización: novedades, descarga, al día y error.", disponible: true, demo: demo("update_window"), estilos: [{ id: "novedades", nombre: "Novedades" }, { id: "buscando", nombre: "Buscando" }, { id: "descarga", nombre: "Descarga" }, { id: "instalando", nombre: "Instalando" }, { id: "al-dia", nombre: "Al día" }, { id: "error", nombre: "Error" }], props: [] },
  { slug: "setup_wizard", nombre: "Setup Wizard", descripcion: "Asistente de instalación: bienvenida, opciones, progreso y final.", disponible: true, demo: demo("setup_wizard"), estilos: [{ id: "bienvenida", nombre: "Bienvenida" }, { id: "opciones", nombre: "Opciones" }, { id: "instalando", nombre: "Instalando" }, { id: "listo", nombre: "Listo" }, { id: "error", nombre: "Error" }, { id: "desinstalar", nombre: "Desinstalar" }], props: [] },
  { slug: "checkbox", nombre: "Checkbox", descripcion: "Casilla de verificación con texto.", disponible: true, demo: demo("checkbox"), props: [] },
  { slug: "tag", nombre: "Tag", descripcion: "Etiqueta pequeña de aviso.", disponible: true, demo: demo("tag"), props: [] },
  { slug: "logo_slot", nombre: "Logo Slot", descripcion: "Hueco para tu logo.", disponible: true, demo: demo("logo_slot"), props: [] },
  { slug: "title_block", nombre: "Title Block", descripcion: "Título grande con subtítulo.", disponible: true, demo: demo("title_block"), props: [] },
  { slug: "settings_window", nombre: "Settings Window", descripcion: "Ventana de ajustes completa: lista lateral, buscador y ocho páginas.", disponible: true, demo: demo("settings_window"), props: [] },
  { slug: "page_header", nombre: "Page Header", descripcion: "Cabecera de página con icono, título y ayuda.", disponible: true, demo: demo("page_header"), props: [] },
  { slug: "navigation_list", nombre: "Navigation List", descripcion: "Filas con icono y flecha que abren otra página.", disponible: true, demo: demo("navigation_list"), props: [] },
  { slug: "value_list", nombre: "Value List", descripcion: "Filas con nombre y valor, con icono opcional.", disponible: true, demo: demo("value_list"), props: [] },
  { slug: "dropdown_list", nombre: "Dropdown List", descripcion: "Casilla que despliega una lista de opciones.", disponible: true, demo: demo("dropdown_list"), props: [] },
  { slug: "dropdown_menu", nombre: "Dropdown Menu", descripcion: "Un botón que se convierte en una lista corta de acciones.", disponible: true, nuevo: true, demo: demo("dropdown_menu"), estilos: [{ id: "iconos", nombre: "Con iconos" }, { id: "compacto", nombre: "Compacto" }], props: [] },
  { slug: "inline_editor", nombre: "Inline Editor", descripcion: "Casilla editable con Aplicar y Cancelar.", disponible: true, demo: demo("inline_editor"), props: [] },
  { slug: "date_stepper", nombre: "Date Stepper", descripcion: "Fecha y hora al estilo macOS: se elige un número y se cambia con las flechas o el teclado.", disponible: true, demo: demo("date_stepper"), props: [] },
  { slug: "date_picker", nombre: "Date Picker", descripcion: "Fecha y hora: calendario que se despliega, calendario en la fila o ruedas.", disponible: true, demo: demo("date_picker"), estilos: [{ id: "compacto", nombre: "Compacto" }, { id: "linea", nombre: "En línea" }, { id: "hora", nombre: "Hora" }], props: [] },
  { slug: "wheel_picker", nombre: "Wheel Picker", descripcion: "Ruedas que se arrastran, se lanzan y caen en una opción.", disponible: true, demo: demo("wheel_picker"), estilos: [{ id: "hora", nombre: "Hora" }, { id: "fecha", nombre: "Fecha y hora" }], props: [] },
  { slug: "reorder_list", nombre: "Reorder List", descripcion: "Lista que se ordena arrastrando, con interruptores.", disponible: true, demo: demo("reorder_list"), props: [] },
  { slug: "computer_art", nombre: "Computer Art", descripcion: "Dibujo de un equipo de sobremesa o portátil.", disponible: true, demo: demo("computer_art"), props: [] },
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
  { slug: "volume_hud", nombre: "Volume HUD", descripcion: "Indicador de volumen en tres estilos: Golden Gate, clásico y iPhone, que brota del borde de la pantalla.", disponible: true, nuevo: true, demo: demo("volume_hud"), estilos: [{ id: "golden", nombre: "Golden Gate" }, { id: "clasico", nombre: "Clásico" }, { id: "iphone", nombre: "iPhone" }], props: [] },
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
  { slug: "search_field", nombre: "Search Field", descripcion: "Casilla de búsqueda.", disponible: true, demo: demo("search_field"), estilos: [{ id: "ajustes", nombre: "Ajustes" }, { id: "launchpad", nombre: "Launchpad" }], props: [] },
  { slug: "search_panel", nombre: "Search Panel", descripcion: "Buscador tipo Spotlight: barra, accesos rápidos y resultados con filtros.", disponible: true, demo: demo("search_panel"), props: [] },
  { slug: "settings_group", nombre: "Settings Group", descripcion: "Tarjeta de filas para una pantalla de ajustes.", disponible: true, demo: demo("settings_group"), props: [] },
  { slug: "settings_list", nombre: "Settings List", descripcion: "Barra lateral de una ventana de ajustes.", disponible: true, demo: demo("settings_list"), props: [] },
]
