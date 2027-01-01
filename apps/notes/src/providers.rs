use super::*;
pub use helion_core::providers::*;
pub fn tools(path: PathBuf, id: usize) -> Tools {
    (
        mcp::definitions(),
        Box::new(move |name, args| {
            let lib = Library::load(&path).map_err(|_| tr("No se pudo consultar el espacio."))?;
            mcp::call(&lib, name, args, Some(id))
        }),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use soup::prelude::*;
    use std::io::{BufRead, Read, Write};
    #[test]
    fn endpoints() {
        assert!(endpoint("http://example.org").is_err());
        assert!(endpoint("https://user:password@example.org").is_err());
        assert!(endpoint("https://example.org/v1?key=abc").is_err());
        assert_eq!(
            endpoint(HERMES).unwrap(),
            "http://127.0.0.1:8642/v1/chat/completions"
        );
        assert_eq!(
            endpoint("https://example.org/v1/chat/completions/").unwrap(),
            "https://example.org/v1/chat/completions"
        );
        assert_eq!(
            Api::new(
                Provider::DeepSeek,
                "https://example.org",
                "dummy",
                "deepseek-flash"
            )
            .unwrap()
            .url(),
            "https://api.deepseek.com/chat/completions"
        );
    }
    #[test]
    fn clients() {
        for (i, name) in NAMES.iter().enumerate() {
            let provider = Provider::get(i as u32);
            assert_eq!(provider.name(), *name);
        }
    }
    #[test]
    fn api_tools() {
        let path =
            std::env::temp_dir().join(format!("helion-api-{}.json", glib::uuid_string_random()));
        let mut l = Library::parse(include_bytes!("../engines/samples.json")).unwrap();
        l.shared = vec![0, 1];
        l.spaces.push("Privado".into());
        l.pages.push(Page {
            space: 1,
            title: "Fuera de alcance".into(),
            ..Default::default()
        });
        l.save(&path).unwrap();
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/v1", server.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            for i in 0..3 {
                let (mut conn, _) = server.accept().unwrap();
                let mut reader = std::io::BufReader::new(&conn);
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                assert!(line.starts_with("POST /v1/chat/completions "));
                let mut size = 0;
                loop {
                    line.clear();
                    reader.read_line(&mut line).unwrap();
                    if line.trim().is_empty() {
                        break;
                    }
                    if let Some(n) = line.to_lowercase().strip_prefix("content-length: ") {
                        size = n.trim().parse().unwrap()
                    }
                }
                let mut data = vec![0; size];
                reader.read_exact(&mut data).unwrap();
                let body: Value = serde_json::from_slice(&data).unwrap();
                assert!(!body.to_string().contains("Fuera de alcance"));
                let msg = if i == 2 {
                    assert!(body.to_string().contains("Bocetos"));
                    json!({"role":"assistant","content":"Listo"})
                } else {
                    if i == 1 {
                        assert!(body.to_string().contains("Estudio de color"))
                    }
                    let (name, args) = if i == 0 {
                        ("helion_search", "{}")
                    } else {
                        ("helion_read", r#"{"id":0}"#)
                    };
                    json!({"role":"assistant","content":null,"tool_calls":[{"id":i.to_string(),"type":"function","function":{"name":name,"arguments":args}}]})
                };
                let out = json!({"choices":[{"message":msg}]}).to_string();
                write!(conn,"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",out.len(),out).unwrap()
            }
        });
        let api = Api::new(Provider::Custom, &url, "", "test").unwrap();
        let ctx = glib::MainContext::new();
        ctx.with_thread_default(|| {
            ctx.block_on(async {
                let session = soup::Session::new();
                session.set_timeout(5);
                assert_eq!(
                    api.chat(&session, "texto".into(), Some(tools(path.clone(), 0)))
                        .await
                        .unwrap(),
                    "Listo"
                )
            })
        })
        .unwrap();
        handle.join().unwrap();
        std::fs::remove_file(path).unwrap();
    }
}
