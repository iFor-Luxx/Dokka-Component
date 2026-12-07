import { componentes } from "@/data/componentes"

// La barra lateral se genera sola: cada componente nuevo aparece aquí.
export const navegacion = [
  {
    grupo: "Comenzar",
    enlaces: [
      { href: "/#resumen", texto: "Resumen" },
      { href: "/#instalacion", texto: "Instalación" },
      { href: "/#catalogo", texto: "Catálogo" },
      { href: "/#como-funcionan", texto: "Cómo funcionan" },
      { href: "/#accesibilidad", texto: "Accesibilidad" },
    ],
  },
  {
    grupo: "Componentes",
    enlaces: [
      ...componentes.map((c) => ({ href: `/catalogo/${c.slug}`, texto: c.nombre, nuevo: c.nuevo })),
    ],
  },
]
