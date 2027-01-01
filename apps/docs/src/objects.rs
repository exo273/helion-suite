use super::*;
use gtk::cairo::{self, Context};
use std::f64::consts::TAU;
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Flow {
    #[default]
    Inline,
    Left,
    Right,
    Block,
}
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Source {
    pub kind: String,
    pub text: String,
    pub color: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<usize>,
    #[serde(default)]
    pub projection: volume::Projection,
}
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub at: usize,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Frame {
    pub fn drag_scale(self, corner: usize, dx: f64, dy: f64) -> f64 {
        let x = if corner % 2 == 0 { -dx } else { dx };
        let y = if corner < 2 { -dy } else { dy };
        (1. + (x * self.w + y * self.h) / (self.w * self.w + self.h * self.h).max(0.01)).max(0.05)
    }

    pub fn corners(self) -> [(f64, f64); 4] {
        [
            (self.x, self.y),
            (self.x + self.w, self.y),
            (self.x, self.y + self.h),
            (self.x + self.w, self.y + self.h),
        ]
    }
}
impl Doc {
    pub fn object_flow(&self, at: usize) -> Flow {
        let mode = self.images[&at].flow;
        if mode == Flow::Inline
            || self.paras[self.index(at)].table.is_some()
            || self
                .images
                .range(self.paragraph(at).start..at)
                .any(|(_, v)| v.flow != Flow::Inline)
        {
            Flow::Inline
        } else {
            mode
        }
    }
}
impl Image {
    pub fn fit(&self, width: f64, height: f64, flow: Flow) -> (f64, f64) {
        let available = if matches!(flow, Flow::Left | Flow::Right) {
            width * 0.62
        } else {
            width
        };
        let k = (available.max(1.) / self.w)
            .min(height.max(1.) / self.h)
            .min(1.);
        (self.w * k, self.h * k)
    }
    pub fn resize(&mut self, w: f64) {
        let ratio = self.h / self.w;
        self.w = w.clamp(1., (4000. / ratio).clamp(1., 4000.));
        self.h = self.w * ratio;
    }
}
const CHARTS: [(&str, &str); 5] = [
    ("bars", "Columnas"),
    ("horizontalBars", "Barras"),
    ("lineChart", "Líneas"),
    ("pie", "Circular"),
    ("ring", "Anillo"),
];
fn rgb(n: u32) -> (f64, f64, f64) {
    let f = |i: u32| ((n >> i) & 255) as f64 / 255.;
    (f(16), f(8), f(0))
}
fn color(c: &Context, n: u32) {
    let (r, g, b) = rgb(n);
    c.set_source_rgb(r, g, b)
}
impl Source {
    pub fn sample(kind: &str) -> Self {
        let text = if kind == "text" {
            "Escribe aquí"
        } else if shapes::lookup(kind).is_some() {
            ""
        } else {
            "24 48 36 72"
        };
        Self {
            kind: kind.into(),
            text: text.into(),
            color: 0x3269cc,
            material: None,
            projection: Default::default(),
        }
    }
    fn ratio(&self) -> f64 {
        match self.kind.as_str() {
            "text" => 2.6,
            "ring" | "pie" => 1.,
            "bars" | "horizontalBars" | "lineChart" => 1.7,
            k => shapes::ratio(k),
        }
    }
    fn draw(&self, c: &Context, w: f64, h: f64) -> Result<()> {
        let kind = self.kind.as_str();
        color(c, self.color);
        if shapes::lookup(kind).is_some() {
            shapes::path(c, kind, w, h);
            if kind == "line" {
                c.set_line_width(h * 0.25);
                let _ = c.stroke();
            } else {
                let _ = c.fill();
            }
        } else if kind == "text" {
            c.set_source_rgba(0.97, 0.98, 1., 1.);
            c.rectangle(0., 0., w, h);
            let _ = c.fill();
            color(c, self.color);
            c.rectangle(0., 0., w * 0.022, h);
            let _ = c.fill();
            let l = pangocairo::functions::create_layout(c);
            l.set_text(&self.text);
            l.set_width((w * 0.86 * 1024.) as i32);
            l.set_wrap(gtk::pango::WrapMode::WordChar);
            let mut font = gtk::pango::FontDescription::from_string("Sans");
            for size in (8..=16).rev() {
                font.set_absolute_size(w / 240. * size as f64 * 1024.);
                l.set_font_description(Some(&font));
                if l.pixel_size().1 as f64 <= h * 0.88 {
                    break;
                }
            }
            let th = l.pixel_size().1 as f64;
            if th > h * 0.92 {
                return Err("El texto es demasiado largo para este cuadro.".into());
            }
            c.move_to(w * 0.07, (h - th) / 2.);
            pangocairo::functions::show_layout(c, &l);
        } else {
            let values: Vec<f64> = self
                .text
                .split(|ch: char| ch.is_whitespace() || ch == ';')
                .filter(|t| !t.is_empty())
                .map(|t| t.replace(',', ".").parse().unwrap_or(-1.))
                .collect();
            let total = values.iter().sum::<f64>();
            if !(2..=30).contains(&values.len())
                || !total.is_finite()
                || total <= 0.
                || values.iter().any(|v| *v < 0.)
            {
                return Err("Usa de 2 a 30 valores positivos separados por espacios.".into());
            }
            let max = values.iter().copied().fold(0., f64::max);
            let step = w / values.len() as f64;
            let volume = self
                .material
                .map(|index| volume::Finish::preset(index, kind == "ring", self.projection));
            let tone = |i: usize| [self.color, 0x42b5a4, 0xf7b354, 0xdd6c65, 0x8e74c5][i % 5];
            if let Some(finish) = volume
                && matches!(kind, "pie" | "ring")
            {
                finish.pie(
                    c,
                    w / 2.,
                    h / 2.,
                    h * 0.445,
                    values
                        .iter()
                        .enumerate()
                        .map(|(i, v)| (format!("#{:06x}", tone(i)), v / total)),
                );
                return Ok(());
            }
            if kind == "horizontalBars" {
                let slot = h / values.len() as f64;
                c.set_font_size((slot * 0.5).min(h * 0.08));
                for (i, v) in values.iter().enumerate() {
                    let y = slot * (i as f64 + 0.16);
                    let length = w * 0.76 * (v / max);
                    let x = w * 0.05;
                    if let Some(finish) = volume {
                        finish.column(
                            c,
                            &format!("#{:06x}", tone(i)),
                            x,
                            y,
                            length,
                            slot * 0.68,
                            true,
                        );
                    } else {
                        c.rectangle(x, y, length, slot * 0.68);
                        let _ = c.fill();
                    }
                    let label = v.to_string();
                    if c.text_extents(&label).is_ok_and(|e| e.width() < w * 0.15) {
                        c.move_to(x + length + w * 0.025, y + slot * 0.46);
                        let _ = c.show_text(&label);
                    }
                }
                return Ok(());
            }
            let mut angle = -TAU / 4.;
            for (i, v) in values.iter().enumerate() {
                let x = step * (i as f64 + 0.5);
                let y = h * (0.92 - 0.8 * v / max);
                match kind {
                    "bars" => {
                        if let Some(finish) = volume {
                            finish.column(
                                c,
                                &format!("#{:06x}", tone(i)),
                                x - step * 0.34,
                                h * 0.92,
                                step * 0.68,
                                y - h * 0.92,
                                false,
                            );
                            continue;
                        }
                        c.rectangle(x - step * 0.34, y, step * 0.68, h * 0.92 - y);
                        let _ = c.fill();
                    }
                    "lineChart" => {
                        if let Some(finish) = volume {
                            if i > 0 {
                                finish.ribbon(
                                    c,
                                    &format!("#{:06x}", self.color),
                                    (x - step, h * (0.92 - 0.8 * values[i - 1] / max)),
                                    (x, y),
                                    h * 0.035,
                                );
                            }
                        } else {
                            c.line_to(x, y);
                        }
                    }
                    _ => {
                        let end = angle + v / total * TAU;
                        color(c, tone(i));
                        c.arc(w / 2., h / 2., h * 0.48, angle, end);
                        if kind == "ring" {
                            c.arc_negative(w / 2., h / 2., h * 0.27, end, angle)
                        } else {
                            c.line_to(w / 2., h / 2.)
                        }
                        c.close_path();
                        let _ = c.fill();
                        angle = end;
                    }
                }
            }
            if kind == "lineChart" && volume.is_none() {
                c.set_line_width(h * 0.035);
                c.set_line_join(cairo::LineJoin::Round);
                let _ = c.stroke();
            }
            if matches!(kind, "lineChart" | "bars") {
                c.set_font_size((step * 0.24).min(h * 0.08));
                for (i, v) in values.iter().enumerate() {
                    let text = v.to_string();
                    let tw = c.text_extents(&text).map_or(0., |e| e.width());
                    if tw < step {
                        c.move_to(
                            step * (i as f64 + 0.5) - tw / 2.,
                            h * (0.88 - 0.8 * v / max),
                        );
                        let _ = c.show_text(&text);
                    }
                }
            }
        }
        Ok(())
    }
    pub fn render(&self) -> Result<Image> {
        let w = if shapes::lookup(&self.kind).is_some() {
            120.
        } else {
            240.
        };
        let h = w / self.ratio();
        let surf = cairo::ImageSurface::create(
            cairo::Format::ARgb32,
            (w * 3.) as i32,
            (h * 3.).ceil() as i32,
        )
        .map_err(|e| e.to_string())?;
        let c = Context::new(&surf).map_err(|e| e.to_string())?;
        c.scale(3., 3.);
        self.draw(&c, w, h)?;
        let mut png = vec![];
        surf.write_to_png(&mut png).map_err(|e| e.to_string())?;
        Ok(Image {
        odt_svg: None,
            w,
            h,
            png: png.into(),
            alt: self.text.clone(),
            source: Some(self.clone()),
            crop: [0; 4],
            flow: Flow::Inline,
        })
    }
}
impl State {
    fn selected_image(&self) -> Option<usize> {
        let at = self.selection().start;
        if self.doc.images.contains_key(&at) {
            Some(at)
        } else if self.selection().is_empty() {
            at.checked_sub(3)
                .filter(|k| self.doc.images.contains_key(k))
        } else {
            None
        }
    }
    pub fn move_image(&mut self, at: usize, to: usize, right: bool) {
        let mut im = self.doc.images[&at].clone();
        if matches!(im.flow, Flow::Left | Flow::Right) {
            im.flow = if right { Flow::Right } else { Flow::Left }
        }
        let to = if im.flow == Flow::Inline {
            to
        } else {
            self.doc.paragraph(to).start
        };
        self.go(at, false);
        self.go(at + 3, true);
        self.replace("");
        self.go(
            if to > at {
                to.saturating_sub(3).max(at)
            } else {
                to
            },
            false,
        );
        self.insert_image(im)
    }
}
impl Ui {
    pub fn object_command(self: &Rc<Self>, key: &str) {
        if key == "Cuadro de texto" {
            self.object_options(None, Source::sample("text").render().unwrap());
            return;
        }
        if matches!(key, "Forma" | "Gráfico") {
            let (w, body) = self.dialog(key);
            let grid = gtk::Grid::builder()
                .column_spacing(5)
                .row_spacing(5)
                .column_homogeneous(true)
                .build();
            let choices: Vec<_> = if key == "Forma" {
                shapes::ITEMS.iter().map(|t| (t.0, t.1)).collect()
            } else {
                CHARTS.repeat(2)
            };
            for (i, (kind, name)) in choices.into_iter().enumerate() {
                let mut sample = Source::sample(kind);
                let label = if key == "Gráfico" && i >= CHARTS.len() {
                    sample.material = Some(3);
                    format!("{} 3D", tr(name))
                } else {
                    tr(name).to_string()
                };
                let selected = sample.clone();
                let preview = DrawingArea::builder()
                    .content_width(if key == "Gráfico" { 104 } else { 76 })
                    .content_height(58)
                    .build();
                preview.set_draw_func(move |_, c, w, h| {
                    let width = (w as f64 - 8.).min((h as f64 - 6.) * sample.ratio());
                    let height = width / sample.ratio();
                    c.translate((w as f64 - width) / 2., (h as f64 - height) / 2.);
                    let _ = sample.draw(c, width, height);
                });
                let weak = w.downgrade();
                let item = button(self, name, "", move |u| {
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                    u.object_options(None, selected.render().unwrap())
                });
                item.add_css_class("visual-card");
                item.set_tooltip_text(Some(&label));
                let col = Row::new(Vertical, 2);
                col.append(&preview);
                let title = Label::new(Some(&label));
                title.set_max_width_chars(14);
                title.set_ellipsize(gtk::pango::EllipsizeMode::End);
                title.add_css_class("caption");
                col.append(&title);
                item.set_child(Some(&col));
                grid.attach(
                    &item,
                    i as i32
                        % if key == "Forma" {
                            6
                        } else {
                            CHARTS.len() as i32
                        },
                    i as i32
                        / if key == "Forma" {
                            6
                        } else {
                            CHARTS.len() as i32
                        },
                    1,
                    1,
                );
            }
            body.append(&grid);
            w.present();
            return;
        }
        let Some(at) = self.e.borrow().now.selected_image() else {
            self.error("Haz clic en una imagen, forma, gráfico o cuadro de texto.");
            return;
        };
        let old = self.e.borrow().now.doc.images[&at].clone();
        if key == "Reemplazar" {
            let u = self.clone();
            let revision = self.rev.get();
            glib::spawn_future_local(async move {
                let file = gtk::FileDialog::builder()
                    .title(tr("Reemplazar imagen"))
                    .build();
                if let Ok(path) = file.open_future(Some(&u.win)).await
                    && let Some(p) = path.path()
                    && revision == u.rev.get()
                {
                    match fs::read(p)
                        .map_err(|e| e.to_string())
                        .and_then(|b| word::image(&b, old.w))
                    {
                        Ok(mut im) => {
                            im.resize(old.w);
                            im.flow = old.flow;
                            im.alt = old.alt;
                            u.change(false, |s| {
                                s.doc().images.insert(at, im);
                            })
                        }
                        Err(e) => u.error(&e),
                    }
                }
            });
            return;
        }
        if key == "Pie de imagen" {
            let (w, b) = self.dialog(key);
            let entry = gtk::Entry::builder()
                .placeholder_text(tr("Figura 1 · Descripción"))
                .build();
            b.append(&entry);
            self.apply(&w, &b, move |u| {
                if entry.text().trim().is_empty() {
                    return false;
                }
                u.change(false, |s| {
                    let end = s.doc.paragraph(at).end;
                    s.go(end, false);
                    s.enter(false);
                    s.paras(|p| {
                        p.align = 1;
                        p.list = 0;
                        p.level = 0;
                    });
                    s.format(|f| {
                        f.size = 10.;
                        f.italic = true;
                        f.ink = 0x526079
                    });
                    s.replace(&entry.text())
                });
                true
            });
            return;
        }
        self.object_options(Some(at), old)
    }
    fn object_options(self: &Rc<Self>, at: Option<usize>, old: Image) {
        let (w, body) = self.dialog(if at.is_some() {
            "Editar objeto"
        } else {
            "Insertar objeto"
        });
        let panels = Row::new(Horizontal, 18);
        body.append(&panels);
        let left = Row::new(Vertical, 8);
        let right = Row::new(Vertical, 8);
        panels.append(&left);
        panels.append(&right);
        let preview = DrawingArea::builder()
            .content_width(265)
            .content_height(177)
            .build();
        left.append(&preview);
        let feedback = Label::new(None);
        feedback.set_wrap(true);
        feedback.set_max_width_chars(30);
        feedback.add_css_class("error");
        left.append(&feedback);
        let alt = gtk::Entry::builder()
            .text(&old.alt)
            .placeholder_text(tr("Descripción accesible"))
            .build();
        left.append(&Label::new(Some(tr("Texto alternativo"))));
        left.append(&alt);
        let width = ribbon::spin(&right, "Ancho (pt)", old.w, 1., 4000., 1.);
        let names = [
            "En línea",
            "Izquierda · texto a la derecha",
            "Derecha · texto a la izquierda",
            "Centrado · arriba y abajo",
        ];
        let flow = gtk::DropDown::from_strings(&names.map(tr));
        flow.set_selected(old.flow as u32);
        right.append(&Label::new(Some(tr("Anclaje y ajuste al párrafo"))));
        right.append(&picker::diagram(&flow, &names, |i, c| {
            for j in 0..8 {
                let (x, w) = match (i, j) {
                    (0, 4) => (32., 40.),
                    (1, 2..=5) => (32., 40.),
                    (2, 2..=5) => (0., 40.),
                    (3, 2..=5) | (0, 1..=3) => continue,
                    _ => (0., 72.),
                };
                picker::rect(c, x, 4. + 6. * j as f64, w, 3., false)
            }
            picker::rect(
                c,
                [0., 0., 44., 22.][i],
                if i == 0 { 10. } else { 16. },
                28.,
                21.,
                true,
            )
        }));
        let pos = at.unwrap_or_else(|| self.e.borrow().now.selection().start);
        {
            let e = self.e.borrow();
            let d = &e.now.doc;
            if d.paras[d.index(pos)].table.is_some()
                || d.images
                    .range(d.paragraph(pos))
                    .any(|(&k, v)| Some(k) != at && v.flow != Flow::Inline)
            {
                flow.set_selected(0);
                flow.set_sensitive(false);
                right.append(&Label::new(Some(tr("Solo en línea en este párrafo."))));
            }
        }
        let content = gtk::Entry::new();
        content.set_max_length(512);
        let pick = gtk::ColorDialogButton::new(Some(
            gtk::ColorDialog::builder().with_alpha(false).build(),
        ));
        let mut cuts: Vec<gtk::SpinButton> = vec![];
        if let Some(src) = &old.source {
            if shapes::lookup(&src.kind).is_none() {
                right.append(&Label::new(Some(tr(if src.kind == "text" {
                    "Texto"
                } else {
                    "Valores separados por espacios"
                }))));
                content.set_text(&src.text);
                right.append(&content);
            }
            let (r, g, b) = rgb(src.color);
            pick.set_rgba(&gdk::RGBA::new(r as f32, g as f32, b as f32, 1.));
            right.append(&Label::new(Some(tr("Color principal"))));
            right.append(&pick);
        } else {
            right.append(&Label::new(Some(tr("Recortar (%)"))));
            for (i, title) in ["Izquierda", "Arriba", "Derecha", "Abajo"]
                .iter()
                .enumerate()
            {
                cuts.push(ribbon::spin(
                    &right,
                    title,
                    old.crop[i] as f64 / 1000.,
                    0.,
                    99.,
                    0.1,
                ));
            }
        }
        for spin in &cuts {
            let weak = preview.downgrade();
            spin.connect_value_changed(move |_| {
                if let Some(p) = weak.upgrade() {
                    p.queue_draw()
                }
            });
        }
        let weak = preview.downgrade();
        content.connect_changed(move |_| {
            if let Some(p) = weak.upgrade() {
                p.queue_draw()
            }
        });
        let weak = preview.downgrade();
        pick.connect_rgba_notify(move |_| {
            if let Some(p) = weak.upgrade() {
                p.queue_draw()
            }
        });
        let mut controls = None;
        let materials = [
            "Plano",
            "Mate",
            "Cristal",
            "Esmerilado",
            "Metal",
            "Perla",
            "Brillo",
        ];
        let material = gtk::DropDown::from_strings(&materials.map(tr));
        if let Some(src) = &old.source
            && CHARTS.iter().any(|t| t.0 == src.kind)
        {
            material.set_selected(src.material.unwrap_or(3).min(materials.len() - 1) as u32);
            let panel = Rc::new(volume::Controls::new(
                &preview,
                src.material.is_some(),
                src.projection,
                material.selected() as usize,
                false,
            ));
            preview.set_content_width(390);
            body.append(&panel.grid);
            let row = Row::new(Horizontal, 8);
            row.append(&panel.modes);
            row.append(&material);
            right.append(&row);
            controls = Some(panel.clone());
            let weak = preview.downgrade();
            material.connect_selected_notify(move |m| {
                panel.update_material(m.selected() as usize);
                if let Some(p) = weak.upgrade() {
                    p.queue_draw()
                }
            });
        }
        let edits = Rc::new(move || -> Result<Image> {
            let mut im = old.clone();
            if let Some(mut src) = im.source.clone() {
                let v = pick.rgba();
                src.color = [v.red(), v.green(), v.blue()]
                    .into_iter()
                    .fold(0, |a, x| a * 256 + (255. * x).round() as u32);
                src.text = content.text().to_string();
                if let Some(panel) = &controls {
                    src.projection = panel.value();
                    src.material = (src.projection.depth > 0 || src.projection.custom())
                        .then(|| material.selected() as usize);
                }
                im = src.render()?;
            } else {
                let [l, t, r, b] = old.crop.map(|n| n as f64);
                let crop = std::array::from_fn(|i| (cuts[i].value() * 1000.).round() as u32);
                let [x, y, z, q] = crop.map(|n| n as f64);
                if x + z > 99000. || y + q > 99000. {
                    return Err("Debe quedar al menos un 1 % de la imagen.".into());
                }
                im.h *= ((100000. - l - r) / (100000. - t - b))
                    * ((100000. - y - q) / (100000. - x - z));
                im.crop = crop;
            }
            im.resize(width.value());
            if old.source.is_none()
                || old.source.as_ref().is_some_and(|src| src.text != old.alt)
                || alt.text() != old.alt
            {
                im.alt = alt.text().into();
            }
            im.flow =
                [Flow::Inline, Flow::Left, Flow::Right, Flow::Block][flow.selected() as usize];
            Ok(im)
        });
        let get = edits.clone();
        let error = feedback.clone();
        preview.set_draw_func(move |_, c, w, h| match get() {
            Ok(im) => {
                error.set_text("");
                if let Ok(pic) =
                    cairo::ImageSurface::create_from_png(&mut std::io::Cursor::new(&*im.png))
                {
                    let k = (w as f64 / im.w).min(h as f64 / im.h);
                    c.translate((w as f64 - k * im.w) / 2., (h as f64 - k * im.h) / 2.);
                    draw_image(c, &pic, im.crop, im.w * k, im.h * k);
                }
            }
            Err(e) => error.set_text(tr(&e)),
        });
        self.apply(&w, &body, move |u| match edits() {
            Ok(im) => {
                u.change(false, |s| {
                    if let Some(i) = at {
                        s.doc().images.insert(i, im);
                    } else {
                        s.insert_image(im)
                    }
                });
                true
            }
            Err(e) => {
                feedback.set_text(tr(&e));
                false
            }
        })
    }
}
pub fn draw_image(c: &Context, pic: &cairo::ImageSurface, crop: [u32; 4], w: f64, h: f64) {
    let _ = c.save();
    c.rectangle(0., 0., w, h);
    c.clip();
    let [l, t, r, b] = crop.map(|n| n as f64 / 100000.);
    let w = w / (1. - l - r);
    let h = h / (1. - t - b);
    c.translate(-l * w, -t * h);
    c.scale(w / pic.width() as f64, h / pic.height() as f64);
    let _ = c.set_source_surface(pic, 0., 0.);
    let _ = c.paint();
    let _ = c.restore();
}
