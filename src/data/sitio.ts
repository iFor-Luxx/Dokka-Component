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
  { nombre: "El diseño ya está resuelto", descripcion: "Cada componente define sus formas, colores y medidas al estilo macOS. La librería los pinta: tu app no dibuja nada." },
  { nombre: "De un interruptor a un panel entero", descripcion: "Controles como deslizadores y selectores, pero también centro de control, buscador y cuadrícula de apps." },
  { nombre: "Ligera", descripcion: "La única dependencia de terceros son los iconos de Lucide. Añades solo los componentes que usas." },
  { nombre: "Código estricto", descripcion: "Las reglas del proyecto prohíben unwrap, expect, panic y el código unsafe." },
]

export const nucleo = [
  { nombre: "dokka-scene", descripcion: "Los tipos con los que se describe un dibujo: rectángulo, panel, texto, icono, color y escena." },
  { nombre: "dokka-theme", descripcion: "Los colores, la tipografía y las medidas." },
  { nombre: "dokka-model", descripcion: "Los datos que reciben algunos paneles: estado de la red, volumen, batería o canción." },
  { nombre: "dokka-liquid", descripcion: "El motor líquido: movimiento elástico y aspecto de cristal de los componentes." },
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
export const flujo = ["Tu lógica", "Datos", "Componente", "Pantalla", "Clic", "Tu lógica"]

// Cómo se reparte el trabajo. Lo muestran el sitio y los llms*.txt.
export const reparto = [
  { que: "Interfaz", libreria: "El diseño, los colores, las formas, las medidas y el movimiento.", app: "Elige qué componentes usa y dónde van." },
  { que: "Pantalla", libreria: "El pintor y las ventanas de Windows.", app: "Abre la ventana y le entrega lo que se ve." },
  { que: "Datos", libreria: "Muestra lo que recibe en las props.", app: "Guarda el estado y pasa los datos." },
  { que: "Acciones", libreria: "Dice qué hay bajo el cursor.", app: "Decide qué pasa al pulsar." },
]

export const alInstalar = [
  {
    titulo: "Llega con el componente",
    puntos: [
      "Su dibujo: formas, medidas, colores y textos.",
      "Qué hay bajo el cursor, para saber qué se pulsó.",
      "El cálculo de sus movimientos. Tu app lo avanza en cada fotograma.",
      "El pintor de Windows, que dibuja paneles, textos, iconos, capas, cristal y formas fundidas. Úsalo tal cual: no hace falta escribir otro.",
    ],
  },
  {
    titulo: "No llega todavía",
    puntos: [
      "Algunos efectos de cristal, sombras y animaciones, que solo están en la demo web.",
      "Los iconos y datos de muestra de las demos: los pone tu app.",
      "La página de cada componente dice cuáles le tocan, en «Solo está en su demo web».",
    ],
  },
]

// Las reglas de la librería. Van al sitio, a los llms*.txt, a la Skill y al AGENTS.md que deja `dokka init`.
export const reglasDeUso = [
  "No edites, crees ni borres componentes. Lo que hay en src/components/ui/ se usa tal cual: no cambies sus colores, formas, medidas ni movimiento, y no lo redibujes. Esa carpeta es de la librería.",
  "No inventes una interfaz propia para algo que la librería ya tiene. Si hay un componente para eso, se usa.",
  "Si falta un componente, o a uno le falta algo, no lo escribas en tu app ni copies una demo: avisa para que se añada a la librería y luego instálalo.",
  "Cada componente se instala con dokka add <nombre>, nunca copiando archivos a mano. Para actualizarlo, dokka add <nombre> --overwrite.",
  "La interfaz no conoce el núcleo de tu app: dentro de src/components/ui/ no se importa nada del proyecto. Recibe datos por sus props y devuelve acciones.",
  "La lógica no importa nada de src/components/ui/. Solo la capa de interfaz los usa y la conecta con la lógica.",
  "Todos los proyectos usan los mismos componentes: por eso no se personalizan para un proyecto.",
]

export const ordenParaIA = "Usa la librería de https://dokkaui.pages.dev/llms.txt para toda la interfaz: instala cada componente con dokka add y úsalo tal cual. No crees, edites ni borres componentes de src/components/ui/; tú solo pones la lógica."

// "Cómo usar un componente correctamente": la web y los llms*.txt.
export const usoCorrecto = [
  {
    titulo: "1. Instalar e importar",
    texto: "Un comando por componente y un use. Con eso llega todo lo que necesita, también los componentes de los que depende.",
    puntos: [
      "dokka init prepara el proyecto una vez; dokka add <nombre> copia el componente a src/components/ui/<nombre>/ y añade las bases que necesite al Cargo.toml.",
      "No edites los archivos copiados. Para recibir una versión nueva: dokka add <nombre> --overwrite.",
      "Los colores y medidas salen del tema de la librería, dokka_theme::light().",
      "El cristal curva lo que hay detrás de la ventana. Por eso una ventana con cristal no sale en capturas, grabaciones ni al compartir pantalla; con la variable de entorno DOKKA_LENS=0 se apaga y vuelve el desenfoque del sistema.",
      "Si tu app ya tiene un tema o una escena propios, no los pases a los componentes ni copies los suyos: usa los tipos de la librería (dokka_scene, dokka_theme) para la interfaz. Dos tipos con el mismo nombre no son el mismo.",
      "Si tu app ya pinta con su propio pintor, cambiar o reinstalar componentes no le da el cristal: el cristal lo dibuja dokka_win_composition. Cambia sus dokka-scene, dokka-theme, dokka-icons, dokka-model, dokka-liquid y pintores propios por los de la librería, todos en la misma revisión, borra las copias y ajusta solo el código de la app. Lo que sea de tu app (sus datos, su marca, sus iconos propios) se queda en un crate tuyo con otro nombre.",
      "La escena trae además Scene::lifted (una pieza de cristal levantada sobre el contenido), Scene::clipped (una lista recortada sobre un panel) y Scene::menu_drop (la gota del menú compacto cuando scene.overlay ya está ocupado).",
    ],
  },
  {
    titulo: "2. Quién hace qué",
    texto: "El componente calcula qué se ve. Que funcione lo conecta tu app.",
    puntos: [
      "Datos: tu app los guarda y los pasa en las props; el componente no recuerda nada.",
      "Clics: el componente da su zona o dice qué hay bajo el cursor; tu app decide qué pasa.",
      "Teclado y rueda: los lee tu app. La ventana de la librería avisa de mover, pulsar, soltar y salir, no de teclas, rueda ni botón derecho.",
      "Tiempo: el componente no tiene reloj; tu app avanza el movimiento en cada fotograma.",
      "Pintado: tu app mete las piezas en la escena y llama a draw.",
    ],
  },
  {
    titulo: "3. Conectar un componente animado",
    texto: "Un componente que solo se dibuja sale quieto. Los nombres cambian de uno a otro; los pasos, no.",
    puntos: [
      "Paso 1. Guarda su movimiento junto a tu dato, uno por pieza (por ejemplo un Lens por interruptor).",
      "Paso 2. Al pulsar dentro de su zona, avisa al movimiento y devuelve true para empezar a recibir fotogramas.",
      "Paso 3. Al mover con el botón pulsado, avisa del arrastre.",
      "Paso 4. Al soltar, que llega como Clicked, mira primero si ese componente estaba pulsado; solo entonces suéltalo y cambia tu dato.",
      "Paso 5. En cada Frame, llama a tick con los segundos y devuelve su resultado: pides fotogramas solo mientras se mueve.",
      "Paso 6. Al dibujar, haz primero el dibujo normal y aplica después el movimiento sobre esos mismos planos (switch_animate, segmented_animate).",
    ],
  },
  {
    titulo: "4. Qué debe saber hacer el pintor",
    texto: "El de la librería ya lo hace, salvo lo indicado. Si tu app usa uno propio, necesita todo lo primero.",
    puntos: [
      "Actualizar sitio, tamaño, color, borde y radio de cada plano en cada fotograma, sin quedarse con los del primero.",
      "Respetar el orden: fondo, paneles, planos, resaltado, líneas, cursores, iconos, puntos, textos, capa, submenú y etiquetas. Los textos van encima de los iconos.",
      "El orden va por tipo, no por cuándo se añade: un panel nunca tapa un texto de la escena. Lo que flota encima va en scene.overlay.",
      "La escena no recorta: lo que quede fuera de una lista se filtra antes de dibujar.",
      "El de Windows no dibuja contornos propios (puntas, gotas con cuello), ni la sombra y el cristal de la lente levantada, ni desenfoca dentro de la ventana: eso lo pintan las demos web.",
    ],
  },
  {
    titulo: "5. Errores típicos",
    texto: "Lo que suele fallar y por qué.",
    puntos: [
      "Sale quieto: solo se dibuja en reposo. Faltan los pasos del movimiento.",
      "Se traga un clic: al soltar se da por bueno un movimiento que aún corre. Mira si estaba pulsado.",
      "No termina de moverse o gasta sin parar: los fotogramas no siguen lo que devuelve tick.",
      "Un texto queda tapado: el pintor dibuja los iconos encima.",
      "Se espera un tipo y llega otro igual: la app tiene copias propias de la base.",
      "Los archivos de un componente cambiaron o falta una carpeta: se editó o borró algo de src/components/ui/. Vuelve a instalarlo con dokka add <nombre> --overwrite y no lo toques.",
    ],
  },
]

// Cómo pinta la web lo que la librería aún no entrega: para repetirlo en una app.
usoCorrecto.push({
  titulo: "6. Lo que solo está en las demos web",
  texto: "Estos efectos, movimientos e iconos no llegan a tu app al usar el componente. Cada página dice cuáles le tocan y en qué archivo del repositorio están. Las recetas que se repiten:",
  puntos: [
    "Gota de cristal (paint_drop): desenfoque 7 de lo de detrás, tinte, brillo alto y filo.",
    "Cristal de panel (paint_glass): desenfoque 24 y tinte.",
    "Brillo alto: de arriba abajo, el color del borde con un cuarto de su alfa que llega a 0 al 45 %.",
    "Filo: en diagonal, el color del borde con su alfa entera en 0, un octavo entre 38 % y 62 % y la mitad al final.",
    "Lente levantada (paint_lifted): sombra negra con alfa 60 según lo levantada, desenfoque 12 y caída 5; borde oscuro de 1,5 con un quinto del alfa; brillo y filo.",
    "El código de estas funciones está en render/dokka-web-canvas/src.",
  ],
})

export const comprobacion = [
  "Se ve igual que en su página.",
  "Al pulsarlo cambia tu dato, y al cambiar tu dato cambia el dibujo.",
  "Si tiene movimiento, se mueve al pulsar y arrastrar, y se queda quieto al terminar.",
  "Pulsar fuera no hace nada y el siguiente clic funciona.",
  "No hay texto tapado ni nada fuera de su sitio.",
  "No copiaste, redibujaste ni cambiaste el componente.",
]

// Las funciones del servidor MCP, en el orden en que se usan.
export const funcionesMcp = [
  { nombre: "crear_proyecto", descripcion: "Crea una app de Windows nueva que ya compila, con el componente de ejemplo instalado en src/components/ui/." },
  { nombre: "listar_componentes", descripcion: "Los componentes que hay y para qué sirve cada uno." },
  { nombre: "ver_componente", descripcion: "El comando para instalar un componente, su ejemplo que compila y sus firmas." },
]

export const piezas = [
  { nombre: "Base de la librería", conoce: "La escena, el tema, los iconos y los modelos de datos.", ignora: "Tu aplicación." },
  { nombre: "Componente", conoce: "La base y los datos que le pasas.", ignora: "El núcleo de tu app, su lógica y de dónde salen los datos." },
  { nombre: "Pintor y ventanas", conoce: "La escena y el tema.", ignora: "Qué componente está pintando y qué hace tu app." },
  { nombre: "Tu aplicación", conoce: "Los componentes que usa: guarda el estado y los conecta con su lógica.", ignora: "Cómo calculan sus formas y medidas." },
]

// Lo que permite adaptar la librería a un proyecto.
export const adaptaciones = [
  { nombre: "Proyectos nuevos o en marcha", descripcion: "Se instala componente a componente en src/components/ui/, sin reorganizar tu código." },
  { nombre: "Windows nativo", descripcion: "Los componentes se pintan en Windows nativo con el pintor de la librería: sin navegador ni webview." },
  { nombre: "Un solo diseño", descripcion: "Todos tus proyectos usan los mismos componentes y se ven igual de cuidados: el aspecto lo mantiene la librería." },
  { nombre: "Tu lógica, aparte", descripcion: "La interfaz no conoce el núcleo de tu app: puedes cambiar uno sin tocar el otro." },
  { nombre: "Solo lo que necesitas", descripcion: "Un interruptor suelto o los paneles completos: instalas solo lo que usas." },
]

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

