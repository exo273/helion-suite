use super::*;
use std::sync::Arc;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Band {
    metrics: Vec<(&'static str, String)>,
    color: Option<u32>,
    centered: Option<tile::Tile>,
    image: Option<Arc<[u8]>>,
    repeat: String,
    shapes: Vec<geometry::Shape>,
}

pub(super) fn read(
    shared: &Document,
    layout: Node,
    master: Node,
    styles: &Styles,
    paints: &HashMap<(&str, &str), Node>,
    name: &str,
    z: &mut Archive,
    budget: &mut usize,
) -> Result<Option<Band>> {
    let Some(content) = master.children().find(|v| v.has_tag_name(name)) else {
        return Ok(None);
    };
    let tag = format!("{name}-style");
    let Some(p) = layout
        .children()
        .find(|v| v.has_tag_name(tag.as_str()))
        .and_then(|v| {
            v.children()
                .find(|x| x.has_tag_name("header-footer-properties"))
        })
    else {
        return Ok(None);
    };
    let mut band = Band::default();
    for key in [
        "min-height",
        "height",
        "margin-left",
        "margin-right",
        "margin-top",
        "margin-bottom",
        "padding",
        "padding-left",
        "padding-right",
        "padding-top",
        "padding-bottom",
    ] {
        if length(attr(p, key)).is_some() {
            band.metrics.push((key, attr(p, key).into()));
        }
    }
    let color = attr(p, "background-color")
        .strip_prefix('#')
        .or_else(|| attr(p, "fill-color").strip_prefix('#'));
    band.color = color
        .filter(|s| s.len() == 6)
        .and_then(|s| u32::from_str_radix(s, 16).ok());
    // style:background-image always starts at top left in Writer. Only
    // convert centered repeating patterns with a known printable area.
    if attr(p, "fill-image-ref-point") == "center" && band.tile_area(name).is_some() {
        band.centered = tile::Tile::read(p, paints, z, budget)?;
    }
    let image = p
        .children()
        .find(|v| v.has_tag_name("background-image") && !attr(*v, "href").is_empty())
        .or_else(|| {
            let id = attr(p, "fill-image-name");
            if attr(p, "fill") != "bitmap" || id.is_empty() {
                return None;
            }
            shared
                .descendants()
                .find(|v| v.has_tag_name("fill-image") && attr(*v, "name") == id)
        });
    if band.centered.is_none()
        && let Some(img) = image
    {
        let path = attr(img, "href").trim_start_matches("./");
        if path.starts_with("Pictures/") && !path.contains("..") && z.index_for_name(path).is_some()
        {
            let size = z.by_name(path).map_err(err)?.size() as usize;
            *budget = budget
                .checked_sub(size)
                .ok_or("ODT · header/footer image")?;
            let data = part(z, path)?;
            if data.starts_with(b"\x89PNG\r\n\x1a\n") || data.starts_with(&[255, 216, 255]) {
                band.image = Some(data.into());
                band.repeat = match [attr(img, "repeat"), attr(p, "repeat")]
                    .into_iter()
                    .find(|s| !s.is_empty())
                {
                    Some("stretch") => "stretch",
                    Some("no-repeat") => "no-repeat",
                    _ => "repeat",
                }
                .into();
            }
        }
    }
    for shape in content
        .descendants()
        .filter(|x| matches!(x.tag_name().name(), "custom-shape" | "rect" | "ellipse"))
    {
        if let Some(mut item) = geometry::read(shape, styles, &Paper::default(), "") {
            if let Some(prop) = styles.get(attr(shape, "style-name")).and_then(|node| {
                node.children()
                    .find(|v| v.has_tag_name("graphic-properties"))
            }) {
                item.tile = tile::Tile::read(prop, paints, z, budget)?;
                if attr(shape, "style-name").starts_with("HelionTileBand")
                    && item.tile.is_some()
                    && band.tile_area(name).is_some()
                {
                    band.centered = item.tile;
                    continue;
                }
            }
            band.shapes.push(item);
        }
    }
    Ok((band.centered.is_some()
        || band.color.is_some()
        || band.image.is_some()
        || !band.shapes.is_empty())
    .then_some(band))
}
impl Band {
    fn tile_area(&self, name: &str) -> Option<(f64, f64)> {
        let metric = |key: &str| {
            self.metrics
                .iter()
                .find(|(k, _)| *k == key)
                .and_then(|(_, v)| length(v))
        };
        let h = metric("height").or_else(|| metric("min-height"))?
            - metric(if name == "header" {
                "margin-bottom"
            } else {
                "margin-top"
            })
            .unwrap_or_default();
        let margins =
            metric("margin-left").unwrap_or_default() + metric("margin-right").unwrap_or_default();
        (h > 0.).then_some((margins, h))
    }
    pub(super) fn write<'a>(
        &'a self,
        id: usize,
        name: &str,
        paper: &Paper,
        styles: &mut String,
        defs: &mut String,
        pics: &mut Vec<(String, &'a [u8])>,
    ) -> (String, String) {
        let mut props = String::new();
        for (key, value) in &self.metrics {
            let prefix = if *key == "height" { "svg" } else { "fo" };
            props += &format!(r#" {prefix}:{key}="{}""#, esc(value));
        }
        if let Some(rgb) = self.color {
            props += &format!(r##" fo:background-color="#{rgb:06x}""##);
        }
        let mut image = String::new();
        if let Some(data) = &self.image {
            let ext = if data.starts_with(&[255, 216]) {
                "jpg"
            } else {
                "png"
            };
            let file = format!("Pictures/{name}{id}.{ext}");
            image = format!(
                r#"<style:background-image xlink:href="{file}" xlink:type="simple" xlink:actuate="onLoad" style:repeat="{}"/>"#,
                self.repeat
            );
            pics.push((file, data));
        }
        let mut body = String::new();
        if let Some(tile) = &self.centered
            && let Some((margins, h)) = self.tile_area(name)
        {
            let w = (paper.w - paper.margins[0] - paper.margins[2] - margins).max(1.);
            let key = format!("HelionTileBand{name}{id}");
            tile.define(&key, defs, pics);
            geometry::write(
                &geometry::Shape::background(w, h, tile.clone()),
                paper,
                &key,
                &mut body,
                styles,
            );
        }
        for (j, shape) in self.shapes.iter().enumerate() {
            if let Some(t) = &shape.tile {
                t.define(&format!("Band{name}{id}_{j}"), defs, pics);
            }
        }
        let mut shapes = self.shapes.clone();
        geometry::Shape::separate(&mut shapes, paper);
        for (j, s) in shapes.iter().enumerate() {
            geometry::write(s, paper, &format!("Band{name}{id}_{j}"), &mut body, styles);
        }
        (
            format!(
                r#"<style:{name}-style><style:header-footer-properties{props}>{image}</style:header-footer-properties></style:{name}-style>"#
            ),
            body,
        )
    }
}

#[test]
fn distinct_band_paints_survive_two_saves() {
    let mut d = Doc::default();
    let mut bg = masters::Background::default();
    bg.bands = [
        Some(Band {
            color: Some(0x104387),
            metrics: vec![("margin-bottom", "0.5cm".into())],
            ..Default::default()
        }),
        Some(Band {
            repeat: "stretch".into(),
            image: Some(Arc::from(&b"\x89PNG\r\n\x1a\n"[..])),
            ..Default::default()
        }),
    ];
    d.odt_backgrounds = vec![bg];
    let copy = exchange(&exchange(&d, "band-paints"), "band-paints-again");
    assert_eq!(copy.odt_backgrounds, d.odt_backgrounds);
}

#[test]
fn centered_header_and_footer_are_not_duplicated() {
    let mut d = Doc::default();
    let mut bg = masters::Background::default();
    bg.bands = ["margin-bottom", "margin-top"].map(|side| {
        Some(Band {
            centered: Some(tile::centered_sample()),
            metrics: vec![("min-height", "30pt".into()), (side, "12pt".into())],
            ..Default::default()
        })
    });
    d.odt_backgrounds = vec![bg];
    let copy = exchange(&exchange(&d, "centered.odt"), "centered-again.odt");
    for (name, b) in ["header", "footer"]
        .into_iter()
        .zip(&copy.odt_backgrounds[0].bands)
    {
        let b = b.as_ref().unwrap();
        assert!(b.centered.is_some() && b.shapes.is_empty());
        assert_eq!(b.tile_area(name), Some((0., 18.)));
    }
}
