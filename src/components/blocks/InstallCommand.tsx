import * as React from "react"

import {
  CodeBlock,
  CodeBlockCopyButton,
  CodeBlockExpandButton,
  CodeBlockHeader,
  CodeBlockLanguage,
} from "@/components/reui/code-block/code-block"
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs"

type Comando = { id: string; label: string; cmd: string }

// Solo agrupa dos componentes sin modificarlos: el CodeBlock de ReUI muestra el
// comando y las Tabs de shadcn eligen cuál. No define estilos propios.
export function InstallCommand({ comandos, language = "bash", lines = 20 }: { comandos: Comando[]; language?: string; lines?: number }) {
  const [activo, setActivo] = React.useState(comandos[0].id)
  const [expandido, setExpandido] = React.useState(false)
  const actual = comandos.find((c) => c.id === activo) ?? comandos[0]

  return (
    <CodeBlock
      className="[&_[data-slot=code-block-viewport]]:[scrollbar-width:none]"
      code={actual.cmd} language={language} wrap
      maxLines={language !== "bash" ? lines : undefined}
      expanded={expandido}
      onExpandedChange={setExpandido}
    >
      <CodeBlockHeader>
        {/* Con muchos archivos, las pestañas se desplazan en vez de ensanchar la página. */}
        <Tabs className="min-w-0 overflow-x-auto overflow-y-hidden [scrollbar-width:thin]" value={activo} onValueChange={(v) => setActivo(String(v))}>
          <TabsList variant="line">
            {comandos.map((c) => (
              <TabsTrigger key={c.id} value={c.id}>
                {c.label}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
        {language !== "bash" && <CodeBlockLanguage />}
        <CodeBlockCopyButton className="ml-auto" />
      </CodeBlockHeader>
      <CodeBlockExpandButton>
        {expandido ? "Mostrar menos" : "Mostrar más"}
      </CodeBlockExpandButton>
    </CodeBlock>
  )
}
