use super::*;
use ironcalc::base::{Function, expressions::types::CellReferenceIndex, types::CellType};

pub fn provider(name: &str) -> bool {
    matches!(
        name,
        "CALL"
            | "REGISTER.ID"
            | "RTD"
            | "IMAGE"
            | "TRANSLATE"
            | "DETECTLANGUAGE"
            | "STOCKHISTORY"
            | "WEBSERVICE"
    ) || name.starts_with("CUBE")
}
pub(crate) fn reason(f: &Function) -> String {
    let key = f.to_localized_name(ironcalc::base::language::get_default_language());
    let category = if provider(&key) {
        "Proveedor externo no conectado"
    } else if key.starts_with("FORECAST.ETS") {
        "Estimación ETS"
    } else {
        "Operación no compatible"
    };
    format!("{} · {key}", tr(category))
}
struct Issue {
    sheet: u32,
    pos: Pos,
    description: String,
}
fn issues(m: &Book) -> Vec<Issue> {
    let mut found = Vec::new();
    let model = m.get_model();
    for (sheet, ws) in model.workbook.worksheets.iter().enumerate() {
        let sheet = sheet as u32;
        for (row, column, c) in ws.sheet_data.cells() {
            let notice = model
                .notices
                .get(&CellReferenceIndex { sheet, row, column });
            let error = c.get_type() == CellType::ErrorValue;
            if !error && notice.is_none() {
                continue;
            }
            let mut description = format!("{}!{}", ws.name, addr(row, column));
            if error {
                description.push_str(&format!("   {}", value(m, sheet, row, column)))
            }
            if let Some(f) = notice {
                description.push_str(&format!("   {}", reason(f)))
            }
            found.push(Issue {
                sheet,
                pos: (row, column),
                description,
            });
        }
    }
    found.sort_by_key(|v| (v.sheet, v.pos));
    found
}
pub fn needs_review(m: &Book) -> bool {
    let model = m.get_model();
    !model.notices.is_empty()
        || model.workbook.worksheets.iter().any(|ws| {
            ws.sheet_data
                .cells()
                .any(|(_, _, cell)| cell.get_type() == CellType::ErrorValue)
        })
}
impl Ui {
    pub fn inspect(self: &Rc<Self>) {
        if !self.commit() {
            return;
        }
        let data = issues(&self.book.borrow());
        let (d, body) = tools::dialog(self, "Revisar cálculos");
        let title = label(&format!("{}  ·  {}", tr("Revisar cálculos"), data.len()));
        title.add_css_class("heading");
        body.append(&title);
        let input = Entry::builder()
            .placeholder_text("A1 · #REF! · ETS")
            .build();
        body.append(&input);
        let rows = Row::new(Vertical, 2);
        let scroll = gtk::ScrolledWindow::builder()
            .min_content_width(500)
            .min_content_height(300)
            .child(&rows)
            .build();
        body.append(&scroll);
        let weak = self.clone();
        let win = d.downgrade();
        let update = move |entry: &Entry| {
            while let Some(w) = rows.first_child() {
                rows.remove(&w)
            }
            let query = entry.text().to_lowercase();
            let mut count = 0;
            for item in data
                .iter()
                .filter(|v| v.description.to_lowercase().contains(&query))
            {
                count += 1;
                if count > 100 {
                    continue;
                }
                let (sheet, pos) = (item.sheet, item.pos);
                let b = Button::new();
                b.add_css_class("flat");
                let text = label(&item.description);
                text.set_xalign(0.);
                text.set_ellipsize(gtk::pango::EllipsizeMode::End);
                text.set_max_width_chars(60);
                b.set_child(Some(&text));
                let m = weak.book.borrow();
                b.set_tooltip_text(
                    m.get_model()
                        .get_cell_formula(sheet, pos.0, pos.1)
                        .ok()
                        .flatten()
                        .as_deref(),
                );
                b.set_sensitive(
                    m.get_worksheets_properties()[sheet as usize]
                        .state
                        .eq_ignore_ascii_case("visible"),
                );
                let dialog = win.clone();
                bind(&b, &weak, move |u| {
                    if let Some(d) = dialog.upgrade() {
                        d.close()
                    }
                    u.switch(sheet);
                    if u.book.borrow().hidden.contains(&pos.0) {
                        u.error(&format!("{} · {}", addr(pos.0, pos.1), tr("Filtro")));
                        return;
                    }
                    u.select(pos, false);
                });
                rows.append(&b);
            }
            if count == 0 {
                rows.append(&label(tr("Sin coincidencias")))
            }
            if count > 100 {
                rows.append(&label(&format!("100 / {count} · {}", tr("Buscar"))))
            }
        };
        update(&input);
        input.connect_changed(update);
        d.present()
    }
}

#[test]
fn errors_and_estimates_are_visible() {
    let mut m = empty();
    for (i, expr) in [
        "=A2",
        "=A1",
        "=1/0",
        "=IFERROR(WEBSERVICE(\"https://example.invalid\"),0)",
        "=FORECAST.ETS(4,{1,2,3},{1,2,3})",
        "=1+2",
    ]
    .iter()
    .enumerate()
    {
        let row = i as i32 + 1;
        let f = formulas::translate(&m, 0, (row, 1), expr);
        m.set_user_input(0, row, 1, &f).unwrap();
    }
    let found = issues(&m);
    assert_eq!(
        found.iter().map(|v| v.pos.0).collect::<Vec<_>>(),
        [1, 2, 3, 4, 5]
    );
    assert!(found[3].description.contains("WEBSERVICE"));
    assert_eq!(value(&m, 0, 4, 1), "0");
    for row in 1..=5 {
        m.set_user_input(0, row, 1, "1").unwrap();
    }
    assert!(!needs_review(&m));
}
