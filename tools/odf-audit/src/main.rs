//! XML regression audit for local Helion exports. The original metric counts
//! every non-manifest XML part against the ODF document schema.
use roxmltree::Document;
use std::{
    collections::HashSet,
    env,
    fs::File,
    io::{Read, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use zip::ZipArchive;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const M: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
const D: &str = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0";
const X: &str = "http://www.w3.org/1999/xlink";
const MATH: &str = "http://www.w3.org/1998/Math/MathML";
const MANIFEST: &str = "META-INF/manifest.xml";

fn valid(schema: &Path, data: &str) -> Result<bool> {
    let mut proc = Command::new("xmllint")
        .args(["--nonet", "--noout", "--relaxng"])
        .arg(schema)
        .arg("-")
        .stdin(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let written = proc.stdin.take().unwrap().write_all(data.as_bytes());
    let code = proc.wait()?.code();
    written?;
    match code {
        Some(0) => Ok(true),
        Some(3 | 4) => Ok(false),
        _ => Err(format!("xmllint {code:?} for {}", schema.display()).into()),
    }
}
fn xml(z: &mut ZipArchive<File>, name: &str) -> Result<String> {
    let mut text = String::new();
    z.by_name(name)?
        .take(64 * 1024 * 1024 + 1)
        .read_to_string(&mut text)?;
    if text.len() > 64 * 1024 * 1024 || text.contains("<!DOCTYPE") {
        return Err(format!("unsupported XML in {name}").into());
    }
    Document::parse(&text)?;
    Ok(text)
}
fn math_part(name: &str, manifest: &Document, content: &Document, part: &Document) -> bool {
    let Some(dir) = name.strip_suffix("/content.xml") else {
        return false;
    };
    if dir.is_empty()
        || dir.split('/').any(|s| matches!(s, "." | ".." | ""))
        || !part.root_element().has_tag_name((MATH, "math"))
    {
        return false;
    }
    let declared = |path: &str, mime: &str| {
        manifest.root_element().children().any(|n| {
            n.has_tag_name((M, "file-entry"))
                && n.attribute((M, "full-path")) == Some(path)
                && n.attribute((M, "media-type")) == Some(mime)
        })
    };
    declared(
        &format!("{dir}/"),
        "application/vnd.oasis.opendocument.formula",
    ) && declared(name, "text/xml")
        && content.descendants().any(|n| {
            n.has_tag_name((D, "object"))
                && n.attribute((X, "href"))
                    .is_some_and(|s| s.strip_prefix("./").unwrap_or(s).trim_end_matches('/') == dir)
        })
}
fn audit(p: &Path, schemas: &[PathBuf]) -> Result<(bool, bool)> {
    let mut z = ZipArchive::new(File::open(p)?)?;
    let m = xml(&mut z, MANIFEST)?;
    let c = xml(&mut z, "content.xml")?;
    let manifest = Document::parse(&m)?;
    let content = Document::parse(&c)?;
    let mut historical = true;
    let mut typed = true;
    let names: Vec<_> = z
        .file_names()
        .filter(|n| n.ends_with(".xml"))
        .map(String::from)
        .collect();
    for name in names {
        let data = xml(&mut z, &name)?;
        let part = Document::parse(&data)?;
        let standard = valid(&schemas[usize::from(name == MANIFEST)], &data)?;
        let math = math_part(&name, &manifest, &content, &part);
        let by_type = if math {
            valid(&schemas[2], &data)?
        } else {
            standard
        };
        historical &= standard;
        typed &= by_type;
        if !standard || !by_type {
            let mut extensions = HashSet::new();
            for n in part.descendants().filter(|n| n.is_element()) {
                for t in std::iter::once(n.tag_name()).chain(n.attributes().map(|a| {
                    roxmltree::ExpandedName::from((a.namespace().unwrap_or(""), a.name()))
                })) {
                    if t.namespace().is_some_and(|v| v.contains(":experimental:")) {
                        extensions.insert(t.name());
                    }
                }
            }
            let mut tags: Vec<_> = extensions.into_iter().collect();
            tags.sort();
            println!(
                "{}\t{name}\t{}",
                p.display(),
                if math && by_type {
                    "MathML 3 OK".into()
                } else if tags.is_empty() {
                    "invalid".into()
                } else {
                    tags.join(",")
                }
            );
        }
    }
    Ok((historical, typed))
}
fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    if args.len() < 4 {
        return Err("expected document.rng manifest.rng mathml3.rng FILE...".into());
    }
    let mut strict = 0;
    let mut typed = 0;
    for p in &args[3..] {
        let (a, b) = audit(p, &args[..3]).map_err(|e| format!("{}: {e}", p.display()))?;
        strict += usize::from(a);
        typed += usize::from(b);
    }
    let total = args.len() - 3;
    println!("ODF XML {strict}/{total}, by type {typed}/{total}");
    if typed < total {
        std::process::exit(1)
    }
    Ok(())
}

#[test]
fn formula_requires_declared_referenced_math() {
    let m = format!(
        r#"<m:manifest xmlns:m="{M}"><m:file-entry m:full-path="F/" m:media-type="application/vnd.oasis.opendocument.formula"/><m:file-entry m:full-path="F/content.xml" m:media-type="text/xml"/></m:manifest>"#
    );
    let c = format!(r#"<r xmlns:d="{D}" xmlns:x="{X}"><d:object x:href="./F"/></r>"#);
    let f = format!(r#"<math xmlns="{MATH}"/>"#);
    let parse = Document::parse;
    let m = parse(&m).unwrap();
    let c = parse(&c).unwrap();
    let f = parse(&f).unwrap();
    let empty = parse("<r/>").unwrap();
    assert!(math_part("F/content.xml", &m, &c, &f));
    assert!(!math_part("F/content.xml", &m, &empty, &f));
    assert!(!math_part("F/content.xml", &empty, &c, &f));
    assert!(!math_part("F/content.xml", &m, &c, &empty));
}
