import { componentes } from "@/data/componentes"
import { pantallas } from "@/data/sitio"

const enlace = (c: (typeof componentes)[number]) => ({ href: `/catalogo/${c.slug}`, texto: c.nombre, nuevo: c.nuevo })

const porNombre = [...componentes].sort((a, b) => a.nombre.localeCompare(b.nombre))

// La barra lateral se genera sola: cada componente nuevo aparece aquí.
export const navegacion = [
  {
    grupo: "Comenzar",
    enlaces: [
      { href: "/#resumen", texto: "Resumen" },
      { href: "/#instalacion", texto: "Instalación" },
      { href: "/#catalogo", texto: "Catálogo" },
      { href: "/#como-funcionan", texto: "Cómo funcionan" },
      { href: "/#usar-un-componente", texto: "Usar un componente" },
      { href: "/#para-ia", texto: "Para IA" },
      { href: "/#base-y-pintado", texto: "Base y pintado" },
      { href: "/#arquitectura", texto: "Arquitectura" },
      { href: "/#reglas-de-codigo", texto: "Reglas de código" },
      { href: "/#motor-liquido", texto: "Motor líquido" },
      { href: "/#cristal", texto: "Cristal" },
      { href: "/#accesibilidad", texto: "Accesibilidad" },
    ],
  },
  {
    grupo: "Pantallas",
    enlaces: porNombre.filter((c) => pantallas.includes(c.slug)).map(enlace),
  },
  {
    grupo: "Componentes",
    enlaces: porNombre.filter((c) => !pantallas.includes(c.slug)).map(enlace),
  },
]
