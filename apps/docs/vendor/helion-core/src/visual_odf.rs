//! Independent, flattened ODF copies. Never replace the editable document.
use cairo::{Context, Format as PixelFormat, ImageSurface};
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};
type Result<T> = std::result::Result<T, String>;
#[derive(Clone, Copy)]
pub enum Format {
    Text,
    Spreadsheet,
    Presentation,
}
const NS: &str = r#"xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" office:version="1.3""#;
fn err(e: impl ToString) -> String {
    e.to_string()
}
pub struct CopyBook {
    kind: Format,
    zip: ZipWriter<Cursor<Vec<u8>>>,
    manifest: String,
    layouts: String,
    masters: String,
    styles: String,
    body: String,
    count: usize,
    bytes: usize,
}
impl CopyBook {
    pub fn new(kind: Format) -> Result<Self> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        let mime = format!("application/vnd.oasis.opendocument.{}", kind.tag());
        zip.start_file(
            "mimetype",
            SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored),
        )
        .map_err(err)?;
        zip.write_all(mime.as_bytes()).map_err(err)?;
        let manifest = format!(
            r#"<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.3"><manifest:file-entry manifest:full-path="/" manifest:media-type="{mime}" manifest:version="1.3"/>"#
        );
        Ok(Self {
            kind,
            zip,
            manifest,
            layouts: String::new(),
            masters: String::new(),
            styles: String::new(),
            body: String::new(),
            count: 0,
            bytes: 0,
        })
    }
    fn put(&mut self, path: &str, mime: &str, data: &[u8]) -> Result<()> {
        self.bytes += data.len();
        if self.bytes > 256 * 1024 * 1024 {
            return Err("ODF > 256 MiB".into());
        }
        self.zip
            .start_file(path, SimpleFileOptions::default())
            .map_err(err)?;
        self.zip.write_all(data).map_err(err)?;
        self.manifest += &format!(
            r#"<manifest:file-entry manifest:full-path="{path}" manifest:media-type="{mime}"/>"#
        );
        Ok(())
    }
    /// Draw in points at 144 dpi, capping the longest side for large posters.
    pub fn page(&mut self, w: f64, h: f64, paint: impl FnOnce(&Context)) -> Result<()> {
        if !(1.0..=72000.).contains(&w) || !(1.0..=72000.).contains(&h) {
            return Err("Invalid ODF page dimensions".into());
        }
        let scale = (4096. / w.max(h)).min(2.);
        let (x, y) = ((w * scale).ceil() as i32, (h * scale).ceil() as i32);
        let surface = ImageSurface::create(PixelFormat::Rgb24, x, y).map_err(err)?;
        let c = Context::new(&surface).map_err(err)?;
        c.set_source_rgb(1., 1., 1.);
        c.paint().map_err(err)?;
        c.scale(x as f64 / w, y as f64 / h);
        paint(&c);
        c.status().map_err(err)?;
        drop(c);
        let mut png = Vec::new();
        surface.write_to_png(&mut png).map_err(err)?;
        let n = self.count + 1;
        let path = format!("Pictures/p{n}.png");
        self.put(&path, "image/png", &png)?;
        let orientation = if w > h { "landscape" } else { "portrait" };
        let fit = if matches!(self.kind, Format::Spreadsheet) {
            r#" style:scale-to-pages="1""#
        } else {
            ""
        };
        self.layouts += &format!(
            r#"<style:page-layout style:name="L{n}"><style:page-layout-properties fo:page-width="{w:.5}pt" fo:page-height="{h:.5}pt" fo:margin="0pt" style:print-orientation="{orientation}"{fit}/></style:page-layout>"#
        );
        self.masters +=
            &format!(r#"<style:master-page style:name="M{n}" style:page-layout-name="L{n}"/>"#);
        let anchor = if matches!(self.kind, Format::Text) {
            r#" text:anchor-type="paragraph" draw:style-name="Photo""#
        } else {
            ""
        };
        let image = format!(
            r#"<draw:frame{anchor} svg:x="0pt" svg:y="0pt" svg:width="{w:.5}pt" svg:height="{h:.5}pt"><draw:image xlink:href="{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#
        );
        match self.kind {
            Format::Text => {
                if n == 1 {
                    self.styles += r#"<style:style style:name="Photo" style:family="graphic"><style:graphic-properties style:wrap="run-through" style:horizontal-pos="from-left" style:horizontal-rel="page" style:vertical-pos="from-top" style:vertical-rel="page"/></style:style>"#;
                }
                let split = if n > 1 {
                    r#" fo:break-before="page""#
                } else {
                    ""
                };
                self.styles += &format!(
                    r#"<style:style style:name="P{n}" style:family="paragraph" style:master-page-name="M{n}"><style:paragraph-properties{split}/></style:style>"#
                );
                self.body += &format!(r#"<text:p text:style-name="P{n}">{image}</text:p>"#);
            }
            Format::Presentation => {
                self.body += &format!(
                    r#"<draw:page draw:name="P{n}" draw:master-page-name="M{n}">{image}</draw:page>"#
                )
            }
            Format::Spreadsheet => {
                self.styles += &format!(
                    r#"<style:style style:name="T{n}" style:family="table" style:master-page-name="M{n}"/>"#
                );
                self.body += &format!(
                    r#"<table:table table:name="P{n}" table:style-name="T{n}"><table:shapes>{image}</table:shapes><table:table-column/><table:table-row><table:table-cell/></table:table-row></table:table>"#
                );
            }
        }
        self.count = n;
        Ok(())
    }
    pub fn finish(mut self) -> Result<Vec<u8>> {
        if self.count == 0 {
            return Err("Empty ODF".into());
        }
        let tag = self.kind.tag();
        let content = format!(
            r#"<office:document-content {NS}><office:automatic-styles>{}</office:automatic-styles><office:body><office:{tag}>{}</office:{tag}></office:body></office:document-content>"#,
            self.styles, self.body
        );
        let styles = format!(
            r#"<office:document-styles {NS}><office:automatic-styles>{}</office:automatic-styles><office:master-styles>{}</office:master-styles></office:document-styles>"#,
            self.layouts, self.masters
        );
        self.put("content.xml", "text/xml", content.as_bytes())?;
        self.put("styles.xml", "text/xml", styles.as_bytes())?;
        self.manifest += "</manifest:manifest>";
        self.zip
            .start_file("META-INF/manifest.xml", SimpleFileOptions::default())
            .map_err(err)?;
        self.zip.write_all(self.manifest.as_bytes()).map_err(err)?;
        Ok(self.zip.finish().map_err(err)?.into_inner())
    }
}
impl Format {
    fn tag(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Presentation => "presentation",
            Self::Spreadsheet => "spreadsheet",
        }
    }
}
#[test]
fn visual_packages() {
    for (kind, ext) in [
        (Format::Text, "odt"),
        (Format::Presentation, "odp"),
        (Format::Spreadsheet, "ods"),
    ] {
        let mut copy = CopyBook::new(kind).unwrap();
        assert!(copy.page(f64::NAN, 12., |_| {}).is_err());
        for i in 0..2 {
            copy.page(612., 792., |c| {
                c.set_source_rgb(0.1, 0.3, 0.6);
                c.rectangle(24., 24., 564., 744.);
                c.stroke().unwrap();
                c.move_to(60., 80.);
                c.set_font_size(24.);
                c.show_text(&format!("Helion {}", i + 1)).unwrap();
            })
            .unwrap();
        }
        let bytes = copy.finish().unwrap();
        let mut z = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        assert_eq!(z.by_index(0).unwrap().name(), "mimetype");
        assert!(z.by_name("Pictures/p2.png").is_ok());
        if let Some(dir) = std::env::var_os("HELION_VISUAL_SAMPLE") {
            std::fs::write(
                std::path::Path::new(&dir).join(format!("sample.{ext}")),
                bytes,
            )
            .unwrap();
        }
    }
}
