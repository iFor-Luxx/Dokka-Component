// Datos de marcador de posición. Se reemplazarán por el registry (JSON) que
// generará la herramienta de Rust cuando existan los componentes reales.

export const comandos = [
  { id: "cargo", label: "cargo", cmd: "cargo install dokka\ndokka init" },
  { id: "binstall", label: "binstall", cmd: "cargo binstall dokka\ndokka init" },
]

export const catalogo = [
  { nombre: "Button", descripcion: "Variantes, tamaños y estados.", disponible: true },
  { nombre: "Input", descripcion: "Campo de texto con etiqueta.", disponible: false },
  { nombre: "Select", descripcion: "Lista desplegable con teclado.", disponible: false },
  { nombre: "Dialog", descripcion: "Ventana modal con foco atrapado.", disponible: false },
  { nombre: "Tabs", descripcion: "Pestañas con navegación por flechas.", disponible: false },
  { nombre: "Switch", descripcion: "Interruptor de dos estados.", disponible: false },
]

// Qué recibes al añadir un componente.
export const incluye = [
  { nombre: "Código", descripcion: "Un archivo .rs que se copia a tu proyecto. Es tuyo: lo editas como quieras." },
  { nombre: "Estilos", descripcion: "Clases de Tailwind dentro del propio código del componente." },
  { nombre: "Vista previa", descripcion: "Una demo interactiva del componente real para probarlo antes de copiarlo." },
  { nombre: "Dependencias", descripcion: "Si un componente necesita a otro, el comando de instalación añade ambos." },
]

export const props = [
  { nombre: "variant", tipo: "ButtonVariant", porDefecto: "Primary", descripcion: "Estilo visual: primario, secundario, contorno, fantasma o destructivo." },
  { nombre: "size", tipo: "ButtonSize", porDefecto: "Md", descripcion: "Altura y relleno del botón." },
  { nombre: "disabled", tipo: "Signal<bool>", porDefecto: "false", descripcion: "Desactiva la interacción y lo anuncia a los lectores de pantalla." },
  { nombre: "class", tipo: "String", porDefecto: '""', descripcion: "Clases de Tailwind adicionales que se suman a las del componente." },
]

export const creditos = [
  { texto: "Interfaz con", nombre: "shadcn/ui", href: "https://ui.shadcn.com" },
  { texto: "Bloques de código de", nombre: "ReUI", href: "https://reui.io" },
]

export const navegacion = [
  {
    grupo: "Comenzar",
    enlaces: [
      { href: "#resumen", texto: "Resumen" },
      { href: "#instalacion", texto: "Instalación" },
      { href: "#codigo", texto: "Código" },
    ],
  },
  {
    grupo: "Componentes",
    enlaces: [{ href: "#catalogo", texto: "Catálogo" }],
  },
  {
    grupo: "Referencia",
    enlaces: [
      { href: "#como-funcionan", texto: "Cómo funcionan" },
      { href: "#props", texto: "Props y valores" },
      { href: "#accesibilidad", texto: "Accesibilidad" },
    ],
  },
]
