import * as React from "react"

import {
  CodeBlock,
  CodeBlockCopyButton,
  CodeBlockHeader,
} from "@/components/reui/code-block/code-block"
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs"

type Comando = { id: string; label: string; cmd: string }

// Solo agrupa dos componentes sin modificarlos: el CodeBlock de ReUI muestra el
// comando y las Tabs de shadcn eligen cuál. No define estilos propios.
export function InstallCommand({ comandos }: { comandos: Comando[] }) {
  const [activo, setActivo] = React.useState(comandos[0].id)
  const actual = comandos.find((c) => c.id === activo) ?? comandos[0]

  return (
    <CodeBlock code={actual.cmd} language="bash">
      <CodeBlockHeader>
        <Tabs value={activo} onValueChange={(v) => setActivo(String(v))}>
          <TabsList variant="line">
            {comandos.map((c) => (
              <TabsTrigger key={c.id} value={c.id}>
                {c.label}
              </TabsTrigger>
            ))}
          </TabsList>
        </Tabs>
        <CodeBlockCopyButton className="ml-auto" />
      </CodeBlockHeader>
    </CodeBlock>
  )
}
