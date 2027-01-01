use super::*;
use serde_json::{Value, json};

pub fn content(p: &Page) -> String {
    let mut text = String::new();
    let mut blocks = p.blocks.iter().peekable();
    for (i, c) in p.text.chars().enumerate() {
        if let Some((_, b)) = blocks.next_if(|(j, _)| *j == i as i32) {
            match b {
                blocks::Block::Media(m) if matches!(m.kind.as_str(), "Imagen" | "Pizarrón") => {
                    text.push_str(&format!("[{}]", tr(&m.kind)))
                }
                blocks::Block::Link(..) => text.push_str(&format!("[{}]", tr("Subpágina"))),
                _ => text.push_str(&b.plain()),
            }
        } else {
            text.push(c)
        }
    }
    text
}
pub fn call(l: &Library, name: &str, args: &Value, scope: Option<usize>) -> Result<Value, String> {
    let allowed =
        |p: &Page| !p.trash && l.shared.contains(&p.space) && scope.is_none_or(|n| p.space == n);
    match name {
        "helion_search" | "meridian_search" => {
            let q = args["query"].as_str().unwrap_or("").to_lowercase();
            let skip = args["offset"].as_u64().unwrap_or(0) as usize;
            Ok(Value::Array(
                l.pages
                    .iter()
                    .enumerate()
                    .filter(|(_, p)| allowed(p) && (q.is_empty() || p.name().to_lowercase().contains(&q) || content(p).to_lowercase().contains(&q)))
                    .skip(skip)
                    .take(50)
                    .map(|(i, p)| json!({"id":i,"title":p.name(),"space":l.spaces[p.space],"folder":p.folder}))
                    .collect(),
            ))
        }
        "helion_read" | "meridian_read" => {
            let p = args["id"]
                .as_u64()
                .and_then(|i| l.pages.get(i as usize))
                .filter(|p| allowed(p))
                .ok_or(tr("Página no compartida o inexistente"))?;
            let text = content(p);
            let at = args["offset"].as_u64().unwrap_or(0) as usize;
            Ok(
                json!({"title":p.name(),"text":text.chars().skip(at).take(16000).collect::<String>(),"length":text.chars().count()}),
            )
        }
        _ => Err(tr("Herramienta desconocida").into()),
    }
}
pub fn definitions() -> Value {
    json!({"tools":[
 {"name":"helion_search","description":tr("Lista y busca páginas de Helion compartidas. Hasta 50 por consulta. offset cuenta resultados."),"inputSchema":{"type":"object","properties":{"query":{"type":"string"},"offset":{"type":"integer","minimum":0}}},"annotations":{"readOnlyHint":true}},
 {"name":"helion_read","description":tr("Lee hasta 16000 caracteres de una página compartida. offset cuenta caracteres."),"inputSchema":{"type":"object","properties":{"id":{"type":"integer","minimum":0},"offset":{"type":"integer","minimum":0}},"required":["id"]},"annotations":{"readOnlyHint":true}}]})
}
fn reply(req: &Value, path: &std::path::Path, scope: Option<usize>) -> Option<Value> {
    helion_core::mcp::reply(
        req,
        "helion-notes",
        env!("CARGO_PKG_VERSION"),
        definitions(),
        |name, args| {
            let l = Library::load(path).map_err(|_| tr("Biblioteca no disponible").to_owned())?;
            call(&l, name, args, scope)
        },
    )
}
pub fn serve() {
    let path = library_path(glib::user_data_dir(), examples());
    let scope = std::env::args()
        .nth(2)
        .map(|s| s.parse().unwrap_or(usize::MAX));
    helion_core::mcp::serve(|v| reply(v, &path, scope));
}
#[test]
fn permissions() {
    let mut l = Library::parse(include_bytes!("../engines/samples.json")).unwrap();
    let a = json!({"id":0});
    assert!(call(&l, "helion_read", &a, None).is_err());
    l.shared.push(0);
    assert!(call(&l, "helion_read", &a, Some(1)).is_err());
    assert!(
        call(&l, "helion_read", &a, Some(0)).unwrap()["text"]
            .as_str()
            .unwrap()
            .contains("Bocetos")
    );
    l.pages[0].trash = true;
    assert!(call(&l, "helion_read", &a, None).is_err());
    assert!(call(&l, "helion_delete", &a, None).is_err());
}

#[test]
fn negotiate_version() {
    for (requested, expected) in [("2025-11-25", "2025-11-25"), ("unknown", "2025-06-18")] {
        let req = json!({"id":1,"method":"initialize","params":{"protocolVersion":requested}});
        let response = reply(&req, std::path::Path::new(""), None).unwrap();
        assert_eq!(response["result"]["protocolVersion"], expected);
        assert_eq!(
            response["result"]["serverInfo"]["version"],
            env!("CARGO_PKG_VERSION")
        );
    }
}
