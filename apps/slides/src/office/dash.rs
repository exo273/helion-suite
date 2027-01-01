use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dash {
    round: bool,
    counts: [u8; 2],
    lengths: [Measure; 2],
    gap: Measure,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
enum Measure {
    Percent(f64),
    Pixels(f64),
}
impl Measure {
    fn read(value: &str) -> Self {
        if let Some(n) = value.strip_suffix('%') {
            Self::Percent(n.parse().unwrap_or_default())
        } else {
            Self::Pixels(unit(value))
        }
    }
    fn xml(self) -> String {
        match self {
            Self::Percent(n) => format!("{n}%"),
            Self::Pixels(n) => format!("{}pt", n * 0.75),
        }
    }
    fn size(self, width: f64) -> f64 {
        let n = match self {
            Self::Percent(n) => width * n / 100.,
            Self::Pixels(n) => n,
        };
        if n.is_finite() && n > 0. { n } else { width }
    }
}
impl Dash {
    pub(super) fn read(n: N) -> Self {
        Self {
            round: attr(n, "style") == "round",
            counts: [
                attr(n, "dots1").parse().unwrap_or(1),
                attr(n, "dots2").parse().unwrap_or(0),
            ],
            lengths: ["dots1-length", "dots2-length"].map(|key| Measure::read(attr(n, key))),
            gap: Measure::read(attr(n, "distance")),
        }
    }
    pub(super) fn definition(&self, id: &str) -> String {
        let style = if self.round { "round" } else { "rect" };
        let mut xml = format!(
            r#"<draw:stroke-dash draw:name="Dash{id}" draw:style="{style}" draw:distance="{}""#,
            self.gap.xml()
        );
        for (i, &count) in self.counts.iter().enumerate() {
            if count == 0 {
                continue;
            }
            let k = i + 1;
            xml += &format!(r#" draw:dots{k}="{count}""#);
            if !matches!(self.lengths[i], Measure::Pixels(0.)) {
                xml += &format!(r#" draw:dots{k}-length="{}""#, self.lengths[i].xml());
            }
        }
        xml + "/>"
    }
    pub(crate) fn apply(&self, c: &gtk::cairo::Context, width: f64) {
        let width = width.max(0.1);
        let mut pattern = Vec::new();
        for (length, count) in self.lengths.iter().zip(self.counts) {
            for _ in 0..count {
                pattern.extend([length.size(width), self.gap.size(width)]);
            }
        }
        if self.round {
            c.set_line_cap(gtk::cairo::LineCap::Round);
        }
        c.set_dash(&pattern, 0.);
    }
}
#[test]
fn alternating_line() {
    let xml = parse(
        r#"<stroke-dash style="round" dots1="2" dots2="1" dots2-length="150%" distance="3pt"/>"#,
    )
    .unwrap();
    let dash = Dash::read(xml.root_element());
    let mut d = Deck::default();
    let mut line = Obj::new("line", 20., 30., 140., 1.);
    line.dashed = true;
    line.border = "#0000ff".into();
    line.odp_dash = Some(dash.clone());
    d.slides[0].objects = vec![line];
    let file = super::exchange::dir().join("Dash.odp");
    super::write(&d, &file, true).unwrap();
    let copy = super::read(&file).unwrap();
    assert_eq!(copy.slides[0].objects[0].odp_dash.as_ref(), Some(&dash));
}
