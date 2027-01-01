use super::*;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Background {
    color: Option<u32>,
    png: Option<Arc<[u8]>>,
    stretch: bool,
    full: bool,
    center: bool,
    pub(super) bands: [Option<bands::Band>; 2],
}

pub(super) fn read(
    shared: &Document,
    z: &mut Archive,
    budget: &mut usize,
) -> Result<Vec<(String, Background)>> {
    let mut layouts = HashMap::new();
    for layout in shared
        .descendants()
        .filter(|n| n.has_tag_name("page-layout"))
    {
        let Some(p) = layout
            .children()
            .find(|n| n.has_tag_name("page-layout-properties"))
        else {
            continue;
        };
        let color = attr(p, "background-color")
            .strip_prefix('#')
            .filter(|v| v.len() == 6)
            .and_then(|v| u32::from_str_radix(v, 16).ok());
        let mut bg = Background {
            color,
            ..Default::default()
        };
        if let Some(img) = p.children().find(|n| n.has_tag_name("background-image")) {
            let path = attr(img, "href").trim_start_matches("./");
            if path.starts_with("Pictures/")
                && !path.contains("..")
                && path.to_ascii_lowercase().ends_with(".png")
                && z.index_for_name(path).is_some()
            {
                let size = z.by_name(path).map_err(err)?.size() as usize;
                *budget = budget.checked_sub(size).ok_or("ODT · page backgrounds")?;
                let data = part(z, path)?;
                if data.starts_with(b"\x89PNG\r\n\x1a\n") {
                    bg.png = Some(data.into());
                    bg.stretch = attr(img, "repeat") == "stretch";
                }
            }
        }
        layouts.insert(attr(layout, "name"), bg);
    }
    let drawings: HashMap<_, _> = shared
        .descendants()
        .filter(|n| n.has_tag_name("style") && attr(*n, "family") == "drawing-page")
        .filter_map(|n| {
            Some((
                attr(n, "name"),
                n.children()
                    .find(|p| p.has_tag_name("drawing-page-properties"))?,
            ))
        })
        .collect();
    let styles = Styles {
        named: shared
            .descendants()
            .filter(|n| n.has_tag_name("style"))
            .map(|n| (attr(n, "name"), n))
            .collect(),
        faces: HashMap::new(),
    };
    let layout_nodes: HashMap<_, _> = shared
        .descendants()
        .filter(|n| n.has_tag_name("page-layout"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let paints = super::textbox::definitions(shared, shared);
    let mut result: Vec<_> = shared
        .descendants()
        .filter(|n| n.has_tag_name("master-page"))
        .map(|n| {
            let mut bg = layouts
                .get(attr(n, "page-layout-name"))
                .cloned()
                .unwrap_or_default();
            if let Some(p) = drawings.get(attr(n, "style-name"))
                && (bg.png.is_some() || bg.color.is_some())
            {
                bg.full = attr(*p, "background-size") == "full";
                bg.center = attr(*p, "fill-image-ref-point") == "center";
            }
            if let Some(&layout) = layout_nodes.get(attr(n, "page-layout-name")) {
                for (i, name) in ["header", "footer"].into_iter().enumerate() {
                    bg.bands[i] =
                        bands::read(shared, layout, n, &styles, &paints, name, z, budget)?;
                }
            }
            Ok((attr(n, "name").to_owned(), bg))
        })
        .collect::<Result<_>>()?;
    if !result.iter().any(|(_, b)| *b != Background::default()) {
        result.clear();
    }
    Ok(result)
}

pub(super) fn name(id: usize) -> String {
    if id == 0 {
        "Standard".into()
    } else {
        format!("Page{id}")
    }
}
pub(super) fn write<'a>(
    doc: &'a Doc,
    pics: &mut Vec<(String, &'a [u8])>,
    page: &str,
    bands: &str,
) -> (String, String, String) {
    let mut defs = String::new();
    let mut layouts = String::new();
    let mut canvases = String::new();
    let mut masters = String::new();
    for i in 0..doc.odt_backgrounds.len().max(1) {
        let mut extra = String::new();
        let mut image = String::new();
        if let Some(bg) = doc.odt_backgrounds.get(i) {
            let size = if bg.full { "full" } else { "border" };
            let mut paint = String::new();
            if let Some(rgb) = bg.color {
                paint = format!(r##" draw:fill="solid" draw:fill-color="#{rgb:06x}""##);
                extra += &format!(r##" fo:background-color="#{rgb:06x}""##);
            }
            if let Some(bytes) = &bg.png {
                let file = format!("Pictures/background{i}.png");
                let repeat = if bg.stretch { "stretch" } else { "repeat" };
                image = format!(
                    r#"<style:background-image xmlns:xlink="http://www.w3.org/1999/xlink" xlink:href="{file}" xlink:type="simple" xlink:actuate="onLoad" style:repeat="{repeat}"/>"#
                );
                defs += &format!(
                    r#"<draw:fill-image draw:name="Bitmap{i}" xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
                );
                let origin = if bg.center { "center" } else { "top-left" };
                paint = format!(
                    r#" draw:fill="bitmap" draw:fill-image-name="Bitmap{i}" style:repeat="{repeat}" draw:fill-image-ref-point="{origin}""#
                );
                pics.push((file, bytes));
            }
            canvases += &format!(
                r#"<style:style style:name="Canvas{i}" style:family="drawing-page"><style:drawing-page-properties draw:background-size="{size}"{paint}/></style:style>"#
            );
        }
        let key = name(i);
        let mut band_styles = String::new();
        let mut bands = bands.to_string();
        if let Some(bg) = doc.odt_backgrounds.get(i) {
            for (name, band) in ["header", "footer"].into_iter().zip(&bg.bands) {
                let Some(band) = band else { continue };
                let (layout, items) =
                    band.write(i, name, &doc.initial.paper, &mut canvases, &mut defs, pics);
                band_styles += &layout;
                let start = format!("<style:{name}><text:p>");
                if bands.contains(&start) {
                    bands = bands.replacen(&start, &format!("{start}{items}"), 1);
                } else {
                    let empty = format!("{start}{items}</text:p></style:{name}>");
                    if name == "header" {
                        bands.insert_str(0, &empty);
                    } else {
                        bands += &empty;
                    }
                }
            }
        }
        layouts += &format!(
            r#"<style:page-layout style:name="Layout{i}"><style:page-layout-properties {page}{extra}>{image}</style:page-layout-properties>{band_styles}</style:page-layout>"#
        );
        masters += &format!(
            r#"<style:master-page style:name="{key}" draw:style-name="Canvas{i}" style:page-layout-name="Layout{i}">{bands}</style:master-page>"#
        );
    }
    (canvases + &layouts, masters, defs)
}

#[test]
fn switches_between_paper_colors() {
    let mut d = Doc::default();
    d.odt_backgrounds = vec![
        Background {
            color: Some(0x123456),
            ..Default::default()
        },
        Background::default(),
    ];
    d.text = "A\nB".into();
    d.paras.push(Para {
        page: true,
        odt_master: Some(1),
        ..Default::default()
    });
    let copy = exchange(&d, "paper-colors");
    assert_eq!(copy.odt_backgrounds, d.odt_backgrounds);
    assert_eq!(copy.paras[1].odt_master, Some(1));
}
