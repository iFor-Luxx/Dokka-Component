// La presentación de cada componente (bajo el título de su página) y su guía de
// uso. También van a llms-full.txt, para que una IA sepa cuándo y cómo usarlo.

export type Uso = {
  /** Qué es, cómo se ve y cómo se usa. Va bajo el título. */
  texto: string
  /** Sitios concretos donde usarlo. */
  donde: string[]
  /** Casos en los que no, cada uno con el componente que conviene. */
  evita: string[]
  /** Cómo integrarlo. Los nombres del código van entre `acentos graves`. */
  como: string[]
  /** Muestra además la tabla de props en la página. */
  props?: boolean
}

export const uso: Record<string, Uso> = {
  alert: {
    texto: "Alert es la alerta de macOS: una tarjeta de cristal que aparece en el centro de la ventana, la oscurece y no deja seguir hasta que se responde. Muestra un icono, un título, una explicación corta y hasta tres botones en cápsula, y puede sumar un triángulo de precaución, una casilla o un campo de contraseña. Aparece creciendo, se sacude cuando la respuesta no vale y responde a Intro y Escape.",
    donde: [
      "Confirmar una acción que no se puede deshacer, como borrar para siempre.",
      "Pedir una contraseña antes de un cambio delicado.",
      "Informar de un error que impide continuar y exige respuesta.",
    ],
    evita: [
      "La acción es frecuente o se puede deshacer: hazla sin preguntar y ofrece deshacer.",
      "Solo quieres informar de que algo terminó: usa Notification.",
      "Hay que rellenar varios datos: usa Sheet.",
    ],
    como: [
      "Crea los botones con `AlertButton::new` y su `AlertRole`; en una acción destructiva usa `Destructive` y no marques ningún principal.",
      "Dibuja con `alert`, resuelve el ratón con `alert_hit` y pasa las teclas a `alert_key` para Intro y Escape.",
      "Guarda un `AlertMotion`: `open` al mostrarla, `shake` si la respuesta no vale, `close` al salir, y llama a `tick` cada fotograma hasta que `is_gone`.",
      "Escribe un título que diga qué va a pasar y botones con el verbo (Eliminar, no Aceptar).",
    ],
  },
  app_grid: {
    texto: "App Grid muestra las apps de un escritorio en dos estilos. Launchpad es la cuadrícula a pantalla completa: siete columnas con el nombre debajo, resaltado bajo el cursor y páginas según la pantalla. Apps es la ventana de cristal de macOS Tahoe: título con búsqueda, píldoras de categoría (las de Tag) que llenan el ancho, una fila de sugeridas y las apps por categoría, de la A a la Z o en lista, con una barra fina al desplazarse.",
    donde: [
      "El lanzador de apps de un escritorio propio.",
      "Una biblioteca de juegos o de proyectos que se reconocen por su imagen.",
      "Cualquier colección grande que se recorre por páginas.",
    ],
    evita: [
      "Son pocas apps de uso constante: usa Dock.",
      "Importan varios datos de cada elemento (fecha, tamaño): usa Table.",
      "El usuario ya sabe el nombre de lo que busca: usa Spotlight.",
    ],
    como: [
      "Calcula con `page_capacity` cuántas apps caben en la pantalla y pasa solo las de la página actual.",
      "Dibuja con `app_highlight`, `app_icons` y `app_texts`; `app_at` dice qué app hay bajo el cursor.",
      "Combínalo con Page Dots para las páginas y con Search Field para filtrar; si el filtro no encuentra nada, muestra `empty_label`.",
      "Para el estilo Apps, pasa todas las apps ya ordenadas en `AppsProps` (cada una con su categoría y si es sugerida; `view` elige Categories, Grid o List) y dibuja con `apps_window`: `frame` (el cristal con la cabecera) y `content` (las apps, ya recortadas); `apps_hit` dice si se pulsó una app, una píldora, la ficha, el botón ⋯ o el campo, y `apps_max_scroll` limita el desplazamiento.",
    ],
  },
  app_tile: {
    texto: "App Tile es la baldosa cuadrada y muy redondeada en la que se presenta el icono de una app. Los iconos llegan con formas distintas: los que ya llenan un cuadrado ocupan toda la baldosa y las siluetas, como un círculo o un escudo, se centran sobre un degradado claro sacado de sus propios colores. El resultado es que todas las apps se ven con el mismo tamaño y la misma forma.",
    donde: [
      "Iconos de apps instaladas que llegan con formas distintas.",
      "Un lanzador, un buscador o una lista donde todos deben verse parejos.",
      "Delante de App Grid o Dock para uniformar sus iconos.",
    ],
    evita: [
      "Son iconos de acciones (guardar, borrar): van sin baldosa, dentro de un Button o una Toolbar.",
      "Es una foto o una carátula: muéstrala tal cual.",
    ],
    como: [
      "Llama a `app_tile` con el icono original y el tema; devuelve la imagen ya compuesta o nada si no puede.",
      "Hazlo una vez por icono y guarda el resultado: no lo repitas en cada fotograma.",
    ],
  },
  background_panel: {
    texto: "Background Panel es el panel de las apps que siguen funcionando sin ventana a la vista. En un solo cristal muestra una fila por app, con su icono y su nombre: al pulsar la fila se abre y con la X se sale de ella. Si no hay ninguna, lo dice en lugar de quedarse en blanco.",
    donde: [
      "Colgado de un icono de la barra superior.",
      "Ver lo que sigue funcionando por detrás y cerrarlo.",
      "El papel de la bandeja del sistema en un escritorio propio.",
    ],
    evita: [
      "Quieres cambiar entre apps con ventana: usa Dock o Preview Card.",
      "Son acciones sueltas y no apps: usa Menu Panel.",
    ],
    como: [
      "Crea cada entrada con `BackgroundApp::new` y mide el panel con `background_size`.",
      "Dibuja con `background_panel` y resuelve con `background_hit`: la fila abre la app y la X sale de ella; tu aplicación hace el trabajo.",
      "Con las flechas del teclado, avanza con `background_next`.",
    ],
  },
  battery_panel: {
    texto: "Battery Panel es el menú de batería de macOS: un cristal que cuelga de la barra con el porcentaje del equipo, de dónde se alimenta y el acceso a los ajustes. En el estilo Lista añade los modos de energía, los aparatos conectados y las apps que más gastan; en el estilo Anillos dibuja un anillo por cada aparato y marca con un rayo el que está cargando.",
    donde: [
      "Colgado del icono de batería de una barra superior.",
      "Elegir el modo de energía y ver qué gasta más.",
      "Revisar la carga de ratón, auriculares y teléfono.",
    ],
    evita: [
      "El equipo no tiene batería ni accesorios que la usen: no lo muestres.",
      "Quieres tenerla siempre a la vista en el escritorio: usa Widgets.",
    ],
    como: [
      "Dibuja con `battery_panel` tras medirlo con `battery_panel_size`; la lista sirve para actuar y los anillos para consultar.",
      "`battery_hit` devuelve el modo, la app o los ajustes pulsados: el cambio lo aplica tu aplicación.",
      "Crea `BatteryPanelIcons` una vez y reutilízalo.",
    ],
  },
  button: {
    texto: "Button es el botón de la librería, la pieza con la que se lanza una acción. Tiene tres aspectos (principal, secundario y destructivo), una versión en píldora para los avisos y un botón redondo de cristal para cerrar o volver. El redondo es de Liquid Glass: se enciende con el cursor, crece al mantenerlo pulsado, se deja arrastrar un poco y vuelve a su sitio rebotando.",
    donde: [
      "Acciones concretas como Guardar, Cancelar o Eliminar.",
      "El pie de diálogos, ventanas y tarjetas.",
      "El botón redondo, para cerrar o volver sobre contenido.",
    ],
    evita: [
      "La acción enciende o apaga algo: usa Switch.",
      "Son varias acciones detrás de un solo botón: usa Dropdown Menu.",
      "Se elige una vista entre varias: usa Segmented Control.",
    ],
    como: [
      "Dibuja con `button` y comprueba el clic con `button_hit`; tu aplicación le dice si el cursor está encima o pulsando.",
      "Usa `Accent` solo en la acción más probable (una por vista), `Muted` en las demás y `Danger` en las destructivas.",
      "Para el redondo usa `round_button` y, si quieres el cristal elástico, guarda un `Liquid` por botón y llama a `tick`.",
      "Distingue la acción preferida por el estilo, no por el tamaño.",
    ],
  },
  checkbox: {
    texto: "Checkbox reúne las dos casillas de selección de macOS, cada una con su texto a la derecha. La casilla cuadrada marca o desmarca una opción y puede quedar a medias, con un guion, cuando solo parte de un grupo está activa. El botón de opción es circular y sirve para elegir una sola entre varias.",
    donde: [
      "Opciones independientes que se pueden combinar.",
      "Aceptar unas condiciones o recordar una elección.",
      "Elegir una entre dos a cinco alternativas, con el botón de opción.",
    ],
    evita: [
      "Es un ajuste importante que se aplica al momento: usa Switch.",
      "Hay más de cinco opciones excluyentes: usa Dropdown List.",
      "Es una acción y no un estado: usa Button.",
    ],
    como: [
      "Dibuja con `checkbox` o `radio_button` y detecta el clic con `checkbox_hit`, que incluye el texto.",
      "Para una casilla que gobierna a otras, calcula su estado con `check_group_state`: queda en `Mixed` si no coinciden.",
      "En un grupo de botones de opción, tu aplicación deja marcado solo uno.",
    ],
  },
  color_well: {
    texto: "Color Well es una casilla pintada con un color que, al pulsarla, permite cambiarlo. Puede abrir un globo de cristal con muestras rápidas o la ventana de colores completa, con rueda, deslizadores, lápices, opacidad, cuentagotas y casillas para guardar los favoritos. Los colores también se pueden arrastrar de una casilla a otra.",
    donde: [
      "El color del texto o del fondo en un editor.",
      "El color de una etiqueta, categoría o calendario.",
      "El tema o color de acento de una app.",
    ],
    evita: [
      "Solo hay unos pocos colores con significado (estados): ofrécelos con nombre en Segmented Control o Dropdown List.",
      "El color no lo puede cambiar el usuario: pinta una Tag.",
    ],
    como: [
      "Dibuja la casilla con `color_well` y pinta en orden las `Layer` que devuelve.",
      "Al pulsarla, abre `swatch_popover` para los colores rápidos o `color_picker` dentro de una Window para el control total.",
      "En la ventana, usa `picker_hit` para saber qué se pulsó y `picker_drag` mientras se arrastra; guarda el valor como `ColorValue`.",
    ],
  },
  combo_box: {
    props: true,
    texto: "Combo Box es una casilla donde se puede escribir cualquier cosa o elegir de una lista que se abre debajo. Une la libertad de un campo de texto con la rapidez de las opciones habituales; lo que se escribe a mano no se añade a la lista. En el estilo Autocompletar termina la palabra mientras se escribe y filtra las sugerencias.",
    donde: [
      "El tamaño de letra o el porcentaje de zoom.",
      "La ciudad o el país en un formulario que admite otros.",
      "Direcciones, rutas o búsquedas ya usadas.",
    ],
    evita: [
      "Solo valen las opciones de la lista: usa Dropdown List.",
      "No hay opciones que sugerir: usa Text Field.",
      "Se busca contenido y no se rellena un dato: usa Search Field.",
    ],
    como: [
      "Guarda lo escrito en un `TextEdit`; dibuja la casilla con `combo_box` y la lista con `combo_list`.",
      "Filtra con `combo_matches` y, si quieres autocompletado, aplica `combo_complete` tras cada letra.",
      "Pon un valor inicial de la propia lista y una etiqueta delante que diga qué se espera.",
      "No añadas a la lista lo que el usuario escribe a mano.",
    ],
  },
  control_center_panel: {
    texto: "Control Center Panel es el centro de control al estilo de macOS Tahoe: una rejilla de piezas de cristal con los ajustes rápidos del equipo, como la red, la música, el brillo y el sonido. Cada pieza crece y se enciende al pulsarla, y las que se acercan al moverlas se funden entre sí como un líquido. Tiene además un modo de edición para quitar controles.",
    donde: [
      "Colgado de la barra superior de un escritorio.",
      "Reunir lo que se cambia a menudo: red, brillo, sonido y música.",
      "Una app de sistema que quiera atajos rápidos.",
    ],
    evita: [
      "Son preferencias que se tocan de vez en cuando: usa Settings Window.",
      "Solo es el sonido: usa Volume Panel.",
      "Son acciones de un documento: usa Toolbar.",
    ],
    como: [
      "Mide con `control_center_size` y dibuja con `control_center_panel`, o con `control_center_liquid` para las piezas elásticas.",
      "`control_center_hit` dice qué control se pulsó; `control_center_slider_value` convierte el arrastre en volumen.",
      "El componente no toca el sistema: tu aplicación cambia la red, el brillo o el sonido.",
    ],
  },
  control_gallery: {
    texto: "Control Gallery es la ventana donde se elige qué aparece en el centro de control. A la izquierda lista las categorías y a la derecha muestra cada control tal como se verá, con el mismo tamaño y dibujo y su nombre debajo. Un botón Aceptar queda siempre abajo para terminar.",
    donde: [
      "Personalizar el centro de control.",
      "Un modo de edición donde se añaden piezas a un tablero.",
      "Elegir accesos rápidos entre muchos, ordenados por categoría.",
    ],
    evita: [
      "No se puede personalizar nada: no la muestres.",
      "Son opciones de sí o no: usa Table agrupada con Switch.",
    ],
    como: [
      "Dibuja con `gallery_panel` y resuelve el ratón con `gallery_hit`: categoría, control, búsqueda o Aceptar.",
      "`visible_items` filtra según la categoría elegida y lo escrito.",
      "Úsala junto a Control Center Panel en modo edición.",
    ],
  },
  date_picker: {
    texto: "Date Picker es el selector de fecha y hora, con las formas que usa Apple. El estilo Compacto muestra la fecha en una cápsula que se despliega en un calendario; En línea lo abre dentro de la propia fila; Calendario es el que sale al pulsar el reloj; Hora se elige girando ruedas y Campo la ajusta con flechas. Al tocar el título del calendario se salta de mes y año sin pasar uno a uno.",
    donde: [
      "Citas, vencimientos y recordatorios.",
      "La hora de una alarma o de un apagado programado.",
      "Los ajustes de fecha y hora.",
    ],
    evita: [
      "La fecha es lejana y conocida, como la de nacimiento: deja escribirla en Text Field.",
      "Es un número que no es fecha: usa Stepper.",
      "Solo quieres mostrar la fecha: escribe el texto.",
    ],
    como: [
      "Dibuja la fila con `date_picker_row` y la cápsula con `date_picker_pill`; el calendario es el de `calendar_panel` y las horas usan `Wheel`.",
      "Calcula con `date_add` y `month_shift` en lugar de sumar días a mano.",
      "Elige el estilo según el sitio: compacto en formularios, calendario cuando importa el día de la semana, campo para ajustes pequeños.",
    ],
  },
  disclosure: {
    texto: "Disclosure agrupa los controles que muestran y ocultan detalles, para que una ventana no enseñe todo a la vez. El triángulo con texto abre una zona de opciones, el botón cuadrado de cristal amplía el control que tiene al lado y los grupos son tarjetas que se abren al pulsar su título. En los tres, el contenido sale frenando, sin saltos.",
    donde: [
      "Opciones avanzadas de una exportación o impresión.",
      "Ampliar un diálogo de guardar con el árbol de carpetas.",
      "Preguntas frecuentes o secciones largas de ayuda.",
    ],
    evita: [
      "Lo escondido es lo que casi todos necesitan: déjalo a la vista.",
      "Son vistas del mismo nivel que se alternan: usa Segmented Control.",
      "Son carpetas con muchos niveles: usa Table en árbol o Sidebar.",
    ],
    como: [
      "Elige `disclosure_triangle` para una zona de opciones, `disclosure_button` junto al control que amplía y `disclosure_group` para tarjetas.",
      "Pasa `open` entre 0 y 1, anímalo con `Glide` y recorta el contenido a lo que haya salido.",
      "Pon un texto que diga qué se va a mostrar y no más de un botón de este tipo por vista.",
    ],
  },
  dock: {
    props: true,
    texto: "Dock es la barra de apps del escritorio de macOS, hecha de cristal. Agranda los iconos al acercar el cursor, muestra el nombre del que se señala, marca con un punto las apps abiertas y separa con una línea las ventanas minimizadas. Puede ir en distintos bordes de la pantalla y, al ocultarse, deja una pequeña línea para volver a llamarlo.",
    donde: [
      "El lanzador principal de un escritorio propio.",
      "Apps y ventanas minimizadas siempre a mano.",
      "Una barra de herramientas flotante de pocas piezas con icono.",
    ],
    evita: [
      "Quieres moverte entre las secciones de una app: usa Sidebar o Segmented Control.",
      "Hay decenas de apps: usa App Grid.",
      "Son acciones de un documento: usa Toolbar.",
    ],
    como: [
      "Calcula la geometría con `dock_layout` y dibuja con `dock`; `dock_hit` devuelve el índice del icono bajo el cursor.",
      "Pasa en las props la posición del cursor para la ampliación, y repinta cuando se mueva.",
      "Al ocultarlo, dibuja `home_line` y usa `home_line_touch` para volver a mostrarlo.",
      "Combínalo con Preview Card para las ventanas de cada app.",
    ],
  },
  dropdown_list: {
    texto: "Dropdown List es el botón desplegable de macOS: una casilla que muestra la opción elegida, con dos flechas a un lado. Al pulsarla, el menú se abre justo encima con esa opción en el mismo sitio y marcada, de modo que cambiar a la de al lado es un movimiento mínimo.",
    donde: [
      "Idioma, zona horaria o tamaño de papel.",
      "Un ajuste con varias opciones fijas y poco sitio.",
      "Filas de formularios y ventanas de ajustes.",
    ],
    evita: [
      "Las entradas son acciones y no valores: usa Dropdown Menu.",
      "Se puede escribir algo distinto: usa Combo Box.",
      "Hay dos o tres opciones: usa Segmented Control o Checkbox.",
    ],
    como: [
      "Dibuja la casilla con `dropdown_list_button`; al pulsarla coloca el menú con `dropdown_list_menu_bounds` y dibuja `dropdown_list_menu`.",
      "`dropdown_list_hit` devuelve la opción bajo el cursor; guarda tú cuál está elegida.",
      "Pon siempre una opción elegida de partida.",
    ],
  },
  dropdown_menu: {
    texto: "Dropdown Menu es un botón que se convierte en una lista corta de acciones. Al pulsarlo se ilumina, se hincha como una gota y se asienta en forma de menú, con acciones grandes acompañadas de icono, separadores y acciones de peligro en otro color. El estilo Compacto nace de un botón redondo de tres puntos.",
    donde: [
      "Compartir, duplicar o eliminar un archivo.",
      "Las acciones de una tarjeta o de una fila.",
      "El botón de tres puntos de una barra (estilo Compacto).",
    ],
    evita: [
      "Se elige un valor que debe quedar a la vista: usa Dropdown List.",
      "Es el menú del clic derecho: usa Menu Panel.",
      "Es una sola acción: usa Button.",
    ],
    como: [
      "Crea las filas con `DropdownRow::item` y márcalas con `icon` o `destructive`; añade `Separator` entre grupos.",
      "Coloca con `dropdown_menu_bounds`, dibuja con `dropdown_menu` y resuelve con `dropdown_menu_hit`; `dropdown_menu_next` sirve para las flechas.",
      "Para la animación de gota guarda un `DropdownDrop`, llama a `tick` en cada fotograma y pasa `frame` a `dropdown_morph`: devuelve el cristal para `scene.overlay` y las acciones para `scene.submenu`. Los iconos de las acciones están en `dokka-icons` (`action_rename_icon`, `action_delete_icon`…).",
      "Pocas acciones y con nombre corto; la peligrosa al final.",
    ],
  },
  gradual_blur: {
    texto: "Gradual Blur es un desenfoque que va creciendo hacia un borde. El contenido que pasa por debajo se apaga poco a poco en lugar de cortarse con una línea, como en las barras de macOS. Se puede elegir el borde, la fuerza y el color del fondo sobre el que se usa.",
    donde: [
      "Cabeceras y pies fijos sobre listas que se desplazan.",
      "Barras sin fondo sobre contenido de colores.",
      "El pie de una imagen con texto encima.",
    ],
    evita: [
      "Debajo no se mueve nada: usa un color liso.",
      "Hay que leer el contenido hasta el borde: deja una separación normal.",
    ],
    como: [
      "Describe el efecto con `gradual_blur`, indicando el borde donde es más fuerte, el color de fondo y su intensidad.",
      "Pinta primero el contenido, luego el desenfoque y encima los controles.",
      "Describe el desenfoque y lo aplica el pintor: el de Windows aún no desenfoca dentro de una ventana.",
    ],
  },
  language_panel: {
    texto: "Language Panel es la lista para cambiar de idioma que cuelga de la barra superior. En un cristal oscuro muestra una fila por idioma instalado, con su código a la derecha, una marca en el que está en uso y, al final, el acceso a los ajustes. En la barra, el idioma activo se representa con su código en texto.",
    donde: [
      "Colgado de la barra superior.",
      "Cambiar de teclado o de idioma sin entrar en los ajustes.",
      "Apps usadas en varios idiomas a la vez.",
    ],
    evita: [
      "El idioma se elige una sola vez: usa Dropdown List dentro de los ajustes.",
    ],
    como: [
      "Mide con `language_size`, dibuja con `language_panel` y resuelve con `language_hit`.",
      "Pasa los idiomas instalados con su nombre completo; el que está en uso lleva la marca.",
      "El componente no cambia el idioma: lo hace tu aplicación.",
    ],
  },
  menu_panel: {
    texto: "Menu Panel es el menú contextual de macOS, el que aparece con el clic derecho. Lista las acciones en filas con resaltado, admite líneas separadoras, marcas en la opción elegida y submenús. Su punta sale del mismo cuerpo y señala lo que se pulsó sin taparlo.",
    donde: [
      "El clic derecho sobre un archivo, un icono o la línea del Dock.",
      "Opciones de vista con marcas.",
      "Acciones agrupadas con un nivel de submenú.",
    ],
    evita: [
      "Es la única forma de llegar a una acción: ponla también en un sitio visible.",
      "Cuelga de un botón a la vista: usa Dropdown Menu.",
      "Se elige el valor de un campo: usa Dropdown List.",
    ],
    como: [
      "Crea las filas con `MenuRow::item`, `MenuRow::checked` y `MenuRow::submenu`.",
      "Mide con `menu_size`, dibuja con `menu_overlay` y resuelve con `menu_row_at`; los submenús usan `submenu_overlay`.",
      "Pocas entradas, las más usadas primero; oculta las que no apliquen y no pases de un nivel de submenú.",
    ],
  },
  menubar: {
    texto: "Menubar es la barra superior de un escritorio, completa y lista para usar. A la izquierda lleva el logotipo y el nombre de la app; a la derecha, los iconos de estado y la hora. Es transparente y de cada icono cuelga su panel (red, sonido, batería, calendario, buscador…), uno a la vez, que se desliza al pasar de un icono a otro.",
    donde: [
      "La barra de un escritorio o capa de sistema propia.",
      "Tener a mano red, sonido, batería, calendario y buscador.",
      "Una app de monitorización con varios indicadores.",
    ],
    evita: [
      "Son herramientas de una ventana concreta: usa Toolbar.",
      "Solo necesitas un indicador: usa su panel suelto.",
    ],
    como: [
      "Dibuja con `menubar` y resuelve con `menubar_hit`.",
      "Guarda un `MenubarOpen` (`press`, `hover`, `away`, `tick`) para saber qué panel está abierto, y colócalo con `menubar_anchor`.",
      "Elige el fondo difuminado o en bloque según lo que haya detrás.",
      "Se instala con los paneles que abre.",
    ],
  },
  music_panel: {
    texto: "Music Panel es el control de reproducción de música, como los de macOS Tahoe. Muestra la carátula y el título, y permite pausar, cambiar de canción, arrastrar el avance y activar aleatorio o repetir. Tiene tres formas: la barra del MiniPlayer, la carátula grande con los controles encima y el cuadro del Centro de control.",
    donde: [
      "Un reproductor propio.",
      "Un mini reproductor siempre a la vista.",
      "El control rápido de la música desde la barra o el centro de control.",
    ],
    evita: [
      "Hay que recorrer la biblioteca o las listas: usa Table.",
      "Solo quieres cambiar el volumen: usa Volume Panel.",
    ],
    como: [
      "Dibuja con `music_panel` según el estilo y resuelve con `music_panel_hit`; `music_panel_progress` convierte un clic en posición de la canción.",
      "En el estilo de carátula grande, prepara antes la imagen con `music_panel_cover`.",
      "El componente no reproduce audio: pásale la canción y su avance.",
    ],
  },
  nav_pill: {
    texto: "Nav Pill es una cápsula de cristal con dos flechas, anterior y siguiente, separadas por una línea corta. El cuerpo entero se hincha y se enciende al pulsarlo, se deja arrastrar como si fuera de goma y vuelve a su sitio. El lado que no puede avanzar se muestra apagado.",
    donde: [
      "Atrás y adelante entre carpetas o páginas visitadas.",
      "Pasar de mes en un calendario.",
      "Recorrer resultados uno a uno.",
    ],
    evita: [
      "Se sube y baja una cantidad: usa Stepper.",
      "Hay un número fijo de páginas que conviene ver: usa Page Dots.",
    ],
    como: [
      "Dibuja con `nav_pill_panel`, `nav_pill_highlight`, `nav_pill_divider` y `nav_pill_icons`; `nav_pill_at` dice qué mitad se pulsó.",
      "Indica qué lados están disponibles para que el otro se vea apagado.",
      "Para el cristal elástico pasa un `Liquid` en las props y llama a `tick`.",
    ],
  },
  network_panel: {
    texto: "Network Panel es el menú de red de macOS Tahoe, un cristal que cuelga de la barra. Reúne el interruptor de Wi-Fi, el punto de acceso personal, las redes conocidas con su candado, las demás redes en un apartado que se despliega, la VPN y los ajustes. Con cable muestra la conexión y, sin ninguna red disponible, solo el aviso.",
    donde: [
      "Colgado del icono de red de una barra superior.",
      "Conectarse a una red sin abrir los ajustes.",
      "Ver el estado de la conexión y la VPN.",
    ],
    evita: [
      "Hay que configurar la red a fondo: usa Settings Window.",
      "Solo indicas si hay conexión: usa una Tag.",
    ],
    como: [
      "Mide con `network_size`, dibuja con `network_panel` y resuelve con `network_hit`; con teclado, `network_next`.",
      "Anima el interruptor de Wi-Fi con `network_animate_switch`.",
      "No busca ni conecta redes: pásale la lista y actúa tú.",
    ],
  },
  notification: {
    texto: "Notification es la notificación de macOS: una tarjeta de cristal que entra por la derecha sin interrumpir lo que se está haciendo, con icono, título y texto. Al acercar el cursor aparecen la X y las acciones; se puede responder ahí mismo, descartarla jalándola hacia un lado y apilar las de una misma app.",
    donde: [
      "Un mensaje recibido mientras se hace otra cosa.",
      "Una descarga o exportación terminada.",
      "Un recordatorio con acciones como Responder o Posponer.",
    ],
    evita: [
      "Es un error o exige respuesta antes de seguir: usa Alert.",
      "La información debe quedarse a la vista: usa una Tag o un Widgets.",
      "Contiene datos privados: no la muestres en pantalla.",
    ],
    como: [
      "Dibuja con `notification` y resuelve con `notification_hit`; para agrupar las de una app usa `notification_stack`.",
      "Guarda un `NotificationMotion::arrive` con su duración, avísale con `hover`, `press`, `drag` y `release`, y quítala cuando `is_gone`.",
      "Texto breve (título y hasta tres líneas) y no repitas el mismo aviso.",
    ],
  },
  page_dots: {
    texto: "Page Dots es la fila de puntos que indica cuántas páginas hay y en cuál se está. Va dentro de una cápsula de cristal por la que se puede arrastrar para pasar de página. En el estilo Líquido, el punto activo viaja como una gota que se estira y rebota al llegar.",
    donde: [
      "Las pantallas de bienvenida de una app.",
      "Una galería que se pasa foto a foto.",
      "Las páginas de un lanzador.",
    ],
    evita: [
      "Hay muchas páginas: muestra «3 de 40» o usa Table.",
      "Se salta a cualquiera por su nombre: usa Sidebar o Segmented Control.",
    ],
    como: [
      "Los puntos sueltos son `page_dots` y `dot_at`; la cápsula de Apple es `control_capsule`, `control_dots` y `control_page`.",
      "Para la gota líquida guarda un `DotFlow`, llama a `go` al cambiar de página y a `tick` cada fotograma.",
      "Céntralos abajo del contenido y úsalos solo en páginas con orden.",
    ],
  },
  page_header: {
    texto: "Page Header es la tarjeta que encabeza una página de ajustes. Presenta la sección con un icono de color, un título y hasta dos líneas que explican para qué sirve, antes de llegar a los controles. Puede llevar una X en la esquina para quien ya no quiera verla.",
    donde: [
      "El comienzo de una página de ajustes.",
      "Presentar una función la primera vez que se visita.",
      "Secciones como Almacenamiento o Actualización.",
    ],
    evita: [
      "No hay nada que explicar: pon solo el título de la Window.",
      "Es un aviso que cambia: usa Notification.",
    ],
    como: [
      "Dibuja con `page_header` y reserva `page_header_height`.",
      "Si se puede cerrar, comprueba la X con `page_header_close_bounds` y guarda que no vuelva a salir.",
    ],
  },
  popover: {
    texto: "Popover es la ventana emergente de macOS: un panel pequeño que aparece junto a algo, con una punta que lo señala sin taparlo, y muestra su contenido en tarjetas. Se cierra al pulsar fuera. Si se arrastra se despega: pierde la punta, gana una cabecera con su X y se queda donde se suelte.",
    donde: [
      "Ver o editar un evento del calendario.",
      "Opciones de una herramienta junto a su botón.",
      "Detalles de un elemento sin salir de la vista.",
    ],
    evita: [
      "El contenido es grande o tiene varios pasos: usa Sheet.",
      "Es una explicación corta de un control: usa Tooltip.",
      "Es una lista de acciones: usa Dropdown Menu.",
    ],
    como: [
      "Colócalo con `popover_beside`, que evita tapar lo que lo abrió; dibuja `popover_panel` con el contorno de `popover_outline` y agrupa con `popover_card`.",
      "Ciérralo al pulsar fuera; si se arrastra, cambia a `popover_detached` y atiende `popover_close`.",
      "Muestra uno cada vez y guarda lo editado al cerrarlo.",
    ],
  },
  preview_card: {
    texto: "Preview Card es una vista previa de las ventanas de una app, que brota de su icono en el Dock y se recoge en él. Es casi toda imagen: muestra una ventana por página, con el nombre sobre un difuminado en la parte de abajo. Desde la tarjeta se puede cerrar o fijar la ventana y controlar la música.",
    donde: [
      "Al pasar por un icono del Dock o de una barra de tareas.",
      "Elegir entre varias ventanas de la misma app.",
      "Controlar la música sin abrir el reproductor.",
    ],
    evita: [
      "No tienes imágenes de las ventanas: usa Menu Panel con sus nombres.",
      "Es un explorador de todas las ventanas: usa una cuadrícula.",
    ],
    como: [
      "Guarda un `StackMotion`: `open` desde el centro del icono, `close` al salir y `tick` cada fotograma.",
      "Coloca con `stack_bounds` y dibuja `stack_thumbnails`, `stack_blur`, `stack_title` y `stack_dots`.",
      "Las miniaturas en vivo las aporta tu aplicación.",
    ],
  },
  progress_bar: {
    texto: "Progress Bar reúne los indicadores de que algo está en marcha. La barra fina y el aro muestran cuánto va de una tarea; cuando no se puede saber, se mueven sin parar. Incluye además el indicador giratorio de macOS para las esperas cortas.",
    donde: [
      "Descargas, copias e instalaciones.",
      "La carga de un contenido.",
      "El avance de un proceso largo dentro de una tarjeta.",
    ],
    evita: [
      "La espera es casi instantánea: no muestres nada.",
      "Es el reparto del espacio de un disco: usa Storage Bar.",
      "Son pasos de un formulario: usa Setup Wizard o Sheet.",
    ],
    como: [
      "Si sabes cuánto va, usa `progress_bar` o `progress_circle` con un valor de 0 a 1.",
      "Si no, usa `progress_bar_busy`, `progress_circle_busy` o `progress_spinner` pasando los segundos y repintando cada fotograma.",
      "Cambia a la versión medida en cuanto sepas el total y no alternes entre barra y aro.",
    ],
  },
  search_field: {
    texto: "Search Field es la casilla de búsqueda que va dentro de una app, con su lupa, un texto de ayuda y una X para borrar lo escrito. Puede filtrar los apartados de una barra lateral, desplegar un menú de sugerencias bajo la barra de herramientas o encabezar un lanzador de apps.",
    donde: [
      "Filtrar los apartados de una barra lateral.",
      "Buscar notas, archivos o mensajes dentro de una app.",
      "La cabecera de un lanzador.",
    ],
    evita: [
      "Se busca en todo el equipo: usa Spotlight.",
      "Se rellena un dato con sugerencias: usa Combo Box.",
      "Hay pocos elementos a la vista: no hace falta.",
    ],
    como: [
      "Dibuja con `search_panel`, `search_magnifier`, `search_label` y `search_cursor`.",
      "Filtra mientras se escribe con `search_matches` y borra con `search_clear` y Escape.",
      "Para sugerencias usa `suggestion_menu` y `suggestion_at`.",
      "El texto de ayuda debe decir qué se puede buscar.",
    ],
  },
  segmented_control: {
    texto: "Segmented Control es un conjunto de opciones unidas en una sola cápsula, donde se ve cuál está elegida. La pastilla se hincha como una lente al pulsarla, se puede arrastrar de una opción a otra y encaja sin rebotar. Sirve como pestañas, como selector de color relleno o para marcar varias a la vez.",
    donde: [
      "Cambiar de vista: día, semana, mes.",
      "Un modo con dos a cinco opciones cortas.",
      "Formato de texto, marcando varias a la vez.",
    ],
    evita: [
      "Son muchas opciones o con nombres largos: usa Dropdown List.",
      "Es encender o apagar una cosa: usa Switch.",
      "Son secciones de toda la app: usa Sidebar.",
    ],
    como: [
      "Dibuja con `segmented_panels` y `segmented_texts`; `segmented_at` dice la opción pulsada.",
      "Para la lente que se arrastra guarda un `SegmentedGlide` (`press`, `drag`, `release`, `tick`) y usa `segmented_liquid`.",
      "Para varias a la vez usa `segmented_toggles`.",
      "Segmentos del mismo ancho, con texto o con icono, sin mezclar.",
    ],
  },
  settings_window: {
    texto: "Settings Window es una ventana de ajustes completa y ya montada. Tiene una barra lateral con buscador y las páginas General, Acerca de, Actualización, Almacenamiento, Fecha y hora, Idioma, Dock y Barra superior, con sus interruptores, deslizadores y listas. La app le da los valores y ella avisa de qué se pulsó.",
    donde: [
      "Las preferencias de un escritorio propio.",
      "Punto de partida para los ajustes de una app de sistema.",
      "Una app con muchas secciones de configuración.",
    ],
    evita: [
      "Tu app tiene cuatro ajustes: monta una Window con Table y Switch.",
      "Es una configuración inicial paso a paso: usa Setup Wizard.",
    ],
    como: [
      "Dibuja con `settings_window`, que devuelve un `SettingsWindow`; `hit` dice qué control hay en cada punto.",
      "Guarda tú los valores y vuelve a dibujar al cambiarlos.",
      "Elige qué páginas muestra con los datos que le pasas; no se edita el componente.",
    ],
  },
  setup_wizard: {
    texto: "Setup Wizard es el asistente de instalación de una aplicación, de principio a fin. Incluye las pantallas de bienvenida, opciones, progreso, final, error y desinstalación, con el nombre de la app que se le indique. El fondo de la ventana es transparente para poner detrás una imagen o un color propios.",
    donde: [
      "El instalador de tu aplicación.",
      "La primera puesta en marcha con permisos y preferencias.",
      "La desinstalación con confirmación.",
    ],
    evita: [
      "No hay nada que decidir: instala y avisa con Notification.",
      "Son unos pasos cortos dentro de una app abierta: usa Sheet.",
    ],
    como: [
      "Dibuja con `setup_wizard` indicando la pantalla (`SetupScreen`) y el nombre de la app.",
      "`setup_wizard_hit` devuelve el control pulsado; tu código decide el siguiente paso e instala.",
      "El fondo es transparente: pon detrás tu imagen o color.",
    ],
  },
  sheet: {
    props: true,
    texto: "Sheet es la hoja de macOS: una tarjeta de cristal que baja desde la parte superior de su ventana y la atenúa hasta que se cierra. Lleva un título, un texto, el contenido que haga falta (campos, casillas, listas) y los botones abajo a la derecha. También puede subir desde abajo, como en iPhone y iPad, y estirarse jalando de su barrita.",
    donde: [
      "Guardar un archivo eligiendo nombre y carpeta.",
      "Mostrar las novedades de una versión.",
      "Un asistente corto de pocos pasos.",
    ],
    evita: [
      "La tarea es larga o hay que seguir usando la ventana: ábrela en otra Window.",
      "Es una confirmación breve: usa Alert.",
      "Son unos detalles junto a un control: usa Popover.",
    ],
    como: [
      "Define las filas con `SheetItem` y los botones con `SheetButton::new`, el principal el último.",
      "Dibuja con `sheet`, resuelve con `sheet_hit` y pasa Intro y Escape a `sheet_key`.",
      "Anima con `SheetMotion`; la inferior que se estira usa `SheetDrawer`.",
      "Una sola hoja cada vez, y no juntes Cancelar, Atrás y el principal.",
    ],
  },
  sidebar: {
    texto: "Sidebar es la barra lateral de macOS, la que organiza las zonas de una ventana. Tiene secciones con título que se pliegan, filas con icono, nombre y contador, un segundo nivel y la fila elegida en azul. Puede flotar sobre el contenido, llegar hasta el borde de la ventana o quedar fija a un lado.",
    donde: [
      "Carpetas de un explorador de archivos.",
      "Cuadernos y etiquetas de una app de notas.",
      "Las categorías de una ventana de ajustes.",
    ],
    evita: [
      "Solo hay dos o tres vistas: usa Segmented Control.",
      "La jerarquía tiene más de dos niveles: usa Table en árbol.",
      "Son acciones y no lugares: usa Toolbar.",
    ],
    como: [
      "Dibuja con `sidebar` y resuelve con `sidebar_hit`; `sidebar_step` mueve la selección con las flechas.",
      "Guarda tú qué sección está abierta, qué fila elegida y el desplazamiento.",
      "Elige flotante, al borde o fija según si el contenido debe pasar por debajo.",
    ],
  },
  slider: {
    texto: "Slider es el deslizador: un riel con un tirador que se arrastra para ajustar un valor entre un mínimo y un máximo. Al mantenerlo pulsado, el tirador se abre en una lente transparente. También puede marcar el valor de fábrica, para volver a él de un vistazo.",
    donde: [
      "Volumen y brillo.",
      "Tamaño, velocidad o intensidad con vista previa.",
      "Un ajuste con valor de fábrica al que volver.",
    ],
    evita: [
      "Hace falta una cifra exacta: usa Stepper o Text Field.",
      "Solo hay unas pocas posiciones con nombre: usa Segmented Control.",
    ],
    como: [
      "Obtén el riel con `slider_track_bounds`, dibuja con `slider_panels` y convierte el cursor en valor (0 a 1) con `slider_hit` y `slider_value_at`.",
      "Para la lente guarda un `Swell` y usa `slider_liquid`.",
      "Aplica el cambio mientras se arrastra y escala el valor a tu rango.",
    ],
  },
  spotlight: {
    texto: "Spotlight es el buscador del sistema, como el de macOS: una barra de cristal que flota sobre todo lo demás. Si se deja vacía, de ella brotan accesos redondos a apps, archivos, personas y acciones; al escribir muestra los resultados, con etiquetas para filtrarlos y una propuesta de autocompletado. La primera vez puede mostrar una breve presentación bajo la barra, con qué es y para qué sirve, y un botón Continuar.",
    donde: [
      "El lanzador de un escritorio, abierto con un atajo.",
      "La paleta de comandos de una app grande.",
      "Buscar apps, archivos, personas y acciones a la vez.",
    ],
    evita: [
      "Solo se busca dentro de una ventana: usa Search Field.",
      "Se elige de una lista pequeña: usa Combo Box.",
    ],
    como: [
      "Filtra con `filter_spotlight_items`, mide con `spotlight_size` y dibuja con `spotlight_panel`.",
      "`spotlight_hit` resuelve el ratón y `spotlight_completion` da el texto sugerido.",
      "Tu aplicación busca y le pasa los resultados; ábrelo centrado y ciérralo con Escape.",
      "La presentación de la primera vez se pide con `SpotlightProps::intro`; tu aplicación recuerda que ya se vio.",
    ],
  },
  stepper: {
    props: true,
    texto: "Stepper es una cápsula pequeña con dos botones que suben y bajan un valor de paso en paso. No muestra el número por sí mismo: acompaña al campo o al texto que lo enseña. Al mantenerlo pulsado repite cada vez más rápido, y tiene la forma vertical del Mac y la horizontal de iPhone y iPad.",
    donde: [
      "Número de copias o de invitados.",
      "Tamaño de letra o minutos de un temporizador.",
      "Ajustes finos junto a una casilla donde también se escribe.",
    ],
    evita: [
      "El recorrido es grande y no importa la cifra exacta: usa Slider.",
      "Se pasa de página o de elemento: usa Nav Pill.",
      "Se elige una hora completa: usa Wheel Picker o Date Picker.",
    ],
    como: [
      "Dibuja con `stepper` y muestra el valor tú: él no lo enseña.",
      "Con `stepper_hit` sabes el lado y con `stepper_step` calculas el nuevo valor dentro del rango.",
      "Guarda un `StepperHold` para repetir al mantenerlo y activa `at_min` y `at_max` en los límites.",
    ],
  },
  storage_bar: {
    texto: "Storage Bar muestra de qué está ocupado un disco. La tarjeta completa presenta el nombre del disco, el espacio usado, una barra dividida en categorías de colores y su leyenda. Al señalar una categoría, las demás se aclaran para que destaque.",
    donde: [
      "La página de almacenamiento de unos ajustes.",
      "Un gestor de discos.",
      "El reparto de una cuota en la nube.",
    ],
    evita: [
      "Es el avance de una tarea: usa Progress Bar.",
      "Hay que ordenar o actuar sobre cada elemento: usa Table.",
    ],
    como: [
      "La tarjeta completa es `storage_card`; su `hit` dice qué categoría está señalada. Solo la barra: `storage_bar`.",
      "Pasa los tamaños ya formateados y la parte de cada categoría de 0 a 1.",
      "Colores con `storage_color` y pocas categorías: agrupa el resto en «Otros».",
    ],
  },
  switch: {
    props: true,
    texto: "Switch es el interruptor de encendido y apagado, con el aspecto de macOS Tahoe. Su tirador alargado cruza de un lado a otro mientras la pista cambia de color, y el cambio se aplica al momento. Al tocarlo, el tirador se hincha en una lente de cristal.",
    donde: [
      "Activar Wi-Fi, notificaciones o el modo oscuro.",
      "Encender una función entera que conviene que destaque.",
      "Filas de una ventana de ajustes.",
    ],
    evita: [
      "Son varias opciones relacionadas o dependientes: usa Checkbox.",
      "Hay tres o más estados: usa Segmented Control.",
      "El cambio necesita confirmarse con un botón: usa Checkbox.",
    ],
    como: [
      "Calcula la zona con `switch_touch`, dibuja con `switch_panels` pasando `on` y cambia el dato al pulsar.",
      "Para la lente guarda un `Lens` y usa `switch_liquid`, repintando mientras `tick` devuelva `true`.",
      "Aplica el efecto al momento y pon al lado un texto que diga qué enciende.",
    ],
  },
  table: {
    texto: "Table es el componente para mostrar datos en filas, como las listas y tablas de macOS. En el estilo Agrupada son tarjetas como las de Ajustes; en Columnas se ordena por encabezado, se ensanchan las columnas y se eligen varias filas; y en Árbol las filas despliegan otras dentro de ellas.",
    donde: [
      "Archivos, canciones o procesos con varias columnas.",
      "Las filas de una pantalla de ajustes (estilo agrupado).",
      "Estructuras de carpetas (estilo árbol).",
    ],
    evita: [
      "Lo que importa es la imagen de cada elemento: usa App Grid.",
      "Es la navegación principal de la app: usa Sidebar.",
      "Son dos o tres opciones: usa Checkbox o Segmented Control.",
    ],
    como: [
      "Dibuja con `table` o `grouped_list` y resuelve con `table_hit`: fila, triángulo, encabezado o línea de columna.",
      "Usa `table_sort`, `table_resize`, `table_select` y `table_step` para ordenar, ensanchar, seleccionar y moverte con flechas.",
      "Texto corto por celda y encabezados que describan cada columna.",
    ],
  },
  tag: {
    texto: "Tag reúne tres etiquetas pequeñas como las de macOS. El Aviso es una cápsula teñida con un punto de color que señala un estado; la Ficha convierte un texto escrito, como un destinatario, en una pieza que se puede seleccionar y borrar; y el Contador es el número rojo sobre un icono.",
    donde: [
      "Marcar una versión de prueba, algo nuevo o un error.",
      "Los destinatarios de un correo o los filtros activos.",
      "Los mensajes sin leer sobre un icono.",
    ],
    evita: [
      "Hay que pulsarla para hacer algo: usa Button.",
      "Es una explicación larga: usa Tooltip o Notification.",
    ],
    como: [
      "Usa `notice` con su `NoticeKind`, `token` junto a un `TokenList` que atiende las teclas y `badge` para el contador.",
      "Mide el ancho con `notice_width` o `token_width`.",
      "Una o dos palabras y no dependas solo del color.",
    ],
  },
  text_field: {
    texto: "Text Field es el campo para escribir una línea de texto, al estilo de macOS. Muestra un texto de ayuda cuando está vacío, un anillo cuando tiene el foco y una X para borrar. Permite mover el cursor y seleccionar con el ratón o el teclado.",
    donde: [
      "Nombre, correo o dirección en un formulario.",
      "Renombrar un archivo o un elemento.",
      "La respuesta rápida de una notificación.",
    ],
    evita: [
      "Las respuestas se conocen de antemano: usa Dropdown List o Combo Box.",
      "Es una búsqueda: usa Search Field.",
      "Es un número con poco recorrido: añade Stepper.",
    ],
    como: [
      "Guarda un `TextEdit` y pásale las teclas con `insert`, `backspace`, `left` o `select_all`.",
      "Dibuja con `text_field`; `text_field_hit` distingue el texto de la X y `text_field_index` coloca el cursor.",
      "Pon texto de ayuda, un ancho acorde a lo esperado y valida cuando tenga sentido.",
    ],
  },
  toolbar: {
    texto: "Toolbar es la barra de herramientas de una ventana. No es una franja continua, sino grupos sueltos de cristal sobre el contenido: la navegación y el título a la izquierda, las acciones y la lupa a la derecha. La lupa se despliega en un buscador y lo que no cabe se guarda tras un botón de dos flechas.",
    donde: [
      "Un explorador de archivos.",
      "Un editor de notas, texto o imágenes.",
      "Cualquier ventana con navegación, título y acciones.",
    ],
    evita: [
      "Son comandos de todo el sistema: usa Menubar.",
      "Es una sola acción: usa Button.",
      "Son lugares de la app: usa Sidebar.",
    ],
    como: [
      "Crea los botones con `ToolbarButton::new`, agrúpalos por afinidad y dibuja con `toolbar`.",
      "`toolbar_hit` resuelve el ratón; lo que no cabe sale con `toolbar_overflow_rows` en un Dropdown Menu.",
      "Guarda un `ToolbarPress` por grupo para el efecto elástico.",
      "Pocas acciones: las demás, tras el botón de dos flechas.",
    ],
  },
  tooltip: {
    texto: "Tooltip son las ayudas flotantes que explican algo sin ocupar sitio. La Ayuda aparece al dejar el ratón quieto sobre un control; el Consejo es una tarjeta con título, texto y X que presenta una función; y la etiqueta Dock muestra el nombre de un icono con una punta que lo señala.",
    donde: [
      "Nombrar botones que solo tienen icono.",
      "Presentar una función nueva una vez.",
      "El nombre de cada icono de un Dock.",
    ],
    evita: [
      "La información es necesaria para completar la tarea: escríbela a la vista.",
      "Hay botones o datos que editar: usa Popover.",
    ],
    como: [
      "Para la ayuda guarda un `HelpDelay` y dibuja `help_tag`; para el consejo usa `tip_above` o `tip_below` con `tip_close`; la etiqueta es `tooltip`.",
      "Texto corto que diga qué se puede hacer.",
      "No repitas lo que ya dice el control.",
    ],
  },
  update_card: {
    texto: "Update Card es una tarjeta pequeña que avisa de que hay una versión nueva, colgada de un icono de la barra. Muestra la versión, una descripción de dos líneas y los botones Más tarde e Instalar. Para las versiones de prueba, el botón principal pasa a ser Probar.",
    donde: [
      "Avisar de una versión nueva desde la barra.",
      "Ofrecer una versión de prueba.",
      "Posponer una actualización sin interrumpir.",
    ],
    evita: [
      "Hay que mostrar novedades o el avance: usa Update Window.",
      "Es un aviso que no tiene que ver con versiones: usa Notification.",
    ],
    como: [
      "Mide con `update_card_size`, dibuja con `update_card_panel` y resuelve con `update_card_hit`.",
      "Pasa el nombre de tu app y la versión; la descarga la hace tu código.",
    ],
  },
  update_window: {
    texto: "Update Window es la ventana que acompaña todo el proceso de actualizar una aplicación. Tiene un estado para cada momento: buscando, novedades, descarga, instalación, al día y error. La app le indica en cuál está y su nombre, y la ventana dibuja lo que corresponde.",
    donde: [
      "La opción «Buscar actualizaciones».",
      "Contar qué cambia antes de instalar.",
      "Seguir la descarga y la instalación.",
    ],
    evita: [
      "Solo quieres avisar de que existe una versión: usa Update Card.",
      "Es la primera instalación: usa Setup Wizard.",
    ],
    como: [
      "Dibuja con `update_window` pasando el `UpdateState` y el nombre de la app.",
      "`window_footer_hit` dice qué botón se pulsó; las notas se desplazan con `release_notes_scroll_step`.",
      "El componente no busca ni descarga: cambia el estado según tu proceso.",
    ],
  },
  volume_hud: {
    texto: "Volume HUD es el indicador que aparece un momento al pulsar las teclas de volumen. Tiene tres estilos: Golden Gate, una barra con el nombre del altavoz; Clásico, el cuadrado con un altavoz grande y cuadritos; e iPhone, una barra vertical que brota del borde de la pantalla.",
    donde: [
      "Al pulsar las teclas de volumen.",
      "Al cambiar el nivel con botones físicos.",
      "Confirmar el silencio sin robar el foco.",
    ],
    evita: [
      "El usuario quiere elegir la salida o silenciar con el ratón: usa Volume Panel.",
      "Es un ajuste fijo en una ventana: usa Slider.",
    ],
    como: [
      "Sube y baja el nivel con `volume_hud_step`, colócalo con `volume_hud_bounds` y dibuja con `volume_hud`; el de borde es `volume_hud_edge`.",
      "Muéstralo al cambiar el volumen y escóndelo tú tras un momento.",
      "No lee el teclado ni cambia el audio.",
    ],
  },
  volume_panel: {
    texto: "Volume Panel es el menú de sonido que cuelga de la barra, hecho de cristal. Muestra el nivel con su porcentaje y un deslizador, las salidas de audio, el interruptor para silenciar y el acceso a los ajustes. Con el mezclador, «Opciones avanzadas» despliega las apps que están sonando: cada una tiene su volumen, se silencia pulsando su icono y, con el botón de su derecha, se elige en un menú desplegable por qué salida de audio suena.",
    donde: [
      "Colgado del icono de altavoz de la barra.",
      "Pasar de altavoces a auriculares.",
      "Bajar la música sin tocar el volumen de una llamada.",
      "Mandar una app a los auriculares y dejar el resto en los altavoces.",
    ],
    evita: [
      "Solo confirmas un cambio hecho con el teclado: usa Volume HUD.",
      "Es el volumen de un reproductor concreto: usa Slider.",
    ],
    como: [
      "Mide con `volume_panel_size`, dibuja con `volume_panel` y resuelve con `volume_panel_hit`.",
      "Al arrastrar, convierte la posición con `volume_slider_value`, o con `volume_app_value` si es la barra de una app.",
      "Para el mezclador, pasa un `VolumeMixer` con tus `AppVolume` y pinta las piezas de `volume_mixer` recortadas a su `area`. Sin mezclador queda el panel sencillo.",
      "El menú de salidas es el `dropdown_menu` en estilo compacto: dale las filas de `volume_output_rows` (con un icono por salida), dibuja su botón en `volume_output_button`, coloca el menú con `volume_output_menu_bounds` y traduce la fila elegida con `volume_output_choice`.",
      "El audio real lo cambia tu aplicación. En Windows, cambiar la salida de una sola app depende de una función sin documentar.",
    ],
  },
  wheel_picker: {
    texto: "Wheel Picker es el selector de ruedas: columnas que giran como un tambor para elegir un valor en cada una. Se arrastran, se lanzan con inercia y se detienen justo en una opción; al llegar al final se estiran como goma y vuelven.",
    donde: [
      "La hora de una alarma o de un temporizador.",
      "Elegir en pantallas táctiles.",
      "Valores ordenados y previsibles, como mes y año.",
    ],
    evita: [
      "Se usa con ratón y teclado y la lista es corta: usa Dropdown List.",
      "Hay que ver un calendario: usa Date Picker.",
      "Es un ajuste de uno en uno: usa Stepper.",
    ],
    como: [
      "Guarda un `Wheel` por columna con `Wheel::new` y llama a `press`, `drag`, `release` y `tick`.",
      "Dibuja con `wheel_columns`; `wheel_column_at` dice qué columna se toca.",
      "Lee el valor elegido con `index` cuando se detenga.",
    ],
  },
  widgets: {
    texto: "Widgets son tarjetas que muestran información en el escritorio sin tener que abrir nada. Incluye calendario, reloj, baterías, tiempo, música y recordatorios, en tamaño pequeño, mediano y grande, y a todo color, transparentes o tintados. La misma tarjeta base sirve para crear widgets propios.",
    donde: [
      "El escritorio: reloj, calendario y tiempo.",
      "Datos que cambian durante el día y se miran de un vistazo.",
      "Un panel lateral de resumen.",
    ],
    evita: [
      "Hay que escribir o completar una tarea: abre la app.",
      "Son controles rápidos del sistema: usa Control Center Panel.",
    ],
    como: [
      "Pide el tamaño con `widget_size` y dibuja con el de cada tipo, como `clock_widget` o `weather_widget`.",
      "Para uno propio usa `widget_card` y los colores de `widget_palette`.",
      "Una sola idea por widget y los datos los aporta tu aplicación.",
    ],
  },
  window: {
    texto: "Window es la ventana donde va todo lo demás: un cuadro de esquinas redondeadas con los botones de cerrar, minimizar y ampliar, el título, un filo fino y su sombra. Cambia de aspecto cuando está inactiva y se ofrece con barra de herramientas, solo con título o como panel pequeño.",
    donde: [
      "La base de cualquier ventana de tu app.",
      "Paneles de utilidades pequeños.",
      "El contenedor de Sidebar, Toolbar y contenido.",
    ],
    evita: [
      "Es una pregunta breve ligada a otra ventana: usa Alert.",
      "Es una tarea corta de esa ventana: usa Sheet.",
      "Es un detalle junto a un control: usa Popover.",
    ],
    como: [
      "Dibuja con `window` y resuelve con `window_hit`: botones, arrastre o cambio de tamaño.",
      "Tu aplicación mueve, agranda e indica si está activa; el contenido va recortado al radio de la ventana.",
      "Usa `window_radius` para que lo de dentro tenga esquinas acordes.",
    ],
  },
  window_controls: {
    texto: "Window Controls son los tres botones redondos de la esquina de una ventana: cerrar, minimizar y ampliar. Muestran su símbolo al acercar el cursor y se vuelven grises cuando la ventana no está activa.",
    donde: [
      "Ventanas sin el marco del sistema.",
      "Cabeceras que dibujas tú.",
      "Paneles propios que se pueden cerrar.",
    ],
    evita: [
      "Ya usas Window, que los incluye.",
      "Solo hace falta cerrar un panel flotante: usa el botón redondo de Button.",
    ],
    como: [
      "Crea `TrafficButtons::new` una vez y dibuja con `traffic_icons` indicando foco y cursor.",
      "`traffic_at` devuelve cerrar, minimizar o ampliar; la acción es tuya.",
      "Déjalos arriba a la izquierda, alineados con el título.",
    ],
  },
}
