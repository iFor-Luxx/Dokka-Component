import { componentes } from "@/data/componentes"
import { pantallas } from "@/data/sitio"

const enlace = (c: (typeof componentes)[number]) => ({ href: `/catalogo/${c.slug}`, texto: c.nombre, nuevo: c.nuevo })

// La barra lateral se genera sola: cada componente nuevo aparece aquí.
export const navegacion = [
  {
    grupo: "Comenzar",
    enlaces: [
      { href: "/#resumen", texto: "Resumen" },
      { href: "/#instalacion", texto: "Instalación" },
      { href: "/#catalogo", texto: "Catálogo" },
      { href: "/#como-funcionan", texto: "Cómo funcionan" },
      { href: "/#motor-liquido", texto: "Motor líquido" },
      { href: "/#accesibilidad", texto: "Accesibilidad" },
    ],
  },
  {
    grupo: "Pantallas",
    enlaces: pantallas.flatMap((s) => componentes.filter((c) => c.slug === s).map(enlace)),
  },
  {
    grupo: "Componentes",
    enlaces: componentes.filter((c) => !pantallas.includes(c.slug)).map(enlace),
  },
]
