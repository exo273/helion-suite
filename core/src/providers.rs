use crate::{cfg, tr};
use gtk::{gio, glib, prelude::*};
use serde_json::{Value, json};
use soup::prelude::*;
use std::path::PathBuf;
type Res<T> = Result<T, String>;
pub const NAMES: [&str; 9] = [
    "Codex",
    "Claude Desktop",
    "Hermes",
    "Antigravity",
    "Kiro Crew",
    "Cursor",
    "DeepSeek",
    "Personalizado",
    "Gemini CLI",
];
pub const DEEP: &str = "https://api.deepseek.com";
pub const HERMES: &str = "http://127.0.0.1:8642/v1";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Provider {
    Codex,
    Claude,
    Hermes,
    Antigravity,
    Kiro,
    Cursor,
    DeepSeek,
    Custom,
    Gemini,
}
impl Provider {
    pub fn get(i: u32) -> Self {
        [
            Self::Codex,
            Self::Claude,
            Self::Hermes,
            Self::Antigravity,
            Self::Kiro,
            Self::Cursor,
            Self::DeepSeek,
            Self::Custom,
            Self::Gemini,
        ]
        .get(i as usize)
        .copied()
        .unwrap_or(Self::Codex)
    }
    pub fn name(self) -> &'static str {
        NAMES[self as usize]
    }
    pub fn desktop(self) -> Option<&'static str> {
        match self {
            Self::Claude => Some("com.anthropic.Claude.desktop"),
            Self::Cursor => Some("cursor.desktop"),
            Self::Antigravity => Some("antigravity-app.desktop"),
            _ => None,
        }
    }
    pub fn api(self) -> bool {
        matches!(self, Self::Hermes | Self::DeepSeek | Self::Custom)
    }
    pub fn defaults(self) -> (&'static str, &'static str) {
        match self {
            Self::Hermes => (HERMES, "hermes-agent"),
            Self::DeepSeek => (DEEP, "deepseek-flash"),
            _ => ("", ""),
        }
    }
    pub fn hint(self) -> &'static str {
        match self {
            Self::Gemini => tr("Gemini CLI usa su sesión local y sus propias herramientas."),
            Self::Codex => {
                tr("Codex usa su sesión local. El historial de Helion se borra al cerrar.")
            }
            Self::Kiro => tr(
                "Kiro Crew usa su sesión y sus permisos locales. Puede consumir créditos y usar sus propias herramientas.",
            ),
            Self::Hermes => tr(
                "Conecta el servidor API de Hermes. Su agente puede utilizar las herramientas que tenga configuradas.",
            ),
            Self::DeepSeek => tr(
                "Usa la API de DeepSeek. Puede generar cargos. La clave se borra al cambiar de agente o cerrar.",
            ),
            Self::Custom => tr(
                "API compatible con Chat Completions. Usa HTTPS o un servidor local. La clave solo se mantiene en esta ventana.",
            ),
            _ => tr(
                "Copia el mensaje y pégalo en la aplicación con Ctrl+V. La respuesta aparecerá allí.",
            ),
        }
    }
}
pub fn endpoint(base: &str) -> Res<String> {
    let base = base.trim().trim_end_matches('/');
    let uri = glib::Uri::parse(base, glib::UriFlags::NONE)
        .map_err(|_| tr("Revisa la URL del servidor."))?;
    let host = uri.host().ok_or(tr("Falta el servidor."))?;
    let local = matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1");
    if host.is_empty()
        || uri.userinfo().is_some()
        || uri.fragment().is_some()
        || uri.query().is_some()
        || base.contains(['\\', ' ', '\n', '\r'])
        || !(uri.scheme() == "https" || local && uri.scheme() == "http")
    {
        return Err(tr("Usa HTTPS o HTTP local, sin credenciales ni parámetros en la URL.").into());
    }
    Ok(if base.ends_with("/chat/completions") {
        base.into()
    } else {
        format!("{base}/chat/completions")
    })
}
pub type Tools = (Value, Box<dyn Fn(&str, &Value) -> Res<Value>>);
pub struct Api {
    url: String,
    key: String,
    model: String,
}
impl Api {
    pub fn url(&self) -> &str {
        &self.url
    }
    pub fn new(p: Provider, url: &str, key: &str, model: &str) -> Res<Self> {
        let url = endpoint(if p == Provider::DeepSeek { DEEP } else { url })?;
        let mut key = key.trim().to_owned();
        if p == Provider::DeepSeek && key.is_empty() {
            key = std::env::var("DEEPSEEK_API_KEY").unwrap_or_default();
            if key.is_empty() {
                return Err(tr("Introduce la clave de API de DeepSeek.").into());
            }
        }
        if key.chars().any(|c| c.is_control() || c.is_whitespace()) {
            return Err(tr("Revisa la clave de API.").into());
        }
        if model.trim().is_empty() {
            return Err(tr("Escribe el nombre del modelo.").into());
        }
        Ok(Self {
            url,
            key,
            model: model.trim().into(),
        })
    }
    pub async fn chat(
        self,
        session: &soup::Session,
        prompt: String,
        scope: Option<Tools>,
    ) -> Res<String> {
        let mut body = json!({"model":self.model,"messages":[{"role":"user","content":prompt}],"stream":false});
        if let Some((defs, _)) = &scope {
            body["tools"] = Value::Array(
                defs["tools"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|t| json!({"type":"function","function":{"name":t["name"],"description":t["description"],"parameters":t["inputSchema"]}}))
                    .collect(),
            );
        }
        for _ in 0..5 {
            let req = soup::Message::new("POST", &self.url).map_err(|_| tr("URL no válida."))?;
            req.set_flags(soup::MessageFlags::NO_REDIRECT);
            if !self.key.is_empty() {
                req.request_headers()
                    .unwrap()
                    .replace("Authorization", &format!("Bearer {}", self.key));
            }
            let bytes = glib::Bytes::from_owned(serde_json::to_vec(&body).unwrap());
            req.set_request_body_from_bytes(Some("application/json"), Some(&bytes));
            let data = session
                .send_and_read_future(&req, glib::Priority::DEFAULT)
                .await
                .map_err(|_| tr("No se pudo conectar. Revisa el servidor y su certificado."))?;
            match req.status_code() {
                200..=299 => (),
                401 | 403 => {
                    return Err(tr("El servidor rechazó la clave o el acceso al modelo.").into());
                }
                402 | 429 => return Err(tr("Revisa el saldo y los límites de la API.").into()),
                n => {
                    return Err(format!(
                        "HTTP {n}. {}", tr("Revisa la URL, el modelo y el soporte de herramientas.")
                    ));
                }
            }
            let res: Value =
                serde_json::from_slice(&data).map_err(|_| tr("Respuesta JSON inválida."))?;
            let msg = &res["choices"][0]["message"];
            let Some(calls) = msg["tool_calls"].as_array().filter(|v| !v.is_empty()) else {
                return msg["content"]
                    .as_str()
                    .filter(|s| !s.trim().is_empty())
                    .map(str::to_owned)
                    .ok_or(tr("El servidor no devolvió texto.").into());
            };
            let (_, run) = scope
                .as_ref()
                .ok_or(tr("Las herramientas están desactivadas en este modo."))?;
            if calls.len() > 6 {
                return Err(tr("Demasiadas consultas en un turno.").into());
            }
            let messages = body["messages"].as_array_mut().unwrap();
            messages.push(msg.clone());
            for call in calls {
                let f = &call["function"];
                let args = serde_json::from_str(f["arguments"].as_str().unwrap_or("{}"))
                    .map_err(|_| tr("Parámetros de herramienta inválidos."))?;
                let result = run(f["name"].as_str().unwrap_or(""), &args)?;
                messages.push(
                    json!({"role":"tool","tool_call_id":call["id"],"content":result.to_string()}),
                )
            }
        }
        Err(tr("Se alcanzó el límite de consultas de este turno.").into())
    }
}

fn profile(provider: Provider) -> PathBuf {
    glib::user_config_dir()
        .join("helion-core")
        .join(format!("{}.json", provider.name()))
}
pub fn load_api(provider: Provider) -> (String, String) {
    let (url, model) = provider.defaults();
    let default = (url.to_string(), model.to_string());
    if !matches!(provider, Provider::Custom | Provider::Hermes) {
        return default;
    }
    std::fs::read(profile(provider))
        .or_else(|_| {
            std::fs::read(
                glib::user_config_dir()
                    .join("helion-notes")
                    .join(format!("{}.json", provider.name())),
            )
        })
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or(default)
}
pub fn save_api(provider: Provider, url: &str, model: &str) -> Result<(), String> {
    endpoint(url)?;
    if model.trim().is_empty() {
        return Err(tr("Falta el modelo.").into());
    }
    let path = profile(provider);
    std::fs::create_dir_all(path.parent().unwrap()).map_err(|e| e.to_string())?;
    gio::File::for_path(path)
        .replace_contents(
            &serde_json::to_vec(&(url, model)).unwrap(),
            None,
            false,
            gio::FileCreateFlags::PRIVATE,
            gio::Cancellable::NONE,
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}

use gio::SubprocessFlags as Flags;

fn codex() -> Option<PathBuf> {
    glib::find_program_in_path("codex").or_else(|| {
        let path = PathBuf::from("/usr/lib/chatgpt/resources/codex");
        path.is_file().then_some(path)
    })
}
pub fn command(
    provider: Provider,
    space: Option<usize>,
    examples: bool,
) -> Result<gio::Subprocess, String> {
    let launcher =
        gio::SubprocessLauncher::new(Flags::STDIN_PIPE | Flags::STDOUT_PIPE | Flags::STDERR_PIPE);
    let dir = glib::user_cache_dir().join("helion-core/chat");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    launcher.set_cwd(dir);
    if provider == Provider::Gemini {
        let bin = glib::find_program_in_path("gemini")
            .ok_or(tr("Instala Gemini CLI y configura su sesión."))?;
        return launcher
            .spawn(&[
                bin.as_os_str(),
                "-p".as_ref(),
                "Responde al mensaje recibido por la entrada estándar.".as_ref(),
            ])
            .map_err(|e| e.to_string());
    }
    if provider == Provider::Kiro {
        let exe = glib::find_program_in_path("kirocrew")
            .unwrap_or_else(|| glib::home_dir().join(".local/bin/kirocrew"));
        if !exe.is_file() {
            return Err(tr("No se encontró Kiro Crew.").into());
        }
        return launcher
            .spawn(&[
                exe.as_os_str(),
                "chat".as_ref(),
                "-m".as_ref(),
                "-".as_ref(),
            ])
            .map_err(|e| e.to_string());
    }
    let bin = codex().ok_or(tr("Instala Codex CLI para usar el chat integrado."))?;
    let mut args = vec![bin.to_string_lossy().to_string()];
    args.extend(
        [
            "exec",
            "--ephemeral",
            "--ignore-user-config",
            "--skip-git-repo-check",
            "--sandbox",
            "read-only",
            "--disable",
            "shell_tool",
            "--disable",
            "unified_exec",
            "--no-subagents",
            "--web-search",
            "disabled",
        ]
        .map(String::from),
    );
    if let Some(id) = space {
        let path = std::env::current_exe().map_err(|e| e.to_string())?;
        args.extend([
            "-c".into(),
            format!(
                "mcp_servers.helion.env={{XDG_DATA_HOME={},HELION_EJEMPLOS=\"{}\"}}",
                serde_json::json!(glib::user_data_dir()),
                u8::from(examples)
            ),
            "-c".into(),
            format!("mcp_servers.helion.command={}", serde_json::json!(path)),
            "-c".into(),
            format!("mcp_servers.helion.args=[\"--mcp\",\"{id}\"]"),
        ]);
    }
    args.push("-".into());
    launcher
        .spawn(&args.iter().map(|s| s.as_ref()).collect::<Vec<_>>())
        .map_err(|e| e.to_string())
}

pub fn preferred() -> u32 {
    std::fs::read_to_string(cfg().join("agent"))
        .ok()
        .and_then(|v| NAMES.iter().position(|n| *n == v))
        .unwrap_or(0) as u32
}
pub fn prefer(i: u32) -> Res<()> {
    crate::save(&cfg().join("agent"), Provider::get(i).name().as_bytes())
}
