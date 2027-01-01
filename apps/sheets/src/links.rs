use super::*;
use ironcalc::base::types::Link;

fn destination(m: &Book, s: u32, location: &str) -> Option<(u32, Pos)> {
    let wb = &m.get_model().workbook;
    let raw = location.trim_start_matches('#');
    let defined = wb
        .defined_names
        .iter()
        .filter(|d| d.name.eq_ignore_ascii_case(raw) && d.sheet_id.is_none_or(|id| id == m.id(s)))
        .max_by_key(|d| d.sheet_id.is_some());
    let raw = defined.map_or(raw, |d| d.formula.trim_start_matches('='));
    let (sheet, cell) = if let Some((name, cell)) = raw.rsplit_once('!') {
        let name = name
            .strip_prefix('\'')
            .and_then(|v| v.strip_suffix('\''))
            .unwrap_or(name)
            .replace("''", "'");
        (
            wb.worksheets
                .iter()
                .position(|w| w.name.to_lowercase() == name.to_lowercase())? as u32,
            cell,
        )
    } else {
        (s, raw)
    };
    if !m
        .get_worksheets_properties()
        .get(sheet as usize)?
        .state
        .eq_ignore_ascii_case("visible")
    {
        return None;
    }
    let first = cell.split(':').next()?.replace('$', "");
    Some((sheet, parse(&first)?))
}

impl Ui {
    pub fn follow(self: &Rc<Self>, r: i32, c: i32) -> bool {
        let s = self.sheet.get();
        let link = self
            .book
            .borrow()
            .get_model()
            .effective_link(s, r, c)
            .cloned();
        let Some(link) = link else { return false };
        if !self.commit() {
            return true;
        }
        match link {
            Link::Internal { location, .. } => {
                let pos = destination(&self.book.borrow(), s, &location);
                if let Some((sheet, p)) = pos {
                    if sheet != s {
                        self.switch(sheet)
                    }
                    if self.sheet.get() == sheet {
                        self.select(p, false)
                    }
                } else {
                    self.alert(&format!("{} «{location}».", tr("No se encontró el destino visible")))
                }
            }
            Link::External { target, .. } => {
                let u = self.clone();
                glib::spawn_future_local(async move {
                    let scheme = target.to_ascii_lowercase();
                    let web = ["https://", "http://", "mailto:"]
                        .iter()
                        .any(|p| scheme.starts_with(p))
                        && !target.chars().any(char::is_control);
                    let mut buttons = vec![tr("Cancelar"), tr("Copiar enlace")];
                    if web {
                        buttons.push(tr("Abrir"))
                    }
                    let dialog = gtk::AlertDialog::builder()
                        .message(tr("Enlace externo"))
                        .detail(&target)
                        .buttons(buttons)
                        .cancel_button(0)
                        .default_button(0)
                        .build();
                    match dialog.choose_future(Some(&u.win)).await {
                        Ok(1) => u.win.clipboard().set_text(&target),
                        Ok(2) if web => {
                            if let Err(e) = gtk::UriLauncher::new(&target)
                                .launch_future(Some(&u.win))
                                .await
                            {
                                u.alert(&e.to_string())
                            }
                        }
                        _ => {}
                    }
                });
            }
        }
        true
    }
}

#[test]
fn formula_link_roundtrip() {
    let mut m = empty();
    m.rename_sheet(0, "D'Angelo").unwrap();
    m.new_sheet().unwrap();
    m.set_user_input(1, 1, 1, r##"=HIPERVINCULO("#'D''Angelo'!$B$3";"Ver")"##)
        .unwrap();
    let m = decode(&encode(&m).unwrap()).unwrap();
    let Some(Link::Internal { location, .. }) = m.get_model().effective_link(1, 1, 1) else {
        panic!("missing dynamic link")
    };
    assert_eq!(destination(&m, 1, location), Some((0, (3, 2))));
    assert_eq!(destination(&m, 1, "Ausente!A1"), None);
}
