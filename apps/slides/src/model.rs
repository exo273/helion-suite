use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PolyPath {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curve: Option<kurbo::BezPath>,
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
    pub join: u8,
    pub cap: u8,
    pub dash: [u16; 2],
}
impl PolyPath {
    pub fn valid_curve(path: &kurbo::BezPath) -> bool {
        if !(2..=4096).contains(&path.elements().len())
            || !matches!(path.elements().first(), Some(kurbo::PathEl::MoveTo(_)))
            || !path.is_finite()
        {
            return false;
        }
        let r = path.control_box();
        r.x0 >= -100. && r.y0 >= -100. && r.x1 <= 100. && r.y1 <= 100.
    }
}
pub const THEMES: [(&str, [&str; 4]); 13] = [
    ("Helion", ["#fff9f2", "#292236", "#e44c34", "#f6b452"]),
    ("Atlas", ["#f6f9ff", "#122342", "#2365cd", "#60cbcf"]),
    ("Oliva", ["#f6f4e9", "#17342d", "#237461", "#b3bc6f"]),
    ("Órbita", ["#19172c", "#faf8ff", "#9c89ff", "#fa9bc0"]),
    ("Tinta", ["#ffffff", "#181c23", "#434953", "#9ca6b5"]),
    ("Océano", ["#082737", "#edffff", "#2bc6bb", "#96d6f5"]),
    ("Arcilla", ["#f5e7db", "#432f29", "#a64332", "#d78d5b"]),
    ("Lavanda", ["#faf8ff", "#341c52", "#7852d6", "#e8a4d1"]),
    ("Capital", ["#0D2035","#F4F8FF","#73DFC7","#4387BB"]),
    ("Atelier", ["#FBF1E5","#362221","#AB3928","#E59A56"]),
    ("Pulso", ["#1A1632","#FCF9FF","#C9ABFF","#FF809E"]),
    ("Bosque", ["#EFF5E9","#103B30","#186749","#A8CA70"]),
    ("Cobalto", ["#F2F6FF","#13254B","#1E50CE","#75C8F6"]),
];
pub const LAYOUTS: [&str; 8] = [
    "Portada",
    "Título y contenido",
    "Dos columnas",
    "Comparación",
    "Solo título",
    "En blanco",
    "Cita",
    "Texto e imagen",
];
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Obj {
    pub slot: String,
    pub kind: String,
    pub surface: surface::Finish,
    pub name: String,
    pub hidden: bool,
    pub framed: bool,
    pub crop_origin: [f64; 2],
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub text: String,
    pub runs: Vec<Run>,
    pub paras: Vec<Para>,
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub(crate) odp_fields: std::collections::BTreeMap<usize, crate::office::fields::Field>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_bullet_styles: Option<Box<[Option<BulletStyle>; 9]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_numbers: Option<Box<[Option<OdpNumber>; 9]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_marker_layout: Option<Box<[Option<[f64; 4]>; 9]>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_marker: Option<(Vec<u8>, f64, f64, [bool; 9])>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_bullets: Option<[Option<char>; 9]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_radius: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_embedded: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_preview: Option<crate::office::embedded::Preview>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_insets: Option<[f64; 4]>,
    pub text_vertical: u8,
    #[serde(default)]
    pub odp_frame_align: bool,
    pub odp_shrink: bool,
    pub odp_auto_width: bool,
    pub text_indent_left: f64,
    pub font_independent_spacing: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub paragraph_margins: Vec<[f64; 2]>,
    pub font: String,
    pub size: f64,
    pub ink: String,
    pub fill: String,
    pub border: String,
    pub gradient: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outline: Option<PolyPath>,
    pub stroke: f64,
    pub angle: f64,
    pub opacity: f64,
    pub spacing: f64,
    pub gap: f64,
    pub columns: usize,
    pub list: usize,
    pub align: usize,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub script: i32,
    pub fit: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub odp_dash: Option<crate::office::dash::Dash>,
    pub dashed: bool,
    pub shadow: bool,
    pub locked: bool,
    pub group: usize,
    #[serde(default)]
    pub odp_stretch: bool,
    pub crop: f64,
    pub oval: bool,
    pub data: Arc<String>,
    pub effect: usize,
    pub effects: Vec<animation::Effect>,
    pub order: usize,
    pub trigger: usize,
    pub connector: Option<(usize, usize)>,
    pub sheet: sheet::Style,
    pub autoplay: bool,
    pub embedded: bool,
    #[serde(skip)]
    pub payload: Arc<Vec<u8>>,
    pub cells: Vec<(usize, usize, usize, String)>,
}
impl Default for Obj {
    fn default() -> Self {
        Self {
            slot: String::new(),
            kind: "text".into(),
            surface: Default::default(),
            name: String::new(),
            hidden: false,
            framed: false,
            crop_origin: [0.5; 2],
            x: 100.,
            y: 100.,
            w: 380.,
            h: 90.,
            text: String::new(),
            runs: vec![],
            paras: vec![],
            odp_fields: Default::default(),
            odp_bullet_styles: None,
            odp_numbers: None,
            odp_marker_layout: None,
            odp_marker: None,
            odp_bullets: None,
            odp_radius: None,
            odp_embedded: None,
            odp_preview: None,
            text_insets: None,
            text_vertical: 0,
            odp_frame_align: false,
            odp_shrink: false,
            odp_auto_width: false,
            text_indent_left: 0.,
            font_independent_spacing: false,
            paragraph_margins: vec![],
            font: String::new(),
            size: 32.,
            ink: "ink".into(),
            fill: String::new(),
            gradient: String::new(),
            border: String::new(),
            outline: None,
            stroke: 2.,
            angle: 0.,
            opacity: 1.,
            spacing: 1.,
            gap: 0.,
            columns: 1,
            list: 0,
            align: 0,
            bold: false,
            italic: false,
            underline: false,
            strike: false,
            script: 0,
            fit: true,
            odp_dash: None,
            dashed: false,
            shadow: false,
            locked: false,
            group: 0,
            odp_stretch: false,
            crop: 1.,
            oval: false,
            data: Arc::default(),
            effect: 0,
            effects: vec![],
            order: 1,
            trigger: 0,
            connector: None,
            sheet: Default::default(),
            autoplay: false,
            embedded: false,
            payload: Default::default(),
            cells: vec![],
        }
    }
}
impl Obj {
    pub fn new(kind: &str, x: f64, y: f64, w: f64, h: f64) -> Self {
        Self {
            kind: kind.into(),
            x,
            y,
            w,
            h,
            ..Default::default()
        }
    }
    pub fn text(s: &str, x: f64, y: f64, w: f64, h: f64, size: f64, bold: bool) -> Self {
        Self {
            text: s.into(),
            size,
            bold,
            ..Self::new("text", x, y, w, h)
        }
    }
    pub fn center(&self) -> (f64, f64) {
        (self.x + self.w / 2., self.y + self.h / 2.)
    }
    pub fn hit(&self, x: f64, y: f64) -> bool {
        if self.hidden || self.connector.is_some() {
            return false;
        }
        let (cx, cy) = self.center();
        let (s, c) = self.angle.to_radians().sin_cos();
        ((x - cx) * c + (y - cy) * s).abs() <= self.w / 2.
            && ((y - cy) * c - (x - cx) * s).abs() <= self.h / 2.
    }
    pub fn rows(&self) -> Vec<Vec<String>> {
        self.text
            .split('\n')
            .map(|l| l.split('\t').map(str::to_owned).collect())
            .collect()
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
#[serde(default)]
pub struct Slide {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub page_name: String,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub odp_paper: Option<[f64;2]>,
    pub layout_id: Option<usize>,
    pub local: Option<design::Brand>,
    pub objects: Vec<Obj>,
    pub notes: String,
    pub comment: String,
    pub section: String,
    pub hidden: bool,
    pub bg: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg_opacity: Option<u8>,
    pub transition: usize,
    pub duration: f64,
    pub note_style: usize,
    pub rehearsal: Option<f64>,
}
impl Slide {
    pub fn layout(layout: usize) -> Self {
        let mut objects = vec![];
        let mut t = |s: &str, x, y, w, h, size, bold| {
            objects.push(Obj::text(tr(s), x, y, w, h, size, bold))
        };
        match layout {
            0 => {
                t(
                    "Título de la presentación",
                    76.,
                    234.,
                    730.,
                    198.,
                    80.,
                    true,
                );
                t("Nombre · Fecha", 80., 467., 666., 76., 29., false);
                let mut tag = Obj::text("HELION    /    01", 80., 90., 430., 60., 20., true);
                tag.ink = "accent".into();
                objects.push(tag);
                for (x, y, d, color) in [
                    (837., 102., 357., "accent"),
                    (918., 339., 277., "gold"),
                    (810., 404., 138., "ink"),
                ] {
                    objects.push(Obj {
                        fill: color.into(),
                        ..Obj::new("ellipse", x, y, d, d)
                    })
                }
            }
            5 => {}
            6 => {
                t(
                    "«Una idea para recordar»",
                    120.,
                    190.,
                    1040.,
                    290.,
                    68.,
                    true,
                );
                t("Autor", 124., 505., 940., 70., 28., false)
            }
            _ => {
                t("Título de la diapositiva", 74., 59., 1132., 112., 55., true);
                if layout == 1 {
                    t("Escribe aquí", 77., 208., 1120., 410., 34., false)
                }
                if layout == 2 || layout == 3 {
                    for x in [78., 665.] {
                        if layout == 3 {
                            t("Subtítulo", x, 190., 515., 68., 36., true)
                        }
                        t(
                            "Escribe aquí",
                            x,
                            if layout == 2 { 200. } else { 282. },
                            515.,
                            330.,
                            30.,
                            false,
                        )
                    }
                }
            }
        }
        if layout == 7 {
            objects.push(Obj::text(
                tr("Escribe aquí"),
                78.,
                200.,
                495.,
                400.,
                32.,
                false,
            ));
            objects.push(Obj {
                fill: "gold".into(),
                text: tr("Imagen").into(),
                ..Obj::new("placeholder", 610., 196., 590., 416.)
            });
        }
        let roles: &[&str] = match layout {
            3 => &["title", "head", "body", "head2", "body2"],
            2 => &["title", "body", "body2"],
            7 => &["title", "body", "image"],
            _ => &["title", "body"],
        };
        for (o, k) in objects.iter_mut().zip(roles) {
            o.slot = k.to_string()
        }
        Self {
            layout_id: Some(layout),
            objects,
            duration: 0.45,
            ..Default::default()
        }
    }
    pub fn remap(&mut self, indices: &[usize]) {
        let old = std::mem::take(&mut self.objects);
        let map = |id| indices.iter().position(|&n| n == id);
        self.objects = indices
            .iter()
            .map(|&i| {
                let mut o = old[i].clone();
                o.connector = o.connector.and_then(|(a, b)| Some((map(a)?, map(b)?)));
                o
            })
            .collect();
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct Deck {
    #[serde(skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub table_styles: table_style::Library,
    pub frames: design::Frames,
    pub slides: Vec<Slide>,
    pub odp_margins: [f64; 4],
    pub w: f64,
    pub h: f64,
    pub palette: [String; 4],
    pub font: String,
    pub footer: String,
    #[serde(default,deserialize_with="crate::office::master_svg::deserialize")]
    pub master_svg: Arc<String>,
    pub logo: Arc<String>,
    pub numbers: bool,
}
impl Default for Deck {
    fn default() -> Self {
        Self {
            table_styles: Default::default(),
            frames: Default::default(),
            slides: vec![Slide::layout(0)],
            odp_margins: [0.; 4],
            w: 1280.,
            h: 720.,
            palette: THEMES[0].1.map(String::from),
            font: "Sans".into(),
            footer: String::new(),
            master_svg: Arc::default(),
            logo: Arc::default(),
            numbers: false,
        }
    }
}
impl Deck {
    pub fn color<'a>(&'a self, c: &'a str) -> &'a str {
        match c {
            "paper" => &self.palette[0],
            "ink" => &self.palette[1],
            "accent" => &self.palette[2],
            "gold" => &self.palette[3],
            _ => c,
        }
    }
    pub fn size(&mut self, w: f64, h: f64) {
        for o in self.slides.iter_mut().flat_map(|s| &mut s.objects) {
            o.x *= w / self.w;
            o.w *= w / self.w;
            o.y *= h / self.h;
            o.h *= h / self.h;
            for r in &mut o.runs {
                if let Some(size) = &mut r.style.size {
                    *size *= (w / self.w).min(h / self.h)
                }
            }
            o.size *= (w / self.w).min(h / self.h)
        }
        self.w = w;
        self.h = h
    }
    pub fn layout(&self, n: usize) -> Slide {
        let mut tmp = Deck {
            slides: vec![Slide::layout(n)],
            ..Deck::default()
        };
        tmp.size(self.w, self.h);
        let mut s = tmp.slides.remove(0);
        for o in &mut s.objects {
            self.place(&format!("{n}:{}", o.slot), o)
        }
        s
    }
    pub fn validate(self) -> Result<Self, String> {
        for o in self.slides.iter().flat_map(|s| &s.objects) {
            if sheet::supported(o) {
                sheet::check(&o.text)?;
            }
            if !o.sheet.valid() {
                return Err(tr("Datos no válidos").into());
            }
        }
        if !design::valid(&self.frames)
            || self.slides.is_empty()
            || self.slides.len() > 3000
            || ![self.w, self.h].iter().all(|v| (10.0..=8192.).contains(v))
            || self.slides.iter().any(|s| {
                s.local.as_ref().is_some_and(|b| !design::valid(&b.frames))
                    || s.layout_id.is_some_and(|n| n >= LAYOUTS.len())
                    || !(0.0..=60.).contains(&s.duration)
                    || s.transition > 3
                    || s.note_style > 3
                    || s.objects.iter().any(|o| {
                        ![
                            o.x, o.y, o.w, o.h, o.angle, o.spacing, o.gap, o.stroke, o.crop, o.size,
                        ]
                        .iter()
                        .all(|v| v.abs() <= 1e7)
                            || o.w <= 0.
                            || o.h <= 0.
                            || !(0.0..=1.).contains(&o.opacity)
                            || o.crop <= 0.
                            || !(0.0..=10000.).contains(&o.text_indent_left)
                            || o.text_vertical > 2
                            || o.text_insets
                                .iter()
                                .flatten()
                                .chain(o.paragraph_margins.iter().flatten())
                                .any(|v| !(0.0..=10000.).contains(v))
                            || o.spacing <= 0.
                            || o.gap < 0.
                            || o.outline.as_ref().is_some_and(|p| {
                                p.curve.as_ref().map_or_else(
                                    || !(2..=4096).contains(&p.points.len()),
                                    |c| !p.points.is_empty() || !PolyPath::valid_curve(c),
                                ) || !p.points.iter().flatten().all(|n| n.abs() <= 100.)
                                    || p.dash.contains(&0)
                            })
                            || o.stroke < 0.
                            || o.list > 2
                            || o.align > 2
                            || o.columns > 10
                            || o.columns == 0
                            || o.size <= 0.
                            || o.size > 4096.
                            || o.order > 10000
                            || o.effects.iter().any(|e| !e.valid())
                            || o.trigger > 2
                            || o.effect > 5
                            || o.runs.iter().any(|r| {
                                r.start >= r.end
                                    || r.style.size.is_some_and(|v| !(0.1..=4096.).contains(&v))
                            })
                            || o.runs.windows(2).any(|p| p[0].end > p[1].start)
                            || o.runs
                                .last()
                                .is_some_and(|r| r.end > o.text.chars().count())
                            || o.paras.iter().any(|p| p.level > 8 || p.list > 2)
                            || o.cells
                                .iter()
                                .any(|&(r, c, n, _)| r > 80 || c > 32 || n > 32)
                    })
            })
        {
            return Err(tr("Archivo no válido").into());
        }
        Ok(self)
    }
}
pub fn atomic(path: &Path, b: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let parent = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(parent)?;
    let tmp = path.with_extension(format!("{}.tmp", glib::uuid_string_random()));
    let mut f = std::fs::OpenOptions::new()
        .create_new(true)
        .mode(0o600)
        .write(true)
        .open(&tmp)?;
    let result = (|| {
        f.write_all(b)?;
        f.sync_all()?;
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(tmp);
    }
    result
}

#[test]
fn layer_changes_preserve_connections() {
    let mut s = Slide::default();
    s.objects = vec![
        Obj::default(),
        Obj::default(),
        Obj {
            connector: Some((0, 1)),
            ..Default::default()
        },
    ];
    s.remap(&[2, 1, 0]);
    assert_eq!(s.objects[0].connector, Some((2, 1)));
    s.remap(&[0, 1]);
    assert_eq!(s.objects[0].connector, None);
}

#[test]
fn reject_invalid_render_parameters() {
    let mut d = Deck::default();
    assert!(d.clone().validate().is_ok());
    d.slides[0].objects[0].x = f64::NAN;
    assert!(d.validate().is_err());
    let mut d = Deck::default();
    d.slides[0].objects[0].opacity = 1.5;
    assert!(d.validate().is_err());
    let mut d = Deck::default();
    d.slides[0].duration = -1.;
    assert!(d.validate().is_err());
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct OdpNumber {
    pub kind: char,
    pub prefix: String,
    pub suffix: String,
    pub left: f64,
    pub width: f64,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct BulletStyle {
    pub font: String,
    pub percent: u16,
    pub left: f64,
    pub width: f64,
}
