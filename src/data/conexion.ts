// Lo que hay que hacer para que cada componente funcione en una app: de qué
// depende, qué conecta la app y qué necesita del pintor. Comprobado contra el
// código de cada componente y su demo. Lo muestran su página y los llms*.txt.

export type Conexion = { conecta: string[]; pintor: string[] }

const SOLTAR = "Al soltar (`Clicked`), comprueba con"
const MOVER = "Al mover el cursor, guarda lo que hay debajo y pásalo en las props para el resaltado."
const TECLADO = "La ventana de la librería no avisa del teclado: tu app lee las teclas por su cuenta."
const RUEDA = "La ventana de la librería no avisa de la rueda del ratón: tu app la lee por su cuenta."
const TIEMPO = "En cada `Frame`, llama a `tick` y pide más fotogramas solo mientras devuelva `true`."
const QUIETO = "La librería lo dibuja en reposo: el movimiento que se ve en la demo web es de la demo."

const NORMAL = "Paneles, textos e iconos: el pintor de la librería los dibuja."
const CAPA = "Es una `Overlay`: va en `scene.overlay`, donde solo cabe una (y un submenú)."
const RECORTE = "La escena no tiene recorte: pasa solo las filas que caben a la vista."
const CRISTAL = "En Windows dentro de la ventana no se ve el cristal que curva ni desenfoca lo de detrás: es de la demo web."
const LENTE = "La lente levantada se ve translúcida, sin la sombra ni el cristal de la gota que pinta la demo web."
const CONTORNO = "El pintor de Windows aún no dibuja este contorno propio."

export const conexion: Record<string, Conexion> = {
  alert: {
    conecta: ["Guarda un `AlertMotion`: `open()` al mostrarla, `shake()` si la respuesta no vale y `close()` al salir; quítala cuando `is_gone()`.", TIEMPO, "Aplica `opacity()`, `scale()` y `shift()` a lo que dibujas.", `${SOLTAR} \`alert_hit\` qué se pulsó.`, "Pasa Intro y Escape a `alert_key`.", TECLADO],
    pintor: [NORMAL, "Dibuja las piezas de `AlertParts` en orden: el velo, el cristal y encima iconos, textos y botones.", CRISTAL],
  },
  app_grid: {
    conecta: ["Pasa solo las apps de la página actual (`page_capacity`).", MOVER, `${SOLTAR} \`app_at\` qué app se pulsó y ábrela tú.`, RUEDA, TECLADO],
    pintor: [NORMAL, "Los nombres son blancos: necesita un fondo oscuro o de escritorio."],
  },
  app_tile: {
    conecta: ["Nada que pulsar ni animar: llama a `app_tile` una vez por icono y guarda el resultado."],
    pintor: ["Devuelve una imagen: se pinta como un icono más."],
  },
  background_panel: {
    conecta: [MOVER, `${SOLTAR} \`background_hit\`: la fila abre la app y la X sale de ella; el trabajo es de tu app.`, "Con las flechas, avanza con `background_next`.", TECLADO],
    pintor: [CAPA, CRISTAL],
  },
  battery_panel: {
    conecta: [MOVER, `${SOLTAR} \`battery_hit\`: modo, app o ajustes. El cambio lo hace tu app.`, "Los datos de batería se los das tú."],
    pintor: [CAPA, "Los textos van encima de los iconos: si no, el número queda tapado por la pila."],
  },
  button: {
    conecta: ["Pasa en las props si el cursor está encima o pulsando.", `${SOLTAR} \`button_hit\` y haz tu acción.`, "Para el cristal elástico guarda un `Liquid`: `hover`, `press`, `drag`, `release` (dice si cuenta como clic) y `apply` sobre el panel.", TIEMPO],
    pintor: [NORMAL, "Con `Liquid`, el plano cambia de tamaño y color en cada fotograma."],
  },
  calendar_panel: {
    conecta: ["`calendar_hit` dice qué día o flecha se pulsó; guarda tú la fecha y el mes.", "Al pulsar la cápsula de flechas, `calendar_step` da el mes nuevo; se conecta como Nav Pill.", "Date Picker lo usa como su estilo Calendario."],
    pintor: [NORMAL],
  },
  checkbox: {
    conecta: [`${SOLTAR} \`checkbox_hit\`, que incluye el texto, y cambia tu dato.`, "En un grupo de opciones, deja marcada solo una.", QUIETO],
    pintor: [NORMAL],
  },
  color_well: {
    conecta: ["Al pulsar la casilla, abre `swatch_popover` o `color_picker`.", "Pulsa con `picker_hit` y, mientras se arrastra, calcula el color con `picker_drag`.", "Guarda el valor como `ColorValue`."],
    pintor: ["Pinta en orden las capas que devuelve.", "La rueda es una imagen calculada: píntala como un icono.", CRISTAL],
  },
  combo_box: {
    conecta: ["Guarda lo escrito en un `TextEdit` y filtra con `combo_matches`.", "Al soltar, `combo_hit` en la casilla y `combo_list_hit` en la lista.", TECLADO, RUEDA],
    pintor: [NORMAL, RECORTE, CRISTAL],
  },
  control_center_panel: {
    conecta: [`${SOLTAR} \`control_center_hit\`; tu app cambia la red, el brillo o el sonido.`, "Mientras se arrastra un deslizador, usa `control_center_slider_value`.", "Para las piezas elásticas usa `control_center_liquid`, avisando de pulsar, arrastrar y soltar.", TIEMPO],
    pintor: [CAPA, "Las piezas que se funden (`Overlay::liquid` y `fused`) ya las dibuja el pintor de Windows.", LENTE],
  },
  control_gallery: {
    conecta: [`${SOLTAR} \`gallery_hit\`: categoría, control, búsqueda o Aceptar.`, "Guarda la categoría, lo escrito y el desplazamiento.", TECLADO, RUEDA],
    pintor: [NORMAL, RECORTE],
  },
  date_picker: {
    conecta: ["Guarda la fecha y cambia de día o mes con `date_add` y `month_shift`.", "Al soltar sobre la cápsula, abre el calendario o las ruedas.", "Las ruedas y el interruptor llevan su propio `Wheel` y `Lens`: pulsar, arrastrar, soltar.", TIEMPO, "El despliegue (`Unfold`) lo guarda tu app.", RUEDA],
    pintor: [NORMAL, RECORTE, LENTE],
  },
  disclosure: {
    conecta: ["Al soltar en la zona, cambia abierto o cerrado.", "Anima con un `Glide` de 0 a 100 y pasa `open` entre 0 y 1.", TIEMPO, "El contenido que se descubre es tuyo: muéstralo hasta donde haya salido."],
    pintor: [NORMAL, "La escena no tiene recorte: oculta lo que aún no ha salido."],
  },
  dock: {
    conecta: ["Calcula el sitio con `dock_layout`.", "En cada movimiento del cursor, pásalo en las props y vuelve a dibujar para la ampliación.", `${SOLTAR} \`dock_hit\` qué icono se pulsó y ábrelo tú.`, "Escondido, dibuja `home_line` y muéstralo con `home_line_touch`.", "Necesita `features = [\"screens\"]`."],
    pintor: [NORMAL, "Va sobre el escritorio: no le pongas un fondo propio."],
  },
  dropdown_list: {
    conecta: ["Al soltar sobre la casilla, coloca el menú con `dropdown_list_menu_bounds` y ábrelo.", "`dropdown_list_hit` da la opción; guarda tú la elegida y cierra al pulsar fuera.", MOVER, QUIETO, TECLADO],
    pintor: [CAPA],
  },
  dropdown_menu: {
    conecta: ["Al soltar sobre el botón, abre; `dropdown_menu_hit` da la fila y pulsar fuera cierra.", "Para la gota guarda un `DropdownDrop`: `set(true)` o `set(false)` y `frame` para colocarla.", TIEMPO, "Con las flechas, `dropdown_menu_next`.", TECLADO],
    pintor: [CAPA, CONTORNO + " En Windows el menú se ve rectangular redondeado, sin la gota."],
  },
  gradual_blur: {
    conecta: ["Nada que pulsar: descríbelo con `gradual_blur` sobre el borde que quieras."],
    pintor: ["El pintor de Windows aún no desenfoca dentro de una ventana: se ve como un panel liso.", "Píntalo después del contenido y antes de los controles."],
  },
  language_panel: {
    conecta: [MOVER, `${SOLTAR} \`language_hit\` y cambia tú el idioma.`, QUIETO],
    pintor: [CAPA],
  },
  menu_panel: {
    conecta: ["Ábrelo con el clic derecho. La ventana de la librería solo avisa del botón izquierdo: tu app lee el derecho por su cuenta.", "Al mover, `menu_row_at` para resaltar y abrir submenús.", `${SOLTAR} \`menu_row_at\`; pulsar fuera cierra.`, TECLADO],
    pintor: [CAPA, "El submenú va en `scene.submenu`.", "El pintor de Windows dibuja la punta como un triángulo."],
  },
  menubar: {
    conecta: ["Guarda un `MenubarOpen`: `press` al soltar, `hover` al mover, `away` al salir y `tick` en cada fotograma.", "`menubar_hit` dice el icono y `menubar_anchor` dónde cuelga su panel.", "Para la animación, un `MenubarMotion` con `follow` y `tick`.", "Cada panel que abre se conecta como en su página.", "Necesita `features = [\"screens\"]`."],
    pintor: [NORMAL, "El fondo difuminado y el cristal del panel son de la demo web."],
  },
  music_panel: {
    conecta: [`${SOLTAR} \`music_panel_hit\`: la acción sobre el audio es tuya.`, "Un clic o arrastre en la barra se convierte en posición con `music_panel_progress`.", "Actualiza la canción y su avance (por ejemplo con el aviso de cada segundo, `Tick`)."],
    pintor: ["La tarjeta, la carátula y su `Overlay` de controles, en ese orden.", "En carátula grande, prepara la imagen con `music_panel_cover`."],
  },
  nav_pill: {
    conecta: [`${SOLTAR} \`nav_pill_at\` qué mitad se pulsó.`, "Indica en las props qué lados se pueden usar.", "Para el cristal elástico guarda un `Liquid`, pásalo en las props y anímalo.", TIEMPO],
    pintor: ["Devuelve piezas sueltas: panel, resaltado, divisor e iconos. Añádelas todas."],
  },
  network_panel: {
    conecta: [MOVER, `${SOLTAR} \`network_hit\`; buscar y conectar redes es de tu app.`, "Interruptor: guarda un `Lens`, `press` sobre `network_switch_touch`, `release` al soltar y `network_animate_switch` sobre la `Overlay` ya dibujada.", TIEMPO, TECLADO],
    pintor: [CAPA, "El interruptor cambia color y posición en cada fotograma.", LENTE],
  },
  notification: {
    conecta: ["Guarda un `NotificationMotion::arrive` con su duración y avísale con `hover`, `press`, `drag`, `release` y `leave`.", TIEMPO, "Colócala según `offset()` y `reveal()`; quítala cuando `is_gone()`.", `${SOLTAR} \`notification_hit\`.`, TECLADO],
    pintor: ["Dibuja las piezas de `NotificationParts`; las acciones y la X solo vienen con el cursor encima.", "Un texto no tiene opacidad propia: aplica `row_opacity` a su color.", CRISTAL],
  },
  page_dots: {
    conecta: [`${SOLTAR} \`dot_at\` o \`control_page\` y cambia de página.`, "En la cápsula, arrastrar también cambia de página con `control_page`.", "Para la gota líquida guarda un `DotFlow`: `go(página)` y `tick`.", TIEMPO],
    pintor: ["Puntos (`scene.dots`) y su cápsula.", "La gota con cuello (`drop_outlines`) es un contorno propio: " + CONTORNO],
  },
  page_header: {
    conecta: ["Reserva `page_header_height` arriba.", "Si se cierra, comprueba la X con `page_header_close_bounds` y guarda que ya no salga.", "La X puede hincharse con un `Liquid`.", TIEMPO],
    pintor: [NORMAL],
  },
  popover: {
    conecta: ["Colócalo con `popover_beside` para no tapar lo que lo abrió.", "Ciérralo al pulsar fuera.", "Si se arrastra, pasa a `popover_detached` y atiende `popover_close`.", QUIETO],
    pintor: [NORMAL, "La punta sale de `popover_outline`: " + CONTORNO],
  },
  preview_card: {
    conecta: ["Guarda un `StackMotion`: `open(centro, página)` al quedarse sobre el icono, `go` para cambiar y `close` al salir.", TIEMPO, "Aplica `scale()` y `opacity()`, y deja de dibujarla cuando no `is_visible()`.", "Las miniaturas de las ventanas las aporta tu app."],
    pintor: [NORMAL, "El pintor de Windows no dibuja el difuminado de abajo (`stack_blur`)."],
  },
  progress_bar: {
    conecta: ["Pasa el avance de 0 a 1 cada vez que cambie.", "En las versiones sin total (`progress_bar_busy`, `progress_spinner`), suma los segundos de cada `Frame` y pide fotogramas mientras se vea."],
    pintor: ["Devuelve iconos calculados: píntalos como iconos."],
  },
  search_field: {
    conecta: ["Guarda lo escrito, filtra con `search_matches` y borra con `search_clear`.", "Las sugerencias: `suggestion_menu` y `suggestion_at`.", TECLADO],
    pintor: [NORMAL, "El cursor del texto va en `scene.cursors`.", CRISTAL],
  },
  segmented_control: {
    conecta: ["Guarda un `SegmentedGlide`: `press` al pulsar, `drag` al arrastrar y `release` al soltar.", TIEMPO, "Dibuja el control y aplica `segmented_animate` sobre los planos ya dibujados, o usa `segmented_liquid`.", "`set` lo mueve desde tu app."],
    pintor: [NORMAL, "La pastilla cambia de tamaño y color en cada fotograma.", LENTE],
  },
  settings_window: {
    conecta: ["Guarda todos los valores y la página abierta.", `${SOLTAR} su \`hit\` qué control hay en ese punto.`, "Cada interruptor, deslizador y selector se anima como en su página (`Lens`, `Swell`, `SegmentedGlide`, `Liquid`).", TECLADO, RUEDA],
    pintor: [NORMAL, RECORTE, LENTE],
  },
  setup_wizard: {
    conecta: ["Guarda la pantalla actual y lo marcado.", `${SOLTAR} \`setup_wizard_hit\`; instalar es de tu app.`, "Sus interruptores usan `Lens`, con la zona que da `setup_wizard_switch`.", TIEMPO],
    pintor: [NORMAL, "El fondo es transparente: pon detrás tu imagen o color.", LENTE],
  },
  sheet: {
    conecta: ["Guarda un `SheetMotion`: `open(alto)`, `resize`, `close`, y quítala cuando `is_gone()`.", "La inferior usa `SheetDrawer`: `press`, `drag` y `release`.", TIEMPO, `${SOLTAR} \`sheet_hit\`; Intro y Escape van a \`sheet_key\`.`, TECLADO],
    pintor: ["Dibuja las piezas de `SheetParts` en orden: velo, cristal y contenido.", CRISTAL, LENTE],
  },
  sidebar: {
    conecta: ["Guarda la fila elegida, las secciones abiertas y el desplazamiento.", `${SOLTAR} \`sidebar_hit\`.`, "Con las flechas, `sidebar_step`.", TECLADO, RUEDA],
    pintor: [NORMAL, "Trae `clip`: la escena no recorta, así que no dibujes lo que quede fuera.", CRISTAL],
  },
  slider: {
    conecta: ["Al pulsar, comprueba `slider_hit`.", "Mientras sigue pulsado, convierte el cursor con `slider_value_at` (0 a 1) y vuelve a dibujar.", "Al soltar, deja de seguirlo y guarda el valor.", "Para la lente guarda un `Swell`: `press`, `release` y `slider_liquid`.", TIEMPO],
    pintor: [NORMAL, "El tirador cambia de sitio, tamaño y color en cada fotograma.", LENTE],
  },
  spotlight: {
    conecta: ["Tu app busca y le pasa los resultados (`filter_spotlight_items`).", `${SOLTAR} \`spotlight_hit\`; Escape cierra.`, "Los accesos que brotan usan un `Bud`.", TIEMPO, TECLADO],
    pintor: [CAPA, "Los cuellos que unen las gotas (`spotlight_necks`) aún no los dibuja el pintor de Windows."],
  },
  stepper: {
    conecta: ["Al pulsar, mira el lado con `stepper_hit` y suma con `stepper_step`.", "Para repetir al mantener, guarda un `StepperHold`: `press`, `release` y `tick`, que dice cuántos pasos dar.", "El valor lo muestras tú.", TIEMPO, TECLADO],
    pintor: [NORMAL, "Con `Liquid`, la cápsula cambia de tamaño y color en cada fotograma."],
  },
  storage_bar: {
    conecta: ["Pasa los tamaños ya formateados y cada categoría de 0 a 1.", MOVER],
    pintor: [NORMAL],
  },
  switch: {
    conecta: ["Guarda un `Lens::at(valor)` por interruptor.", "Al pulsar dentro de `switch_touch`, `press()`.", "Al arrastrar, `drag(posición)` de 0 a 1.", "Al soltar, mira `is_pressed()` antes de `release()`, que devuelve cómo quedó.", TIEMPO, "Dibuja con `switch_panels` y después aplica `switch_animate` sobre esos mismos planos.", "Si el dato cambia desde tu app, `set(valor)`."],
    pintor: ["Dos planos seguidos, pista y tirador, que cambian de color, sitio y tamaño en cada fotograma.", LENTE],
  },
  table: {
    conecta: ["Guarda orden, anchos, selección y desplazamiento.", `${SOLTAR} \`table_hit\`: fila, triángulo, encabezado o línea de columna.`, "Aplica `table_sort`, `table_resize` (al arrastrar), `table_select` y `table_step`.", TECLADO, RUEDA],
    pintor: [NORMAL, "Trae `clip`: la escena no recorta, así que pasa solo las filas visibles."],
  },
  tag: {
    conecta: ["El aviso y el contador solo se dibujan.", "Las fichas usan un `TokenList`, que atiende las teclas.", TECLADO, "El saltito del contador es de la demo web."],
    pintor: [NORMAL],
  },
  text_field: {
    conecta: ["Guarda un `TextEdit` y pásale las teclas (`insert`, `backspace`, `left`, `select_all`…).", "Al pulsar, `text_field_hit` distingue el texto de la X y `text_field_index` coloca el cursor.", "El parpadeo del cursor lo marca tu app.", TECLADO],
    pintor: [NORMAL, "Trae `clip` y `selection`: la escena no recorta, así que acorta tú el texto que no quepa."],
  },
  toolbar: {
    conecta: [`${SOLTAR} \`toolbar_hit\`.`, "Lo que no cabe sale con `toolbar_overflow_rows` en un Dropdown Menu.", "Para el cristal elástico guarda un `ToolbarPress` por grupo y aplica `toolbar_press` a la pieza dibujada.", TIEMPO, TECLADO],
    pintor: [NORMAL, "El contenido que pasa por debajo del cristal es de la demo web."],
  },
  tooltip: {
    conecta: ["Guarda un `HelpDelay`: `hover(encima)` al mover y `tick` en cada fotograma; dibuja cuando `shown()`.", "El consejo se coloca con `tip_above` o `tip_below` y se cierra con `tip_close`."],
    pintor: [NORMAL, "Las puntas salen de `tip_outline`: " + CONTORNO],
  },
  update_card: {
    conecta: [MOVER, `${SOLTAR} \`update_card_hit\`; descargar es de tu app.`],
    pintor: [CAPA],
  },
  update_window: {
    conecta: ["Cambia el `UpdateState` según tu proceso.", `${SOLTAR} \`window_footer_hit\`.`, "Las notas se desplazan con `release_notes_scroll_step`.", RUEDA],
    pintor: [NORMAL, RECORTE],
  },
  volume_hud: {
    conecta: ["Al cambiar el volumen, calcula el nivel con `volume_hud_step`, muéstralo y escóndelo tú tras un momento.", "No lee las teclas de volumen ni cambia el audio.", "El de borde se arrastra: `Liquid` o `Bounce` y `tick`."],
    pintor: [NORMAL, "El marco que se abomba (`volume_hud_edge`) es un contorno propio: " + CONTORNO],
  },
  volume_panel: {
    conecta: [`${SOLTAR} \`volume_panel_hit\`; el audio lo cambia tu app.`, "Mientras se arrastra, `volume_slider_value` o `volume_app_value`.", "Guarda un `Swell` para el deslizador y un `Lens` para el silencio, ambos en las props.", TIEMPO, "El menú de salidas es Dropdown Menu: conéctalo como en su página."],
    pintor: [CAPA, "El mezclador (`volume_mixer`) va recortado a su `area`: la escena no recorta.", LENTE],
  },
  wheel_picker: {
    conecta: ["Guarda un `Wheel` por columna.", "Pulsar, arrastrar y soltar: `press`, `drag`, `release`.", TIEMPO, "Lee `index()` cuando pare.", RUEDA],
    pintor: [NORMAL, "El aplastado de las filas de arriba y abajo (`squash`) no está en la escena: el pintor lo dibuja sin él."],
  },
  widgets: {
    conecta: ["Los datos los aporta tu app; para el reloj, vuelve a dibujar cada segundo (`Tick`).", "Música y recordatorios se pulsan con `music_widget_hit` y `reminders_widget_hit`."],
    pintor: [NORMAL, "El pintor de Windows no desenfoca el fondo de la tarjeta."],
  },
  window: {
    conecta: [`${SOLTAR} \`window_hit\`: botones, arrastre o cambio de tamaño.`, "Mover y agrandar la ventana es de tu app (`begin_drag` para moverla).", "Pasa si está activa."],
    pintor: ["El marco, su sombra (`scene.panel_shadow`), los botones y el título.", "Lo de dentro se ajusta a `content`: la escena no recorta."],
  },
  window_controls: {
    conecta: ["Crea `TrafficButtons::new` una vez.", "Al mover, indica en las props que el cursor está encima.", `${SOLTAR} \`traffic_at\`: cerrar, minimizar o ampliar es tuyo.`],
    pintor: ["Devuelve iconos."],
  },
}

/** Lo que solo existe en la demo web de cada componente: la app no lo recibe.
 * Los archivos son de `demos/<componente>/src` y las funciones `paint_*`, de
 * `render/dokka-web-canvas`. */
export const soloDemo: Record<string, string[]> = {
  "alert": [
    "El cristal por capas: desenfoque, color avivado, borde que curva la luz, tinte, filos y sombra (`glass.rs`).",
    "Los iconos de las alertas de muestra: FileText, Folder y Lock de Lucide (`cases.rs`)."
  ],
  "background_panel": [
    "El cristal, la sombra y los colores en claro y oscuro (`glass.rs`)."
  ],
  "battery_panel": [
    "El cristal, la sombra y los colores en claro y oscuro (`glass.rs`)."
  ],
  "button": [
    "El cristal y la sombra del botón redondo (`lib.rs`)."
  ],
  "color_well": [
    "El globo y la ventana de cristal con su contorno y su sombra (`paint.rs`)."
  ],
  "combo_box": [
    "El cristal esmerilado de la lista y su sombra (`paint.rs`)."
  ],
  "control_center_panel": [
    "El material de cristal de las piezas sueltas y fundidas, en claro y oscuro (`glass.rs`).",
    "La sombra y el cristal de la lente levantada (`paint_lifted`)."
  ],
  "date_picker": [
    "El cristal, la sombra y el recorte del calendario desplegado y de las flechas (`draw.rs`, `field.rs`).",
    "Las filas aplastadas de las ruedas (`paint_text_squashed`)."
  ],
  "disclosure": [
    "El cristal y la sombra del botón y de la ventana (`draw.rs`, `save.rs`)."
  ],
  "dock": [
    "El muelle de la ampliación: sin rebote, rigidez 28 (`spring.rs`).",
    "El salto del icono al pulsarlo: 600 ms y 26 de alto, en media onda (`lib.rs`).",
    "El cristal y la sombra de la barra (`lib.rs`)."
  ],
  "dropdown_list": [
    "El cristal de la casilla y del menú, en claro y oscuro (`paint.rs`)."
  ],
  "dropdown_menu": [
    "El pintado de la gota: recorte con su contorno, inclinación, escala, opacidad y desenfoque del contenido y del botón (`compact.rs`). El cálculo (`DropdownDrop`) sí está en la librería.",
    "La flexión al pulsar: crece a 1.025 con un suavizado de 0,04 s y cede al arrastrar como mucho 7 puntos, con resistencia 0,12 (`compact.rs`).",
    "El resaltado que se desliza hasta la fila: suavizado de 0,025 s (`compact.rs`).",
    "El botón, lo que lleva y los colores en claro y oscuro; la sombra es negra con alfa 70, desenfoque 30 y caída 12 (`paint.rs`).",
    "El estilo ancho al convertirse en menú (`morph.rs`).",
    "Los iconos: Pencil, Copy, Share2, Trash2, Ellipsis y ChevronDown de Lucide (`rows.rs`, `paint.rs`)."
  ],
  "gradual_blur": [
    "El desenfoque en sí (`paint_gradual_blur`)."
  ],
  "language_panel": [
    "El cristal, la sombra y los colores en claro y oscuro (`glass.rs`)."
  ],
  "menu_panel": [
    "El cristal claro u oscuro y el contorno con punta (`style.rs`)."
  ],
  "menubar": [
    "El fondo difuminado o en bloque, la sombra y el cristal de los paneles que se transforman (`stage.rs`, `app_menu.rs`)."
  ],
  "music_panel": [
    "El cristal, la sombra y los colores en claro y oscuro (`glass.rs`).",
    "Las carátulas de muestra, dibujadas por código (`art.rs`)."
  ],
  "nav_pill": [
    "El cristal y la sombra de la cápsula (`lib.rs`)."
  ],
  "network_panel": [
    "El cristal, la sombra y los colores en claro y oscuro (`glass.rs`).",
    "La sombra y el cristal de la lente levantada (`paint_lifted`)."
  ],
  "notification": [
    "El cristal y la sombra de cada aviso (`paint.rs`).",
    "El fondo que se recoge y la onda al brotar (`gather.rs`).",
    "Los iconos de muestra: Calendar, Mail y MessageCircle de Lucide (`messages.rs`)."
  ],
  "page_dots": [
    "El cristal por capas de la cápsula (`glass.rs`) y la gota líquida (`lib.rs`)."
  ],
  "page_header": [
    "El cristal y la sombra de la X (`lib.rs`)."
  ],
  "popover": [
    "El cristal con la forma de la punta y su sombra (`lib.rs`)."
  ],
  "preview_card": [
    "El difuminado de las ventanas, el cristal, la sombra y los botones (`card.rs`, `lib.rs`)."
  ],
  "search_field": [
    "El cristal de la casilla y de las sugerencias (`sidebar.rs`, `toolbar.rs`)."
  ],
  "segmented_control": [
    "El cristal y la sombra de la pastilla (`lib.rs`).",
    "El texto partido por el borde de la lente, ampliado por dentro (`labels.rs`)."
  ],
  "settings_window": [
    "La sombra y el cristal de la lente levantada (`paint_lifted`)."
  ],
  "setup_wizard": [
    "La sombra y el cristal de la lente levantada (`paint_lifted`)."
  ],
  "sheet": [
    "El cristal claro por capas (`glass.rs`).",
    "La sombra y el cristal de la lente levantada (`paint_lifted`).",
    "Los iconos de muestra: AudioLines, Share y Watch de Lucide (`cases.rs`)."
  ],
  "sidebar": [
    "El cristal por capas (`glass.rs`).",
    "Los iconos de las barras de muestra, de Lucide (`data.rs`)."
  ],
  "slider": [
    "La lente: sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5; borde oscuro de 1,5 y el brillo y filo del cristal (`paint_lifted`)."
  ],
  "spotlight": [
    "La fusión de las gotas con sus cuellos y su cristal (`style.rs`)."
  ],
  "stepper": [
    "El cristal y la sombra de la cápsula (`paint.rs`)."
  ],
  "switch": [
    "La lente: desenfoque 7 de lo de detrás, con brillo y filo (`paint_drop`), y sombra negra con alfa 60 según lo levantada, desenfoque 10 y caída 4 (`lib.rs`)."
  ],
  "table": [
    "El consejo de cristal y su sombra (`tip.rs`).",
    "Los iconos de las filas de muestra, de Lucide (`data.rs`)."
  ],
  "tag": [
    "El cristal y el salto del contador (`counter.rs`, `notices.rs`)."
  ],
  "text_field": [
    "El cristal del campo y su sombra (`paint.rs`)."
  ],
  "toolbar": [
    "El cristal de los grupos y del menú, la sombra y el difuminado de la barra (`paint.rs`, `menu.rs`).",
    "Los iconos de los botones de muestra (`groups.rs`)."
  ],
  "tooltip": [
    "El cristal de la ayuda, el consejo y la etiqueta del Dock (`help.rs`, `tip.rs`, `dock.rs`)."
  ],
  "update_card": [
    "El cristal, la sombra y los colores en claro y oscuro (`glass.rs`)."
  ],
  "volume_hud": [
    "El cristal, la sombra y los colores en claro y oscuro (`glass.rs`).",
    "El marco que se abomba por el borde (`edge_paint.rs`)."
  ],
  "volume_panel": [
    "El cristal, la sombra y los colores en claro y oscuro (`glass.rs`).",
    "La sombra y el cristal de la lente levantada (`paint_lifted`).",
    "Abrir «Opciones avanzadas»: la demo usa el `Glide` de la librería, de 0 a 100, y pasa `value() / 100.0` como `open` del mezclador (`mixing.rs`).",
    "Los iconos de las salidas: Headphones, Monitor y Speaker de Lucide (`menu.rs`), y los logos de las apps de muestra (`public/demos/iconos`)."
  ],
  "wheel_picker": [
    "Las filas aplastadas arriba y abajo (`paint_text_squashed`)."
  ]
}

/** De qué depende un componente, leído de su `Cargo.toml`. */
export const dependeDe = (cargo: string) => {
  const bloque = cargo.split("[dependencies]")[1]?.split("\n[")[0] ?? ""
  return [...bloque.matchAll(/^(dokka-[a-z-]+)/gm)].map((m) => m[1])
}
