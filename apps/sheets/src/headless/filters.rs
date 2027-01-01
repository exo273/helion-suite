use crate::book::Res;
use encoding_rs::{Encoding, UTF_8, UTF_16BE, UTF_16LE};
use helion_core::cli::Job;

#[derive(Default)]
pub(super) struct Filters {
    pub input_delimiter: Option<u8>,
    pub input_quote: Option<u8>,
    pub output_delimiter: Option<u8>,
    pub output_quote: Option<u8>,
    pub as_text: bool,
    pub skip: usize,
    pub quote_all: bool,
    pub crlf: bool,
    input: Option<String>,
    output: Option<String>,
    bom: bool,
}
fn symbol(s: &str) -> Res<u8> {
    match s {
        "tab" | "\\t" => Ok(b'\t'),
        "comma" => Ok(b','),
        "semicolon" => Ok(b';'),
        "pipe" => Ok(b'|'),
        _ if s.len() == 1 && s.as_bytes()[0].is_ascii_graphic() => Ok(s.as_bytes()[0]),
        _ => Err(format!(
            "Expected a single ASCII delimiter or quote, got {s}"
        )),
    }
}
fn latin1(label: &str) -> bool {
    matches!(label, "latin1" | "latin-1" | "iso-8859-1" | "iso8859-1")
}
fn encoding(label: &str) -> Res<&'static Encoding> {
    Encoding::for_label(label.as_bytes()).ok_or_else(|| format!("Unknown encoding {label}"))
}
impl Filters {
    pub fn parse(j: &Job) -> Res<Self> {
        let input = j
            .input
            .as_ref()
            .and_then(|p| p.extension()?.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let read = matches!(input.as_str(), "csv" | "tsv");
        let write = matches!(j.extension().as_str(), "csv" | "tsv") || j.action == "text";
        let mut f = Self::default();
        let mut seen = std::collections::HashSet::new();
        for (key, value) in &j.csv {
            let k = match key.as_str() {
                "--delimiter" => {
                    if write {
                        "--output-delimiter"
                    } else {
                        "--input-delimiter"
                    }
                }
                "--quote" => {
                    if write {
                        "--output-quote"
                    } else {
                        "--input-quote"
                    }
                }
                "--encoding" => {
                    if write {
                        "--output-encoding"
                    } else {
                        "--input-encoding"
                    }
                }
                k => k,
            };
            if !seen.insert(k) {
                return Err(format!("Duplicate option {k}"));
            }
            let is_in = k.starts_with("--input-") || matches!(k, "--skip-rows" | "--as-text");
            if is_in && !read || !is_in && !write {
                return Err(format!(
                    "{key} requires a delimited {}",
                    if is_in { "input" } else { "output" }
                ));
            }
            match k {
                "--input-delimiter" => f.input_delimiter = Some(symbol(value)?),
                "--output-delimiter" => f.output_delimiter = Some(symbol(value)?),
                "--input-quote" => f.input_quote = Some(symbol(value)?),
                "--output-quote" => f.output_quote = Some(symbol(value)?),
                "--input-encoding" => f.input = Some(value.to_ascii_lowercase()),
                "--output-encoding" => f.output = Some(value.to_ascii_lowercase()),
                "--skip-rows" => {
                    f.skip = value
                        .parse()
                        .map_err(|_| "Expected a non-negative record count")?
                }
                "--line-ending" => {
                    f.crlf = match value.to_ascii_lowercase().as_str() {
                        "lf" => false,
                        "crlf" => true,
                        _ => return Err("Expected lf or crlf".into()),
                    }
                }
                "--as-text" => f.as_text = true,
                "--bom" => f.bom = true,
                "--quote-all" => f.quote_all = true,
                _ => return Err(format!("Unexpected filter {key}")),
            }
        }
        Ok(f)
    }
    pub fn decode(&self, data: &[u8]) -> Res<String> {
        let bom = Encoding::for_bom(data);
        let requested = self.input.as_deref().unwrap_or("auto");
        if matches!(requested, "ascii" | "us-ascii") && !data.is_ascii() {
            return Err("Invalid ASCII".into());
        }
        if latin1(requested) {
            return Ok(data.iter().map(|&x| char::from(x)).collect());
        }
        let enc = match requested {
            "auto" => bom.map_or(UTF_8, |b| b.0),
            "utf-16" | "utf16" => match bom {
                Some((e, _)) if e == UTF_16LE || e == UTF_16BE => e,
                _ => return Err("UTF-16 requires BOM or explicit byte order".into()),
            },
            _ => encoding(requested)?,
        };
        let bytes = match bom {
            Some((e, n)) if e == enc => &data[n..],
            Some(_) => return Err("BOM conflicts with --input-encoding".into()),
            None => data,
        };
        enc.decode_without_bom_handling_and_without_replacement(bytes)
            .map(|s| s.into_owned())
            .ok_or_else(|| format!("Invalid {}. Specify --input-encoding", enc.name()))
    }
    pub fn encode(&self, bytes: Vec<u8>) -> Res<Vec<u8>> {
        let label = self.output.as_deref().unwrap_or("utf-8");
        if self.output.is_none() && !self.bom {
            return Ok(bytes);
        }
        let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
        if matches!(label, "ascii" | "us-ascii") && !bytes.is_ascii() {
            return Err("Not representable in ASCII".into());
        }
        if latin1(label) {
            if self.bom {
                return Err("Latin-1 has no BOM".into());
            }
            return text
                .chars()
                .map(|c| {
                    u8::try_from(c as u32).map_err(|_| "Not representable in Latin-1".to_string())
                })
                .collect();
        }
        let utf16 = matches!(label, "utf16" | "utf-16");
        let enc = if utf16 { UTF_16LE } else { encoding(label)? };
        let mut out = vec![];
        if enc == UTF_16LE || enc == UTF_16BE {
            if self.bom || utf16 {
                out.extend(if enc == UTF_16LE {
                    [255, 254]
                } else {
                    [254, 255]
                })
            }
            for unit in text.encode_utf16() {
                out.extend(if enc == UTF_16LE {
                    unit.to_le_bytes()
                } else {
                    unit.to_be_bytes()
                })
            }
            return Ok(out);
        }
        if self.bom {
            if enc != UTF_8 {
                return Err("BOM requires a Unicode encoding".into());
            }
            out.extend([239, 187, 191]);
        }
        let (data, _, errors) = enc.encode(text);
        if errors {
            return Err(format!("Not representable in {}", enc.name()));
        }
        out.extend_from_slice(&data);
        Ok(out)
    }
}
#[test]
fn codecs() {
    for label in ["utf-8", "utf-16", "utf-16be", "windows-1252", "latin1"] {
        let f = Filters {
            input: Some(label.into()),
            output: Some(label.into()),
            ..Default::default()
        };
        let b = f.encode("Año;Ñ".as_bytes().to_vec()).unwrap();
        assert_eq!(f.decode(&b).unwrap(), "Año;Ñ");
    }
    assert!(Filters::default().decode(&[0xff]).is_err());
    let latin = Filters {
        output: Some("latin1".into()),
        ..Default::default()
    };
    assert!(latin.encode("€".as_bytes().to_vec()).is_err());
}
