use roxmltree::Node;
use std::io::{Cursor, Read, Write};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};
type Result<T> = std::result::Result<T, String>;
pub type Archive<'a> = ZipArchive<Cursor<&'a [u8]>>;
pub fn attr<'a>(n: Node<'a, 'a>, name: &str) -> &'a str {
    n.attributes()
        .find(|a| a.name() == name)
        .map_or("", |a| a.value())
}
pub fn esc(s: &str) -> String {
    let clean:String=s.chars().filter(|&c|matches!(c,'\t'|'\n'|'\r'|' '..='\u{d7ff}'|'\u{e000}'..='\u{fffd}'|'\u{10000}'..='\u{10ffff}')).collect();
    gtk::glib::markup_escape_text(&clean).into()
}
pub fn text(s: &str) -> String {
    esc(&s.replace('\x0b', "\t"))
        .replace(' ', "<text:s/>")
        .replace('\t', "<text:tab/>")
        .replace(['\n', '\u{2028}', '\u{2029}'], "<text:line-break/>")
}
pub fn content(kind: &str, styles: &str, body: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content office:version="1.3" xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:number="urn:oasis:names:tc:opendocument:xmlns:datastyle:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:chart="urn:oasis:names:tc:opendocument:xmlns:chart:1.0" xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink"><office:automatic-styles>{styles}</office:automatic-styles><office:body><office:{kind}>{body}</office:{kind}></office:body></office:document-content>"#
    )
}
pub fn package(kind: &str, xml: String, styles: &str, pics: &[(String, &[u8])]) -> Result<Vec<u8>> {
    let mime = format!("application/vnd.oasis.opendocument.{kind}");
    let mut z = ZipWriter::new(Cursor::new(Vec::new()));
    let mut manifest = format!(
        r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:version="1.3" manifest:media-type="{mime}"/>"#
    );
    let options = SimpleFileOptions::default();
    z.start_file(
        "mimetype",
        options.compression_method(zip::CompressionMethod::Stored),
    )
    .map_err(err)?;
    z.write_all(mime.as_bytes()).map_err(err)?;
    for (name, data) in [
        ("content.xml", xml.as_bytes()),
        ("styles.xml", styles.as_bytes()),
    ]
    .into_iter()
    .filter(|(_, b)| !b.is_empty())
    .chain(pics.iter().map(|(name, b)| (name.as_str(), *b)))
    {
        if let Some(folder) = name.strip_suffix("/content.xml") {
            manifest += &format!(
                r#"<manifest:file-entry manifest:full-path="{folder}/" manifest:media-type="application/vnd.oasis.opendocument.chart"/>"#
            );
        }
        let ty = if name.ends_with(".png") {
            "image/png"
        } else {
            roxmltree::Document::parse(std::str::from_utf8(data).map_err(err)?).map_err(err)?;
            "text/xml"
        };
        manifest += &format!(
            r#"<manifest:file-entry manifest:full-path="{name}" manifest:media-type="{ty}"/>"#
        );
        z.start_file(name, options).map_err(err)?;
        z.write_all(data).map_err(err)?;
    }
    z.start_file("META-INF/manifest.xml", options)
        .map_err(err)?;
    z.write_all((manifest + "</manifest:manifest>").as_bytes())
        .map_err(err)?;
    Ok(z.finish().map_err(err)?.into_inner())
}
pub fn err(e: impl ToString) -> String {
    e.to_string()
}
pub fn part(z: &mut Archive, name: &str) -> Result<Vec<u8>> {
    let file = z.by_name(name).map_err(err)?;
    let mut data = Vec::new();
    file.take(64 * 1024 * 1024 + 1)
        .read_to_end(&mut data)
        .map_err(err)?;
    if data.len() > 64 * 1024 * 1024 {
        return Err(format!("{name} > 64 MiB"));
    }
    Ok(data)
}
pub fn unpack<'a>(bytes: &'a [u8], kind: &str) -> Result<(Archive<'a>, String)> {
    let mut z = ZipArchive::new(Cursor::new(bytes)).map_err(err)?;
    let mime = part(&mut z, "mimetype")?;
    let base = format!("application/vnd.oasis.opendocument.{kind}");
    if mime != base.as_bytes() && mime != format!("{base}-template").as_bytes() {
        return Err("OpenDocument · mimetype".into());
    }
    let xml = String::from_utf8(part(&mut z, "content.xml")?).map_err(err)?;
    Ok((z, xml))
}
