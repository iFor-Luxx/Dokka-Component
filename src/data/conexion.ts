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
const CRISTAL = "En Windows el cristal desenfoca y curva lo que hay detrás de la ventana, no lo que la propia ventana pinta debajo. Las capas propias de la demo web no se reproducen."
const LENTE = "La lente levantada se ve translúcida, sin la sombra ni el cristal de la gota que pinta la demo web."
const CONTORNO = "El pintor de Windows aún no dibuja este contorno propio."

export const conexion: Record<string, Conexion> = {
  alert: {
    conecta: ["Guarda un `AlertMotion`: `open()` al mostrarla, `shake()` si la respuesta no vale y `close()` al salir; quítala cuando `is_gone()`.", TIEMPO, "Aplica `opacity()`, `scale()` y `shift()` a lo que dibujas.", `${SOLTAR} \`alert_hit\` qué se pulsó.`, "Pasa Intro y Escape a `alert_key`.", TECLADO],
    pintor: [NORMAL, "Dibuja las piezas de `AlertParts` en orden: el velo, el cristal y encima iconos, textos y botones.", CRISTAL],
  },
  app_grid: {
    conecta: ["Launchpad: pasa solo las apps de la página actual (`page_capacity`).", "Apps: guarda la categoría, la búsqueda, la vista y el desplazamiento, y llama a `apps_window`; coloca `frame` y luego `content` (`scene.overlay` y `scene.submenu`).", MOVER, `${SOLTAR} \`app_at\` (Launchpad) o \`apps_hit\` (Apps) qué se pulsó y ábrelo tú.`, "El botón ⋯ es el del Dropdown Menu compacto: ponlo en `apps_more_bounds` (con `draw_more: false`) y se convierte en el menú con Por categoría, Cuadrícula y Lista.", "`AppsProps::dark` cambia el velo, el texto y las líneas; el cristal siempre deja ver lo de detrás.", RUEDA, TECLADO],
    pintor: [NORMAL, "Los nombres del Launchpad son blancos: necesita un fondo oscuro o de escritorio.", "La ventana Apps pide el cristal compartido (`presets::WINDOW`) y recorta las apps con `Overlay::content_clip`."],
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
    conecta: ["Para animar el paso de mes pasa `slide` (`MonthSlide`): el mes anterior, el avance de 0 a 1 y el sentido.", "`calendar_hit` dice qué día o flecha se pulsó; guarda tú la fecha y el mes.", "Al pulsar la cápsula de flechas, `calendar_step` da el mes nuevo; se conecta como Nav Pill.", "Date Picker lo usa como su estilo Calendario."],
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
    conecta: ["Guarda la fecha y cambia de día o mes con `date_add` y `month_shift`.", "Al soltar sobre la cápsula, abre el calendario o las ruedas.", "Las ruedas y el interruptor llevan su propio `Wheel` y `Lens`: pulsar, arrastrar, soltar.", "Para animar el paso de mes pasa `slide` (`MonthSlide`) en las props, con el avance de 0 a 1 de un `Glide`; con `None` cambia de golpe.", TIEMPO, "El despliegue (`Unfold`) lo guarda tu app.", RUEDA],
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
    conecta: ["Al soltar sobre el botón, abre; `dropdown_menu_hit` da la fila y pulsar fuera cierra.", "Para la gota guarda un `DropdownDrop`: `set(true)` o `set(false)`, `tick` en cada fotograma y `frame` para calcularla; `dropdown_morph(&menu, &frame)` la convierte en dos capas, el cristal (`scene.overlay`) y las acciones (`scene.submenu`). Ejemplo animado: `cargo run -p dokka-ui --example gota`.", TIEMPO, "Con las flechas, `dropdown_menu_next`.", TECLADO],
    pintor: [CAPA, "El pintor de Windows dibuja la gota con su contorno fundido. Mientras brota, las acciones se recortan al contorno de la gota, pero no se inclinan ni se desenfocan."],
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
    conecta: ["Tu app busca y le pasa los resultados (`filter_spotlight_items`).", `${SOLTAR} \`spotlight_hit\`; Escape cierra.`, "Los accesos que brotan usan un `Bud`.", "La presentación (qué es Spotlight y para qué sirve, sin atajos) sale con `intro: true`: la tarjeta crece a su alto (`spotlight_size`) y `spotlight_hit` devuelve `Continue` sobre el botón; al pulsarlo, pon `intro: false` y la tarjeta se encoge a la barra. Muéstrala la primera vez.", TIEMPO, TECLADO],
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
    "Cristal por capas (`glass.rs`): lo de detrás con desenfoque 14 y color avivado 1,45, el borde curva la luz 22, tinte a medias y filos.",
    "Sombra: negra con alfa 80, desenfoque 44 y caída 18. Con la ventana de detrás, alfa 80, desenfoque 40 y caída 18.",
    "Los iconos de muestra: FileText, Folder y Lock de Lucide."
  ],
  "app_grid": [
    "El parpadeo del cursor, cada 530 ms.",
    "El deslizamiento entre páginas y su empujón en el extremo: media onda con las medidas del tema (`lib.rs`).",
    "El velo sobre el fondo (`paint_veil`).",
    "Estilo Apps: el escritorio de colores (`paint_wallpaper`), el cristal de la ventana (`paint_window_glass`: desenfoque 12 y colores avivados) y el recorte de las apps al contorno (`apps.rs`).",
    "Estilo Apps: la categoría de cada app de muestra y el menú ⋯ con la gota compacta de Dropdown Menu (Por categoría, Cuadrícula, Lista y «Mostrar apps del iPhone»).",
    "Estilo Apps: abrir y cerrar. La ventana se cierra con Esc (tras limpiar búsqueda y categoría) o pulsando fuera, y vuelve con el icono Apps del Dock, ⌘1 o F4; aparece con un `Glide` (crece de 0,94 a 1 y se aclara). La app decide cuándo está abierta (`apps.rs`).",
    "Estilo Apps: seis apps del iPhone de muestra (cuadrados de color dibujados por código) que se mezclan en orden alfabético al activar la opción. La librería solo recibe la lista ya armada."
  ],
  "app_tile": [
    "Nada propio: la demo solo pone el fondo y los datos de muestra."
  ],
  "background_panel": [
    "Cristal de gota (`paint_drop`) con colores propios para claro y oscuro (`glass.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12.",
    "El alto que crece o encoge: usa el `Glide` de la librería; quien lo conecta es la demo (`lib.rs`).",
    "El aviso de lo pulsado, 1,6 s."
  ],
  "battery_panel": [
    "Cristal de gota (`paint_drop`) con colores propios para claro y oscuro (`glass.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12.",
    "El alto al cambiar de estilo: usa el `Glide` de la librería; quien lo conecta es la demo (`lib.rs`).",
    "El aviso de lo pulsado, 1,6 s."
  ],
  "button": [
    "El botón redondo se pinta como gota (`paint_drop`).",
    "Sombra: negra con alfa 55, desenfoque 18 y caída 5."
  ],
  "calendar_panel": [
    "No tiene demo propia: es el estilo Calendario de Date Picker."
  ],
  "checkbox": [
    "Nada propio: la demo solo pone el fondo y los datos de muestra."
  ],
  "color_well": [
    "El globo y la ventana, cristal con la forma de la punta (`paint_fluid`, `paint.rs`).",
    "Sombras con alfa, desenfoque y caída: 90, 12 y 5; 100, 14 y 5; 80, 34 y 12.",
    "La aparición del globo: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`).",
    "El color que se arrastra con el cursor."
  ],
  "combo_box": [
    "La lista, cristal esmerilado (`paint_frost`).",
    "Sombra: negra con alfa 70, desenfoque 28 y caída 10.",
    "El despliegue de la lista: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`)."
  ],
  "control_center_panel": [
    "Un solo material para piezas sueltas y fundidas (`glass.rs`): desenfoque 12, color avivado 1,6, borde con desenfoque 3 y curvatura 1,07.",
    "Lente levantada de los interruptores y deslizadores (`paint_lifted`): sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5."
  ],
  "control_gallery": [
    "El parpadeo del cursor, cada 530 ms."
  ],
  "date_picker": [
    "Las tarjetas, en cristal por capas con su sombra (`paint_liquid_glass`). En Windows van en `scene.glass` o en el panel flotante para tener cristal; como paneles planos salen opacas.",
    "El calendario y las flechas, recortados (`draw.rs`, `field.rs`).",
    "Las filas aplastadas de las ruedas (`paint_text_squashed`).",
    "Los despliegues del calendario y de las ruedas: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`)."
  ],
  "disclosure": [
    "El botón y la ventana, en cristal con sombra (`draw.rs`, `save.rs`).",
    "Lo que se abre y se cierra: usa el `Glide` de la librería; quien lo conecta es la demo (`export.rs`). Va de 0 a 100."
  ],
  "dock": [
    "El muelle de la ampliación: sin rebote, rigidez 28 (`spring.rs`).",
    "El salto del icono al pulsarlo: 600 ms y 26 de alto, en media onda.",
    "Sombra de la barra: negra con alfa 50, desenfoque 24 y caída 8. La barra es una gota de cristal."
  ],
  "dropdown_list": [
    "La casilla y el menú, gotas de cristal en claro y oscuro (`paint.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12."
  ],
  "dropdown_menu": [
    "El recorte de las acciones al contorno de la gota, su inclinación y su desenfoque (`compact.rs`). El contorno, el cristal, la escala y la opacidad sí están en la librería (`DropdownDrop` y `dropdown_morph`).",
    "La flexión al pulsar: crece a 1,025 con un suavizado de 0,04 s y cede al arrastrar como mucho 7 puntos, con resistencia 0,12.",
    "El resaltado que se desliza hasta la fila: suavizado de 0,025 s.",
    "El botón y lo que lleva, con colores para claro y oscuro (`paint.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12.",
    "El estilo ancho: se convierte en menú con desenfoque 7 mientras llega el contenido (`morph.rs`).",
    "Los iconos: Pencil, Copy, Share2, Trash2, Ellipsis y ChevronDown de Lucide."
  ],
  "gradual_blur": [
    "El desenfoque en sí (`paint_gradual_blur`): por franjas, con un lavado de 8 pasos."
  ],
  "language_panel": [
    "Cristal de gota (`paint_drop`) con colores propios para claro y oscuro (`glass.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12."
  ],
  "menu_panel": [
    "El cristal claro u oscuro con el contorno de la punta (`style.rs`).",
    "Sombra: negra con alfa 70, desenfoque 28 y caída 10.",
    "El Dock desde el que se abre es solo de la demo."
  ],
  "menubar": [
    "El fondo difuminado o en bloque (`stage.rs`).",
    "Los paneles que se transforman, en cristal (`stage.rs`, `app_menu.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12."
  ],
  "music_panel": [
    "Cristal de gota (`paint_drop`) con colores propios para claro y oscuro (`glass.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12.",
    "Las carátulas de muestra, dibujadas por código (`art.rs`)."
  ],
  "nav_pill": [
    "La cápsula en cristal (`paint_drop`).",
    "Sombra que crece al encenderse: alfa de 45 a 70, desenfoque de 14 a 24 y caída de 4 a 7, según `Liquid::glow`."
  ],
  "network_panel": [
    "Cristal de gota (`paint_drop`) con colores propios para claro y oscuro (`glass.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12.",
    "Lente levantada de los interruptores y deslizadores (`paint_lifted`): sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5.",
    "El alto al desplegar «Otras redes»: usa el `Glide` de la librería; quien lo conecta es la demo (`lib.rs`)."
  ],
  "notification": [
    "Cada aviso en cristal (`paint.rs`).",
    "Sombra: negra con alfa 46, desenfoque 22 y caída 8.",
    "El fondo que se recoge y la onda al brotar (`gather.rs`).",
    "Apilar, desplegar y «Borrar todo»: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`).",
    "Los iconos de muestra: Calendar, Mail y MessageCircle de Lucide."
  ],
  "page_dots": [
    "La cápsula por capas (`glass.rs`): desenfoque 1,3, color avivado 1,12 y el borde curva 14.",
    "Sombra: negra con alfa 38, desenfoque 20 y caída 6.",
    "La gota líquida (`paint_fluid`).",
    "El paso de los puntos: usa el `Glide` de la librería; quien lo conecta es la demo (`lib.rs`)."
  ],
  "page_header": [
    "La X en cristal.",
    "Sombra: negra con alfa 45, desenfoque 10 y caída 3."
  ],
  "popover": [
    "El cristal con la forma de la punta (`paint_fluid`).",
    "Sombra: negra con alfa 80, desenfoque 34 y caída 12.",
    "Abre con `Bounce` de la librería y la cabecera crece con `Glide` al despegarlo."
  ],
  "preview_card": [
    "El difuminado de las ventanas, la tarjeta y sus botones en cristal (`card.rs`, `lib.rs`).",
    "Sombra de la tarjeta: negra con alfa 110, desenfoque 34 y caída 14. La de los botones: alfa 50, desenfoque 10 y caída 3."
  ],
  "progress_bar": [
    "Nada propio: la demo solo pone el fondo y los datos de muestra."
  ],
  "search_field": [
    "La casilla y las sugerencias, en cristal (`sidebar.rs`, `toolbar.rs`).",
    "Sombras: alfa 60, desenfoque 28 y caída 10 en Ajustes; 50, 18 y 6 en la barra.",
    "La aparición de las sugerencias: usa el `Glide` de la librería; quien lo conecta es la demo (`lib.rs`).",
    "El parpadeo del cursor, cada 530 ms."
  ],
  "segmented_control": [
    "La pastilla en cristal, con sombra (`lib.rs`).",
    "El texto partido por el borde de la lente, ampliado por dentro (`labels.rs`).",
    "El saltito al marcar varias: usa el `Glide` de la librería; quien lo conecta es la demo (`toggles.rs`). Va de -10 a 0."
  ],
  "settings_window": [
    "Lente levantada de los interruptores y deslizadores (`paint_lifted`): sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5."
  ],
  "setup_wizard": [
    "Lente levantada de los interruptores y deslizadores (`paint_lifted`): sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5.",
    "La instalación simulada, 3,5 s."
  ],
  "sheet": [
    "Cristal por capas (`glass.rs`): lo de detrás con desenfoque 20 y color avivado 1,45, el borde curva la luz 22, tinte a medias y filos.",
    "Sombra: negra con alfa 80, desenfoque 44 y caída 18. Con la ventana de detrás, alfa 80, desenfoque 40 y caída 18.",
    "Lente levantada de los interruptores y deslizadores (`paint_lifted`): sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5.",
    "Los iconos de muestra: AudioLines, Share y Watch de Lucide."
  ],
  "sidebar": [
    "Cristal por capas (`glass.rs`): lo de detrás con desenfoque 20 y color avivado 1,45, el borde curva la luz 22, tinte a medias y filos.",
    "Sombra: negra con alfa 80, desenfoque 44 y caída 18.",
    "Esconder la barra: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`).",
    "Los iconos de las barras de muestra, de Lucide (`data.rs`)."
  ],
  "slider": [
    "La lente: sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5; borde oscuro de 1,5 y el brillo y filo del cristal (`paint_lifted`)."
  ],
  "spotlight": [
    "La fusión de las gotas con sus cuellos y su cristal (`style.rs`).",
    "El alto de los resultados: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`).",
    "El parpadeo del cursor, cada 530 ms.",
    "La presentación: arranca a la vista, y «Continuar», Enter, Escape o empezar a escribir la quitan; la tarjeta se encoge con su `Glide` y el estado `leaving_intro` evita que salgan las etiquetas mientras tanto (`state.rs`)."
  ],
  "stepper": [
    "La cápsula en cristal (`paint.rs`).",
    "Sombra que crece al encenderse: alfa de 30 a 60, desenfoque de 4 a 14 y caída de 1 a 4, según `Liquid::glow`."
  ],
  "storage_bar": [
    "La tarjeta de cristal de detrás (`paint_glass`), solo de escenario."
  ],
  "switch": [
    "La lente: gota de cristal que desenfoca 7 lo de detrás, con brillo y filo (`paint_drop`).",
    "Su sombra: negra con alfa 60 según lo levantada, desenfoque 10 y caída 4."
  ],
  "table": [
    "El consejo de cristal (`tip.rs`).",
    "Sombras: alfa 70, desenfoque 28 y caída 10; y 28, 14 y 4.",
    "La aparición del consejo: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`).",
    "Los iconos de las filas de muestra, de Lucide (`data.rs`)."
  ],
  "tag": [
    "El contador y los avisos en cristal (`counter.rs`, `notices.rs`).",
    "Sombra: negra con alfa 70, desenfoque 22 y caída 8.",
    "El saltito del contador, con `Bounce` de la librería."
  ],
  "text_field": [
    "El campo en cristal (`paint.rs`).",
    "Sombra: negra con alfa 60, desenfoque 24 y caída 8.",
    "El parpadeo del cursor, cada 530 ms.",
    "El doble clic, hasta 400 ms entre los dos."
  ],
  "toolbar": [
    "Los grupos y el menú en cristal (`paint.rs`, `menu.rs`).",
    "Sombras: alfa 80, desenfoque 40 y caída 18 en la ventana; 36, 14 y 4 en los grupos; 60, 28 y 10 en el menú.",
    "El difuminado de la barra y lo que pasa por debajo (`paint_gradual_blur`).",
    "Desplegar el buscador: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`).",
    "Los iconos de los botones de muestra (`groups.rs`)."
  ],
  "tooltip": [
    "La ayuda, el consejo y la etiqueta del Dock, en cristal (`help.rs`, `tip.rs`, `dock.rs`).",
    "Sombras: alfa 55, desenfoque 12 y caída 4 en la ayuda; 70, 28 y 10 en el consejo.",
    "La aparición, con `Bounce` de la librería."
  ],
  "update_card": [
    "Cristal de gota (`paint_drop`) con colores propios para claro y oscuro (`glass.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12."
  ],
  "update_window": [
    "La descarga simulada, 4 s."
  ],
  "volume_hud": [
    "Cristal de gota (`paint_drop`) con colores propios para claro y oscuro (`glass.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12.",
    "El marco que se abomba por el borde (`edge_paint.rs`).",
    "El estilo de borde sale con `Bounce` y se esconde a los 1,8 s (`edge.rs`).",
    "El nivel que se mueve: usa el `Glide` de la librería; quien lo conecta es la demo (`lib.rs`)."
  ],
  "volume_panel": [
    "Cristal de gota (`paint_drop`) con colores propios para claro y oscuro (`glass.rs`).",
    "Sombra: negra con alfa 70, desenfoque 30 y caída 12.",
    "Lente levantada de los interruptores y deslizadores (`paint_lifted`): sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5.",
    "Abrir «Opciones avanzadas»: `Glide` de la librería de 0 a 100, y `value() / 100.0` va como `open` del mezclador (`mixing.rs`).",
    "Los iconos de las salidas: Headphones, Monitor y Speaker de Lucide (`menu.rs`), y los logos de las apps de muestra (`public/demos/iconos`)."
  ],
  "wheel_picker": [
    "Las filas aplastadas arriba y abajo (`paint_text_squashed`)."
  ],
  "widgets": [
    "El escritorio con su velo y la sombra de cada widget: negra con alfa 70, desenfoque 30 y caída 10 (`stage.rs`).",
    "El cambio de tamaño: usa el `Glide` de la librería; quien lo conecta es la demo (`stage.rs`).",
    "La entrada de los datos, tras 1,2 s."
  ],
  "window": [
    "Sombra: negra con alfa 28, desenfoque 14 y caída 4.",
    "Minimizar, cerrar y volver: usa el `Glide` de la librería; quien lo conecta es la demo (`state.rs`).",
    "La ventana encoge y se desvanece al irse (`paint.rs`)."
  ],
  "window_controls": [
    "Nada propio: la demo solo pone el fondo y los datos de muestra."
  ]
}

/** De qué depende un componente, leído de su `Cargo.toml`. */
export const dependeDe = (cargo: string) => {
  const bloque = cargo.split("[dependencies]")[1]?.split("\n[")[0] ?? ""
  return [...bloque.matchAll(/^(dokka-[a-z-]+)/gm)].map((m) => m[1])
}
