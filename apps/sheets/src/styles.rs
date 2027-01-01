use super::*;
use crate::tools::{apply, dialog, dropdown};
use gtk::cairo::{Context, LinearGradient};
use ironcalc::base::{
    cf_types::{CfRuleInput as Rule, Cfvo, ColorScaleThreshold, ValueOperator},
    types::{Color, Dxf, Fill},
};
pub fn rgb(s: &str) -> (f64, f64, f64) {
    let n = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or_default();
    let part = |shift: u32| ((n >> shift) & 255) as f64 / 255.;
    (part(16), part(8), part(0))
}
pub fn contrast(s: &str) -> &'static str {
    let (r, g, b) = rgb(s);
    if 0.299 * r + 0.587 * g + 0.114 * b > 0.55 {
        "#172333"
    } else {
        "#ffffff"
    }
}
pub fn bar(
    cr: &Context,
    (x, y, w, h): (f64, f64, f64, f64),
    tone: &str,
    gradient: bool,
    negative: bool,
) {
    if w <= 0. || h <= 0. {
        return;
    }
    let (r, g, b) = rgb(tone);
    let f = if negative { x + w } else { x };
    let t = if negative { x } else { x + w };
    let grad = LinearGradient::new(f, y, t, y);
    grad.add_color_stop_rgba(0., r, g, b, 0.65);
    grad.add_color_stop_rgba(1., r, g, b, if gradient { 0.14 } else { 0.65 });
    let _ = cr.set_source(&grad);
    cr.rectangle(x, y, w, h);
    let _ = cr.fill();
}
// Same header, paper, band and ink colors as Helion Slides.
const THEMES: [(&str, [&str; 4]); 9] = [
    ("Helion", ["#00785E", "#FFFFFF", "#E0F6ED", "#123B33"]),
    ("Nord", ["#21436B", "#FFFFFF", "#EDF4FD", "#162F4D"]),
    ("Salvia", ["#14675B", "#FAFFFC", "#E1F4EB", "#123D35"]),
    ("Lino", ["#F0E6D7", "#FFFCF6", "#F7F2EB", "#44352B"]),
    ("Coral", ["#AE402C", "#FFFFFF", "#FFF0E9", "#58281D"]),
    ("Iris", ["#5F479D", "#FFFEFF", "#F3EFFF", "#392966"]),
    ("Grafito", ["#252A33", "#FFFFFF", "#F2F3F5", "#1F232A"]),
    ("Boreal", ["#84E3DD", "#142338", "#1F354C", "#EAF6FF"]),
    ("Eclipse", ["#39344D", "#211F30", "#302D42", "#FAF7FF"]),
];
fn paint(
    theme: usize,
    flags: [bool; 4],
    i: i32,
    j: i32,
    h: i32,
) -> (&'static str, &'static str, bool) {
    let [head, paper, band, ink] = THEMES[theme].1;
    if flags[0] && i == 0 || flags[3] && i == h - 1 {
        return (head, contrast(head), true);
    }
    let first = flags[2] && j == 0;
    (
        if first || flags[1] && i % 2 == 0 {
            band
        } else {
            paper
        },
        ink,
        first,
    )
}
pub fn style_table(m: &mut Book, a: &Area, theme: usize, flags: [bool; 4]) -> Res<()> {
    check(a)?;
    let mut styles = vec![];
    for i in 0..a.height {
        let mut row = vec![];
        for j in 0..a.width {
            let mut st = m.get_cell_style(a.sheet, a.row + i, a.column + j)?;
            let (bg, fg, bold) = paint(theme, flags, i, j, a.height);
            st.fill.color = Color::Rgb(bg.into());
            st.font.color = Color::Rgb(fg.into());
            st.font.b = bold;
            row.push(st)
        }
        styles.push(row)
    }
    m.set_selected_cell(a.row, a.column)?;
    m.set_selected_range(
        a.row,
        a.column,
        a.row + a.height - 1,
        a.column + a.width - 1,
    )?;
    m.on_paste_styles(&styles)
}
pub fn tile(
    name: &str,
    w: i32,
    h: i32,
    draw: impl Fn(&Context, f64, f64) + 'static,
) -> gtk::ToggleButton {
    let b = gtk::ToggleButton::new();
    b.update_property(&[gtk::accessible::Property::Label(tr(name))]);
    let body = Row::new(Vertical, 4);
    let area = DrawingArea::builder()
        .content_width(w)
        .content_height(h)
        .build();
    crate::charts::follow_theme(&area);
    area.set_draw_func(move |_, c, w, h| draw(c, w as f64, h as f64));
    body.append(&area);
    body.append(&Label::new(Some(tr(name))));
    b.set_child(Some(&body));
    b.add_css_class("sample");
    b
}
pub fn group(buttons: &[gtk::ToggleButton], selected: usize) {
    for b in buttons.iter().skip(1) {
        b.set_group(Some(&buttons[0]))
    }
    buttons[selected].set_active(true)
}
pub fn choice(buttons: &[gtk::ToggleButton]) -> usize {
    buttons.iter().position(|b| b.is_active()).unwrap_or(0)
}
pub fn range(a: &Area) -> String {
    format!(
        "{}:{}",
        addr(a.row, a.column),
        addr(a.row + a.height - 1, a.column + a.width - 1)
    )
}
const COLORS: [&str; 4] = ["#20AB82", "#3689DF", "#9A6BE3", "#E46C45"];
pub(crate) fn rule(i: usize, tone: usize, threshold: &str) -> Res<Rule> {
    let color = |s: &str| Color::Rgb(s.to_string());
    let format = Dxf {
        fill: Some(Fill {
            color: color(COLORS[tone]),
        }),
        ..Default::default()
    };
    Ok(match i {
        0 => Rule::DataBar {
            min: None,
            max: None,
            positive_color: color(COLORS[tone]),
            negative_color: color("#E85959"),
            is_gradient: true,
            show_value: true,
        },
        1 | 2 => {
            let colors = if i == 1 {
                ["#EF706C", "#FFE196", "#49BF94"]
            } else {
                ["#ECF6FF", "#98C9F9", "#2663B9"]
            };
            Rule::ColorScale {
                thresholds: [Cfvo::Min, Cfvo::Percent(50.), Cfvo::Max]
                    .into_iter()
                    .zip(colors)
                    .map(|(cfvo, s)| ColorScaleThreshold {
                        cfvo,
                        color: color(s),
                    })
                    .collect(),
            }
        }
        3 | 4 => {
            let n = threshold
                .trim()
                .replace(',', ".")
                .parse::<f64>()
                .ok()
                .filter(|n| n.is_finite())
                .ok_or("Escribe un límite numérico")?;
            Rule::CellIs {
                operator: if i == 3 {
                    ValueOperator::GreaterThan
                } else {
                    ValueOperator::LessThan
                },
                formula: n.to_string(),
                formula2: None,
                format,
                stop_if_true: false,
            }
        }
        _ => Rule::DuplicateValues {
            format,
            stop_if_true: false,
        },
    })
}
pub fn conditional_rule(m: &mut Book, a: &Area, rule: Option<Rule>) -> Res<()> {
    check(a)?;
    let span = range(a);
    let s = a.sheet;
    let mut rule = rule;
    // The rule editor produces an invariant number, but IronCalc parses user input.
    if let Some(Rule::CellIs { formula, .. }) = rule.as_mut()
        && m.get_locale() == "es"
        && formula.parse::<f64>().is_ok()
    {
        *formula = formula.replace('.', ",");
    }
    let existing = m.get_conditional_formatting_list(s)?.into_iter().find(|r| {
        r.range.replace('$', "") == span
            || a.width == 1 && a.height == 1 && r.range == addr(a.row, a.column)
    });
    match (existing, rule) {
        (Some(r), Some(v)) => m.update_conditional_formatting(s, r.index as u32, &span, v)?,
        (None, Some(v)) => m.add_conditional_formatting(s, &span, v)?,
        (Some(r), None) => m.delete_conditional_formatting(s, r.index as u32)?,
        _ => return Err("Selecciona el rango exacto de la regla".into()),
    }
    m.evaluate();
    Ok(())
}
impl Ui {
    pub fn table_gallery(self: &Rc<Self>) {
        let Some(block) = self.table() else { return };
        let a = block.range(self.sheet.get());
        let (d, b) = dialog(self, "Estilos de tabla");
        b.append(&label(&range(&a)));
        let box_flags = Row::new(Horizontal, 8);
        let flags = ["Encabezado", "Bandas", "Primera columna", "Totales"].map(|n| {
            let c = gtk::CheckButton::with_label(tr(n));
            box_flags.append(&c);
            c
        });
        flags[0].set_active(true);
        flags[1].set_active(true);
        let grid = gtk::Grid::builder()
            .row_spacing(7)
            .column_spacing(7)
            .column_homogeneous(true)
            .build();
        b.append(&grid);
        b.append(&box_flags);
        let mut tiles = vec![];
        for (i, (name, _)) in THEMES.iter().enumerate() {
            let options = flags.clone();
            let t = tile(name, 130, 65, move |cr, w, h| {
                for r in 0..5 {
                    for c in 0..3 {
                        let (bg, fg, _) =
                            paint(i, options.each_ref().map(|b| b.is_active()), r, c, 5);
                        let x = c as f64 * w / 3.;
                        let y = r as f64 * h / 5.;
                        grid::color(cr, bg);
                        cr.rectangle(x, y, w / 3. - 1., h / 5. - 1.);
                        let _ = cr.fill();
                        grid::color(cr, fg);
                        cr.rectangle(
                            x + 5.,
                            y + h / 10. - 1.,
                            if c == 0 { w * 0.19 } else { w * 0.12 },
                            2.,
                        );
                        let _ = cr.fill();
                    }
                }
            });
            grid.attach(&t, i as i32 % 3, i as i32 / 3, 1, 1);
            tiles.push(t)
        }
        group(&tiles, 0);
        for f in &flags {
            let weak = grid.downgrade();
            f.connect_toggled(move |_| {
                if let Some(g) = weak.upgrade() {
                    for t in g.observe_children().iter::<gtk::Widget>().flatten() {
                        if let Some(a) = t.first_child().and_then(|w| w.first_child()) {
                            a.queue_draw()
                        }
                    }
                }
            });
        }
        let u = self.clone();
        apply(&d, &b, "Aplicar estilo", move || {
            style_table(
                &mut u.book.borrow_mut(),
                &a,
                choice(&tiles),
                flags.each_ref().map(|b| b.is_active()),
            )?;
            u.changed(1);
            Ok(())
        })
    }
    pub fn changed(&self, ops: usize) {
        self.book.borrow_mut().record(ops);
        self.modified();
        self.refresh()
    }
    pub fn conditional(self: &Rc<Self>) {
        let a = self.area();
        let (d, b) = dialog(self, "Formato condicional");
        b.append(&label(&format!(
            "{}   {}   ·   {}",
            tr("Rango"), range(&a), tr("Una regla por selección")
        )));
        let grid = gtk::Grid::builder()
            .row_spacing(6)
            .column_spacing(6)
            .column_homogeneous(true)
            .build();
        b.append(&grid);
        let mut tiles = vec![];
        let tone = dropdown(&["Verde", "Azul", "Violeta", "Coral"].map(tr));
        let threshold = Entry::builder()
            .placeholder_text(tr("Valor de comparación"))
            .visible(false)
            .build();
        for (i, name) in [
            "Barras de datos",
            "Semáforo",
            "Escala azul",
            "Mayor que",
            "Menor que",
            "Duplicados",
        ]
        .iter()
        .enumerate()
        {
            let t = tone.clone();
            let f = tile(name, 122, 54, move |cr, w, h| {
                let accent = COLORS[t.selected() as usize];
                for (j, v) in [0.25, 0.64, 0.93].iter().enumerate() {
                    let y = j as f64 * h / 3.;
                    let color = match i {
                        1 => ["#EF706C", "#FFE196", "#49BF94"][j],
                        2 => ["#ECF6FF", "#98C9F9", "#2663B9"][j],
                        3 if j > 0 => accent,
                        4 if j == 0 => accent,
                        5 if j != 1 => accent,
                        _ => "#e8edf3",
                    };
                    grid::color(cr, color);
                    cr.rectangle(0., y, w, h / 3. - 2.);
                    let _ = cr.fill();
                    if i == 0 {
                        bar(cr, (2., y + 1., w * v, h / 3. - 4.), accent, true, false)
                    }
                    let text = if i == 5 && j == 2 {
                        "25"
                    } else {
                        ["25", "64", "93"][j]
                    };
                    grid::color(cr, contrast(color));
                    cr.set_font_size(11.);
                    cr.move_to(w - 23., y + 12.);
                    let _ = cr.show_text(text);
                }
            });
            let w = f.downgrade();
            tone.connect_selected_notify(move |_| {
                if let Some(a) = w
                    .upgrade()
                    .and_then(|v| v.first_child())
                    .and_then(|v| v.first_child())
                {
                    a.queue_draw()
                }
            });
            let input = threshold.clone();
            let t = tone.clone();
            f.connect_toggled(move |b| {
                if b.is_active() {
                    input.set_visible(matches!(i, 3 | 4));
                    t.set_sensitive(!matches!(i, 1 | 2))
                }
            });
            grid.attach(&f, i as i32 % 3, i as i32 / 3, 1, 1);
            tiles.push(f);
        }
        group(&tiles, 0);
        b.append(&tone);
        b.append(&threshold);
        let remove = gtk::CheckButton::with_label(tr("Quitar regla del rango exacto"));
        b.append(&remove);
        let u = self.clone();
        apply(&d, &b, "Aplicar formato", move || {
            let next = if remove.is_active() {
                None
            } else {
                Some(rule(
                    choice(&tiles),
                    tone.selected() as usize,
                    &threshold.text(),
                )?)
            };
            conditional_rule(&mut u.book.borrow_mut(), &a, next)?;
            u.changed(1);
            Ok(())
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn style_roundtrip() {
        let mut m = orders().unwrap();
        let a = area(0, 1, 1, 9, 7);
        style_table(&mut m, &a, 5, [true, true, false, false]).unwrap();
        let n = decode(&encode(&m).unwrap()).unwrap();
        assert_eq!(
            n.get_cell_style(0, 1, 1).unwrap().fill.color,
            Color::Rgb("#5F479D".into())
        );
        assert_eq!(n.get_cell_content(0, 2, 6).unwrap(), "=D2*E2");
        assert_eq!(value(&n, 0, 2, 6), "$ 96,00");
        m.undo().unwrap();
        assert_ne!(
            m.get_cell_style(0, 1, 1).unwrap().fill.color,
            Color::Rgb("#5F479D".into())
        );
    }
    #[test]
    fn conditional_roundtrip() {
        let mut m = orders().unwrap();
        let a = area(0, 2, 6, 8, 1);
        let b = area(0, 2, 4, 8, 1);
        conditional_rule(&mut m, &a, Some(rule(0, 1, "").unwrap())).unwrap();
        conditional_rule(&mut m, &b, Some(rule(1, 0, "").unwrap())).unwrap();
        let mut n = decode(&encode(&m).unwrap()).unwrap();
        let style = |m: &Book, c| m.get_model().get_extended_style_for_cell(0, 2, c).unwrap();
        assert!(style(&n, 6).data_bar.is_some());
        assert_ne!(
            style(&n, 4).style.fill,
            n.get_cell_style(0, 2, 4).unwrap().fill
        );
        n.set_user_input(0, 2, 4, "499").unwrap();
        assert!(style(&n, 6).data_bar.unwrap().value > 0.99);
        conditional_rule(&mut n, &a, Some(rule(3, 0, "100").unwrap())).unwrap();
        assert_eq!(n.get_conditional_formatting_list(0).unwrap().len(), 2);
        assert_ne!(
            style(&n, 6).style.fill,
            n.get_cell_style(0, 2, 6).unwrap().fill
        );
        conditional_rule(&mut n, &a, None).unwrap();
        assert_eq!(n.get_conditional_formatting_list(0).unwrap().len(), 1);
    }
}
