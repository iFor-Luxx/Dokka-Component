// Base y pintado, Arquitectura, Reglas de código y Cristal: las secciones que explican cómo
// se pinta y cómo se ordena un proyecto. Salen al sitio, a los llms*.txt, a la Skill y a AGENTS.md.

// Los diagramas se dibujan solo con ASCII: los caracteres de caja se parten en el bloque de código.
const ascii = (t: string) =>
  t
    .replaceAll("──►", "-->")
    .replaceAll("◄───", "<---")
    .replaceAll("───►", "--->")
    .replaceAll(/[┌┐└┘├┤┬┴┼]/g, "+")
    .replaceAll("─", "-")
    .replaceAll("│", "|")
    .replaceAll("▼", "v")
    .replaceAll("▲", "^")

export const pintado = {
  resumen:
    "Un componente no pinta: devuelve una Scene, una lista de lo que hay que dibujar (paneles, texto, iconos, cristal). Un único pintor, dokka_win_composition, la dibuja con el compositor de Windows, que usa la GPU. Todo se pinta igual en todos los componentes porque cada efecto está escrito una sola vez, en el pintor.",
  diagrama: ascii(`  tu app                 componente              pintor                    pantalla
  ──────                 ──────────              ─────                     ────────
  datos y estado  ──►    switch(props)   ──►     dokka_win_      ──►       ventana de
  (lógica)               devuelve una            composition lee           Windows
                         Scene                   la Scene y la dibuja      (compositor)

  Scene
   ├─ panel, paneles, sombras ........ formas con esquinas, borde y sombra
   ├─ glass (dokka_glass) ............ cristal: desenfoca y curva lo que hay detrás
   ├─ texts, icons, dots, dividers ... texto, iconos, puntos y líneas
   ├─ labels, overlay, submenu ....... etiquetas con punta y capas que flotan
   └─ header_veil (GradualBlur) ...... desenfoque progresivo`),
  pasos: [
    "El componente solo calcula qué se ve: medidas y colores del tema, sin pintar nada.",
    "La app guarda el estado y, en cada fotograma, pide al componente su Scene.",
    "dokka_win_composition convierte la Scene en capas del compositor: formas, texto, cristal y fundidos, en el orden correcto.",
    "Las capas se crean una vez y, en cada fotograma, solo se actualiza lo que cambió: lo quieto no se repinta.",
    "El cristal toma el desenfoque y el tinte de dokka_glass. La lente del pintor copia el monitor y, en cada pieza de cristal, desenfoca y curva en el borde lo que hay detrás de la ventana; si no puede, queda el desenfoque del compositor.",
    "El resultado se ve en una ventana de Windows con esquinas redondeadas y transparencia reales.",
  ],
  reglas: [
    "Un efecto no existe hasta que está en dokka_win_composition. Ninguna app ni componente pinta por su cuenta ni lleva su propio cristal.",
    "El pintado no depende de un navegador ni de WebGL: es Rust nativo sobre el compositor de Windows.",
    "Una ventana con lente no sale en capturas, grabaciones ni al compartir pantalla: se excluye para no verse a sí misma. Con la variable de entorno DOKKA_LENS=0 se apaga la lente y vuelve el desenfoque del sistema.",
    "Sin la lente, el cristal del escritorio solo se ve con la ventana activa: es cómo lo entrega Windows.",
  ],
}

export const arquitectura = {
  resumen:
    "Un proyecto se ordena en capas aisladas. Cada capa solo conoce a la de abajo, y la interfaz y la lógica no se conocen entre sí: las conecta main.rs.",
  diagrama: ascii(`┌────────────────────────────────────────────────────────────────────────────┐
│  main.rs                                                                   │
│  Abre la ventana, reparte los eventos y conecta las dos capas.             │
└───────────────┬──────────────────────────────────────────┬─────────────────┘
                │ acciones                         datos   │
                ▼                                          ▼
┌──────────────────────────────────┐        ┌──────────────────────────────────┐
│  LÓGICA        app_core/         │        │  INTERFAZ      ui/               │
│                                  │        │                                  │
│  Estado, reglas y datos de tu    │  ◄───  │  Coloca los componentes y        │
│  app. No importa nada de         │ acción │  traduce un clic en una acción.  │
│  components::ui.                 │  ───►  │  No importa nada de la lógica.   │
│                                  │  datos │                                  │
└──────────────────────────────────┘        └───────────────┬──────────────────┘
                                                            │ usa, sin editar
                                                            ▼
                                            ┌──────────────────────────────────┐
                                            │  COMPONENTES   components/ui/    │
                                            │  De la librería. Se instalan     │
                                            │  con dokka add y no se tocan.    │
                                            │  Reciben datos y devuelven       │
                                            │  una Scene.                      │
                                            └───────────────┬──────────────────┘
                                                            │ Scene
                                                            ▼
                    ┌─────────────────────────────────────────────────────────┐
                    │  BASE   dokka_scene · dokka_theme · dokka_icons         │
                    │         dokka_model · dokka_liquid · dokka_glass        │
                    │  Tipos, tema, iconos, movimiento y cristal.             │
                    └───────────────────────────┬─────────────────────────────┘
                                                │ Scene
                                                ▼
                    ┌─────────────────────────────────────────────────────────┐
                    │  PINTOR  dokka_win_composition                          │
                    │  Dibuja la Scene con el compositor de Windows.          │
                    └───────────────────────────┬─────────────────────────────┘
                                                │ fotogramas
                                                ▼
                    ┌─────────────────────────────────────────────────────────┐
                    │  VENTANA   dokka_win_surface                            │
                    │  Ventana de Windows, ratón y bucle de fotogramas.       │
                    └─────────────────────────────────────────────────────────┘`),
  capas: [
    { nombre: "Lógica", conoce: "Solo tus datos y tus reglas.", ignora: "La interfaz, los componentes y el pintado." },
    { nombre: "Interfaz", conoce: "Los componentes y los datos que recibe de la lógica.", ignora: "Cómo funciona la lógica por dentro." },
    { nombre: "Componentes", conoce: "La base: Scene, tema, iconos, movimiento y cristal.", ignora: "Tu proyecto: no importan nada de él." },
    { nombre: "Base", conoce: "Solo a sí misma.", ignora: "Cualquier componente concreto." },
    { nombre: "Pintor", conoce: "La Scene y el compositor de Windows.", ignora: "Qué componente la ha generado." },
  ],
  sentido: [
    "Las flechas van siempre hacia abajo: una capa nunca importa a la que tiene encima.",
    "La lógica y la interfaz no se importan entre sí. Solo main.rs conoce a las dos.",
    "Un cambio en una capa no obliga a tocar las demás.",
  ],
}

export const reglasDeCodigo = [
  "Cada archivo tiene como máximo 300 líneas. Si crece, se divide por responsabilidad.",
  "Un archivo hace una sola cosa y su nombre la dice: cart_total.rs, no utils.rs ni helpers.rs.",
  "Nada de archivos cajón: sin utils, common, misc ni helpers.",
  "Las capas no se mezclan: la lógica no importa nada de components::ui y la interfaz no importa nada de la lógica.",
  "Los datos cruzan de una capa a otra como tipos simples (struct, enum), nunca como referencias a objetos de la otra capa.",
  "Sin unwrap(), expect() ni panic! en código de aplicación: los errores se devuelven con Result.",
  "Variantes y modos como enum con Default, no como cadenas sueltas.",
  "Se prueba la lógica sin interfaz y la interfaz sin lógica.",
]

export const reglasDeCodigoEjemplo = ascii(`src/
├─ main.rs                  # conecta las capas (menos de 80 líneas)
├─ app_core/                # LÓGICA: no importa components::ui
│  ├─ mod.rs
│  ├─ cart_state.rs         # un archivo, una responsabilidad
│  ├─ cart_total.rs
│  └─ cart_action.rs        # lo que la interfaz puede pedir
├─ ui/                      # INTERFAZ: no importa app_core
│  ├─ mod.rs
│  ├─ cart_screen.rs        # coloca los componentes
│  └─ cart_events.rs        # clic → acción
└─ components/ui/           # DE LA LIBRERÍA: no se edita
   ├─ button/
   └─ switch/`)

export const cristal = {
  instalacion:
    "Llega solo: dokka init y dokka add lo añaden al Cargo.toml junto al resto de la base. Para usarlo en otro proyecto, sin componentes, basta con esta línea.",
  comando: "cargo add --git https://github.com/iFor-Luxx/Dokka-Component dokka-glass",
  lente:
    "En Windows, el pintor curva en el borde de cada pieza de cristal lo que hay detrás de la ventana. Para no verse a sí misma, una ventana con cristal no sale en capturas, grabaciones ni al compartir pantalla; con la variable de entorno DOKKA_LENS=0 se apaga y queda el desenfoque del sistema.",
  resumen:
    "dokka-glass es el cristal de la librería: un crate independiente, dokka_glass en el código, que viene con la base. Describe cómo se ve un cristal con unos pocos números; el motor lo dibuja. Solo existe un cristal: todos los componentes lo usan con sus ajustes.",
  parametros: [
    { nombre: "blur", descripcion: "Radio del desenfoque de lo que hay detrás, en píxeles lógicos." },
    { nombre: "saturation", descripcion: "Intensidad del color del fondo a través del cristal. 1 lo deja igual." },
    { nombre: "bend", descripcion: "Cuánto se curva la luz en el borde, como una lente. 0 no curva." },
    { nombre: "magnify", descripcion: "Aumento del fondo dentro del cristal. 1 no aumenta." },
    { nombre: "luminosity", descripcion: "Cuánto aclara el cristal. 0 no aclara." },
    { nombre: "body", descripcion: "Opacidad del tinte a lo largo del alto (arriba, 35 %, 75 % y abajo). Todo 0 no tiñe." },
    { nombre: "tone", descripcion: "Color del tinte, de 0 a 1 por canal." },
    { nombre: "shine", descripcion: "Fuerza del filo de luz del borde. 0 no lo dibuja. glass.dark() da el ajuste para tema oscuro." },
    { nombre: "stops", descripcion: "Dónde caen, a lo largo del alto, el segundo y el tercer punto de body (0,35 y 0,75 por defecto)." },
    { nombre: "sheen", descripcion: "Brillo de las gotas: cuánto del color del borde se ve arriba (0,25 en una gota), con un filo en diagonal. 0 no lo pone." },
    { nombre: "thread", descripcion: "Hilo oscuro por fuera del borde: opacidad en las puntas redondas y en el resto. Todo 0 no lo pone." },
    { nombre: "rim", descripcion: "Fuerza del filo de luz vertical (fuerte arriba y abajo). 0 no lo pone." },
    { nombre: "glow", descripcion: "Resplandor blanco hacia dentro del borde, como el del Centro de control. 0 no lo pone." },
    { nombre: "band", descripcion: "Franja del borde que enseña el fondo ampliado, como una lente: ancho, desenfoque y aumento. Ancho 0 no la pone." },
    { nombre: "rings", descripcion: "Curvado por escalones, como el de la web: número de anillos y ancho de cada uno. 0 anillos da un curvado continuo." },
  ],
  presets: [
    { nombre: "DROP", descripcion: "Gota simple: botones redondos y piezas pequeñas." },
    { nombre: "PANEL", descripcion: "Paneles y menús grandes." },
    { nombre: "ALERT", descripcion: "Alertas: desenfoca y aviva lo de detrás y curva el borde." },
    { nombre: "SHEET", descripcion: "Hojas que cuelgan de una ventana." },
    { nombre: "CONTROL", descripcion: "Controles con más color, como los del Centro de control." },
    { nombre: "DOTS", descripcion: "Cápsula de puntos de página." },
  ],
  ejemplo: `use dokka_glass::presets;
use dokka_scene::{Color, GlassPanel, Panel, Rect, Scene, Shadow};

fn tarjeta(scene: &mut Scene) {
    scene.glass.push(GlassPanel {
        // La forma, el tinte y el borde.
        panel: Panel {
            bounds: Rect { x: 60.0, y: 100.0, width: 440.0, height: 100.0 },
            corner_radius: 26.0,
            border_width: 1.0,
            tint: Color::rgba(255, 255, 255, 40),
            border: Color::rgba(255, 255, 255, 110),
        },
        // Cómo se ve el cristal: un ajuste ya medido, o los tuyos.
        glass: presets::ALERT,
        shadow: Some(Shadow { color: Color::rgba(0, 0, 0, 80), blur: 30.0, offset: (0.0, 12.0) }),
        // Radio propio para las esquinas de la izquierda; None usa el del panel.
        left_radius: None,
    });
}`,
  reutilizar:
    "dokka_glass no depende de ningún componente ni de Windows: lo puedes usar en otros proyectos para describir cristal, y dokka_win_composition lo dibuja (desenfoque, color avivado, curva en el borde, tinte en degradado y filo de luz). Los paneles flotantes (los que se dibujan con un Overlay) piden cristal con Overlay::glass, que es el material del panel, y Overlay::tile_glass, que es el de sus piezas y fundidos; con None se pintan planos. La sombra del panel va en Overlay::panel_shadow, y dokka_scene::DROP_SHADOW es la de las gotas.",
}
