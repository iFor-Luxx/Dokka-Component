import { componentes } from "@/data/componentes"

// La barra lateral se genera sola: cada componente nuevo aparece aquí.
export const navegacion = [
  {
    grupo: "Comenzar",
    enlaces: [
      { href: "/#resumen", texto: "Resumen" },
      { href: "/#instalacion", texto: "Instalación" },
      { href: "/#codigo", texto: "Código" },
    ],
  },
  {
    grupo: "Componentes",
    enlaces: [
      { href: "/#catalogo", texto: "Catálogo" },
      ...componentes.map((c) => ({ href: `/catalogo/${c.slug}`, texto: c.nombre })),
    ],
  },
  {
    grupo: "Referencia",
    enlaces: [
      { href: "/#como-funcionan", texto: "Cómo funcionan" },
      { href: "/#props", texto: "Props y valores" },
      { href: "/#accesibilidad", texto: "Accesibilidad" },
    ],
  },
]
