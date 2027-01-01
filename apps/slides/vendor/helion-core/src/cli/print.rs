use super::Job;
use std::{
    fs,
    io::{Seek, Write},
    os::unix::fs::OpenOptionsExt,
    process::{Command, Stdio},
};
#[derive(Default, serde::Deserialize)]
#[serde(default)]
struct Preferences {
    printer: String,
    grayscale: bool,
    duplex: bool,
}
#[derive(Default)]
pub(super) struct Settings {
    pub printer: Option<String>,
    pub copies: Option<u32>,
    pub sides: Option<String>,
    pub color: Option<String>,
    pub paper: Option<String>,
    pub dry_run: bool,
}
impl Settings {
    pub fn configured(&self) -> bool {
        self.printer.is_some()
            || self.copies.is_some()
            || self.sides.is_some()
            || self.color.is_some()
            || self.paper.is_some()
            || self.dry_run
    }
    pub fn prepare(&self, j: &Job) -> Result<Request, String> {
        let prefs: Preferences = match fs::read(crate::cfg().join("print.json")) {
            Ok(data) => {
                serde_json::from_slice(&data).map_err(|e| format!("Invalid print.json: {e}"))?
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Preferences::default(),
            Err(e) => return Err(e.to_string()),
        };
        let printer = self.printer.clone().unwrap_or(prefs.printer);
        if printer.starts_with('-') || printer.chars().any(char::is_control) {
            return Err("Invalid printer name".into());
        }
        let title = j
            .opt
            .title
            .clone()
            .or_else(|| j.input.as_ref()?.file_name()?.to_str().map(str::to_owned))
            .unwrap_or_else(|| "Helion".into());
        Ok(Request {
            printer,
            title,
            copies: self.copies.unwrap_or(1),
            sides: self.sides.clone().unwrap_or_else(|| {
                if prefs.duplex {
                    "two-sided-long-edge"
                } else {
                    "one-sided"
                }
                .into()
            }),
            color: self.color.clone().unwrap_or_else(|| {
                if prefs.grayscale {
                    "monochrome"
                } else {
                    "color"
                }
                .into()
            }),
            paper: self.paper.clone(),
            dry_run: self.dry_run,
        })
    }
}
#[derive(serde::Serialize)]
pub(super) struct Request {
    printer: String,
    title: String,
    copies: u32,
    sides: String,
    color: String,
    paper: Option<String>,
    dry_run: bool,
}
impl Request {
    pub fn send(self, pdf: Vec<u8>) -> Result<(), String> {
        if !pdf.starts_with(b"%PDF-") {
            return Err("Print job did not produce PDF".into());
        }
        if self.dry_run {
            println!(
                "{}",
                serde_json::to_string(&self).map_err(|e| e.to_string())?
            );
            return Ok(());
        }
        // Unlink immediately. Only lp receives the complete PDF via stdin.
        let path =
            std::env::temp_dir().join(format!("helion-print-{}", gtk::glib::uuid_string_random()));
        let mut f = fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&path)
            .map_err(|e| e.to_string())?;
        fs::remove_file(&path).map_err(|e| e.to_string())?;
        f.write_all(&pdf)
            .and_then(|_| f.rewind())
            .map_err(|e| e.to_string())?;
        let mut lp = Command::new("lp");
        if !self.printer.is_empty() {
            lp.arg("-d").arg(self.printer);
        }
        lp.arg("-t")
            .arg(self.title)
            .arg("-n")
            .arg(self.copies.to_string());
        for option in [
            format!("sides={}", self.sides),
            format!("print-color-mode={}", self.color),
        ] {
            lp.arg("-o").arg(option);
        }
        if let Some(media) = self.paper {
            lp.arg("-o").arg(format!("media={media}"));
        }
        let status = lp
            .stdin(Stdio::from(f))
            .status()
            .map_err(|e| format!("CUPS lp unavailable: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("CUPS lp failed ({status})"))
        }
    }
}
