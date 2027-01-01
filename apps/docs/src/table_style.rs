use super::*;
use crate::table::Grid;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Look {
    pub fill: [u32; 5],
    pub ink: [Option<u32>; 5],
    pub border: Option<u32>,
    pub flags: [bool; 4],
}
const THEMES: [(&str, [u32; 6], [bool; 4]); 9] = [
    (
        "Original",
        [0xe6f0ff, 0xffffff, 0xf0f5fa, 0xd1e5fa, 0x162f4d, 0x9aaec8],
        [true, false, false, false],
    ),
    (
        "Nord",
        [0x21436b, 0xffffff, 0xedf4fd, 0xd1e5fa, 0x162f4d, 0xcbd9ea],
        [true, true, false, false],
    ),
    (
        "Salvia",
        [0x14675b, 0xfafffc, 0xe1f4eb, 0xbce5d4, 0x123d35, 0],
        [true, true, true, false],
    ),
    (
        "Lino",
        [0xf0e6d7, 0xfffcf6, 0xf7f2eb, 0xe8d6be, 0x44352b, 0xc7b7a1],
        [true, false, false, true],
    ),
    (
        "Coral",
        [0xae402c, 0xffffff, 0xfff0e9, 0xffd2c2, 0x58281d, 0xf0b5a3],
        [true, true, false, true],
    ),
    (
        "Iris",
        [0x5f479d, 0xfffeff, 0xf3efff, 0xe0d6ff, 0x392966, 0],
        [true, true, false, false],
    ),
    (
        "Grafito",
        [0x252a33, 0xffffff, 0xf2f3f5, 0xdedfe4, 0x1f232a, 0xa9b0ba],
        [true, false, true, false],
    ),
    (
        "Boreal",
        [0x84e3dd, 0x142338, 0x1f354c, 0x295069, 0xeaf6ff, 0],
        [true, true, false, true],
    ),
    (
        "Eclipse",
        [0x39344d, 0x211f30, 0x302d42, 0x504668, 0xfaf7ff, 0x625a7a],
        [true, true, true, false],
    ),
];
impl Default for Look {
    fn default() -> Self {
        Self::preset(0)
    }
}
impl Look {
    pub fn preset(i: usize) -> Self {
        let (_, [head, body, stripe, accent, text, border], flags) = THEMES[i];
        let title = if matches!(i, 0 | 3 | 7) {
            text
        } else {
            0xffffff
        };
        Self {
            fill: [head, body, stripe, accent, head],
            ink: if i == 0 {
                [None; 5]
            } else {
                [title, text, text, text, title].map(Some)
            },
            border: (border != 0).then_some(border),
            flags,
        }
    }
    pub fn paint(&self, i: usize, j: usize, last: bool) -> (u32, Option<u32>) {
        let [head, stripes, first, total] = self.flags;
        let z = if head && i == 0 {
            0
        } else if total && last {
            4
        } else if first && j == 0 {
            3
        } else if stripes && i.is_multiple_of(2) {
            2
        } else {
            1
        };
        (self.fill[z], self.ink[z])
    }
}
fn rgba(n: u32) -> gdk::RGBA {
    let f = |s: u32| ((n >> s) & 255) as f32 / 255.;
    gdk::RGBA::new(f(16), f(8), f(0), 1.)
}
fn sample(look: Rc<Cell<Look>>, large: bool, labels: Vec<Vec<String>>) -> DrawingArea {
    let a = DrawingArea::builder()
        .content_width(if large { 245 } else { 82 })
        .content_height(if large { 158 } else { 48 })
        .build();
    a.set_draw_func(move |_, c, w, h| {
        let look = look.get();
        let set = |n| {
            let v = rgba(n);
            c.set_source_rgb(v.red() as f64, v.green() as f64, v.blue() as f64)
        };
        let dx = w as f64 / 3.;
        let dy = h as f64 / 5.;
        for i in 0..5 {
            for j in 0..3 {
                let (bg, fg) = look.paint(i, j, i == 4);
                let x = dx * j as f64;
                let y = dy * i as f64;
                set(bg);
                c.rectangle(x, y, dx, dy);
                let _ = c.fill();
                if let Some(n) = look.border {
                    set(n);
                    c.rectangle(x, y, dx, dy);
                    c.set_line_width(0.65);
                    let _ = c.stroke();
                }
                set(fg.unwrap_or(0x20242b));
                if large {
                    let fallback = [
                        ["Zona", "Cantidad", "Importe"],
                        ["Norte", "15", "120"],
                        ["Centro", "10", "80"],
                        ["Sur", "20", "160"],
                        ["Total", "45", "360"],
                    ];
                    let text = labels
                        .get(i)
                        .and_then(|v| v.get(j))
                        .filter(|t| !t.is_empty())
                        .map_or(tr(fallback[i][j]), String::as_str);
                    let _ = c.save();
                    c.rectangle(x + 4., y, dx - 8., dy);
                    c.clip();
                    c.move_to(x + 7., y + dy / 2. + 4.);
                    c.set_font_size(12.);
                    let _ = c.show_text(text);
                    let _ = c.restore();
                } else {
                    c.rectangle(x + 4., y + dy / 2., dx * 0.52, 1.5);
                    let _ = c.fill();
                }
            }
        }
    });
    a
}
impl Ui {
    pub fn table_command(self: &Rc<Self>, key: &str) {
        let g = {
            let e = self.e.borrow();
            Grid::at(&e.now.doc, e.now.pos)
        };
        let Some(g) = g else {
            self.error("Coloca el cursor dentro de una tabla.");
            return;
        };
        let items: &[&str] = match key {
            "Filas" => &["Insertar encima", "Añadir fila", "Eliminar fila"],
            "Columnas de tabla" => &["Insertar izquierda", "Añadir columna", "Eliminar columna"],
            "Distribuir" => &["Distribuir columnas", "Distribuir filas"],
            "Opciones de fila" => {
                let (w, b) = self.dialog(key);
                let repeat =
                    gtk::CheckButton::with_label(tr("Repetir la primera fila en cada página"));
                repeat.set_active(g.rows[0].row.repeat);
                b.append(&repeat);
                let split =
                    gtk::CheckButton::with_label(tr("Permitir dividir esta fila entre páginas"));
                split.set_active(!g.rows[g.i].row.keep);
                b.append(&split);
                let height = gtk::SpinButton::with_range(0., 1500., 1.);
                height.set_value(g.rows[g.i].row.height);
                b.append(&Label::new(Some(tr("Altura mínima en puntos · 0 automática"))));
                b.append(&height);
                self.apply(&w, &b, move |u| {
                    u.change(false, |s| {
                        let p = &mut s.doc().paras;
                        p[g.first].table.as_mut().unwrap().repeat = repeat.is_active();
                        let r = p[g.first + g.i].table.as_mut().unwrap();
                        r.keep = !split.is_active();
                        r.height = height.value();
                    });
                    true
                });
                return;
            }
            "Estilos de tabla" => return self.table_gallery(g),
            _ => {
                let mut result = Ok(());
                self.change(false, |s| result = s.table_edit(key));
                if let Err(e) = result {
                    self.error(&e)
                }
                return;
            }
        };
        let (w, b) = self.dialog(key);
        let cards = Row::new(Horizontal, 8);
        cards.set_homogeneous(true);
        b.append(&cards);
        for (i, &item) in items.iter().enumerate() {
            let weak = w.downgrade();
            let action = button(self, item, "", move |u| {
                if let Some(w) = weak.upgrade() {
                    w.close()
                }
                u.table_command(item)
            });
            let rows = key == "Filas" || item == "Distribuir filas";
            let distribute = key == "Distribuir";
            picker::card(&action, item, false, move |c, w, _| {
                for y in 0..3 {
                    for x in 0..3 {
                        let idx = if rows { y } else { x };
                        let active = distribute || idx == [0, 2, 1][i];
                        let (px, py) = (w / 2. - 35. + x as f64 * 24., 4. + y as f64 * 16.);
                        if i == 2 && active {
                            c.set_source_rgb(0.93, 0.31, 0.29);
                            c.rectangle(px, py, 22., 14.);
                            let _ = c.fill();
                        } else {
                            picker::rect(c, px, py, 22., 14., active)
                        }
                    }
                }
                if distribute {
                    c.set_source_rgb(1., 1., 1.);
                    c.set_font_size(14.);
                    c.move_to(w / 2. - 6., 32.);
                    let _ = c.show_text(if rows { "↕" } else { "↔" });
                }
            });
            cards.append(&action)
        }
        w.present()
    }
    fn table_gallery(self: &Rc<Self>, g: Grid) {
        let (w, b) = self.dialog("Estilos de tabla");
        let path = data().join("table-styles.json");
        let library = fs::read(&path)
            .ok()
            .and_then(|v| serde_json::from_slice::<BTreeMap<String, Look>>(&v).ok())
            .unwrap_or_default();
        let look = Rc::new(Cell::new(g.rows[0].row.look));
        let labels = {
            let e = self.e.borrow();
            g.rows
                .iter()
                .take(5)
                .map(|r| {
                    r.cells
                        .iter()
                        .take(3)
                        .map(|c| e.now.doc.text[c.clone()].chars().take(25).collect())
                        .collect()
                })
                .collect()
        };
        let preview = sample(look.clone(), true, labels);
        let panels = Row::new(Horizontal, 18);
        let left = Row::new(Vertical, 8);
        let colors = gtk::Grid::builder()
            .column_spacing(10)
            .row_spacing(5)
            .build();
        left.append(&preview);
        panels.append(&left);
        panels.append(&colors);
        let mut picks = vec![];
        let mut flags = vec![];
        for (i, title) in ["Zona", "Fondo", "Texto"].iter().enumerate() {
            colors.attach(&Label::new(Some(title)), i as i32, 0, 1, 1)
        }
        for (i, title) in [
            "Encabezado",
            "Impares",
            "Pares",
            "Primera columna",
            "Totales",
            "Bordes",
        ]
        .iter()
        .enumerate()
        {
            let y = i as i32 + 1;
            if i == 1 {
                colors.attach(&Label::new(Some(title)), 0, y, 1, 1)
            } else {
                let check = gtk::CheckButton::with_label(tr(title));
                let idx = flags.len();
                let l = look.clone();
                let p = preview.clone();
                check.connect_toggled(move |c| {
                    let mut v = l.get();
                    if idx < 4 {
                        v.flags[idx] = c.is_active()
                    } else {
                        v.border = c.is_active().then_some(v.border.unwrap_or(0x9aaec8))
                    }
                    l.set(v);
                    p.queue_draw()
                });
                colors.attach(&check, 0, y, 1, 1);
                flags.push(check);
            }
            for j in 0..if i == 5 { 1 } else { 2 } {
                let pick = gtk::ColorDialogButton::new(Some(
                    gtk::ColorDialog::builder().with_alpha(false).build(),
                ));
                let l = look.clone();
                let p = preview.clone();
                let border = flags.last().unwrap().clone();
                pick.connect_rgba_notify(move |c| {
                    let v = c.rgba();
                    let n = [v.red(), v.green(), v.blue()]
                        .into_iter()
                        .fold(0, |a, x| a * 256 + (x * 255.).round() as u32);
                    let mut s = l.get();
                    if i == 5 {
                        border.set_active(true);
                        s.border = Some(n)
                    } else if j == 0 {
                        s.fill[i] = n
                    } else {
                        s.ink[i] = Some(n)
                    }
                    l.set(s);
                    p.queue_draw()
                });
                colors.attach(&pick, j + 1, y, 1, 1);
                picks.push(pick);
            }
        }
        let l = look.clone();
        let select = Rc::new(move |v: Look| {
            for (i, c) in picks.iter().enumerate() {
                c.set_rgba(&rgba(if i == 10 {
                    v.border.unwrap_or(0x9aaec8)
                } else if i % 2 == 0 {
                    v.fill[i / 2]
                } else {
                    v.ink[i / 2].unwrap_or(0x20242b)
                }))
            }
            for (i, c) in flags.iter().enumerate() {
                c.set_active(if i == 4 {
                    v.border.is_some()
                } else {
                    v.flags[i]
                })
            }
            l.set(v);
            preview.queue_draw()
        });
        select(look.get());
        let grid = gtk::Grid::builder()
            .column_homogeneous(true)
            .column_spacing(2)
            .row_spacing(2)
            .build();
        for (i, (name, v)) in THEMES
            .iter()
            .enumerate()
            .map(|(i, t)| (tr(t.0), Look::preset(i)))
            .chain(library.iter().map(|(n, v)| (n.as_str(), *v)))
            .enumerate()
        {
            let cb = select.clone();
            let card = button(self, name, "", move |_| cb(v));
            let col = Row::new(Vertical, 4);
            col.append(&sample(Rc::new(Cell::new(v)), false, vec![]));
            let label = Label::new(Some(name));
            label.set_max_width_chars(10);
            label.set_ellipsize(gtk::pango::EllipsizeMode::End);
            col.append(&label);
            card.set_child(Some(&col));
            grid.attach(&card, i as i32 % 5, i as i32 / 5, 1, 1)
        }
        b.append(
            &ScrolledWindow::builder()
                .min_content_height(180)
                .propagate_natural_width(true)
                .child(&grid)
                .build(),
        );
        b.append(&panels);
        let name = gtk::Entry::builder()
            .placeholder_text(tr("Guardar como estilo local · nombre opcional"))
            .build();
        b.append(&name);
        self.apply(&w, &b, move |u| {
            let v = look.get();
            let text = name.text();
            let key = text.trim();
            if !key.is_empty() {
                let mut lib = library.clone();
                lib.insert(key.into(), v);
                if let Err(e) = files::atomic(&path, &serde_json::to_vec(&lib).unwrap()) {
                    u.error(&e);
                    return false;
                }
            }
            u.change(false, |s| {
                for p in &mut s.doc().paras[g.first..g.first + g.rows.len()] {
                    let r = p.table.as_mut().unwrap();
                    r.look = v;
                    for c in &mut r.cells {
                        c.fill = None
                    }
                }
            });
            true
        })
    }
}
