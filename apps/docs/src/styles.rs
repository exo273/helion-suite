use super::*;
use std::collections::{BTreeMap, HashMap};

pub type Styles = BTreeMap<String, Style>;
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Style {
    pub name: String,
    pub parent: String,
    pub character: bool,
    pub family: Option<String>,
    pub size: Option<f64>,
    pub ink: Option<u32>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub level: Option<u8>,
    pub after: Option<f64>,
}
impl Style {
    fn inherit(&mut self, parent: &Self) {
        macro_rules! fill{($($key:ident),*)=>{$(if self.$key.is_none(){self.$key=parent.$key.clone();})*}}
        fill!(family, size, ink, bold, italic, underline, level, after);
    }
    pub fn apply(&self, f: &mut Font) {
        macro_rules! put{($($key:ident),*)=>{$(if let Some(v)=&self.$key{f.$key=v.clone();})*}}
        put!(family, size, ink, bold, italic, underline);
    }
    pub fn font(&self) -> Font {
        let mut f = Font::default();
        self.apply(&mut f);
        f
    }
}
pub fn resolve(map: &Styles, id: &str) -> Style {
    let mut out = map.get(id).cloned().unwrap_or_default();
    let mut next = out.parent.clone();
    for _ in 0..map.len() {
        let Some(parent) = map.get(&next) else { break };
        if parent.character != out.character {
            break;
        }
        out.inherit(parent);
        next = parent.parent.clone();
    }
    out
}
pub fn defaults() -> Styles {
    let mut out = Styles::new();
    out.insert(
        "Normal".into(),
        Style {
            name: "Normal".into(),
            after: Some(6.),
            ..Default::default()
        },
    );
    for n in 1..=9 {
        out.insert(
            format!("Heading{n}"),
            Style {
                name: format!("Título {n}"),
                parent: "Normal".into(),
                family: Some("Liberation Sans".into()),
                size: Some(match n {
                    1 => 25.,
                    2 => 18.,
                    _ => 14.,
                }),
                bold: Some(true),
                ink: Some(if n == 1 { 0x163766 } else { 0x215abd }),
                level: Some(n),
                after: Some(8.),
                ..Default::default()
            },
        );
    }
    out.insert(
        "Emphasis".into(),
        Style {
            name: "Énfasis".into(),
            character: true,
            italic: Some(true),
            ..Default::default()
        },
    );
    out
}
fn rebase(f: &mut Font, old: &Font, new: &Font) {
    macro_rules! update{($($key:ident),*)=>{$(if f.$key==old.$key{f.$key=new.$key.clone();})*}}
    update!(family, size, ink, bold, italic, underline);
}

impl Para {
    pub fn marker_width(&self) -> f64 {
        (self.font.size * (1.2 + 0.9 * self.depth as f64)).max(18.)
    }
    pub fn list_indent(&self) -> f64 {
        self.marker_width() + self.depth as f64 * 18.
    }
    pub fn num_id(&self) -> u64 {
        if self.list == 1 {
            1
        } else {
            2 + self.series as u64
        }
    }
}
impl Doc {
    pub fn markers(&self) -> Vec<String> {
        let mut groups = HashMap::<u32, [usize; 9]>::new();
        self.paras
            .iter()
            .map(|p| {
                let n = p.depth as usize;
                match p.list {
                    1 => ["•", "◦", "▪"][n % 3].into(),
                    2 => {
                        let counters = groups.entry(p.series).or_default();
                        for x in &mut counters[..n] {
                            *x = (*x).max(1);
                        }
                        counters[n] += 1;
                        counters[n + 1..].fill(0);
                        counters[..=n]
                            .iter()
                            .map(usize::to_string)
                            .collect::<Vec<_>>()
                            .join(".")
                    }
                    _ => String::new(),
                }
            })
            .collect()
    }
    // Recompute only inherited properties. Local emphasis, links and highlighting survive changes.
    fn restyle(&mut self, old: &Styles, selection: Option<(usize, usize, &str)>) {
        let mut offset = 0;
        let mut spans = Vec::new();
        for (i, line) in self.text.split('\n').enumerate() {
            let p = &mut self.paras[i];
            let before = resolve(old, &p.style_id);
            let selected = selection.is_some_and(|(a, b, _)| i >= a && i <= b);
            let old_font = p.font.clone();
            if let Some((_, _, id)) = selection.filter(|_| selected) {
                p.style_id = id.into();
            }
            let after = resolve(&self.styles, &p.style_id);
            if selected || before != after {
                p.font = after.font();
                if selected || before.level != after.level {
                    p.level = after.level.unwrap_or(0);
                    p.keep_next = p.level > 0;
                    p.before = if p.level > 0 { 8. } else { 0. };
                }
                if selected || before.after != after.after {
                    p.after = after.after.unwrap_or(6.);
                }
            }
            let new_font = p.font.clone();
            let end = (offset + line.len() + 1).min(self.text.len());
            for (range, f) in self.runs(offset..end) {
                let mut a = old_font.clone();
                let mut b = new_font.clone();
                if !f.character.is_empty() {
                    resolve(old, &f.character).apply(&mut a);
                    resolve(&self.styles, &f.character).apply(&mut b);
                }
                let mut style = f.clone();
                rebase(&mut style, &a, &b);
                spans.push(Span { range, style });
            }
            offset = end;
        }
        self.spans = spans;
    }
}
impl State {
    pub fn define(&mut self, id: &str, style: Style) {
        let d = self.doc();
        let old = d.styles.clone();
        d.styles.insert(id.into(), style);
        d.restyle(&old, None);
        self.pending = None;
    }
    pub fn apply_style(&mut self, id: &str) {
        let style = resolve(&self.doc.styles, id);
        if style.character {
            self.format(|f| {
                f.character = id.into();
                style.apply(f)
            });
        } else {
            let r = self.selection();
            let a = self.doc.index(r.start);
            let b = self.doc.index(if r.is_empty() {
                r.end
            } else {
                self.doc.prev(r.end)
            });
            let old = self.doc.styles.clone();
            self.doc().restyle(&old, Some((a, b, id)));
            self.pending = Some(style.font());
        }
    }
    pub fn list_depth(&mut self, increase: bool) {
        self.paras(|p| {
            if p.list != 0 {
                p.depth = if increase {
                    (p.depth + 1).min(8)
                } else {
                    p.depth.saturating_sub(1)
                }
            }
        });
    }
    pub fn sequence(&mut self, restart: bool) {
        let a = self.doc.index(self.selection().start);
        let series = if restart {
            self.doc
                .paras
                .iter()
                .map(|p| p.series)
                .max()
                .unwrap_or(0)
                .saturating_add(1)
        } else {
            self.doc.paras[..a]
                .iter()
                .rev()
                .find(|p| p.list == 2)
                .map_or(0, |p| p.series)
        };
        let prev = self.doc.paras[a].series;
        for (j, p) in self.doc().paras[a..].iter_mut().enumerate() {
            if j > 0 && (p.list != 2 || p.series != prev) {
                break;
            }
            p.list = 2;
            p.series = series;
            if j == 0 && restart {
                p.depth = 0;
            }
        }
    }
}

fn field(b: &Row, name: &str, control: &impl IsA<gtk::Widget>) {
    let row = Row::new(Horizontal, 12);
    let key = label(name, "heading");
    key.set_width_chars(15);
    row.append(&key);
    control.set_hexpand(true);
    row.append(control);
    b.append(&row);
}
fn name_entry(value: &str, hint: &str) -> gtk::Entry {
    gtk::Entry::builder()
        .text(value)
        .placeholder_text(tr(hint))
        .max_length(100)
        .build()
}
fn valid_parent(map: &Styles, current: &str, mut id: String) -> bool {
    for _ in 0..=map.len() {
        if id.is_empty() {
            return true;
        }
        if id == current {
            return false;
        }
        let Some(s) = map.get(&id) else { return false };
        id = s.parent.clone();
    }
    false
}

impl Ui {
    pub fn lists_dialog(self: &Rc<Self>) {
        let (w, b) = self.dialog("Lista multinivel");
        w.set_default_size(490, -1);
        let current = {
            let e = self.e.borrow();
            e.now.doc.paras[e.now.doc.index(e.now.pos)].list
        };
        let preview = Row::new(Horizontal, 8);
        for (k, text) in [
            (
                2,
                "1    Título\n    1.1   Subtítulo\n    1.2   Subtítulo\n2    Título",
            ),
            (
                1,
                "•    Elemento\n    ◦    Subnivel\n    ◦    Subnivel\n•    Elemento",
            ),
        ] {
            let win = w.downgrade();
            let btn = button(self, text, "", move |u| {
                u.change(false, |s| s.paras(|p| p.list = k));
                if let Some(w) = win.upgrade() {
                    w.close()
                }
            });
            btn.set_child(Some(&label(text, "body")));
            btn.add_css_class("tile");
            if current == k {
                btn.add_css_class("chosen");
            }
            btn.set_hexpand(true);
            preview.append(&btn);
        }
        b.append(&preview);
        let actions = picker::grid();
        b.append(&actions);
        for (i, name) in [
            "Aumentar nivel    ·    Tab",
            "Disminuir nivel    ·    Mayús+Tab",
            "Reiniciar en 1",
            "Continuar lista anterior",
            "Quitar lista",
        ]
        .into_iter()
        .enumerate()
        {
            let win = w.downgrade();
            let action = button(self, name, "", move |u| {
                u.change(false, |s| match i {
                    0 | 1 => s.list_depth(i == 0),
                    2 | 3 => s.sequence(i == 2),
                    _ => s.paras(|p| {
                        p.list = 0;
                        p.depth = 0;
                        p.series = 0;
                    }),
                });
                if let Some(w) = win.upgrade() {
                    w.close()
                }
            });
            let caption = tr(name).replace("    ·    ", "\n");
            picker::card_caption(&action, &caption, false, false, move |c, w, _| {
                for j in 0..3 {
                    let shift = if (i == 0 && j == 1) || (i == 1 && j != 1) {
                        14.
                    } else {
                        0.
                    };
                    if i != 4 {
                        c.set_source_rgb(0.28, 0.56, 0.93);
                        c.set_font_size(12.);
                        c.move_to(w / 2. - 37. + shift, 16. + 15. * j as f64);
                        let _ = c.show_text(&format!("{}.", j + if i == 3 { 4 } else { 1 }));
                    }
                    picker::rect(
                        c,
                        w / 2. - 20. + shift,
                        10. + 15. * j as f64,
                        52. - shift,
                        4.,
                        j == 1,
                    );
                }
            });
            if i == 4 {
                b.append(&action)
            } else {
                actions.attach(&action, i as i32 % 2, i as i32 / 2, 1, 1)
            }
        }
        w.present();
    }
    pub fn styles_dialog(self: &Rc<Self>) {
        let (w, b) = self.dialog("Estilos del documento");
        let (paragraph, character_id) = {
            let e = self.e.borrow();
            (
                e.now.doc.paras[e.now.doc.index(e.now.pos)].style_id.clone(),
                e.now.font().character,
            )
        };
        let d = self.e.borrow().now.doc.clone();
        let stack = gtk::Stack::new();
        let tabs = gtk::StackSwitcher::builder()
            .stack(&stack)
            .halign(gtk::Align::Center)
            .build();
        b.append(&tabs);
        b.append(&stack);
        for (character, title) in [(false, "Párrafo"), (true, "Carácter")] {
            let panel = Row::new(Vertical, 8);
            let items = picker::grid();
            let mut styles = d
                .styles
                .iter()
                .filter(|(_, s)| s.character == character)
                .collect::<Vec<_>>();
            styles.sort_by_key(|(id, _)| match id.as_str() {
                "Normal" => 0,
                "HelionHeadings" | "MeridianHeadings" => 1,
                "Heading1" | "Heading2" | "Heading3" => 2,
                v if v.starts_with("Heading") => 4,
                _ => 3,
            });
            for (i, (id, def)) in styles.into_iter().enumerate() {
                let line = Row::new(Horizontal, 5);
                let weak = w.downgrade();
                let sid = id.clone();
                let pick = button(self, &def.name, "", move |u| {
                    u.change(false, |s| s.apply_style(&sid));
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                });
                let font = resolve(&d.styles, id).font();
                let preview = label("", "body");
                preview.set_ellipsize(gtk::pango::EllipsizeMode::End);
                preview.set_max_width_chars(12);
                pick.set_tooltip_text(Some(&def.name));
                pick.set_height_request(56);
                preview.set_markup(&format!(r##"<span font_family="{}" size="{}" weight="{}" style="{}" foreground="#{:06x}">{}</span>"##,
                    glib::markup_escape_text(&font.family),(font.size.clamp(10.,21.)*1024.) as i32,if font.bold{"bold"}else{"normal"},if font.italic{"italic"}else{"normal"},font.ink,glib::markup_escape_text(&def.name)));
                pick.set_child(Some(&preview));
                pick.set_hexpand(true);
                pick.add_css_class("style-preview");
                picker::mark(
                    &pick,
                    id == if character { &character_id } else { &paragraph },
                );
                let weak = w.downgrade();
                let sid = id.clone();
                let edit = button(self, "Editar estilo", "document-edit-symbolic", move |u| {
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                    u.edit_style(Some(sid.clone()), character);
                });
                line.append(&pick);
                line.append(&edit);
                items.attach(&line, i as i32 % 2, i as i32 / 2, 1, 1)
            }
            panel.append(
                &ScrolledWindow::builder()
                    .min_content_width(560)
                    .min_content_height(330)
                    .child(&items)
                    .build(),
            );
            let weak = w.downgrade();
            let new = button(self, "+ Crear estilo", "", move |u| {
                if let Some(w) = weak.upgrade() {
                    w.close()
                }
                u.edit_style(None, character);
            });
            new.remove_css_class("flat");
            new.add_css_class("suggested-action");
            panel.append(&new);
            stack.add_titled(&panel, Some(title), title);
        }
        w.present()
    }
    pub(crate) fn edit_style(self: &Rc<Self>, id: Option<String>, character: bool) {
        let (w, b) = self.dialog(if character {
            "Estilo de carácter"
        } else {
            "Estilo de párrafo"
        });
        let map = self.e.borrow().now.doc.styles.clone();
        let new = id.is_none();
        let id =
            id.unwrap_or_else(|| format!("Helion{}", glib::uuid_string_random().replace('-', "")));
        let def = map.get(&id).cloned().unwrap_or_else(|| Style {
            character,
            parent: if character {
                String::new()
            } else {
                "Normal".into()
            },
            ..Default::default()
        });
        let name = name_entry(&def.name, "Nombre del estilo");
        field(&b, "Nombre", &name);
        let mut ids = vec![String::new()];
        let mut names = vec![tr("Sin base")];
        for (key, s) in &map {
            if s.character == character && valid_parent(&map, &id, key.clone()) {
                ids.push(key.clone());
                names.push(&s.name);
            }
        }
        let parent = gtk::DropDown::from_strings(&names);
        parent.set_selected(ids.iter().position(|v| v == &def.parent).unwrap_or(0) as u32);
        field(&b, "Basado en", &parent);
        let family = name_entry(def.family.as_deref().unwrap_or(""), "Heredar fuente");
        field(&b, "Fuente", &family);
        let size = name_entry(
            &def.size.map(|x| x.to_string()).unwrap_or_default(),
            "Heredar tamaño",
        );
        field(&b, "Tamaño (pt)", &size);
        let ink = name_entry(
            &def.ink.map(|x| format!("#{x:06X}")).unwrap_or_default(),
            "Heredar color",
        );
        let row = Row::new(Horizontal, 4);
        row.append(&ink);
        let color = gtk::ColorDialogButton::new(Some(
            gtk::ColorDialog::builder().with_alpha(false).build(),
        ));
        let f = resolve(&map, &id).font();
        color.set_rgba(&gdk::RGBA::new(
            ((f.ink >> 16) & 255) as f32 / 255.,
            ((f.ink >> 8) & 255) as f32 / 255.,
            (f.ink & 255) as f32 / 255.,
            1.,
        ));
        let entry = ink.clone();
        color.connect_rgba_notify(move |c| {
            let v = c.rgba();
            entry.set_text(&format!(
                "#{:02X}{:02X}{:02X}",
                (v.red() * 255.).round() as u8,
                (v.green() * 255.).round() as u8,
                (v.blue() * 255.).round() as u8
            ));
        });
        row.append(&color);
        field(&b, "Color", &row);
        let [bold, italic, underline] = [
            ("Negrita", def.bold),
            ("Cursiva", def.italic),
            ("Subrayado", def.underline),
        ]
        .map(|(title, v)| {
            let pick = gtk::DropDown::from_strings(&["Heredar", "Sí", "No"].map(tr));
            pick.set_selected(match v {
                None => 0,
                Some(true) => 1,
                Some(false) => 2,
            });
            let group = Row::new(Horizontal, 0);
            group.add_css_class("linked");
            group.set_homogeneous(true);
            let mut first = None;
            for (i, choice) in ["Heredar", "Sí", "No"].iter().enumerate() {
                let opt = gtk::ToggleButton::with_label(tr(choice));
                opt.set_group(first.as_ref());
                if i == 0 {
                    first = Some(opt.clone())
                }
                opt.set_active(pick.selected() == i as u32);
                let m = pick.clone();
                opt.connect_toggled(move |o| {
                    if o.is_active() {
                        m.set_selected(i as u32)
                    }
                });
                group.append(&opt);
            }
            field(&b, title, &group);
            pick
        });
        let after = name_entry(
            &def.after.map(|x| x.to_string()).unwrap_or_default(),
            "Heredar espaciado",
        );
        if !character {
            field(&b, "Después (pt)", &after);
        }
        let status = label("Los campos vacíos heredan el estilo base.", "dim-label");
        b.append(&status);
        self.apply(&w, &b, move |u| {
            let title = name.text().trim().to_string();
            if title.is_empty()
                || map.iter().any(|(k, v)| {
                    *k != id && v.character == character && v.name.eq_ignore_ascii_case(&title)
                })
            {
                status.set_text(tr("Usa un nombre único."));
                return false;
            }
            let value = |e: &gtk::Entry, min: f64, max: f64| -> Option<Option<f64>> {
                if e.text().trim().is_empty() {
                    return Some(None);
                }
                let v = e.text().replace(',', ".").parse::<f64>().ok()?;
                (min..=max)
                    .contains(&v)
                    .then_some(Some((v * 2.).round() / 2.))
            };
            let (Some(size), Some(after)) = (value(&size, 4., 180.), value(&after, 0., 200.))
            else {
                status.set_text(tr("Tamaño de 4 a 180 pt y espacio de 0 a 200 pt."));
                return false;
            };
            let c = ink.text();
            let c = c.trim().trim_start_matches('#');
            let ink = if c.is_empty() {
                None
            } else if c.len() == 6
                && let Ok(v) = u32::from_str_radix(c, 16)
            {
                Some(v)
            } else {
                status.set_text(tr("Elige un color o escribe #RRGGBB."));
                return false;
            };
            let flag = |pick: &gtk::DropDown| match pick.selected() {
                1 => Some(true),
                2 => Some(false),
                _ => None,
            };
            let style = Style {
                name: title,
                character,
                parent: ids[parent.selected() as usize].clone(),
                family: (!family.text().trim().is_empty()).then(|| family.text().trim().into()),
                size,
                ink,
                bold: flag(&bold),
                italic: flag(&italic),
                underline: flag(&underline),
                after,
                level: def.level,
            };
            u.change(false, |s| {
                s.define(&id, style);
                if new {
                    s.apply_style(&id);
                }
            });
            true
        });
    }
}
