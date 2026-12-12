// Cada componente se instala por separado con `dokka add`. Lo muestran el sitio y los llms*.txt.

export const repositorio = "https://github.com/iFor-Luxx/Dokka-Component"

export const version = "v0.1.0"

export const instalarCli = `cargo install --git ${repositorio}.git dokka`
export const iniciar = "dokka init"
export const agregar = (slug: string) => `dokka add ${slug}`
export const importar = (slug: string) => `use crate::components::ui::${slug};`

// El código de la librería se escribe contra `dokka_ui`; en un proyecto con los componentes
// instalados, la base son sus crates y cada componente vive en `components/ui/`.
export const aProyecto = (codigo: string) =>
  codigo
    .replace(/dokka_ui::win::(composition|surface|text)/g, "dokka_win_$1")
    .replace(/dokka_ui::(scene|theme|icons|model|liquid)\b/g, "dokka_$1")
    .replace(/dokka_ui::([a-z_]+)/g, "crate::components::ui::$1")
    .replace(/dokka_ui(?![a-z_:])/g, "components::ui")

export const dependencia = {
  intro: "Dokka Components UI se instala componente a componente, como shadcn: cada uno se copia a la carpeta src/components/ui/ de tu proyecto, con sus archivos, y tu app lo usa tal cual. Así todos tus proyectos tienen los mismos componentes.",
  cli: "Instala el comando dokka una sola vez. Requiere Rust 1.88 o superior (edición 2024).",
  iniciar: "En la carpeta de tu proyecto, prepara src/components/ui/ y las bases de la librería (escena, tema, iconos, modelos, motor líquido y el pintor de Windows). También deja un AGENTS.md con las reglas de uso para tu asistente de IA.",
  agregar: "Añade cada componente que uses. Si depende de otros, se instalan solos, cada uno en su carpeta. Para recibir una versión nueva de un componente se vuelve a instalar con --overwrite: reemplaza la carpeta entera, y por eso no se edita.",
  importar: "Cada componente queda como un módulo de tu proyecto, como crate::components::ui::switch. La base se importa de sus crates: dokka_scene, dokka_theme, dokka_icons, dokka_model, dokka_liquid y dokka_glass; el pintor, de dokka_win_composition; las ventanas, de dokka_win_surface.",
  pintar: "Un componente describe qué dibujar: una Scene, que se pinta tal cual; un Overlay, que va en scene.overlay; o piezas sueltas (paneles, textos e iconos) que se suman a la escena. Los paneles planos, sin cristal, van en flat_panels. Este ejemplo abre una ventana con un interruptor que responde al clic. Para que la app no abra una consola, añade #![windows_subsystem = \"windows\"] al principio.",
  alcance: "El pintor de Windows dibuja paneles, textos, iconos, capas, cristal y formas fundidas. Los efectos que las demos calculan en el navegador, como ondas o desenfoques dentro de una tarjeta, no forman parte de él.",
  nombres: "No crees en tu app crates propios con los nombres de la base, ni copias de ellos: dokka-scene, dokka-theme, dokka-icons, dokka-model, dokka-liquid, dokka-glass, dokka-win-surface y dokka-win-text. Dos tipos con el mismo nombre no son el mismo tipo, y el motor solo entiende los de la librería.",
}

// Lo que instala un asistente de IA: el servidor MCP y la Skill.
export const instalarMcp = `cargo install --git ${repositorio}.git dokka-mcp`
export const conectarClaude = "claude mcp add dokka -- dokka-mcp"
export const conectarOpenCode = "opencode mcp add dokka -- dokka-mcp"
export const conectarOtros = `{
  "mcpServers": {
    "dokka": { "command": "dokka-mcp" }
  }
}`
export const instalarSkill =
  "curl.exe --create-dirs -o .claude/skills/dokka-ui/SKILL.md https://dokkaui.pages.dev/skill/dokka-ui/SKILL.md"
