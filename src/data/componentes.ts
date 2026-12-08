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
  { slug: "widgets", nombre: "Widgets", descripcion: "Widgets de escritorio: calendario, reloj, baterías, tiempo, música y recordatorios, en tres tamaños y tres estilos.", disponible: true, demo: demo("widgets"), estilos: [{ id: "todos", nombre: "Todos" }, { id: "calendario", nombre: "Calendario" }, { id: "calendario", nombre: "Calendario" }, { id: "bateria", nombre: "Batería" }, { id: "tiempo", nombre: "Tiempo" }, { id: "musica", nombre: "Música" }, { id: "recordatorios", nombre: "Recordatorios" }], ajustes: ajustesWidget, props: [] },
  { slug: "button", nombre: "Button", descripcion: "Botón compacto (principal, secundario o destructivo), en píldora para avisos y redondo para cerrar o volver.", disponible: true, demo: demo("button"), estilos: [{ id: "button", nombre: "Button" }, { id: "round", nombre: "Round Button" }, { id: "alerta", nombre: "Alert Button" }], props: [] },
  { slug: "progress_bar", nombre: "Progress Bar", descripcion: "Progreso en barra, en aro y el indicador giratorio de macOS.", disponible: true, demo: demo("progress_bar"), estilos: [{ id: "barra", nombre: "Progress Bar" }, { id: "circular", nombre: "Circle Progress" }, { id: "macos", nombre: "macOS" }], props: [] },
  { slug: "dock", nombre: "Dock", descripcion: "Barra de apps con lupa, puntos, separador y etiquetas, y la línea que queda al ocultarse.", disponible: true, demo: demo("dock"), estilos: [{ id: "dock", nombre: "Dock" }, { id: "linea", nombre: "Home Line" }], props: [] },
  { slug: "storage_bar", nombre: "Storage Bar", descripcion: "Almacenamiento de un disco: espacio usado, barra por categorías y leyenda.", disponible: true, demo: demo("storage_bar"), props: [] },
  { slug: "menubar", nombre: "Menubar", descripcion: "Barra superior con el menú de la app, los iconos de estado y la hora; cada uno abre su panel.", disponible: true, demo: demo("menubar"), estilos: [{ id: "difuminado", nombre: "Difuminado" }, { id: "bloque", nombre: "Bloque" }], props: [] },
  { slug: "update_window", nombre: "Update Window", descripcion: "Ventana de actualización: novedades, descarga, al día y error.", disponible: true, demo: demo("update_window"), estilos: [{ id: "novedades", nombre: "Novedades" }, { id: "buscando", nombre: "Buscando" }, { id: "descarga", nombre: "Descarga" }, { id: "instalando", nombre: "Instalando" }, { id: "al-dia", nombre: "Al día" }, { id: "error", nombre: "Error" }], props: [] },
  { slug: "setup_wizard", nombre: "Setup Wizard", descripcion: "Asistente de instalación: bienvenida, opciones, progreso y final.", disponible: true, demo: demo("setup_wizard"), estilos: [{ id: "bienvenida", nombre: "Bienvenida" }, { id: "opciones", nombre: "Opciones" }, { id: "instalando", nombre: "Instalando" }, { id: "listo", nombre: "Listo" }, { id: "error", nombre: "Error" }, { id: "desinstalar", nombre: "Desinstalar" }], props: [] },
  { slug: "checkbox", nombre: "Checkbox", descripcion: "Casillas cuadradas y botones de opción circulares, como los de macOS.", disponible: true, demo: demo("checkbox"), estilos: [{ id: "cuadrado", nombre: "Cuadrado" }, { id: "circular", nombre: "Circular" }], props: [] },
  { slug: "combo_box", nombre: "Combo Box", descripcion: "Casilla donde se escribe lo que se quiera o se elige de una lista, con autocompletado.", disponible: true, nuevo: true, demo: demo("combo_box"), estilos: [{ id: "lista", nombre: "Lista" }, { id: "autocompletar", nombre: "Autocompletar" }], props: [] },
  { slug: "color_well", nombre: "Color Well", descripcion: "Casilla de color con muestras rápidas en un globo de cristal o la ventana de colores con rueda, deslizadores y lápices.", disponible: true, demo: demo("color_well"), estilos: [{ id: "muestras", nombre: "Muestras" }, { id: "selector", nombre: "Selector" }], props: [] },
  { slug: "disclosure", nombre: "Disclosure", descripcion: "Mostrar y ocultar detalles: triángulo con texto, botón de cristal que amplía un diálogo y grupos que se abren.", disponible: true, demo: demo("disclosure"), estilos: [{ id: "triangulo", nombre: "Triángulo" }, { id: "boton", nombre: "Botón" }, { id: "grupos", nombre: "Grupos" }], props: [] },
  { slug: "stepper", nombre: "Stepper", descripcion: "Cápsula pequeña que sube y baja un valor: de cristal, se deja jalar y repite al mantenerla.", disponible: true, demo: demo("stepper"), estilos: [{ id: "mac", nombre: "Mac" }, { id: "horizontal", nombre: "Horizontal" }], props: [] },
  { slug: "table", nombre: "Table", descripcion: "Lista agrupada en tarjetas y tabla de columnas que se ordenan y se ensanchan, también como árbol.", disponible: true, demo: demo("table"), estilos: [{ id: "agrupada", nombre: "Agrupada" }, { id: "columnas", nombre: "Columnas" }, { id: "arbol", nombre: "Árbol" }], props: [] },
  { slug: "tag", nombre: "Tag", descripcion: "Aviso con punto de color, fichas de destinatarios y contador de avisos.", disponible: true, demo: demo("tag"), estilos: [{ id: "aviso", nombre: "Aviso" }, { id: "ficha", nombre: "Ficha" }, { id: "contador", nombre: "Contador" }], props: [] },
  { slug: "settings_window", nombre: "Settings Window", descripcion: "Ventana de ajustes completa: lista lateral, buscador y ocho páginas.", disponible: true, demo: demo("settings_window"), props: [] },
  { slug: "page_header", nombre: "Page Header", descripcion: "Cabecera de página con icono, título y ayuda, que se puede cerrar.", disponible: true, demo: demo("page_header"), props: [] },
  { slug: "dropdown_list", nombre: "Dropdown List", descripcion: "Casilla con la opción elegida; el menú para cambiarla se abre encima.", disponible: true, demo: demo("dropdown_list"), props: [] },
  { slug: "dropdown_menu", nombre: "Dropdown Menu", descripcion: "Un botón que se convierte en una lista corta de acciones.", disponible: true, demo: demo("dropdown_menu"), estilos: [{ id: "iconos", nombre: "Con iconos" }, { id: "compacto", nombre: "Compacto" }], props: [] },
  { slug: "text_field", nombre: "Text Field", descripcion: "Campo de texto con ayuda, foco, selección y botón para borrar.", disponible: true, demo: demo("text_field"), props: [] },
  { slug: "date_picker", nombre: "Date Picker", descripcion: "Fecha y hora: calendario que se despliega, en la fila o desde el reloj, ruedas y campo con flechas.", disponible: true, demo: demo("date_picker"), estilos: [{ id: "compacto", nombre: "Compacto" }, { id: "linea", nombre: "En línea" }, { id: "calendario", nombre: "Calendario" }, { id: "hora", nombre: "Hora" }, { id: "campo", nombre: "Campo" }], props: [] },
  { slug: "wheel_picker", nombre: "Wheel Picker", descripcion: "Ruedas que se arrastran, se lanzan y caen en una opción.", disponible: true, demo: demo("wheel_picker"), estilos: [{ id: "hora", nombre: "Hora" }, { id: "fecha", nombre: "Fecha y hora" }], props: [] },
  { slug: "switch", nombre: "Switch", descripcion: "Interruptor de encendido y apagado.", disponible: true, demo: demo("switch"), props: [] },
  { slug: "slider", nombre: "Slider", descripcion: "Deslizador con marca opcional del valor de fábrica.", disponible: true, demo: demo("slider"), props: [] },
  { slug: "segmented_control", nombre: "Segmented Control", descripcion: "Pestañas o selector con una lente que se arrastra, y opciones de varias a la vez.", disponible: true, demo: demo("segmented_control"), estilos: [{ id: "pestanas", nombre: "Pestañas" }, { id: "relleno", nombre: "Relleno" }, { id: "varias", nombre: "Varias" }], props: [] },
  { slug: "page_dots", nombre: "Page Dots", descripcion: "Puntos para indicar y cambiar de página, con cápsula de cristal o gota líquida.", disponible: true, demo: demo("page_dots"), estilos: [{ id: "cristal", nombre: "Cristal" }, { id: "liquido", nombre: "Líquido" }], props: [] },
  { slug: "nav_pill", nombre: "Nav Pill", descripcion: "Botones de anterior y siguiente en una cápsula.", disponible: true, demo: demo("nav_pill"), props: [] },
  { slug: "window", nombre: "Window", descripcion: "La ventana de esquinas redondeadas donde va todo lo demás: semáforos, título, filo, sombra y estado inactivo.", disponible: true, demo: demo("window"), estilos: [{ id: "barra", nombre: "Con barra" }, { id: "titulo", nombre: "Solo título" }, { id: "panel", nombre: "Panel" }], ajustes: [{ nombre: "Esquina", opciones: [{ id: "tahoe", nombre: "Tahoe" }, { id: "golden", nombre: "Golden Gate" }] }], props: [] },
  { slug: "window_controls", nombre: "Window Controls", descripcion: "Botones de cerrar, minimizar y ampliar la ventana.", disponible: true, demo: demo("window_controls"), props: [] },
  { slug: "tooltip", nombre: "Tooltip", descripcion: "Ayuda al dejar el ratón quieto, consejo con cierre y la etiqueta con nombre del Dock.", disponible: true, demo: demo("tooltip"), estilos: [{ id: "ayuda", nombre: "Ayuda" }, { id: "consejo", nombre: "Consejo" }, { id: "dock", nombre: "Dock" }], props: [] },
  { slug: "battery_panel", nombre: "Battery Panel", descripcion: "Menú de batería con modos de energía y tus dispositivos, en lista o en anillos.", disponible: true, demo: demo("battery_panel"), estilos: [{ id: "lista", nombre: "Lista" }, { id: "anillos", nombre: "Anillos" }], props: [] },
  { slug: "network_panel", nombre: "Network Panel", descripcion: "Menú de red con Wi-Fi, punto de acceso, redes conocidas y VPN.", disponible: true, demo: demo("network_panel"), estilos: [{ id: "wifi", nombre: "Wi-Fi" }, { id: "ethernet", nombre: "Ethernet" }, { id: "sin_internet", nombre: "Sin internet" }], props: [] },
  { slug: "language_panel", nombre: "Language Panel", descripcion: "Lista para cambiar de idioma.", disponible: true, demo: demo("language_panel"), props: [] },
  { slug: "music_panel", nombre: "Music Panel", descripcion: "Reproductor en tres estilos: MiniPlayer, carátula grande y Centro de control.", disponible: true, demo: demo("music_panel"), estilos: [{ id: "mini", nombre: "MiniPlayer" }, { id: "caratula", nombre: "Carátula grande" }, { id: "centro", nombre: "Centro de control" }], props: [] },
  { slug: "volume_hud", nombre: "Volume HUD", descripcion: "Indicador de volumen en tres estilos: Golden Gate, clásico y iPhone, que brota del borde de la pantalla.", disponible: true, demo: demo("volume_hud"), estilos: [{ id: "golden", nombre: "Golden Gate" }, { id: "clasico", nombre: "Clásico" }, { id: "iphone", nombre: "iPhone" }], props: [] },
  { slug: "volume_panel", nombre: "Volume Panel", descripcion: "Volumen, silencio y salida de audio.", disponible: true, demo: demo("volume_panel"), props: [] },
  { slug: "update_card", nombre: "Update Card", descripcion: "Aviso de una nueva versión, para instalar o dejar para luego.", disponible: true, demo: demo("update_card"), estilos: [{ id: "estable", nombre: "Estable" }, { id: "prueba", nombre: "Prueba" }], props: [] },
  { slug: "background_panel", nombre: "Background Panel", descripcion: "Apps abiertas en segundo plano, para abrirlas o salir de ellas.", disponible: true, demo: demo("background_panel"), props: [] },
  { slug: "app_tile", nombre: "App Tile", descripcion: "Convierte cualquier icono en una baldosa cuadrada.", disponible: true, demo: demo("app_tile"), estilos: [{ id: "silueta", nombre: "Silueta" }, { id: "cuadrado", nombre: "Cuadrado" }], props: [] },
  { slug: "app_grid", nombre: "App Grid", descripcion: "Cuadrícula de apps a pantalla completa.", disponible: true, demo: demo("app_grid"), props: [] },
  { slug: "control_center_panel", nombre: "Control Center Panel", descripcion: "Centro de control con red, música, brillo y sonido.", disponible: true, demo: demo("control_center_panel"), props: [] },
  { slug: "control_gallery", nombre: "Control Gallery", descripcion: "Ventana para elegir los controles del centro de control.", disponible: true, demo: demo("control_gallery"), props: [] },
  { slug: "gradual_blur", nombre: "Gradual Blur", descripcion: "Desenfoque progresivo en el borde de una lista o cabecera.", disponible: true, demo: demo("gradual_blur"), props: [] },
  { slug: "menu_panel", nombre: "Menu Panel", descripcion: "Menú contextual con punta y submenús, como el de la línea del Dock.", disponible: true, demo: demo("menu_panel"), props: [] },
  { slug: "popover", nombre: "Popover", descripcion: "Ventana emergente con una punta que señala lo que la abre; se cierra al pulsar fuera y se despega arrastrándola.", disponible: true, demo: demo("popover"), props: [] },
  { slug: "preview_card", nombre: "Preview Card", descripcion: "Las ventanas de una app en una tarjeta que brota del Dock, con cerrar, fijar y música.", disponible: true, demo: demo("preview_card"), props: [] },
  { slug: "search_field", nombre: "Search Field", descripcion: "Casilla de búsqueda: filtra una barra lateral o sugiere desde la barra de herramientas.", disponible: true, demo: demo("search_field"), estilos: [{ id: "ajustes", nombre: "Ajustes" }, { id: "barra", nombre: "Barra" }, { id: "launchpad", nombre: "Launchpad" }], props: [] },
  { slug: "toolbar", nombre: "Toolbar", descripcion: "Barra de herramientas de una ventana: grupos de cristal, título, buscador y un menú para lo que no cabe.", disponible: true, demo: demo("toolbar"), estilos: [{ id: "archivos", nombre: "Archivos" }, { id: "notas", nombre: "Notas" }], ajustes: [{ nombre: "Fondo", opciones: [{ id: "flotante", nombre: "Flotante" }, { id: "fondo", nombre: "Con fondo" }] }], props: [] },
  { slug: "notification", nombre: "Notification", descripcion: "Notificación de cristal que llega por la derecha, con acciones, respuesta y grupos apilados.", disponible: true, demo: demo("notification"), estilos: [{ id: "banner", nombre: "Banner" }, { id: "acciones", nombre: "Con acciones" }, { id: "apiladas", nombre: "Apiladas" }, { id: "brotar", nombre: "Brotar" }], props: [] },
  { slug: "alert", nombre: "Alert", descripcion: "Alerta sobre una ventana, con botones en cápsula, casilla y campo de contraseña.", disponible: true, demo: demo("alert"), estilos: [{ id: "confirmar", nombre: "Confirmar" }, { id: "destructiva", nombre: "Destructiva" }, { id: "contrasena", nombre: "Contraseña" }], props: [] },
  { slug: "sheet", nombre: "Sheet", descripcion: "Hoja de cristal que cuelga de una ventana para una tarea corta: guardar, ver novedades o seguir unos pasos. También sube desde abajo.", disponible: true, demo: demo("sheet"), estilos: [{ id: "guardar", nombre: "Guardar" }, { id: "novedades", nombre: "Novedades" }, { id: "pasos", nombre: "Pasos" }, { id: "inferior", nombre: "Inferior" }], props: [] },
  { slug: "spotlight", nombre: "Spotlight", descripcion: "Buscador del sistema: barra, accesos rápidos y resultados con filtros.", disponible: true, demo: demo("spotlight"), props: [] },
  { slug: "sidebar", nombre: "Sidebar", descripcion: "Barra lateral con secciones que se pliegan, contadores y un segundo nivel; flotante, al borde de la ventana o fija a un lado.", disponible: true, demo: demo("sidebar"), estilos: [{ id: "flotante", nombre: "Flotante" }, { id: "borde", nombre: "Al borde" }, { id: "fijo", nombre: "Fijo" }], ajustes: [{ nombre: "Contenido", opciones: [{ id: "archivos", nombre: "Archivos" }, { id: "notas", nombre: "Notas" }, { id: "ajustes", nombre: "Ajustes" }] }], props: [] },
]
