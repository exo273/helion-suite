use super::*;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Tile {
    bytes: Arc<[u8]>,
    png: Arc<[u8]>,
    origin: String,
    size: [String; 2],
}
impl Tile {
    pub(super) fn read(
        prop: Node,
        defs: &HashMap<(&str, &str), Node>,
        zip: &mut Archive,
        budget: &mut usize,
    ) -> Result<Option<Self>> {
        if attr(prop, "fill") != "bitmap" || !matches!(attr(prop, "repeat"), "" | "repeat") {
            return Ok(None);
        }
        let Some(node) = defs.get(&("fill-image", attr(prop, "fill-image-name"))) else {
            return Ok(None);
        };
        let path = attr(*node, "href").trim_start_matches("./");
        if !path.starts_with("Pictures/")
            || path.contains("..")
            || zip.index_for_name(path).is_none()
        {
            return Ok(None);
        }
        let size = zip.by_name(path).map_err(err)?.size() as usize;
        *budget = budget.checked_sub(size).ok_or("ODT · shape tile budget")?;
        let data = part(zip, path)?;
        if !data.starts_with(b"\x89PNG\r\n\x1a\n") && !data.starts_with(&[255, 216, 255]) {
            return Ok(None);
        }
        let Ok(im) = word::image(&data, 2048.) else {
            return Ok(None);
        };
        *budget = budget
            .checked_sub(im.png.len())
            .ok_or("ODT · decoded tile budget")?;
        let origin = match attr(prop, "fill-image-ref-point") {
            v @ ("top-left" | "top" | "top-right" | "left" | "center" | "right" | "bottom-left"
            | "bottom" | "bottom-right") => v,
            _ => "center",
        };
        Ok(Some(Self {
            bytes: data.into(),
            png: im.png.as_slice().into(),
            origin: origin.into(),
            size: ["fill-image-width", "fill-image-height"].map(|k| {
                let v = attr(prop, k);
                if length(v).is_some_and(|n| n > 0.) {
                    v.into()
                } else {
                    String::new()
                }
            }),
        }))
    }
    pub(super) fn define<'a>(
        &'a self,
        key: &str,
        defs: &mut String,
        pics: &mut Vec<(String, &'a [u8])>,
    ) {
        let ext = if self.bytes.starts_with(&[255, 216]) {
            "jpg"
        } else {
            "png"
        };
        let file = format!("Pictures/{key}.{ext}");
        *defs += &format!(
            r#"<draw:fill-image draw:name="Tile{key}" xlink:href="{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
        );
        pics.push((file, &self.bytes));
    }
    pub(super) fn properties(&self, key: &str) -> String {
        let mut s = format!(
            r#"draw:fill="bitmap" draw:fill-image-name="Tile{key}" style:repeat="repeat" draw:fill-image-ref-point="{}""#,
            self.origin
        );
        for (k, v) in ["width", "height"].into_iter().zip(&self.size) {
            if !v.is_empty() {
                s += &format!(r#" draw:fill-image-{k}="{}""#, esc(v));
            }
        }
        s
    }
    pub(super) fn source(&self, c: &gtk::cairo::Context, w: f64, h: f64) {
        use gtk::cairo::{Extend, ImageSurface, Matrix, SurfacePattern};
        let Ok(img) = ImageSurface::create_from_png(&mut &self.png[..]) else {
            return;
        };
        let pat = SurfacePattern::create(&img);
        pat.set_extend(Extend::Repeat);
        let dim = |n: i32, dim: &str, span: f64, start: &str, end: &str| {
            let size = length(dim).unwrap_or(n as f64 * 0.75).max(0.01);
            let offset = if self.origin.contains(start) {
                0.
            } else if self.origin.contains(end) {
                span - size
            } else {
                (span - size) / 2.
            };
            let scale = n as f64 / size;
            (scale, -offset * scale)
        };
        let (sx, x) = dim(img.width(), &self.size[0], w, "left", "right");
        let (sy, y) = dim(img.height(), &self.size[1], h, "top", "bottom");
        pat.set_matrix(Matrix::new(sx, 0., 0., sy, x, y));
        let _ = c.set_source(&pat);
    }
}

#[test]
fn tiled_rectangle_keeps_pattern() {
    let bytes:Arc<[u8]>=glib::base64_decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=").into();
    let tile = Tile {
        png: bytes.clone(),
        bytes,
        origin: "bottom-left".into(),
        size: ["8pt".into(), "10pt".into()],
    };
    let mut d = Doc::default();
    let xml=Document::parse(r#"<r><style name="S"><graphic-properties fill="bitmap"/></style><rect style-name="S" anchor-type="paragraph" width="50pt" height="40pt"/></r>"#).unwrap();
    let styles = Styles {
        named: HashMap::from([("S", xml.root_element().first_element_child().unwrap())]),
        faces: HashMap::new(),
    };
    let mut s = geometry::read(
        xml.root_element().last_element_child().unwrap(),
        &styles,
        &d.initial.paper,
        "",
    )
    .unwrap();
    s.tile = Some(tile.clone());
    d.paras[0].odt_shapes.push(s);
    let copy = exchange(&exchange(&d, "tile"), "tile-again");
    let t = copy.paras[0].odt_shapes[0].tile.as_ref().unwrap();
    assert_eq!(t.origin, tile.origin);
    assert_eq!(t.size, tile.size);
    assert_eq!(t.bytes, tile.bytes);
}

#[cfg(test)]
pub(super) fn centered_sample() -> Tile {
    let bytes:Arc<[u8]>=glib::base64_decode("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=").into();
    Tile {
        png: bytes.clone(),
        bytes,
        origin: "center".into(),
        size: Default::default(),
    }
}
