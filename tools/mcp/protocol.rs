use serde_json::{Value, json};
use std::io::{BufRead, Write};
pub fn reply(
    req: &Value,
    server: &str,
    version: &str,
    definitions: Value,
    call: impl FnOnce(&str, &Value) -> Result<Value, String>,
) -> Option<Value> {
    let id = req.get("id")?;
    let params = &req["params"];
    let result = match req["method"].as_str()? {
        "initialize" => {
            let v = params["protocolVersion"]
                .as_str()
                .filter(|v| {
                    matches!(
                        *v,
                        "2024-11-05" | "2025-03-26" | "2025-06-18" | "2025-11-25"
                    )
                })
                .unwrap_or("2025-06-18");
            json!({"protocolVersion":v,"capabilities":{"tools":{}},"serverInfo":{"name":server,"version":version}})
        }
        "ping" => json!({}),
        "tools/list" => definitions,
        "tools/call" => {
            let res = call(params["name"].as_str().unwrap_or(""), &params["arguments"]);
            let err = res.is_err();
            let text = res.map(|x| x.to_string()).unwrap_or_else(|e| e);
            json!({"content":[{"type":"text","text":text}],"isError":err})
        }
        _ => {
            return Some(
                json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Method not found"}}),
            );
        }
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub fn serve(reply: impl Fn(&Value) -> Option<Value>) {
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let response = match serde_json::from_str(&line) {
            Ok(v) => reply(&v),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(v) = response
            && writeln!(out, "{v}").and_then(|_| out.flush()).is_err()
        {
            break;
        }
    }
}
