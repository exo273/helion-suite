use super::*;
#[derive(Default)]
pub struct Report(pub std::collections::BTreeMap<usize, std::collections::BTreeSet<String>>);
impl Report {
    pub fn add(&mut self, i: usize, kind: &str, detail: &str) {
        self.0
            .entry(i)
            .or_default()
            .insert(format!("{} · {}", tr(kind), detail));
    }
    pub fn unsupported(&mut self, i: usize, detail: &str) {
        self.add(i, "No compatible", detail)
    }
    pub fn image(&mut self, i: usize, detail: &str) {
        self.add(i, "Convertido en imagen", detail)
    }
    pub fn show(mut self, u: &Rc<Ui>) {
        let context = u.win.pango_context();
        let families = context
            .list_families()
            .into_iter()
            .map(|f| f.name().to_lowercase())
            .collect::<std::collections::HashSet<_>>();
        let deck = u.deck.borrow();
        let mut text = String::new();
        for (i, s) in deck.slides.iter().enumerate() {
            for o in &s.objects {
                for f in std::iter::once(o.font.as_str())
                    .chain(o.runs.iter().filter_map(|r| r.style.font.as_deref()))
                {
                    let family = f.trim_matches(['\'', '"']);
                    if !family.is_empty() && !families.contains(&family.to_lowercase()) {
                        let desc = gtk::pango::FontDescription::from_string(family);
                        let replacement = context
                            .load_font(&desc)
                            .and_then(|p| p.describe().family())
                            .unwrap_or_else(|| "Sans".into());
                        self.add(i, "Fuente sustituida", &format!("{family} → {replacement}"))
                    }
                }
            }
            if let Some(items) = self.0.get(&i) {
                text += &format!("{} {}\n", tr("Diapositiva"), i + 1);
                for item in items {
                    text += &format!("• {item}\n")
                }
                text += "\n";
            }
        }
        if text.is_empty() {
            u.status.set_text(tr("Sin incidencias detectadas"));
            return;
        }
        let (win, col) = tools::dialog(u, "Informe de importación");
        win.set_default_size(540, 380);
        let view = TextView::builder()
            .editable(false)
            .cursor_visible(false)
            .wrap_mode(gtk::WrapMode::WordChar)
            .left_margin(14)
            .right_margin(14)
            .top_margin(14)
            .build();
        view.buffer().set_text(text.trim());
        col.append(
            &gtk::ScrolledWindow::builder()
                .vexpand(true)
                .child(&view)
                .build(),
        );
        let weak = win.downgrade();
        col.append(&btn(u, "Cerrar", move |_| {
            if let Some(w) = weak.upgrade() {
                w.close()
            }
        }));
        win.present()
    }
}
