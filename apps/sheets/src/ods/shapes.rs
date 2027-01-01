use super::*;
use crate::records::Block;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Shape {
    pub(crate) cells: Block,
    ellipse: bool,
    offsets: [f64; 4],
    size: [f64; 2],
    fill: Option<u32>,
    stroke: Option<u32>,
    thickness: f64,
    layer: u32,
}
fn color(v: &str) -> Option<u32> {
    let hex = v.strip_prefix('#')?;
    (hex.len() == 6)
        .then(|| u32::from_str_radix(hex, 16).ok())
        .flatten()
}
fn graphic<'a, 'b>(n: Node<'a, 'b>) -> Option<Node<'a, 'b>> {
    n.children().find(|v| v.has_tag_name("graphic-properties"))
}
pub(super) fn defaults(doc: &Document) -> (u32, u32) {
    let g = doc
        .descendants()
        .find(|n| n.has_tag_name("default-style") && attr(*n, "family") == "graphic")
        .and_then(graphic);
    (
        g.and_then(|v| color(attr(v, "fill-color")))
            .unwrap_or(0x729fcf),
        g.and_then(|v| color(attr(v, "stroke-color")))
            .unwrap_or(0x3465a4),
    )
}
impl Shape {
    pub(super) fn read(
        n: Node,
        styles: &HashMap<&str, Node>,
        base: (u32, u32),
        s: u32,
        start: Pos,
        model: &Model,
    ) -> Option<Self> {
        let ellipse = n.has_tag_name("ellipse");
        if !(ellipse || n.has_tag_name("rect")) || !attr(n, "transform").is_empty() {
            return None;
        }
        let (sheet, end) = ranges::model_range(model, s, attr(n, "end-cell-address"))?;
        let (top, left) = start;
        if s != sheet || end.top < top || end.left < left || end.bottom > ROWS || end.right > COLS {
            return None;
        }
        let props = styles.get(attr(n, "style-name")).and_then(|v| graphic(*v));
        let prop = |k| props.map(|v| attr(v, k)).unwrap_or_default();
        let len = |k| {
            let v = attr(n, k);
            if v.is_empty() {
                Some(0.)
            } else {
                layout::offset(v)
            }
        };
        Some(Self {
            cells: Block {
                top,
                left,
                bottom: end.top,
                right: end.left,
            },
            ellipse,
            offsets: [len("x")?, len("y")?, len("end-x")?, len("end-y")?],
            size: [
                layout::points(attr(n, "width"))?,
                layout::points(attr(n, "height"))?,
            ],
            fill: (prop("fill") != "none").then(|| color(prop("fill-color")).unwrap_or(base.0)),
            stroke: (prop("stroke") != "none")
                .then(|| color(prop("stroke-color")).unwrap_or(base.1)),
            thickness: layout::offset(prop("stroke-width")).unwrap_or(0.).max(0.),
            layer: attr(n, "z-index").parse().unwrap_or_default(),
        })
    }
    pub(crate) fn paint(
        &self,
        cr: &gtk::cairo::Context,
        x: f64,
        y: f64,
        end_x: Option<f64>,
        end_y: Option<f64>,
        zoom: f64,
    ) {
        let k = zoom / 0.75;
        let [l, t, r, b] = self.offsets;
        let (x, y) = (x + l * k, y + t * k);
        let w = end_x.map_or(self.size[0] * k, |v| v + r * k - x);
        let h = end_y.map_or(self.size[1] * k, |v| v + b * k - y);
        if w <= 0. || h <= 0. {
            return;
        }
        let rgb = |v: u32| {
            cr.set_source_rgb(
                (v >> 16) as f64 / 255.,
                ((v >> 8) & 255) as f64 / 255.,
                (v & 255) as f64 / 255.,
            )
        };
        cr.new_path();
        if self.ellipse {
            let _ = cr.save();
            cr.translate(x + w / 2., y + h / 2.);
            cr.scale(w / 2., h / 2.);
            cr.arc(0., 0., 1., 0., std::f64::consts::TAU);
            let _ = cr.restore();
        } else {
            cr.rectangle(x, y, w, h)
        }
        if let Some(v) = self.fill {
            rgb(v);
            let _ = cr.fill_preserve();
        }
        if let Some(v) = self.stroke {
            rgb(v);
            cr.set_line_width((self.thickness * k).max(1.));
            let _ = cr.stroke();
        }
        cr.new_path();
    }
}
pub(super) fn write(book: &Book, s: u32, styles: &mut String, frames: &mut BTreeMap<Pos, String>) {
    let Some(settings) = book.settings(s) else {
        return;
    };
    for (i, shape) in settings.odf_shapes.iter().enumerate() {
        let name = format!("Anchor{s}_{i}");
        let tag = if shape.ellipse { "ellipse" } else { "rect" };
        let cell = shape.cells;
        let sheet = &book.get_model().workbook.worksheets[s as usize].name;
        let end = esc(&format!(
            "'{}'.{}",
            sheet.replace('\'', "''"),
            addr(cell.bottom, cell.right)
        ));
        let [x, y, ex, ey] = shape.offsets;
        let [w, h] = shape.size;
        let fill = shape.fill.map_or_else(
            || r#"draw:fill="none""#.into(),
            |v| format!(r##"draw:fill="solid" draw:fill-color="#{v:06x}""##),
        );
        let stroke = shape.stroke.map_or_else(
            || r#"draw:stroke="none""#.into(),
            |v| {
                format!(
                    r##"draw:stroke="solid" svg:stroke-color="#{v:06x}" svg:stroke-width="{}pt""##,
                    shape.thickness
                )
            },
        );
        *styles += &format!(
            r#"<style:style style:name="{name}" style:family="graphic"><style:graphic-properties {fill} {stroke}/></style:style>"#
        );
        *frames.entry((cell.top, cell.left)).or_default() += &format!(
            r#"<draw:{tag} draw:style-name="{name}" draw:z-index="{}" table:end-cell-address="{end}" table:end-x="{ex}pt" table:end-y="{ey}pt" svg:x="{x}pt" svg:y="{y}pt" svg:width="{w}pt" svg:height="{h}pt"><text:p/></draw:{tag}>"#,
            shape.layer
        );
    }
}
#[test]
fn anchors_follow_insertions() {
    let body = r#"<table:table table:name="A"><table:table-row><table:table-cell><draw:ellipse table:end-cell-address="A.C4" table:end-x="0pt" table:end-y="3pt" svg:width="100pt" svg:height="50pt"/></table:table-cell></table:table-row></table:table>"#;
    let bytes = package("spreadsheet", content("spreadsheet", "", body), "", &[]).unwrap();
    let mut b = read(&bytes, &|_| Ok(())).unwrap();
    b.restructure(&area(0, 2, 1, 2, 1), true, true).unwrap();
    b.restructure(&area(0, 1, 1, 1, 1), false, true).unwrap();
    let copy = read(&encode(&b).unwrap(), &|_| Ok(())).unwrap();
    let shape = &copy.settings(0).unwrap().odf_shapes[0];
    assert_eq!(
        shape.cells,
        Block {
            top: 1,
            left: 2,
            bottom: 6,
            right: 4
        }
    );
    assert_eq!(shape.offsets, [0., 0., 0., 3.]);
}
