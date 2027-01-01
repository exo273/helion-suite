use super::*;
use crate::styles::Style;

pub const NAMES: [&str; 9] = [
    "Informe ejecutivo",
    "Carta formal",
    "Contrato",
    "Trabajo universitario",
    studio::NAMES[0],
    studio::NAMES[1],
    studio::NAMES[2],
    studio::NAMES[3],
    studio::NAMES[4],
];
pub fn example(index: usize) -> Doc {
    if index >= 4 {
        return studio::document(index - 4);
    }
    let mut s = State::default();
    let accent = [0x145e68, 0x88492c, 0x233861, 0x61428a][index];
    s.doc().initial.normal.header = tr([
        "ESTRATEGIA     /     INFORME",
        "[ORGANIZACIÓN]",
        "[ORGANIZACIÓN]     /     ACUERDOS",
        "[UNIVERSIDAD]     /     [FACULTAD]",
    ][index])
    .into();
    s.doc().initial.normal.footer = tr([
        "[Equipo]     ·     [Fecha]",
        "[Dirección]     ·     [Contacto]",
        "[Referencia]     ·     Borrador",
        "[Asignatura]     ·     [Semestre]",
    ][index])
    .into();
    s.doc().initial.normal.number = index != 1;
    s.define(
        "HelionHeadings",
        Style {
            name: tr("Títulos del documento").into(),
            parent: "Normal".into(),
            family: Some(if index >= 2 {
                "Liberation Serif".into()
            } else {
                "Liberation Sans".into()
            }),
            bold: Some(true),
            ink: Some(accent),
            ..Default::default()
        },
    );
    for n in 1..=3 {
        let style = s.doc().styles.get_mut(&format!("Heading{n}")).unwrap();
        style.parent = "HelionHeadings".into();
        style.family = None;
        style.ink = None;
        style.bold = None;
        style.size = Some([26., 16., 13.][n - 1]);
    }
    s.define(
        "HelionNote",
        Style {
            name: tr("Detalle").into(),
            parent: "Normal".into(),
            italic: Some(true),
            ink: Some(accent),
            after: Some(18.),
            ..Default::default()
        },
    );
    let mut line = |level: u8, text: &str, depth: Option<u8>| {
        if !s.doc.text.is_empty() {
            s.enter(false)
        }
        if level == 4 {
            s.apply_style("HelionNote")
        } else {
            s.style(level)
        }
        s.paras(|p| {
            p.list = if depth.is_some() { 2 } else { 0 };
            p.depth = depth.unwrap_or(0);
            p.after = 10.;
        });
        s.replace(tr(text));
    };
    match index {
        0 => {
            line(1, "Informe de resultados", None);
            line(4, "[Proyecto]   /   [Periodo]   /   [Responsable]", None);
            line(2, "Resumen ejecutivo", None);
            line(
                0,
                "[Explica qué cambió durante el periodo, por qué importa y qué decisión requiere el equipo.]",
                None,
            );
            line(2, "Indicadores clave", None);
            line(
                0,
                "[Indicador]     ·     [Meta]     ·     [Resultado]     ·     [Variación]",
                None,
            );
            line(2, "Hallazgos", None);
            line(
                0,
                "[Relaciona cada hallazgo con la evidencia que lo respalda.]",
                None,
            );
            line(2, "Próximos pasos", None);
            line(0, "[Acción prioritaria, responsable y plazo]", Some(0));
            line(0, "[Seguimiento y fecha de revisión]", Some(0));
        }
        1 => {
            line(1, "[Nombre y apellido]", None);
            line(4, "[Cargo]   ·   [Correo]   ·   [Teléfono]", None);
            line(0, "[Ciudad], [día] de [mes] de [año]", None);
            line(0, "[Destinatario]", None);
            line(0, "[Cargo y organización]", None);
            line(2, "Asunto · [Motivo de la carta]", None);
            line(0, "Estimado/a [nombre],", None);
            line(
                0,
                "[Presenta el motivo de esta comunicación y los antecedentes relevantes.]",
                None,
            );
            line(
                0,
                "[Indica la acción solicitada, el plazo y cómo responder.]",
                None,
            );
            line(0, "Atentamente,", None);
            line(4, "[Firma y nombre]", None);
        }
        2 => {
            line(1, "Contrato de servicios", None);
            line(4, "[Ciudad]   ·   [Fecha]   ·   [Referencia]", None);
            line(0, "[Identifica a las partes y a sus representantes.]", None);
            line(2, "Objeto del contrato", Some(0));
            line(3, "Alcance", Some(1));
            line(
                0,
                "[Describe los servicios incluidos y las exclusiones.]",
                None,
            );
            line(3, "Entregables", Some(1));
            line(
                0,
                "[Detalla los resultados y los criterios de aceptación.]",
                None,
            );
            line(2, "Plazos y condiciones", Some(0));
            line(
                0,
                "[Completa los hitos, importes y condiciones acordadas.]",
                None,
            );
            line(
                4,
                "[Firma de la primera parte]                       [Firma de la segunda parte]",
                None,
            );
        }
        _ => {
            line(1, "[Título de la investigación]", None);
            line(
                4,
                "[Autoría]   ·   [Curso]   ·   [Docente]   ·   [Fecha]",
                None,
            );
            for (title, body) in [
                (
                    "Resumen",
                    "[Sintetiza la pregunta, el método y los principales hallazgos.]",
                ),
                (
                    "Introducción",
                    "[Presenta el problema, su contexto y los objetivos.]",
                ),
                (
                    "Metodología",
                    "[Describe las fuentes y el procedimiento de análisis.]",
                ),
                (
                    "Resultados y discusión",
                    "[Expón los resultados y contrástalos con la bibliografía.]",
                ),
                (
                    "Conclusiones",
                    "[Responde a la pregunta inicial y explica las limitaciones.]",
                ),
                (
                    "Referencias",
                    "[Incluye las fuentes según la norma de tu institución.]",
                ),
            ] {
                line(2, title, None);
                line(0, body, None);
            }
        }
    }
    Rc::unwrap_or_clone(s.doc)
}
fn save(folder: &Path, title: &str, d: &Doc) -> Result<()> {
    let title = title.trim();
    if title.is_empty()
        || title.starts_with('.')
        || title.contains('/')
        || title.len() > 160
        || title.chars().any(char::is_control)
    {
        return Err("Elige un nombre válido para la plantilla.".into());
    }
    fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let target = folder.join(format!("{title}.docx"));
    if target.exists() {
        return Err("Ya existe una plantilla con ese nombre.".into());
    }
    files::checked_write(&target, &word::encode(d)?, None).map(|_| ())
}
impl Ui {
    pub fn save_template(self: &Rc<Self>) {
        let (w, b) = self.dialog("Guardar como plantilla");
        let input = gtk::Entry::builder()
            .placeholder_text(tr("Nombre de la plantilla"))
            .activates_default(true)
            .build();
        b.append(&input);
        let msg = label(
            "Se guardará una copia local con todo el contenido, incluidas las imágenes.",
            "dim-label",
        );
        msg.set_wrap(true);
        msg.set_max_width_chars(40);
        b.append(&msg);
        if !self.e.borrow().now.doc.warnings.is_empty() {
            let warn = label(
                "Algunos elementos importados pueden perderse en la copia.",
                "warning",
            );
            warn.set_wrap(true);
            b.append(&warn);
        }
        self.apply(&w, &b, move |u| {
            match save(
                &data().join("templates"),
                &input.text(),
                &u.e.borrow().now.doc,
            ) {
                Ok(()) => {
                    u.hint
                        .set_text(tr("Plantilla guardada en Archivo → Plantillas"));
                    true
                }
                Err(e) => {
                    msg.set_text(tr(&e));
                    false
                }
            }
        });
    }
    pub fn gallery(self: &Rc<Self>) {
        let (w, b) = self.dialog("Nuevo desde una plantilla");
        let content = Row::new(Vertical, 12);
        b.append(
            &ScrolledWindow::builder()
                .min_content_width(760)
                .max_content_height(525)
                .propagate_natural_height(true)
                .child(&content)
                .build(),
        );
        let mut saved = fs::read_dir(data().join("templates"))
            .into_iter()
            .flatten()
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|v| v == "docx"))
            .collect::<Vec<_>>();
        saved.sort();
        for own in [false, true] {
            content.append(&label(
                if own { "Mis plantillas" } else { "Helion Docs" },
                "heading",
            ));
            if own && saved.is_empty() {
                content.append(&label(
                    "Usa Archivo → Guardar plantilla para añadir tu primer diseño.",
                    "dim-label",
                ));
                break;
            }
            let grid = gtk::Grid::builder()
                .column_homogeneous(true)
                .column_spacing(8)
                .row_spacing(8)
                .build();
            content.append(&grid);
            for i in 0..if own { saved.len() } else { NAMES.len() } {
                let name = if own {
                    saved[i]
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .into_owned()
                } else {
                    tr(NAMES[i]).to_string()
                };
                let doc = if own {
                    match word::open(&saved[i]) {
                        Ok(d) => d,
                        Err(_) => {
                            grid.attach(
                                &label("Plantilla ilegible", "dim-label"),
                                (i % 4) as i32,
                                (i / 4) as i32,
                                1,
                                1,
                            );
                            continue;
                        }
                    }
                } else {
                    example(i)
                };
                let preview = DrawingArea::builder()
                    .content_width(150)
                    .content_height(208)
                    .build();
                let d = Rc::new(doc);
                let page = d.clone();
                let book = layout::Book::new(&page);
                preview.set_draw_func(move |_, cr, width, height| {
                    let p = book.paper(0);
                    let k = (width as f64 / p.w).min(height as f64 / p.h);
                    cr.translate(
                        (width as f64 - p.w * k) / 2.,
                        (height as f64 - p.h * k) / 2.,
                    );
                    cr.scale(k, k);
                    book.paint(cr, &page, 0, 0..0, None);
                });
                let tile = Row::new(Vertical, 8);
                tile.append(&preview);
                let text = Label::new(Some(&name));
                text.add_css_class("heading");
                text.set_max_width_chars(16);
                text.set_ellipsize(gtk::pango::EllipsizeMode::End);
                tile.append(&text);
                let weak = w.downgrade();
                let btn = button(self, &name, "", move |u| {
                    if let Some(w) = weak.upgrade() {
                        w.close()
                    }
                    build(&u.app(), (*d).clone(), None);
                });
                btn.add_css_class("tile");
                btn.set_child(Some(&tile));
                btn.set_tooltip_text(Some(&name));
                btn.update_property(&[gtk::accessible::Property::Label(&name)]);
                grid.attach(&btn, (i % 4) as i32, (i / 4) as i32, 1, 1);
            }
        }
        w.present()
    }
}
#[test]
fn private_template() {
    let folder = std::env::temp_dir().join(glib::uuid_string_random().as_str());
    let doc = example(1);
    assert!(save(&folder, "../original", &doc).is_err());
    save(&folder, "Mi carta", &doc).unwrap();
    assert!(save(&folder, "Mi carta", &example(0)).is_err());
    let loaded = word::open(&folder.join("Mi carta.docx")).unwrap();
    assert_eq!(doc.text, loaded.text);
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn localized_template() {
    let doc = example(0);
    assert!(doc.text.contains(tr("Informe de resultados")));
    assert!(doc.text.contains(tr("Resumen ejecutivo")));
}
