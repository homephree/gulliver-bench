//! The agent's face (DESIGN.md §7): the command table served over MCP, on standard input and
//! output, for one person. A tool is a [`Command`] and nothing else, so an agent can do exactly
//! what the window can.
//!
//! At this step every command only reads. What an agent may write, and where, comes with the
//! commands that write.

use crate::{Bench, Command};
use serde_json::{Value, json};
use std::io::{BufRead, Write};

const PROTOCOL: &str = "2025-06-18";

fn tools() -> Value {
    json!(
        Command::ALL
            .iter()
            .map(|command| {
                let properties: serde_json::Map<String, Value> = command
                    .takes()
                    .iter()
                    .map(|argument| {
                        (
                            argument.name.to_string(),
                            json!({ "type": "string", "description": argument.about }),
                        )
                    })
                    .collect();
                let required: Vec<&str> = command
                    .takes()
                    .iter()
                    .filter(|argument| argument.needed)
                    .map(|argument| argument.name)
                    .collect();
                json!({
                    "name": command,
                    "description": command.about(),
                    "inputSchema": {
                        "type": "object",
                        "properties": properties,
                        "required": required,
                        "additionalProperties": false,
                    },
                })
            })
            .collect::<Vec<_>>()
    )
}

/// The answer to one message, or nothing for a notification.
pub fn answer(bench: &Bench, person: &str, request: &Value) -> Option<Value> {
    let id = request.get("id").filter(|id| !id.is_null())?.clone();
    let result = match request["method"].as_str().unwrap_or_default() {
        "initialize" => Ok(json!({
            "protocolVersion": request["params"]["protocolVersion"].as_str().unwrap_or(PROTOCOL),
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "gulliver-bench", "version": env!("CARGO_PKG_VERSION") },
            "instructions": "Gulliver Bench, open on one project for one person. Every tool is a \
                             row of the bench's command table: the same commands its window calls. \
                             Start with `project` and `library`; `guide` explains the rest.",
        })),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => {
            let name = request["params"]["name"].as_str().unwrap_or_default();
            let arguments = request["params"].get("arguments").unwrap_or(&Value::Null);
            let said = name
                .parse::<Command>()
                .and_then(|command| bench.call(person, command, arguments));
            let text = match &said {
                Ok(value) => serde_json::to_string_pretty(value).unwrap_or_default(),
                Err(problem) => problem.to_string(),
            };
            Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": said.is_err() }))
        }
        other => Err(
            json!({ "code": -32601, "message": format!("gulliver-bench has no method `{other}`") }),
        ),
    };
    Some(match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(error) => json!({ "jsonrpc": "2.0", "id": id, "error": error }),
    })
}

/// Serves until standard input ends: one message a line in, one answer a line out.
pub fn serve(bench: &Bench, person: &str) -> Result<(), String> {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines() {
        let line = line.map_err(|e| e.to_string())?;
        let Ok(request) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        if let Some(reply) = answer(bench, person, &request) {
            writeln!(out, "{reply}")
                .and_then(|()| out.flush())
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}
