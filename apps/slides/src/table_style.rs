use super::*;
use serde::{Deserialize, Serialize};

pub type Library = std::collections::BTreeMap<String, Look>;
type Colors = [Option<[u8; 3]>; 5];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colors: Option<Colors>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inks: Option<Colors>,
    pub preset: u8,
    pub header: bool,
    pub stripes: bool,
    pub first: bool,
    pub total: bool,
    pub keep_colors: bool,
}

struct Theme {
    name: &'static str,
    // Header, body, stripe, highlighted cells, body text, dividing lines.
    colors: [&'static str; 6],
    vertical: bool,
    flags: [bool; 3],
}
const THEMES: [Theme; 9] = [
    Theme {
        name: "Original",
        colors: ["accent", "paper", "paper", "accent", "ink", "ink"],
        vertical: true,
        flags: [false, false, false],
    },
    Theme {
        name: "Nord",
        colors: [
            "#21436B", "#FFFFFF", "#EDF4FD", "#D1E5FA", "#162F4D", "#CBD9EA",
        ],
        vertical: false,
        flags: [true, false, false],
    },
    Theme {
        name: "Salvia",
        colors: ["#14675B", "#FAFFFC", "#E1F4EB", "#BCE5D4", "#123D35", ""],
        vertical: false,
        flags: [true, true, false],
    },
    Theme {
        name: "Lino",
        colors: [
            "#F0E6D7", "#FFFCF6", "#F7F2EB", "#E8D6BE", "#44352B", "#C7B7A1",
        ],
        vertical: false,
        flags: [false, false, true],
    },
    Theme {
        name: "Coral",
        colors: [
            "#AE402C", "#FFFFFF", "#FFF0E9", "#FFD2C2", "#58281D", "#F0B5A3",
        ],
        vertical: true,
        flags: [true, false, true],
    },
    Theme {
        name: "Iris",
        colors: ["#5F479D", "#FFFEFF", "#F3EFFF", "#E0D6FF", "#392966", ""],
        vertical: false,
        flags: [true, false, false],
    },
    Theme {
        name: "Grafito",
        colors: [
            "#252A33", "#FFFFFF", "#F2F3F5", "#DEDFE4", "#1F232A", "#A9B0BA",
        ],
        vertical: true,
        flags: [false, true, false],
    },
    Theme {
        name: "Boreal",
        colors: ["#84E3DD", "#142338", "#1F354C", "#295069", "#EAF6FF", ""],
        vertical: false,
        flags: [true, false, true],
    },
    Theme {
        name: "Eclipse",
        colors: [
            "#39344D", "#211F30", "#302D42", "#504668", "#FAF7FF", "#625A7A",
        ],
        vertical: true,
        flags: [true, true, false],
    },
];

impl Default for Look {
    fn default() -> Self {
        Self::new(0)
    }
}
pub struct Paint {
    pub bg: String,
    pub ink: String,
    pub bold: bool,
}
impl Look {
    fn new(preset: u8) -> Self {
        let [stripes, first, total] = THEMES[preset as usize].flags;
        Self {
            colors: None,
            inks: None,
            preset,
            header: true,
            stripes,
            first,
            total,
            keep_colors: true,
        }
    }
    pub fn original(&self) -> bool {
        *self == Self::default()
    }
    fn theme(self) -> &'static Theme {
        THEMES.get(self.preset as usize).unwrap_or(&THEMES[0])
    }
    pub fn line(self, border: &str, side: usize) -> &str {
        if self.preset == 0 {
            return if border.is_empty() { "ink" } else { border };
        }
        if side % 2 == 1 && !self.theme().vertical {
            return "";
        }
        self.theme().colors[5]
    }
    // A missing override stays linked to the local slide palette, even after saving.
    fn swatch(self, d: &Deck, i: usize) -> String {
        let [r, g, b] = self.colors.unwrap_or_default()[i].unwrap_or_else(|| {
            let (key, mix) = [
                ("accent", 1.),
                ("accent", 0.10),
                ("paper", 1.),
                ("accent", 0.2),
                ("gold", 0.4),
            ][i];
            let (r, g, b) = render::rgb(d.color(key));
            let (x, y, z) = render::rgb(d.color("paper"));
            std::array::from_fn(|j| {
                (([r, g, b][j] * mix + [x, y, z][j] * (1. - mix)) * 255.).round() as u8
            })
        });
        format!("#{r:02x}{g:02x}{b:02x}")
    }
    pub fn paint(self, d: &Deck, r: usize, k: usize, n: usize, custom: &str) -> Paint {
        let [head, base, band, highlight, _, _] = self.theme().colors;
        let header = self.header && r == 0;
        let emphasis = (self.first && k == 0) || (self.total && r + 1 == n);
        let role = if header {
            0
        } else if self.total && r + 1 == n {
            4
        } else if self.first && k == 0 {
            3
        } else if self.stripes && r % 2 == 1 {
            1
        } else {
            2
        };
        let bg = if self.keep_colors && !custom.is_empty() {
            custom.to_owned()
        } else if self.colors.is_some() {
            self.swatch(d, role)
        } else {
            (if header {
                head
            } else if emphasis {
                highlight
            } else if self.stripes && r % 2 == usize::from(self.header) {
                if self.preset == 0 { "#E4EBF3" } else { band }
            } else {
                base
            })
            .to_owned()
        };
        let ink = if self.original() && custom.is_empty() {
            if header { "paper".into() } else { "ink".into() }
        } else {
            self.foreground(d, role, &bg)
        };
        Paint {
            bg,
            ink,
            bold: header || emphasis,
        }
    }
    fn foreground(self, d: &Deck, role: usize, bg: &str) -> String {
        if let Some([r, g, b]) = self.inks.unwrap_or_default()[role] {
            return format!("#{r:02x}{g:02x}{b:02x}");
        }
        let text = self.theme().colors[4];
        let luma = |color: &str| {
            let (r, g, b) = render::rgb(d.color(color));
            let f = |v: f64| {
                if v <= 0.04045 {
                    v / 12.92
                } else {
                    ((v + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b)
        };
        let a = luma(bg) + 0.05;
        let b = luma(text) + 0.05;
        if a.max(b) / a.min(b) >= 4.5 {
            text
        } else if a > 0.229 {
            "#000000"
        } else {
            "#FFFFFF"
        }
        .to_owned()
    }
    fn customized(mut self, d: &Deck) -> Self {
        if self.colors.is_none() {
            if self.preset == 0 {
                self.colors = Some(Colors::default());
                self.stripes = true;
            } else {
                // Preserve the selected preset when editing only its lettering.
                let [head, base, band, highlight, _, _] = self.theme().colors;
                self.colors = Some([head, band, base, highlight, highlight].map(|s| {
                    let (r, g, b) = render::rgb(d.color(s));
                    Some([r, g, b].map(|v| (v * 255.).round() as u8))
                }));
            }
        }
        self
    }
}
fn miniature(style: Rc<Deck>, look: Look) -> DrawingArea {
    let area = DrawingArea::builder()
        .content_width(110)
        .content_height(65)
        .build();
    area.set_draw_func(move |_, c, w, h| {
        let (w, h) = (w as f64, h as f64);
        shapes::path(c, "roundRect", w, h);
        c.clip();
        let cw = w / 4.;
        let rh = h / 5.;
        for r in 0..5 {
            for k in 0..4 {
                let cell = look.paint(&style, r, k, 5, "");
                let (x, y) = (cw * k as f64, rh * r as f64);
                render::color(c, style.color(&cell.bg));
                c.rectangle(x, y, cw + 0.5, rh);
                c.fill().unwrap();
                for side in [0, 3] {
                    let edge = look.line("", side);
                    if edge.is_empty() {
                        continue;
                    }
                    render::color(c, style.color(edge));
                    c.set_line_width(0.8);
                    if side == 0 && r > 0 {
                        c.move_to(x, y);
                        c.line_to(x + cw, y);
                    }
                    if side == 3 && k > 0 {
                        c.move_to(x, y);
                        c.line_to(x, y + rh);
                    }
                    c.stroke().unwrap();
                }
                let (red, green, blue) = render::rgb(style.color(&cell.ink));
                c.set_source_rgba(red, green, blue, if cell.bold { 0.85 } else { 0.48 });
                c.set_line_width(if cell.bold { 2.6 } else { 1.8 });
                c.set_line_cap(cairo::LineCap::Round);
                let length = cw
                    * if k == 0 {
                        0.62
                    } else {
                        0.22 + 0.09 * ((k + r * 2) % 4) as f64
                    };
                let start = if k == 0 { x + 5. } else { x + cw - length - 5. };
                c.move_to(start, y + rh / 2.);
                c.line_to(start + length, y + rh / 2.);
                c.stroke().unwrap();
            }
        }
    });
    area
}

struct Customizer {
    style: Rc<Deck>,
    draft: Rc<RefCell<Obj>>,
    saved: Rc<RefCell<Library>>,
    view: glib::WeakRef<DrawingArea>,
    stack: glib::WeakRef<gtk::Stack>,
    checks: Vec<glib::WeakRef<gtk::CheckButton>>,
    buttons: Vec<glib::WeakRef<gtk::ToggleButton>>,
}
const ROLES: [&str; 5] = [
    "Encabezado",
    "Filas pares",
    "Filas impares",
    "Primera columna",
    "Fila de totales",
];
impl Customizer {
    fn look(&self) -> Look {
        self.draft.borrow().sheet.look
    }
    fn apply(&self, look: Look) {
        self.draft.borrow_mut().sheet.look = look;
        for b in &self.buttons {
            if let Some(b) = b.upgrade() {
                b.set_active(false);
            }
        }
        for (b, value) in self.checks.iter().zip([
            look.header,
            look.stripes,
            look.first,
            look.total,
            look.keep_colors,
        ]) {
            if let Some(b) = b.upgrade() {
                b.set_active(value)
            }
        }
        if let Some(a) = self.view.upgrade() {
            a.queue_draw();
        }
    }
    fn change_color(&self, i: usize, ink: bool, color: Option<[u8; 3]>) {
        let mut look = self.look();
        if ink {
            let mut colors = look.inks.unwrap_or_default();
            if i == 5 {
                colors.fill(color)
            } else {
                colors[i] = color
            }
            look.inks = colors.iter().any(Option::is_some).then_some(colors);
        } else {
            look.colors.get_or_insert_default()[i] = color;
        }
        if color.is_some() {
            match i {
                0 => look.header = true,
                1 | 2 => look.stripes = true,
                3 => look.first = true,
                4 => look.total = true,
                _ => {}
            }
        }
        self.apply(look);
    }
    fn open(self: &Rc<Self>, look: Look, name: &str) {
        let Some(stack) = self.stack.upgrade() else {
            return;
        };
        if let Some(old) = stack.child_by_name("custom") {
            stack.remove(&old);
        }
        self.apply(look);
        let body = Row::new(Vertical, 6);
        let head = Row::new(Horizontal, 8);
        let back = Button::builder()
            .icon_name("go-previous-symbolic")
            .tooltip_text(tr("Estilos"))
            .css_classes(["flat"])
            .build();
        let weak = stack.downgrade();
        back.connect_clicked(move |_| {
            if let Some(stack) = weak.upgrade() {
                stack.set_visible_child_name("tiles");
            }
        });
        head.append(&back);
        head.append(&label(tr("Personalizar"), "heading"));
        let all = Button::with_label(tr("Texto de toda la tabla"));
        all.add_css_class("flat");
        let clear = Button::builder()
            .icon_name("edit-undo-symbolic")
            .tooltip_text(tr("Contraste automático"))
            .css_classes(["flat"])
            .build();
        let spacer = Row::new(Horizontal, 0);
        spacer.set_hexpand(true);
        head.append(&spacer);
        head.append(&all);
        head.append(&clear);
        body.append(&head);
        let status = label("", "dim-label");
        let status_ref = status.downgrade();
        let grid = gtk::Grid::builder()
            .column_spacing(10)
            .row_spacing(4)
            .build();
        body.append(&grid);
        let mut fields = Vec::new();
        for (col, title) in [(1, "Fondo"), (2, "Texto")] {
            grid.attach(&label(tr(title), "heading"), col, 0, 1, 1);
        }
        for (i, role) in ROLES.iter().enumerate() {
            let l = label(tr(role), "");
            l.set_hexpand(true);
            grid.attach(&l, 0, i as i32 + 1, 1, 1);
            for ink in [false, true] {
                let line = Row::new(Horizontal, 4);
                let description =
                    format!("{} · {}", tr(role), tr(if ink { "Texto" } else { "Fondo" }));
                let reset = Button::builder()
                    .icon_name("edit-undo-symbolic")
                    .tooltip_text(tr(if ink {
                        "Contraste automático"
                    } else {
                        "Usar color del tema"
                    }))
                    .css_classes(["flat"])
                    .build();
                let caption = label("", "dim-label");
                caption.set_width_chars(8);
                let picker = Button::builder()
                    .css_classes(["flat", "sample-tile"])
                    .tooltip_text(&description)
                    .build();
                picker.update_property(&[gtk::accessible::Property::Label(&description)]);
                let sample = DrawingArea::builder()
                    .content_width(44)
                    .content_height(24)
                    .build();
                picker.set_child(Some(&sample));
                line.append(&picker);
                line.append(&caption);
                line.append(&reset);
                grid.attach(&line, if ink { 2 } else { 1 }, i as i32 + 1, 1, 1);
                fields.push((i, ink, picker, caption, reset, sample, description));
            }
        }
        let refresh = {
            let refs = fields
                .iter()
                .map(|(i, ink, _, cap, reset, sample, _)| {
                    (
                        *i,
                        *ink,
                        cap.downgrade(),
                        reset.downgrade(),
                        sample.downgrade(),
                    )
                })
                .collect::<Vec<_>>();
            let this = self.clone();
            let clear = clear.downgrade();
            let msg = status_ref.clone();
            Rc::new(move || {
                let look = this.look();
                if let Some(b) = clear.upgrade() {
                    b.set_sensitive(look.inks.is_some())
                }
                if let Some(l) = msg.upgrade() {
                    l.set_text("")
                }
                for (i, ink, cap, reset, sample) in &refs {
                    let (Some(cap), Some(reset), Some(sample)) =
                        (cap.upgrade(), reset.upgrade(), sample.upgrade())
                    else {
                        continue;
                    };
                    let bg = look.swatch(&this.style, *i);
                    let fg = look.foreground(&this.style, *i, &bg);
                    let fg = this.style.color(&fg).to_owned();
                    let manual = if *ink { look.inks } else { look.colors }.unwrap_or_default()[*i]
                        .is_some();
                    reset.set_sensitive(manual);
                    cap.set_text(if manual {
                        if *ink { &fg } else { &bg }
                    } else if *ink {
                        "Auto"
                    } else {
                        tr("Tema")
                    });
                    let ink = *ink;
                    sample.set_draw_func(move |_, c, w, h| {
                        shapes::path(c, "roundRect", w as f64, h as f64);
                        render::color(c, &bg);
                        c.fill().unwrap();
                        if ink {
                            render::color(c, &fg);
                            c.select_font_face(
                                "Sans",
                                cairo::FontSlant::Normal,
                                cairo::FontWeight::Bold,
                            );
                            c.set_font_size(14.);
                            let ext = c.text_extents("Aa").unwrap();
                            c.move_to(
                                (w as f64 - ext.width()) / 2. - ext.x_bearing(),
                                (h as f64 - ext.height()) / 2. - ext.y_bearing(),
                            );
                            c.show_text("Aa").unwrap();
                        }
                    });
                    sample.queue_draw();
                }
            })
        };
        refresh();
        let controls = fields
            .into_iter()
            .map(|(i, ink, picker, _, reset, _, title)| (i, ink, picker, reset, title));
        for (i, ink, picker, reset, title) in controls.chain(std::iter::once((
            5,
            true,
            all,
            clear,
            tr("Texto de toda la tabla").into(),
        ))) {
            let this = self.clone();
            let update = refresh.clone();
            picker.connect_clicked(move |b| {
                let Some(parent) = b.root().and_then(|r| r.downcast::<gtk::Window>().ok()) else {
                    return;
                };
                let look = this.look();
                let role = if i == 5 { 2 } else { i };
                let bg = look.swatch(&this.style, role);
                let hex = if ink {
                    look.foreground(&this.style, role, &bg)
                } else {
                    bg
                };
                let initial = gdk::RGBA::parse(this.style.color(&hex)).ok();
                let dialog = gtk::ColorDialog::builder()
                    .with_alpha(false)
                    .title(&title)
                    .build();
                let this = this.clone();
                let update = update.clone();
                dialog.choose_rgba(
                    Some(&parent),
                    initial.as_ref(),
                    None::<&gio::Cancellable>,
                    move |result| {
                        if let Ok(color) = result {
                            let rgb = [color.red(), color.green(), color.blue()]
                                .map(|v| (v * 255.).round() as u8);
                            this.change_color(i, ink, Some(rgb));
                            update();
                        }
                    },
                );
            });
            let this = self.clone();
            let update = refresh.clone();
            reset.connect_clicked(move |_| {
                this.change_color(i, ink, None);
                update();
            });
        }
        let save_line = Row::new(Horizontal, 6);
        let entry = gtk::Entry::builder()
            .placeholder_text(tr("Nombre del estilo"))
            .max_length(60)
            .hexpand(true)
            .text(name)
            .build();
        let save = Button::with_label(tr("Guardar estilo"));
        save.set_sensitive(false);
        let weak = save.downgrade();
        let this = self.clone();
        let msg = status_ref.clone();
        entry.connect_changed(move |e| {
            let name = e.text();
            let name = name.trim();
            let duplicate = this
                .saved
                .borrow()
                .keys()
                .any(|s| s.to_lowercase() == name.to_lowercase());
            if let Some(b) = weak.upgrade() {
                b.set_sensitive(!name.is_empty() && !duplicate);
            }
            if let Some(l) = msg.upgrade() {
                l.set_text(if duplicate {
                    tr("Ese nombre ya está en uso.")
                } else {
                    ""
                })
            }
        });
        let weak = entry.downgrade();
        let this = self.clone();
        save.connect_clicked(move |b| {
            if let Some(e) = weak.upgrade() {
                let name = e.text().trim().to_owned();
                if name.is_empty() {
                    return;
                }
                this.saved.borrow_mut().insert(name, this.look());
                b.set_sensitive(false);
                if let Some(l) = status_ref.upgrade() {
                    l.set_text(tr("Guardado"))
                }
            }
        });
        save_line.append(&entry);
        save_line.append(&save);
        body.append(&save_line);
        body.append(&status);
        stack.add_named(&body, Some("custom"));
        stack.set_visible_child_name("custom");
    }
    fn build(self: Rc<Self>, stack: &gtk::Stack) -> Row {
        let actions = Row::new(Horizontal, 8);
        let new = Button::with_label(&format!("+  {}", tr("Personalizar")));
        new.set_hexpand(true);
        let this = self.clone();
        new.connect_clicked(move |_| {
            let look = this.look().customized(&this.style);
            this.open(look, "");
        });
        let menu = gtk::MenuButton::builder()
            .label(tr("Mis estilos"))
            .hexpand(true)
            .build();
        let popup = gtk::Popover::new();
        menu.set_popover(Some(&popup));
        let this = self.clone();
        popup.connect_show(move |pop| {
            let list = Row::new(Vertical, 4);
            let saved = this.saved.borrow();
            if saved.is_empty() {
                list.append(&label(tr("Sin estilos guardados"), "dim-label"));
            }
            for (name, &look) in saved.iter() {
                let row = Row::new(Horizontal, 10);
                let sample = miniature(this.style.clone(), look);
                sample.set_content_width(85);
                sample.set_content_height(45);
                row.append(&sample);
                let text = label(name, "heading");
                text.set_max_width_chars(24);
                text.set_width_chars(16);
                text.set_hexpand(true);
                text.set_ellipsize(gtk::pango::EllipsizeMode::End);
                row.append(&text);
                let b = Button::builder()
                    .child(&row)
                    .css_classes(["flat"])
                    .tooltip_text(name)
                    .build();
                let weak = pop.downgrade();
                let this = this.clone();
                let name = name.clone();
                b.connect_clicked(move |_| {
                    if let Some(pop) = weak.upgrade() {
                        pop.popdown()
                    }
                    this.open(look, &name);
                });
                list.append(&b);
            }
            let scroll = gtk::ScrolledWindow::builder()
                .width_request(320)
                .propagate_natural_height(true)
                .max_content_height(280)
                .hscrollbar_policy(gtk::PolicyType::Never)
                .child(&list)
                .build();
            pop.set_child(Some(&scroll));
        });
        actions.append(&new);
        actions.append(&menu);
        let weak = new.downgrade();
        stack.connect_visible_child_name_notify(move |s| {
            if let Some(b) = weak.upgrade() {
                b.set_visible(s.visible_child_name().as_deref() != Some("custom"));
            }
        });
        actions
    }
}

pub fn gallery(
    style: Rc<Deck>,
    draft: Rc<RefCell<Obj>>,
    view: &DrawingArea,
    keep: &gtk::CheckButton,
    saved: Rc<RefCell<Library>>,
) -> Row {
    let panel = Row::new(Vertical, 10);
    let tiles = gtk::Grid::builder()
        .column_homogeneous(true)
        .column_spacing(8)
        .row_spacing(8)
        .build();
    let stack = gtk::Stack::new();
    stack.add_named(&tiles, Some("tiles"));
    panel.append(&stack);
    let options = gtk::Grid::builder()
        .column_homogeneous(true)
        .column_spacing(6)
        .build();
    panel.append(&options);
    let initial = draft.borrow().sheet.look;
    let mut checks = vec![];
    for (i, (title, on)) in [
        ("Encabezado", initial.header),
        ("Filas alternas", initial.stripes),
        ("Primera columna", initial.first),
        ("Fila de totales", initial.total),
        ("Fondos de celda", initial.keep_colors),
    ]
    .into_iter()
    .enumerate()
    {
        let check = if i == 4 {
            keep.clone()
        } else {
            gtk::CheckButton::with_label(tr(title))
        };
        check.set_active(on);
        let obj = draft.clone();
        let area = view.downgrade();
        check.connect_toggled(move |b| {
            let look = &mut obj.borrow_mut().sheet.look;
            let v = b.is_active();
            match i {
                0 => look.header = v,
                1 => look.stripes = v,
                2 => look.first = v,
                3 => look.total = v,
                _ => look.keep_colors = v,
            }
            if let Some(a) = area.upgrade() {
                a.queue_draw()
            }
        });
        options.attach(&check, i as i32 % 2, i as i32 / 2, 1, 1);
        checks.push(check);
    }
    let mut group = None;
    let mut buttons = Vec::new();
    for (i, theme) in THEMES.iter().enumerate() {
        let look = Look::new(i as u8);
        let b = gtk::ToggleButton::builder()
            .css_classes(["flat", "sample-tile"])
            .build();
        let tile = Row::new(Vertical, 4);
        tile.append(&miniature(style.clone(), look));
        tile.append(&Label::new(Some(tr(theme.name))));
        b.set_child(Some(&tile));
        b.update_property(&[gtk::accessible::Property::Label(tr(theme.name))]);
        b.set_group(group.as_ref());
        group.get_or_insert_with(|| b.clone());
        b.set_active(initial.colors.is_none() && initial.preset == i as u8);
        buttons.push(b.downgrade());
        let obj = draft.clone();
        let area = view.downgrade();
        let checks = checks.clone();
        b.connect_clicked(move |b| {
            let mut look = look;
            if i != 0 {
                look.keep_colors = obj.borrow().sheet.look.keep_colors;
            }
            b.set_active(true);
            obj.borrow_mut().sheet.look = look;
            for (check, v) in checks.iter().zip([
                look.header,
                look.stripes,
                look.first,
                look.total,
                look.keep_colors,
            ]) {
                check.set_active(v)
            }
            if let Some(a) = area.upgrade() {
                a.queue_draw()
            }
        });
        tiles.attach(&b, i as i32 % 3, i as i32 / 3, 1, 1);
    }
    let custom = Customizer {
        style,
        draft,
        view: view.downgrade(),
        stack: stack.downgrade(),
        saved,
        checks: checks.iter().map(|c| c.downgrade()).collect(),
        buttons,
    };
    let actions = Rc::new(custom).build(&stack);
    panel.insert_child_after(&actions, Some(&stack));
    panel
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legacy_and_overrides() {
        let d = Deck::default();
        let original: sheet::Style = serde_json::from_str("{}").unwrap();
        assert!(original.look.original());
        assert_eq!(original.look.paint(&d, 0, 0, 4, "").bg, "accent");
        for id in 0..THEMES.len() {
            let mut look = Look::new(id as u8);
            assert_eq!(look.paint(&d, 1, 0, 4, "#abcdef").bg, "#abcdef");
            look.keep_colors = false;
            assert_ne!(look.paint(&d, 1, 0, 4, "#abcdef").bg, "#abcdef");
            look.first = false;
            look.total = true;
            look.stripes = true;
            assert_ne!(
                look.paint(&d, 1, 1, 4, "").bg,
                look.paint(&d, 2, 1, 4, "").bg
            );
            assert!(look.paint(&d, 3, 1, 4, "").bold);
            assert!(!look.paint(&d, 3, 1, 5, "").bold);
        }
    }
    #[test]
    fn named_style_follows_theme_and_keeps_manual_overrides() {
        let mut d = Deck::default();
        let mut look = Look {
            colors: Some([None, Some([12, 34, 56]), None, None, None]),
            stripes: true,
            total: true,
            first: true,
            ..Look::default()
        };
        let original = look.swatch(&d, 0);
        d.table_styles.insert("Empresa".to_string(), look);
        d.slides[0].local = Some(d.brand());
        d.palette[2] = "#b12367".into();
        assert_eq!(look.paint(&d, 0, 0, 5, "").bg, "#b12367");
        assert_eq!(look.paint(&d, 1, 1, 5, "").bg, "#0c2238");
        assert_eq!(look.paint(&d, 2, 1, 5, "").bg, look.swatch(&d, 2));
        assert_eq!(look.paint(&d, 1, 0, 5, "").bg, look.swatch(&d, 3));
        assert_eq!(look.paint(&d, 4, 0, 5, "").bg, look.swatch(&d, 4));
        let local = d.local_style(0).unwrap();
        assert_eq!(local.table_styles["Empresa"].swatch(&local, 0), original);
        look.colors.as_mut().unwrap()[1] = None;
        assert_ne!(look.swatch(&d, 1), d.table_styles["Empresa"].swatch(&d, 1));
        let file = std::env::temp_dir().join(format!("{}.mslide", glib::uuid_string_random()));
        fs::write(&file, files::native(&d).unwrap()).unwrap();
        let back = office::read(&file).unwrap();
        fs::remove_file(file).unwrap();
        assert_eq!(back.table_styles, d.table_styles);
        assert_eq!(back.style_only().table_styles, d.table_styles);
    }
    #[test]
    fn ink_follows_role_or_actual_background() {
        let d = Deck::default();
        let mut look = Look::new(8).customized(&d);
        look.header = true;
        look.total = true;
        look.stripes = true;
        look.first = true;
        assert_eq!(look.paint(&d, 1, 1, 5, "").bg, "#302d42");
        assert_eq!(look.paint(&d, 1, 1, 5, "#ffffff").ink, "#000000");
        let inks = std::array::from_fn(|i| Some([255, i as u8, 44]));
        look.inks = Some(inks);
        for (i, (r, k)) in [(0, 0), (1, 1), (2, 1), (1, 0), (4, 0)]
            .into_iter()
            .enumerate()
        {
            assert_eq!(
                look.paint(&d, r, k, 5, "#101010").ink,
                format!("#ff{i:02x}2c")
            );
        }
        look.inks = None;
        assert_eq!(look.paint(&d, 1, 1, 5, "#ffffff").ink, "#000000");
        assert_eq!(Look::default().paint(&d, 1, 1, 4, "#000000").ink, "#FFFFFF");
    }
    #[test]
    fn styled_table_files() {
        let mut d = Deck::default();
        let mut o = Obj::new("table", 0., 0., 600., 240.);
        o.text = "A\tB\nQ1\t34\nQ2\t41".into();
        o.sheet.look = Look::new(7).customized(&d);
        o.sheet.look.inks = Some([Some([31, 90, 133]); 5]);
        d.table_styles.insert("Tinta".into(), o.sheet.look);
        d.slides[0].objects = vec![o];
        let dir = std::env::temp_dir().join(glib::uuid_string_random().as_str());
        fs::create_dir(&dir).unwrap();
        let native = dir.join("test.mslide");
        fs::write(&native, files::native(&d).unwrap()).unwrap();
        assert_eq!(office::read(&native).unwrap(), d);
        for od in [false, true] {
            let file = dir.join(if od { "test.odp" } else { "test.pptx" });
            office::write(&d, &file, od).unwrap();
            use std::io::Read;
            let mut zip = zip::ZipArchive::new(fs::File::open(&file).unwrap()).unwrap();
            let mut xml = String::new();
            zip.by_name(if od {
                "content.xml"
            } else {
                "ppt/slides/slide1.xml"
            })
            .unwrap()
            .read_to_string(&mut xml)
            .unwrap();
            assert!(xml.to_lowercase().contains("1f5a85"));
            let back = office::read(&file).unwrap();
            let obj = &back.slides[0].objects[0];
            assert_eq!(obj.text, d.slides[0].objects[0].text);
            assert!(
                obj.cells
                    .iter()
                    .any(|v| v.3.eq_ignore_ascii_case("#84e3dd")),
                "{:?}",
                obj.cells
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
