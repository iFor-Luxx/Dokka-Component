//! Servidor MCP de Dokka Components UI: le da a un asistente de IA las reglas,
//! un proyecto que ya compila y el ejemplo de cada componente. Habla JSON-RPC
//! por la entrada y la salida estándar, un mensaje por línea.

mod docs;
mod tools;

use std::io::{self, BufRead, Write};

use serde_json::{Value, json};

/// Versión del protocolo si el cliente no dice la suya.
const PROTOCOL: &str = "2025-06-18";

fn main() -> io::Result<()> {
    let mut output = io::stdout().lock();
    for line in io::stdin().lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(message) => answer(&message),
            Err(_) => Some(error(&Value::Null, -32700, "JSON no válido")),
        };
        if let Some(response) = response {
            writeln!(output, "{response}")?;
            output.flush()?;
        }
    }
    Ok(())
}

fn error(id: &Value, code: i32, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// La respuesta a un mensaje. Los avisos, que no llevan `id`, no se contestan.
fn answer(message: &Value) -> Option<Value> {
    let id = message.get("id")?;
    let params = message.get("params").unwrap_or(&Value::Null);
    let result = match message.get("method").and_then(Value::as_str) {
        Some("initialize") => json!({
            "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(PROTOCOL),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "dokka", "version": env!("CARGO_PKG_VERSION") },
            "instructions": format!(
                "Dokka Components UI: la interfaz ya está hecha, tú solo la colocas. \
                 Orden: crear_proyecto, listar_componentes, ver_componente.\n\n{}",
                docs::rules()
            ),
        }),
        Some("ping") => json!({}),
        Some("tools/list") => json!({ "tools": tools::list() }),
        Some("tools/call") => {
            let name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let arguments = params.get("arguments").unwrap_or(&Value::Null);
            let (text, failed) = match tools::call(name, arguments) {
                Ok(text) => (text, false),
                Err(text) => (text, true),
            };
            json!({ "content": [{ "type": "text", "text": text }], "isError": failed })
        }
        _ => return Some(error(id, -32601, "Método no admitido")),
    };
    Some(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_requests_and_ignores_notices() {
        let start = json!({ "id": 1, "method": "initialize", "params": {} });
        let reply = answer(&start).unwrap_or_default();
        assert_eq!(reply["result"]["serverInfo"]["name"], "dokka");
        assert!(answer(&json!({ "method": "notifications/initialized" })).is_none());
        let unknown = answer(&json!({ "id": 2, "method": "x" })).unwrap_or_default();
        assert_eq!(unknown["error"]["code"], -32601);
    }
}
