use super::*;
use sheet::{CellFill, GradientKind};

// The same named texture can be referenced by many repeated cells.
pub(super) struct Library<'a> {
    gradients: HashMap<&'a str, N<'a>>,
    images: HashMap<&'a str, N<'a>>,
    cache: HashMap<String, Arc<String>>,
    budget: usize,
}
impl<'a> Library<'a> {
    pub fn new(shared: Option<&'a Document>, doc: &'a Document) -> Self {
        let resources = |tag: &'static str| {
            shared
                .into_iter()
                .chain([doc])
                .flat_map(|d| d.descendants())
                .filter(|n| n.has_tag_name(tag))
                .map(|n| (attr(n, "name"), n))
                .collect()
        };
        Self {
            gradients: resources("gradient"),
            images: resources("fill-image"),
            cache: HashMap::new(),
            budget: 16 * 1024 * 1024,
        }
    }
    fn load_png(&mut self, z: &mut Z, href: &str) -> Option<Arc<String>> {
        let key = href.strip_prefix("./").unwrap_or(href);
        if !key.starts_with("Pictures/") || !key.ends_with(".png") || key.contains("..") {
            return None;
        }
        let png = if let Some(p) = self.cache.get(key) {
            p.clone()
        } else {
            let size = z.by_name(key).ok()?.size();
            if size > 2 * 1024 * 1024 {
                return None;
            }

            let data = bytes(z, key).ok()?;
            if !sheet::valid_tile(&data) {
                return None;
            }
            let p = Arc::new(glib::base64_encode(&data).to_string());
            self.cache.insert(key.into(), p.clone());
            p
        };
        self.budget = self.budget.checked_sub(png.len())?;
        Some(png)
    }
    // ODF cells may carry a background image without an Impress fill definition.
    pub fn background(&mut self, z: &mut Z, node: N) -> Option<CellFill> {
        if !matches!(attr(node, "repeat"), "" | "repeat" | "stretch") {
            return None;
        }
        let png = self.load_png(z, attr(node, "href"))?;
        let bytes = glib::base64_decode(png.as_str());
        let size = |i: usize| f64::from(u32::from_be_bytes(bytes[i..i + 4].try_into().unwrap()));
        let tile = CellFill::Tile {
            stretch: attr(node, "repeat") == "stretch",
            png,
            w: size(16),
            h: size(20),
        };
        tile.valid().then_some(tile)
    }
    pub fn resolve<'b>(&mut self, z: &mut Z, get: impl Fn(&str) -> &'b str) -> Option<CellFill> {
        let fill = match get("fill") {
            "none" => CellFill::Clear,
            "gradient" => {
                let g = *self.gradients.get(get("fill-gradient-name"))?;
                let kind = match attr(g, "style") {
                    "linear" => GradientKind::Linear,
                    "axial" => GradientKind::Axial,
                    "radial" => GradientKind::Radial,
                    "ellipsoid" => GradientKind::Ellipsoid,
                    _ => return None,
                };
                let percent = |key: &str, default: f64| match attr(g, key) {
                    "" => Some(default),
                    raw => raw
                        .strip_suffix('%')?
                        .parse::<f64>()
                        .ok()
                        .filter(|v| (0.0..=100.).contains(v)),
                };
                let border = percent("border", 0.)?;
                let cx = percent("cx", 50.)?;
                let cy = percent("cy", 50.)?;
                let first = percent("start-intensity", 100.)?;
                let last = percent("end-intensity", 100.)?;
                let a = attr(g, "angle");
                // Impress 24.2 and 26.8 both read unitless draw:angle as degrees.
                // Keep tenths internally and always emit an explicit unit.
                let angle = if a.is_empty() {
                    0.
                } else if let Some(v) = a.strip_suffix("rad") {
                    v.parse::<f64>().ok()?.to_degrees() * 10.
                } else {
                    a.strip_suffix("deg").unwrap_or(a).parse::<f64>().ok()? * 10.
                };
                if !angle.is_finite() {
                    return None;
                }
                let start = attr(g, "start-color").into();
                let end = attr(g, "end-color").into();
                let angle = angle.round().rem_euclid(3600.) as u16;
                if kind == GradientKind::Linear && border == 0. && first == 100. && last == 100. {
                    CellFill::Linear { start, end, angle }
                } else {
                    CellFill::Gradient {
                        kind,
                        start,
                        end,
                        angle,
                        border,
                        cx,
                        cy,
                        first,
                        last,
                    }
                }
            }
            "bitmap"
                if matches!(get("repeat"), "" | "repeat" | "stretch")
                    && matches!(get("fill-image-ref-point"), "top-left" | "") =>
            {
                let image = *self.images.get(get("fill-image-name"))?;
                if get("repeat") == "stretch" {
                    return self.background(z, image).map(|mut tile| {
                        if let CellFill::Tile { stretch, .. } = &mut tile {
                            *stretch = true;
                        }
                        tile
                    });
                }
                let png = self.load_png(z, attr(image, "href"))?;
                CellFill::Tile {
                    stretch: false,
                    png,
                    w: unit(get("fill-image-width")),
                    h: unit(get("fill-image-height")),
                }
            }
            _ => return None,
        };
        fill.valid().then_some(fill)
    }
}

// A constant gradient at full intensity is already represented by fo:background-color.
pub(super) fn uniform(fill: &CellFill) -> bool {
    match fill {
        CellFill::Linear { start, end, .. } => start.eq_ignore_ascii_case(end),
        CellFill::Gradient {
            start,
            end,
            first,
            last,
            ..
        } => start.eq_ignore_ascii_case(end) && *first == 100. && *last == 100.,
        _ => false,
    }
}
// Only the paint becomes a bitmap, never the cell text or borders.
pub(super) fn flatten_gradients(d: &Deck, o: &mut Obj, budget: &mut usize) -> Res<()> {
    if !o.sheet.metrics.iter().any(|m| {
        matches!(
            m.fill,
            Some(CellFill::Gradient { .. } | CellFill::Linear { .. })
        )
    }) {
        return Ok(());
    }
    let boxes = sheet::boxes(o, &o.rows());
    for m in &mut o.sheet.metrics {
        let Some(fill @ (CellFill::Gradient { .. } | CellFill::Linear { .. })) = &m.fill else {
            continue;
        };
        if uniform(fill) {
            continue;
        }
        let Some(cell) = boxes.iter().find(|c| c.r == m.row && c.k == m.col) else {
            continue;
        };
        let [_, _, w, h] = cell.xywh;
        let (width, height) = (
            w.ceil().clamp(1., 4096.) as i32,
            h.ceil().clamp(1., 4096.) as i32,
        );
        *budget = budget
            .checked_sub((width * height) as usize)
            .ok_or("ODF · PNG")?;
        let bytes = render::gradient_png(d, fill, width, height)?;
        m.fill = Some(CellFill::Tile {
            stretch: true,
            png: Arc::new(glib::base64_encode(&bytes).to_string()),
            w,
            h,
        });
    }
    Ok(())
}
// Impress ignores style:background-image in a table. Share the existing PNG
// with a grouped drawing below the table to keep text and borders editable.
pub(super) fn backdrops(o: &Obj, id: &str, styles: &mut String) -> (String, String) {
    let mut behind = String::new();
    let mut front = String::new();
    let rows = o.rows();
    let boxes = sheet::boxes(o, &rows);
    let n = rows.iter().map(Vec::len).max().unwrap_or(1);
    let grid = o
        .sheet
        .odp_grid_width
        .filter(|w| (*w - o.w).abs() <= n as f64 * 0.02)
        .unwrap_or(o.w);
    let columns = sheet::lengths(&o.sheet.widths, n, grid);
    let heights = sheet::lengths(&o.sheet.heights, rows.len(), o.h);
    // Impress rounds each track separately to hundredths of a millimetre.
    let mm = |v: f64| (v * 2540. / 96. + 1e-8).round() * 72. / 2540.;
    let span = |v: &[f64]| v.iter().copied().map(mm).sum::<f64>();
    for m in &o.sheet.metrics {
        let Some(fill) = &m.fill else {
            continue;
        };
        let Some(cell) = boxes.iter().find(|c| c.r == m.row && c.k == m.col) else {
            continue;
        };
        // Empty borderless tiles can paint in row order above adjacent
        // solid backgrounds. Never obscure editable text or grid lines.
        let out = if matches!(fill, CellFill::Tile { .. })
            && cell.w == 1
            && cell.h == 1
            && rows
                .get(m.row)
                .and_then(|r| r.get(m.col))
                .is_some_and(String::is_empty)
            && cell
                .edges
                .as_ref()
                .is_some_and(|e| e.iter().all(String::is_empty))
        {
            &mut front
        } else {
            &mut behind
        };
        let key = format!("Fill{id}x{}_{}", m.row, m.col);
        // A normal drawing style can carry the original gradient or tile
        // without the non-standard graphic-properties element on the cell.
        let Some(attrs) = paint_attributes(fill, &key) else {
            continue;
        };
        *styles += &format!(
            r#"<style:style style:name="Paint{key}" style:family="graphic"><style:graphic-properties {attrs} draw:stroke="none"/></style:style>"#
        );
        *out += &format!(
            r#"<draw:rect draw:name="Helion.cell.{key}" draw:style-name="Paint{key}" svg:x="{}pt" svg:y="{}pt" svg:width="{}pt" svg:height="{}pt"/>"#,
            mm(o.x) + span(&columns[..cell.k]),
            mm(o.y) + span(&heights[..cell.r]),
            span(&columns[cell.k..cell.k + cell.w]),
            span(&heights[cell.r..cell.r + cell.h])
        );
    }
    (behind, front)
}
pub(super) fn definitions(
    o: &Obj,
    id: &str,
    z: &mut Archive,
    manifest: &mut String,
    styles: &mut String,
) -> Res<()> {
    for m in &o.sheet.metrics {
        if m.fill.as_ref().is_some_and(uniform) {
            continue;
        }
        let name = format!("Fill{id}x{}_{}", m.row, m.col);
        match &m.fill {
            Some(CellFill::Gradient {
                kind,
                start,
                end,
                angle,
                border,
                cx,
                cy,
                first,
                last,
            }) => {
                let style = match kind {
                    GradientKind::Linear => "linear",
                    GradientKind::Axial => "axial",
                    GradientKind::Radial => "radial",
                    GradientKind::Ellipsoid => "ellipsoid",
                };
                *styles += &format!(
                    r#"<draw:gradient draw:name="{name}" draw:style="{style}" draw:start-color="{}" draw:end-color="{}" draw:start-intensity="{first}%" draw:end-intensity="{last}%" draw:angle="{}deg" draw:border="{border}%" draw:cx="{cx}%" draw:cy="{cy}%"/>"#,
                    esc(start),
                    esc(end),
                    f64::from(*angle) / 10.
                );
            }
            Some(CellFill::Linear { start, end, angle }) => {
                *styles += &format!(
                    r#"<draw:gradient draw:name="{name}" draw:style="linear" draw:start-color="{}" draw:end-color="{}" draw:start-intensity="100%" draw:end-intensity="100%" draw:angle="{}deg" draw:border="0%"/>"#,
                    esc(start),
                    esc(end),
                    f64::from(*angle) / 10.
                );
            }
            Some(CellFill::Tile { png, .. }) => {
                let path = format!("Pictures/{name}.png");
                put(z, &path, glib::base64_decode(png.as_str()))?;
                *manifest += &format!(
                    r#"<manifest:file-entry manifest:full-path="{path}" manifest:media-type="image/png"/>"#
                );
                *styles += &format!(
                    r#"<draw:fill-image draw:name="{name}" xlink:href="{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
                );
            }
            _ => (),
        }
    }
    Ok(())
}

fn paint_attributes(fill: &CellFill, name: &str) -> Option<String> {
    if uniform(fill) {
        return None;
    }
    let attrs = match fill {
        // table-cell-properties already carries fo:background-color="transparent".
        CellFill::Clear => return None,
        CellFill::Gradient { .. } | CellFill::Linear { .. } => {
            format!(r#"draw:fill="gradient" draw:fill-gradient-name="{name}""#)
        }
        CellFill::Tile { stretch: true, .. } => {
            format!(r#"draw:fill="bitmap" draw:fill-image-name="{name}" style:repeat="stretch""#)
        }
        CellFill::Tile { w, h, .. } => format!(
            r#"draw:fill="bitmap" draw:fill-image-name="{name}" draw:fill-image-width="{}pt" draw:fill-image-height="{}pt" style:repeat="repeat" draw:fill-image-ref-point="top-left" draw:fill-image-ref-point-x="0%" draw:fill-image-ref-point-y="0%""#,
            w * 0.75,
            h * 0.75
        ),
    };
    Some(attrs)
}
pub(super) fn properties(fill: &CellFill, name: &str) -> String {
    let Some(attrs) = paint_attributes(fill, name) else {
        return String::new();
    };
    format!(
        r#"<loext:graphic-properties xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" {attrs}/>"#
    )
}

#[test]
fn painted_cells_survive_odp() {
    use sheet::{CellFill, CellMetrics};
    let mut d = Deck::default();
    let mut obj = Obj::new("table", 12., 12., 250., 110.);
    sheet::set(&mut obj, vec![vec!["A".into(), "B".into(), "C".into()]]).unwrap();
    let data = glib::base64_encode(&glib::base64_decode(
        "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=",
    ));
    let fills = [
        CellFill::Linear {
            start: "#123456".into(),
            end: "#abcdef".into(),
            angle: 600,
        },
        CellFill::Tile {
            stretch: false,
            png: Arc::new(data.into()),
            w: 40.,
            h: 50.,
        },
        CellFill::Clear,
    ];
    for (col, fill) in fills.iter().enumerate() {
        obj.sheet.metrics.push(CellMetrics {
            row: 0,
            col,
            fill: Some(fill.clone()),
            padding: [None; 4],
            widths: [None; 4],
        });
    }
    obj.sheet.edges.push((0, 1, Default::default()));
    let (back, front) = backdrops(&obj, "test", &mut String::new());
    assert!(front.is_empty() && back.contains("Filltestx0_1"));
    let mut empty = obj.clone();
    empty.text = obj.text.replace('B', "");
    let (back, front) = backdrops(&empty, "test", &mut String::new());
    assert!(front.contains("Filltestx0_1") && !back.contains("Filltestx0_1"));
    obj.sheet.odp_grid_width = Some(250.03);
    d.slides[0].objects = vec![obj];
    assert!(properties(&CellFill::Clear, "clear").is_empty());
    let path = super::exchange::dir().join("fills.odp");
    write(&d, &path, true).unwrap();
    let mut archive = Z::new(fs::File::open(&path).unwrap()).unwrap();
    let xml = String::from_utf8(bytes(&mut archive, "content.xml").unwrap()).unwrap();
    let doc = Document::parse(&xml).unwrap();
    let bg = doc
        .descendants()
        .find(|n| n.has_tag_name("background-image"))
        .unwrap();
    let mut library = Library::new(None, &doc);
    let tile = library.background(&mut archive, bg).unwrap();
    assert!(matches!(tile, CellFill::Tile { w: 1., h: 1., .. }));
    let copy = read(&path).unwrap();
    let table = &copy.slides[0].objects[0].sheet;
    assert_eq!(
        table
            .metrics
            .iter()
            .filter_map(|m| m.fill.clone())
            .collect::<Vec<_>>(),
        fills
    );
    assert!((table.odp_grid_width.unwrap() - 250.03).abs() < 1e-6);
}

#[test]
fn advanced_gradients_roundtrip() {
    let mut d = Deck::default();
    let mut obj = Obj::new("table", 12., 12., 600., 150.);
    sheet::set(
        &mut obj,
        vec![vec![
            "Linear".into(),
            "Axial".into(),
            "Radial".into(),
            "Ellipse".into(),
        ]],
    )
    .unwrap();
    for (col, kind) in [
        GradientKind::Linear,
        GradientKind::Axial,
        GradientKind::Radial,
        GradientKind::Ellipsoid,
    ]
    .into_iter()
    .enumerate()
    {
        obj.sheet.metrics.push(sheet::CellMetrics {
            row: 0,
            col,
            fill: Some(CellFill::Gradient {
                kind,
                start: "#174477".into(),
                end: "#37eaca".into(),
                angle: 450,
                border: 12.5,
                cx: 35.,
                cy: 65.,
                first: 80.,
                last: 95.,
            }),
            padding: [None; 4],
            widths: [None; 4],
        });
    }
    let expected = obj.sheet.metrics.clone();
    d.slides[0].objects = vec![obj];
    let live = super::hybrid_profile(&d, false).unwrap();
    let mut live_zip = ZipArchive::new(Cursor::new(live)).unwrap();
    let live_xml = xml(&mut live_zip, "content.xml").unwrap();
    assert!(!live_xml.contains("Helion.cell."));
    assert_eq!(live_xml.matches("<loext:graphic-properties").count(), 4);
    assert_eq!(live_xml.matches("<style:background-image").count(), 4);
    let hybrid_path = super::exchange::dir().join("hybrid-gradients.odp");
    std::fs::write(&hybrid_path, super::hybrid(&d).unwrap()).unwrap();
    let copy = read(&hybrid_path).unwrap();
    assert_eq!(copy.slides[0].objects.len(), 1);
    let table = &copy.slides[0].objects[0];
    assert_eq!(table.group, 0);
    let mut z = ZipArchive::new(Cursor::new(super::hybrid(&d).unwrap())).unwrap();
    let content = xml(&mut z, "content.xml").unwrap();
    let doc = Document::parse(&content).unwrap();
    let group = doc.descendants().find(|n| n.has_tag_name("g")).unwrap();
    assert_eq!(
        group.children().filter(|n| n.has_tag_name("rect")).count(),
        4
    );
    assert!(group.last_element_child().unwrap().has_tag_name("frame"));
    assert_eq!(table.rows(), d.slides[0].objects[0].rows());
    assert_eq!(
        table
            .sheet
            .metrics
            .iter()
            .filter(|m| matches!(m.fill, Some(CellFill::Tile { stretch: true, .. })))
            .count(),
        4
    );
    for i in 0..2 {
        let path = super::exchange::dir().join(format!("gradients{i}.odp"));
        write(&d, &path, true).unwrap();
        if let Some(dir) = std::env::var_os("HELION_INTEROP") {
            std::fs::copy(
                &path,
                std::path::PathBuf::from(dir).join(path.file_name().unwrap()),
            )
            .unwrap();
        }
        d = read(&path).unwrap();
        let actual = &d.slides[0].objects[0].sheet.metrics;
        assert_eq!(actual.len(), 4);
        for (a, b) in actual.iter().zip(&expected) {
            assert_eq!(a.fill, b.fill);
        }
    }
}

#[test]
fn uniform_gradient_uses_standard_background() {
    let mut fill = CellFill::Linear {
        start: "#ffAA00".into(),
        end: "#ffaa00".into(),
        angle: 450,
    };
    assert!(properties(&fill, "same").is_empty());
    if let CellFill::Linear { end, .. } = &mut fill {
        *end = "#ffffff".into();
    }
    assert!(properties(&fill, "different").contains("loext:graphic-properties"));
}
