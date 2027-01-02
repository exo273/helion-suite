// Command parsing happens before GTK or the desktop application's single-instance registration.
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};
mod print;
pub mod plan;
pub type Output = Result<Vec<u8>, String>;
pub struct Job {
    opt: Options,
    pub csv: std::collections::BTreeMap<String, String>,
    print: print::Settings,
    pub action: String,
    pub input: Option<PathBuf>,
    pub output: Option<PathBuf>,
    pub index: Option<usize>,
}
impl Job {
    pub fn extension(&self) -> String {
        if self.action == "print" {
            return "pdf".into();
        }
        self.output
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase()
    }
}
#[derive(Default)]
struct Options {
    pages: Option<String>,
    width: Option<u32>,
    dpi: Option<u32>,
    quality: Option<u32>,
    title: Option<String>,
    watermark: Option<String>,
    version: Option<String>,
}
fn parse(args: &[std::ffi::OsString]) -> Result<Job, String> {
    let mut print = print::Settings::default();
    let mut csv = std::collections::BTreeMap::new();
    let mut opt = Options::default();
    let mut index = None;
    let mut paths = vec![];
    let mut seen = std::collections::HashSet::new();
    let mut iter = args.iter();
    while let Some(v) = iter.next() {
        let key = v.to_str().unwrap_or("");
        if !key.starts_with("--") {
            paths.push(PathBuf::from(v));
            continue;
        }
        if !seen.insert(key) {
            return Err(format!("Repeated option {key}"));
        }
        match key {
            "--dry-run" => {
                print.dry_run = true;
                continue;
            }
            "--quote-all" | "--bom" | "--as-text" => {
                csv.insert(key.to_string(), String::new());
                continue;
            }
            _ => (),
        }
        let value = iter
            .next()
            .and_then(|v| v.to_str())
            .filter(|s| !s.is_empty() && !s.starts_with("--"))
            .ok_or_else(|| format!("Expected a value for {key}"))?;
        let number = |limit| {
            value
                .parse::<u32>()
                .ok()
                .filter(|n| *n > 0 && *n <= limit)
                .ok_or_else(|| format!("{key} requires 1..{limit}"))
        };
        match key {
            "--printer" => print.printer = Some(value.into()),
            "--copies" => print.copies = Some(number(999)?),
            "--duplex" => {
                print.sides = Some(
                    match value {
                        "off" | "one-sided" => "one-sided",
                        "long" | "two-sided-long-edge" => "two-sided-long-edge",
                        "short" | "two-sided-short-edge" => "two-sided-short-edge",
                        _ => return Err("Use --duplex off|long|short".into()),
                    }
                    .into(),
                )
            }
            "--color" if matches!(value, "color" | "monochrome") => {
                print.color = Some(value.into())
            }
            "--paper"
                if value
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-._".contains(&c)) =>
            {
                print.paper = Some(value.into())
            }
            "--input-encoding" | "--output-encoding" | "--input-delimiter"
            | "--output-delimiter" | "--input-quote" | "--output-quote" | "--encoding"
            | "--delimiter" | "--quote" | "--skip-rows" | "--line-ending" => {
                csv.insert(key.to_string(), value.into());
            }
            "--index" => index = Some((number(u32::MAX)? - 1) as usize),
            "--pages" => opt.pages = Some(value.into()),
            "--width" => opt.width = Some(number(16384)?),
            "--dpi" => opt.dpi = Some(number(1200)?),
            "--quality" => opt.quality = Some(number(100)?),
            "--title" => opt.title = Some(value.into()),
            "--watermark" => opt.watermark = Some(value.into()),
            "--pdf-version" if matches!(value, "1.4" | "1.5") => opt.version = Some(value.into()),
            _ => return Err(format!("Invalid option {key} or value {value}")),
        }
    }
    let action = paths.first().and_then(|p| p.to_str()).unwrap_or("");
    let (input, output) = match (action, paths.as_slice()) {
        ("new", [_, p]) if index.is_none() => (None, Some(p.clone())),
        ("info", [_, p]) if index.is_none() => (Some(p.clone()), None),
        ("text" | "print", [_, p]) => (Some(p.clone()), None),
        ("convert", [_, p, q]) => (Some(p.clone()), Some(q.clone())),
        _ => return Err("Invalid arguments. Try --headless --help".into()),
    };
    let job = Job {
        action: action.into(),
        input,
        output,
        index,
        opt,
        csv,
        print,
    };
    if action != "print" && job.print.configured() {
        return Err("Printing options require print".into());
    }
    let o = &job.opt;
    let ext = job.extension();
    if o.pages.is_some() && !job.visual() {
        return Err("--pages requires PDF or images".into());
    }
    if (o.width.is_some() || o.dpi.is_some())
        && (!job.images() || o.width.is_some() && o.dpi.is_some())
    {
        return Err("Use either --width or --dpi with images".into());
    }
    if o.quality.is_some() && !matches!(ext.as_str(), "jpg" | "jpeg") {
        return Err("--quality requires JPEG".into());
    }
    if (o.title.is_some() || o.watermark.is_some() || o.version.is_some()) && ext != "pdf" {
        return Err("PDF options require PDF output".into());
    }
    Ok(job)
}
// Publish only complete files. An existing file (including a symlink) is never replaced.
pub fn publish(path: &Path, data: &[u8]) -> Result<(), String> {
    use std::os::unix::fs::OpenOptionsExt;
    let tmp = path.with_file_name(format!(".helion-{}", gtk::glib::uuid_string_random()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .map_err(|e| e.to_string())?;
    let result = file
        .write_all(data)
        .and_then(|_| file.sync_all())
        .and_then(|_| crate::publish::staged_new(&tmp, path));
    let _ = fs::remove_file(tmp);
    result.map_err(|e| format!("{}: {e}", path.display()))
}
pub fn dispatch(app: &str, formats: &str, run: impl FnOnce(Job) -> Output) {
    let argv = std::env::args_os().skip(1).collect::<Vec<_>>();
    if !argv.first().is_some_and(|x| x == "--headless") {
        return;
    }
    if argv.len() == 1 || argv[1] == "--help" {
        println!(
            "helion {app} print INPUT [--printer NAME --copies N --duplex off|long|short --paper A4 --color color|monochrome --dry-run]\nhelion {app} new OUTPUT | info INPUT | text INPUT | convert INPUT OUTPUT\n{formats}\nPDF, PNG, JPEG, SVG: --pages 1,3-5. Images: --width PX or --dpi N, JPEG --quality 1..100. PDF: --title TEXT --watermark TEXT --pdf-version 1.4|1.5.\nOutputs must not exist."
        );
        std::process::exit(0)
    }
    let job = parse(&argv[1..]).unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(2)
    });
    if app != "sheets" && !job.csv.is_empty() {
        eprintln!("CSV options require Sheets");
        std::process::exit(2)
    }
    let print = if job.action == "print" {
        Some(job.print.prepare(&job).unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1)
        }))
    } else {
        None
    };
    let dest = job.output.clone().filter(|_| !job.images());
    let result = run(job).and_then(|b| match (print, dest) {
        (Some(request), _) => request.send(b),
        (_, Some(p)) => publish(&p, &b),
        (_, None) => std::io::stdout()
            .lock()
            .write_all(&b)
            .map_err(|e| e.to_string()),
    });
    if let Err(e) = result {
        eprintln!("helion {app}: {e}");
        std::process::exit(1)
    }
    std::process::exit(0)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_clobber() {
        let p = std::env::temp_dir().join(gtk::glib::uuid_string_random().as_str());
        publish(&p, b"first").unwrap();
        assert!(publish(&p, b"second").is_err());
        assert_eq!(fs::read(&p).unwrap(), b"first");
        fs::remove_file(p).unwrap();
    }
}
use cairo::{Context, ImageSurface, PdfSurface, SvgSurface};
fn msg(e: impl ToString) -> String {
    e.to_string()
}
fn pages(spec: Option<&str>, count: usize) -> Result<Vec<usize>, String> {
    if count == 0 {
        return Err("Nothing to render".into());
    }
    let Some(s) = spec else {
        return Ok((0..count).collect());
    };
    let mut list = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let number = |v: &str| {
        v.parse::<usize>()
            .ok()
            .filter(|n| *n > 0 && *n <= count)
            .ok_or_else(|| format!("Page {v} outside 1..{count}"))
    };
    for part in s.split(',') {
        let (a, b) = part.split_once('-').unwrap_or((part, part));
        let (a, b) = (number(a)?, number(b)?);
        if a > b {
            return Err("Descending page range".into());
        }
        for n in a..=b {
            if !seen.insert(n) {
                return Err("Repeated page".into());
            }
            list.push(n - 1)
        }
    }
    Ok(list)
}
fn stream(s: &cairo::Surface) -> Output {
    s.finish_output_stream()
        .map_err(msg)?
        .downcast::<Vec<u8>>()
        .map(|b| *b)
        .map_err(|_| "Invalid output stream".into())
}
impl Job {
    pub fn selected_pages(&self, count: usize) -> Result<Vec<usize>, String> {
        pages(self.opt.pages.as_deref(), count)
    }
    pub fn configure_pdf(&self, s: &PdfSurface) -> Result<(), String> {
        if let Some(v) = &self.opt.version {
            s.restrict(if v == "1.4" {
                cairo::PdfVersion::_1_4
            } else {
                cairo::PdfVersion::_1_5
            })
            .map_err(msg)?
        }
        if let Some(t) = &self.opt.title {
            s.set_metadata(cairo::PdfMetadata::Title, t).map_err(msg)?
        }
        Ok(())
    }
    pub fn watermark(&self, c: &Context, w: f64, h: f64) -> Result<(), String> {
        if let Some(text) = &self.opt.watermark {
            c.save().map_err(msg)?;
            c.translate(w / 2., h / 2.);
            c.rotate(-0.45);
            c.set_source_rgba(0.28, 0.3, 0.34, 0.25);
            c.set_font_size(50.);
            let len = c.text_extents(text).map_err(msg)?.width().max(1.);
            c.set_font_size((40. * w / len).min(h * 0.14));
            let e = c.text_extents(text).map_err(msg)?;
            c.move_to(
                -e.width() / 2. - e.x_bearing(),
                -e.height() / 2. - e.y_bearing(),
            );
            c.show_text(text).map_err(msg)?;
            c.restore().map_err(msg)?;
        }
        Ok(())
    }
    pub fn images(&self) -> bool {
        matches!(self.extension().as_str(), "png" | "jpg" | "jpeg" | "svg")
    }
    pub fn visual(&self) -> bool {
        self.images() || self.extension() == "pdf"
    }
    pub fn default_pdf(&self) -> bool {
        self.extension() == "pdf"
            && self.opt.pages.is_none()
            && self.opt.watermark.is_none()
            && self.opt.version.is_none()
            && self.opt.title.is_none()
    }
    // All dimensions are in PDF points. Render images one at a time.
    pub fn render(
        &self,
        count: usize,
        size: impl Fn(usize) -> (f64, f64),
        draw: impl Fn(&Context, usize),
    ) -> Output {
        let selection = pages(self.opt.pages.as_deref(), count)?;
        let dimensions = |n| {
            let (w, h) = size(n);
            if !(w > 0. && h > 0. && w <= 1e6 && h <= 1e6) {
                return Err("Invalid page size".to_string());
            }
            Ok((w, h))
        };
        if self.extension() == "pdf" {
            let (w, h) = dimensions(selection[0])?;
            let s = PdfSurface::for_stream(w, h, Vec::<u8>::new()).map_err(msg)?;
            self.configure_pdf(&s)?;
            let c = Context::new(&s).map_err(msg)?;
            for n in selection {
                let (w, h) = dimensions(n)?;
                s.set_size(w, h).map_err(msg)?;
                c.save().map_err(msg)?;
                draw(&c, n);
                c.restore().map_err(msg)?;
                self.watermark(&c, w, h)?;
                c.show_page().map_err(msg)?;
            }
            drop(c);
            return stream(&s);
        }
        let ext = self.extension();
        let dest = self.output.as_ref().ok_or("Missing destination")?;
        let mut files = Vec::new();
        for &n in &selection {
            let mut p = dest.clone();
            if selection.len() > 1 {
                let mut name = p.file_stem().ok_or("Expected file name")?.to_owned();
                name.push(format!("-{:03}.{ext}", n + 1));
                p.set_file_name(name);
            }
            if p.symlink_metadata().is_ok() {
                return Err(format!("{} already exists", p.display()));
            }
            files.push(p)
        }
        let mut report = String::new();
        for (n, p) in selection.into_iter().zip(files) {
            let (w, h) = dimensions(n)?;
            let scale = self
                .opt
                .width
                .map(|v| v as f64 / w)
                .unwrap_or(self.opt.dpi.unwrap_or(96) as f64 / 72.);
            let (x, y) = ((w * scale).round().max(1.), (h * scale).round().max(1.));
            if x * y > 40_000_000. || x > 32767. || y > 32767. {
                return Err("Image too large. Reduce --width or --dpi".into());
            }
            let paint = |s: &cairo::Surface| -> Result<(), String> {
                let c = Context::new(s).map_err(msg)?;
                c.set_source_rgb(1., 1., 1.);
                c.paint().map_err(msg)?;
                c.scale(x / w, y / h);
                draw(&c, n);
                c.status().map_err(msg)
            };
            let data = if ext == "svg" {
                let mut s = SvgSurface::for_stream(x, y, Vec::<u8>::new()).map_err(msg)?;
                s.set_document_unit(cairo::SvgUnit::Px);
                paint(&s)?;
                stream(&s)?
            } else {
                let mut s =
                    ImageSurface::create(cairo::Format::Rgb24, x as i32, y as i32).map_err(msg)?;
                paint(&s)?;
                if ext == "png" {
                    let mut bytes = vec![];
                    s.write_to_png(&mut bytes).map_err(msg)?;
                    bytes
                } else {
                    let mut rgb = Vec::with_capacity((x * y) as usize * 3);
                    for v in s.data().map_err(msg)?.chunks_exact(4) {
                        let px = u32::from_ne_bytes(v.try_into().unwrap());
                        rgb.extend([(px >> 16) as u8, (px >> 8) as u8, px as u8]);
                    }
                    use gtk::gdk_pixbuf::{Colorspace, Pixbuf};
                    Pixbuf::from_mut_slice(
                        rgb,
                        Colorspace::Rgb,
                        false,
                        8,
                        x as i32,
                        y as i32,
                        x as i32 * 3,
                    )
                    .save_to_bufferv(
                        "jpeg",
                        &[("quality", &self.opt.quality.unwrap_or(90).to_string())],
                    )
                    .map_err(msg)?
                }
            };
            publish(&p, &data)?;
            report.push_str(&format!("{}\n", p.display()));
        }
        Ok(report.into_bytes())
    }
}
#[test]
fn page_selection() {
    assert_eq!(pages(Some("3,1-2"), 3).unwrap(), [2, 0, 1]);
    for s in ["0", "1,1", "1-4", "2-1", "-1", "1,"] {
        assert!(pages(Some(s), 3).is_err())
    }
}
