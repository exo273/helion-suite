use super::*;
use layout::Book;
fn roundtrip(d: &Doc) -> Doc {
    let tmp = std::env::temp_dir().join(format!("{}.docx", glib::uuid_string_random()));
    fs::write(&tmp, word::checked_docx(d).unwrap()).unwrap();
    let read = word::open(&tmp).unwrap();
    fs::remove_file(tmp).unwrap();
    read
}
#[test]
fn page_break_roundtrip() {
    let d = sample::example();
    let v = roundtrip(&d);
    assert_eq!(v.text, d.text);
    assert_eq!(v.initial.normal.header, d.initial.normal.header);
    assert_eq!(v.initial.normal.footer, d.initial.normal.footer);
    assert!(v.initial.normal.number);
    assert_eq!(Book::new(&v).len(), 2);
    assert_eq!(v.paras.iter().filter(|p| p.table.is_some()).count(), 5);
    assert_eq!(v.paras.iter().filter(|p| p.list == 2).count(), 3);
    assert!(v.font(1).bold);
    assert_eq!(v.font(1).size, 25.);
    assert_eq!(v.paras.iter().filter(|p| p.page).count(), 1)
}
#[test]
fn native_layout_and_word_units() {
    for (name, w, h) in PAPERS {
        for land in [true, false] {
            let mut d = sample::example();
            d.initial.paper.w = pt(if land { *h } else { *w });
            d.initial.paper.h = pt(if land { *w } else { *h });
            d.initial.paper.margins = [25., 30., 40., 55.];
            let v = roundtrip(&d);
            assert_eq!(v.initial.paper.name(), *name);
            assert_eq!(v.initial.paper.margins, d.initial.paper.margins);
            assert!((d.initial.paper.w - v.initial.paper.w).abs() < 0.03);
            assert!((d.initial.paper.h - v.initial.paper.h).abs() < 0.03);
            let b = Book::new(&v);
            assert!(b.len() >= 2);
            assert!(b.pdf(&v).unwrap().starts_with(b"%PDF"));
            if !land && let Ok(dir) = std::env::var("DOCS_FIXTURES") {
                let path = Path::new(&dir).join(name.split(' ').next().unwrap());
                fs::write(path.with_extension("docx"), word::encode(&v).unwrap()).unwrap();
                fs::write(path.with_extension("pdf"), b.pdf(&v).unwrap()).unwrap()
            }
        }
    }
}
#[test]
fn auto_pages_and_reflow() {
    let mut d = Doc::default();
    d.replace(
        0..0,
        &"Cada página necesita espacio para escribir y editar. ".repeat(500),
        &Font::default(),
    );
    let b = Book::new(&d);
    assert!(b.len() > 3);
    for line in &b.lines {
        assert!(line.y >= 72. && line.y + line.h <= d.initial.paper.h - 72.01 + 0.02)
    }
    for i in 0..b.len() {
        assert_eq!(b.lines[b.index(b.start(i))].page, i)
    }
    d.initial.paper.margins = [30.; 4];
    assert!(Book::new(&d).len() < b.len());
}
#[test]
fn paragraph_measurement() {
    let mut d = Doc::default();
    d.replace(0..0, "Primero\nSegundo\nTercero", &Font::default());
    d.paras[1].page = true;
    let b = Book::new(&d);
    assert_eq!(b.len(), 2);
    assert_eq!(b.hit(1, 72., 72.), 8);
    assert_eq!(b.hit(0, 74., 75.), 0);
    assert_eq!(b.start(1), 8);
}
#[test]
fn edit_history() {
    let mut e = Editor::new(Doc::default());
    e.change(true, |s| s.replace("Hola"));
    e.change(false, |s| s.enter(true));
    assert!(e.dirty());
    assert_eq!(e.book.len(), 2);
    e.history(false);
    assert_eq!(e.book.len(), 1);
    e.history(false);
    assert!(!e.dirty());
    e.history(true);
    assert_eq!(e.now.doc.text, "Hola");
}
#[test]
fn text_styles_and_special_characters() {
    let mut s = State::default();
    s.replace("María & Tomás <libro> 🦀");
    s.anchor = 0;
    s.format(|f| {
        f.mark = Some(0xffddcc);
        f.ink = 0x235588;
        f.italic = true;
        f.underline = true
    });
    let v = roundtrip(&s.doc);
    assert_eq!(s.doc.text, v.text);
    assert_eq!(s.doc.font(2), v.font(2))
}
#[test]
fn picture() {
    let surf = gtk::cairo::ImageSurface::create(gtk::cairo::Format::ARgb32, 80, 60).unwrap();
    let mut png = vec![];
    surf.write_to_png(&mut png).unwrap();
    let im = word::image(&png, 200.).unwrap();
    let mut s = State::default();
    s.insert_image(im);
    let v = roundtrip(&s.doc);
    assert_eq!(v.images.values().next().unwrap().w, 60.);
    assert_eq!(Book::new(&v).len(), 1)
}
#[test]
fn external_docx() {
    {
        let file = std::env::var("EXTERNAL_DOCX").unwrap_or_else(|_| "Bienvenida.docx".to_string());
        let d = word::open(Path::new(&file)).unwrap();
        assert!(d.text.contains("primera página"));
        assert!(d.text.contains("Antes de compartir"));
        assert_eq!(Book::new(&d).len(), 2);
        assert_eq!(d.text, roundtrip(&d).text)
    }
}
#[test]
fn oversized_row_continues() {
    let mut s = State::default();
    s.block(
        &format!("{}\t{}", "Palabra ".repeat(500), "Celda ".repeat(650)),
        |p| p.table = Some(Default::default()),
    );
    let b = Book::new(&s.doc);
    assert!(b.len() > 1);
    assert!(b.lines.windows(2).all(|v| v[0].start <= v[1].start));
    assert!(
        b.lines
            .iter()
            .all(|l| l.y + l.h <= b.paper(0).h - 72. + 0.01)
    );
}
#[test]
fn rich_clipboard() {
    let mut a = State::default();
    a.replace("Texto ");
    a.format(|f| f.italic = true);
    a.replace("con énfasis");
    a.anchor = 0;
    let mut s = State::default();
    s.replace("Inicio ");
    s.paste(&a);
    assert_eq!(s.doc.text, "Inicio Texto con énfasis");
    assert!(!s.doc.font(9).italic);
    assert!(s.doc.font(s.pos).italic)
}

#[test]
fn inline_images_edit_and_paste() {
    let mut s = State::default();
    s.replace("Á\u{fffc}\u{fffc} fin");
    for (at, w) in [(2, 80), (5, 120)] {
        let surf = cairo::ImageSurface::create(cairo::Format::ARgb32, w, 60).unwrap();
        let mut png = vec![];
        surf.write_to_png(&mut png).unwrap();
        s.doc().images.insert(at, word::image(&png, 200.).unwrap());
    }
    s.go(5, false);
    s.enter(false);
    assert_eq!(s.doc.images[&6].w, 90.);
    s.go(5, true);
    s.replace("");
    s.go(2, false);
    s.go(8, true);
    let mut dst = State::default();
    dst.replace("Hola ");
    dst.paste(&s);
    let d = roundtrip(&dst.doc);
    assert_eq!(d.images.len(), 2);
    assert_eq!(d.images[&5].w, 60.);
    assert_eq!(d.images[&8].w, 90.);
    assert_eq!(d.text, dst.doc.text);
    let b = Book::new(&d);
    assert!(b.lines[0].cx(11) - b.lines[0].cx(5) > 145.);
    assert!(b.pdf(&d).is_ok());
}
#[test]
fn document_language_and_links() {
    let mut d = Doc {
        language: "es-CL".into(),
        ..Default::default()
    };
    d.append("Ir a ", &Font::default());
    d.append(
        "edición",
        &Font {
            bold: true,
            link: Some("https://example.org/?a=1&b=2".into()),
            ..Default::default()
        },
    );
    let other = roundtrip(&d);
    assert_eq!(other.language, d.language);
    assert_eq!(other.font(7), d.font(7));
    assert!(other.warnings.is_empty());
}
#[test]
fn preferred_column() {
    let mut d = Doc::default();
    d.replace(0..0, "abcdefgh\nx\nabcdefgh", &Font::default());
    let b = Book::new(&d);
    let x = b.lines[0].cx(6);
    assert_eq!(b.vertical(&d, 1, x), 10);
    assert_eq!(b.vertical(&d, 2, x), 17);
}

#[test]
fn mixed_sections() {
    let mut s = State::default();
    s.section_mut().paper = Paper {
        w: 612.,
        h: 792.,
        ..Default::default()
    };
    s.section_mut().first = Some(Band::default());
    s.section_mut().normal.number = true;
    s.style(1);
    s.replace("Atlas de papel");
    s.enter(false);
    s.replace("HELION DOCS    /    0.3\n\nCarta · Portada sin numeración");
    s.split_section(false);
    let sec = s.section_mut();
    sec.paper = Paper::default();
    sec.restart = Some(1);
    sec.first = None;
    sec.normal.header = "ESTUDIO    /    IMPARES".into();
    sec.normal.footer = "Composición de página".into();
    sec.even = Some(Band {
        header: "ESTUDIO    /    PARES".into(),
        footer: "Helion Docs".into(),
        number: true,
    });
    s.style(1);
    s.replace("01   La página");
    s.enter(false);
    s.replace("Esta sección utiliza papel A4. La numeración vuelve a empezar en uno.");
    s.enter(true);
    s.style(1);
    s.replace("02   Encabezados");
    s.enter(false);
    s.replace("Las páginas pares tienen un encabezado y un pie propios.");
    s.split_section(false);
    let sec = s.section_mut();
    sec.paper = Paper {
        w: 1008.,
        h: 612.,
        margins: [54., 48., 54., 48.],
    };
    sec.normal.header = "ANEXO    /    LEGAL HORIZONTAL".into();
    sec.even = None;
    s.style(1);
    s.replace("Anexo    /    Medidas de papel");
    s.enter(false);
    s.paras(|p| {
        p.tabs = vec![144., 288.];
        p.together = true;
    });
    s.replace("Formato\tAncho\tAlto\nCarta\t215,9 mm\t279,4 mm\nA4\t210 mm\t297 mm\nLegal horizontal\t355,6 mm\t215,9 mm");
    let d = roundtrip(&s.doc);
    assert_eq!(s.doc.text, d.text);
    assert_eq!(d.paras.iter().filter(|p| p.section.is_some()).count(), 2);
    assert!(d.initial.first.is_some());
    assert_eq!(d.paras.last().unwrap().tabs, [144., 288.]);
    let b = Book::new(&d);
    assert_eq!(b.len(), 4);
    for (i, name) in ["Carta · Letter", "A4", "A4", "Legal"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(b.paper(i).name(), name);
        assert_eq!(b.at_y(b.origin(i, 1.4) + 4., 1.4), i);
    }
    assert_eq!(b.paper(3).w, 1008.);
    assert_eq!(b.paper(3).margins, [54., 48., 54., 48.]);
    if let Ok(dir) = std::env::var("DOCS_FIXTURES") {
        let p = Path::new(&dir).join("Secciones");
        fs::write(p.with_extension("pdf"), b.pdf(&d).unwrap()).unwrap();
        fs::write(p.with_extension("docx"), word::encode(&d).unwrap()).unwrap();
    }
}
#[test]
fn continuous_columns() {
    let mut s = State::default();
    s.replace("Inicio");
    s.split_section(true);
    s.section_mut().columns = 2;
    s.paras(|p| {
        p.first = -12.;
        p.indent = 12.;
        p.before = 3.;
        p.after = 4.;
        p.widow = false;
    });
    s.replace(&"columna\n".repeat(45));
    let d = roundtrip(&s.doc);
    assert!(d.paras[1].section.as_ref().unwrap().continuous);
    assert_eq!(d.paras[1].first, -12.);
    assert!(!d.paras[1].widow);
    let b = Book::new(&d);
    assert_eq!(b.len(), 1);
    assert!(b.lines.last().unwrap().x > 300.);
    assert!(b.lines[1..].iter().all(|l| l.y > b.lines[0].y));
}
#[test]
fn keep_heading_and_next() {
    let mut s = State::default();
    s.section_mut().paper = Paper {
        w: 300.,
        h: 180.,
        margins: [20.; 4],
    };
    s.replace("a\nb\nc\nd");
    s.enter(false);
    s.style(1);
    s.replace("Título");
    s.enter(false);
    s.replace("Texto");
    let b = Book::new(&s.doc);
    assert_eq!(b.lines[4].page, 1);
    assert_eq!(b.lines[4].page, b.lines[5].page);
}
#[test]
fn widow_control_and_paragraph_integrity() {
    let mut s = State::default();
    s.replace("a\u{2028}b\u{2028}c\u{2028}d\u{2028}e");
    let h = Book::new(&s.doc).lines[0].h;
    s.section_mut().paper = Paper {
        w: 350.,
        h: 100. + 4.5 * h,
        margins: [50.; 4],
    };
    let b = Book::new(&s.doc);
    assert_eq!(
        b.lines.iter().map(|l| l.page).collect::<Vec<_>>(),
        [0, 0, 0, 1, 1]
    );
    s.paras(|p| p.widow = false);
    assert_eq!(Book::new(&s.doc).lines[3].page, 0);
    let mut p = State::default();
    p.section_mut().paper = s.section().paper.clone();
    p.replace("a\nb\nc\u{2028}d\u{2028}e");
    p.paras(|v| v.together = true);
    let b = Book::new(&roundtrip(&p.doc));
    assert_eq!(b.lines[2].page, 1);
    assert_eq!(b.lines[4].page, 1);
}
#[test]
fn split_preserves_selected_text_and_undo() {
    let mut e = Editor::new(Doc::default());
    e.change(false, |s| s.replace("uno dos"));
    e.go(4, false);
    e.go(7, true);
    e.change(false, |s| {
        s.split_section(false);
        s.section_mut().paper.w = 612.;
    });
    assert_eq!(e.now.doc.text, "uno \ndos");
    assert_eq!(e.book.len(), 2);
    e.history(false);
    assert_eq!(e.now.doc.text, "uno dos");
    assert_eq!(e.book.len(), 1);
}
#[test]
fn heading_returns_to_body() {
    let mut s = State::default();
    s.style(1);
    s.replace("Título");
    s.enter(false);
    s.replace("Cuerpo");
    assert_eq!(s.font().size, 12.);
}
#[test]
fn section_after_table() {
    let mut s = State::default();
    s.replace("Uno\tDos");
    s.paras(|p| p.table = Some(Default::default()));
    s.split_section(false);
    s.replace("Anexo");
    let d = roundtrip(&s.doc);
    assert_eq!(d.text, s.doc.text);
    assert!(d.paras[1].section.is_some());
    assert_eq!(Book::new(&d).len(), 2);
}
#[test]
#[ignore = "set WRITER_SECTIONS to a Writer round trip of Secciones.docx"]
fn writer_sections() {
    let d = word::open(Path::new(&std::env::var("WRITER_SECTIONS").unwrap())).unwrap();
    let b = Book::new(&d);
    assert_eq!(b.len(), 4);
    assert_eq!(b.paper(0).name(), "Carta · Letter");
    assert_eq!(b.paper(1).name(), "A4");
    assert_eq!(b.paper(3).name(), "Legal");
    assert!(b.paper(3).w > b.paper(3).h);
    assert_eq!(
        d.paras
            .iter()
            .filter_map(|p| p.section.as_ref())
            .next()
            .unwrap()
            .restart,
        Some(1)
    );
}

fn assert_contract(d: &Doc) {
    let labels = d
        .markers()
        .into_iter()
        .filter(|m| !m.is_empty())
        .collect::<Vec<_>>();
    assert_eq!(labels, ["1", "1.1", "1.2", "2"]);
    assert_eq!(
        d.paras
            .iter()
            .filter(|p| p.list == 2 && p.depth == 0 && (p.font.size - 19.).abs() < 0.1)
            .count(),
        2
    );
}
#[test]
fn template_contract() {
    for i in 0..templates::NAMES.len() {
        let doc = templates::example(i);
        let restored = roundtrip(&doc);
        assert_eq!(restored.text, doc.text);
        assert_eq!(Book::new(&restored).len(), 1);
    }
    let mut s = State {
        doc: Rc::new(templates::example(2)),
        ..Default::default()
    };
    let mut all = s.doc.styles["HelionHeadings"].clone();
    all.ink = Some(0x155975);
    s.define("HelionHeadings", all);
    let mut title = s.doc.styles["Heading2"].clone();
    title.size = Some(19.);
    s.define("Heading2", title);
    let d = roundtrip(&s.doc);
    assert_contract(&d);
    assert!(
        d.paras
            .iter()
            .filter(|p| p.level > 0)
            .all(|p| p.font.ink == 0x155975)
    );
    if let Ok(dir) = std::env::var("DOCS_FIXTURES") {
        let path = Path::new(&dir).join("Contrato");
        fs::write(path.with_extension("docx"), word::encode(&d).unwrap()).unwrap();
        fs::write(path.with_extension("pdf"), Book::new(&d).pdf(&d).unwrap()).unwrap();
    }
}
#[test]
#[ignore = "set WRITER_CONTRACT to the round trip of Contrato.docx"]
fn writer_contract() {
    let d = word::open(Path::new(&std::env::var("WRITER_CONTRACT").unwrap())).unwrap();
    assert_contract(&d);
    assert_contract(&roundtrip(&d));
}
#[test]
fn inherited_styles_and_local_emphasis() {
    use crate::styles::Style;
    let mut s = State::default();
    s.replace("Este título\nOtro título");
    s.anchor = 0;
    s.define(
        "Base",
        Style {
            name: "Base".into(),
            size: Some(17.),
            ..Default::default()
        },
    );
    s.define(
        "Hijo",
        Style {
            name: "Hijo".into(),
            parent: "Base".into(),
            bold: Some(true),
            ..Default::default()
        },
    );
    s.apply_style("Hijo");
    s.go(0, false);
    s.go(4, true);
    s.format(|f| f.underline = true);
    s.define(
        "Especial",
        Style {
            name: "Especial".into(),
            parent: "Emphasis".into(),
            character: true,
            ink: Some(0xff0000),
            ..Default::default()
        },
    );
    s.apply_style("Especial");
    s.doc = Rc::new(roundtrip(&s.doc));
    let mut parent = s.doc.styles["Base"].clone();
    parent.size = Some(23.);
    s.define("Base", parent);
    let mut special = s.doc.styles["Especial"].clone();
    special.ink = Some(0x00aa00);
    s.define("Especial", special);
    let d = roundtrip(&s.doc);
    assert_eq!(d.font(1).size, 23.);
    assert_eq!(d.font(d.text.len()).size, 23.);
    assert!(d.font(1).italic && d.font(1).bold && d.font(1).underline);
    assert_eq!(d.font(1).ink, 0x00aa00);
    assert!(!d.font(8).italic);
}
#[test]
fn restart_continue() {
    let mut s = State::default();
    s.replace("a\nb\nc\nd");
    s.anchor = 0;
    s.paras(|p| p.list = 2);
    s.go(2, false);
    s.list_depth(true);
    assert_eq!(s.doc.markers(), ["1", "1.1", "2", "3"]);
    s.go(4, false);
    s.sequence(true);
    assert_eq!(roundtrip(&s.doc).markers(), ["1", "1.1", "1", "2"]);
    s.sequence(false);
    assert_eq!(roundtrip(&s.doc).markers(), ["1", "1.1", "2", "3"]);
    s.go(2, false);
    s.list_depth(false);
    assert_eq!(s.doc.markers(), ["1", "2", "3", "4"]);
}

#[test]
fn edit_cells() {
    let mut s = State::default();
    s.insert_table("á\tB\tC\n1\t2\t3");
    s.table_edit("Combinar").unwrap();
    assert_eq!(s.doc.paras[0].table.as_ref().unwrap().cells[0].span, 2);
    s.table_edit("Dividir").unwrap();
    assert_eq!(s.doc.text, "á\tB\tC\n1\t2\t3\n");
    s.table_edit("Añadir columna").unwrap();
    assert_eq!(s.doc.text, "á\t\tB\tC\n1\t\t2\t3\n");
    s.table_edit("Eliminar columna").unwrap();
    s.table_edit("Insertar encima").unwrap();
    s.table_edit("Eliminar fila").unwrap();
    assert_eq!(s.doc.text, "á\tB\tC\n1\t2\t3\n");
    s.go(s.doc.text.len() - 1, false);
    s.table_tab(false);
    assert!(s.doc.text.ends_with("3\n\t\t\n"));
    s.replace("Anexo");
    s.enter(false);
    s.replace("Segunda línea");
    assert_eq!(roundtrip(&s.doc).text, s.doc.text);
    s.table_edit("Convertir en texto").unwrap();
    assert!(s.doc.text.contains("Anexo\nSegunda línea"));
    assert!(s.doc.paras.iter().all(|p| p.table.is_none()));
}
#[test]
fn table_drag() {
    let mut s = State::default();
    s.insert_table("A\tB\nC\tD");
    let b = Book::new(&s.doc);
    let x = b.paper(0).w / 2.;
    let edge = b.edge(0, x, 80.).unwrap();
    s.resize_table(edge, 32., 0.);
    let b = Book::new(&s.doc);
    assert!(b.edge(0, x + 32., 80.).is_some());
    let edge = b.edge(0, 80., 72. + edge.height).unwrap();
    s.resize_table(edge, 0., 18.);
    assert_eq!(
        s.doc.paras[0].table.as_ref().unwrap().height,
        edge.height + 18.
    );
    assert_eq!(
        s.doc.paras[0].table.as_ref().unwrap().widths,
        s.doc.paras[1].table.as_ref().unwrap().widths
    );
}
#[test]
fn report_table() {
    let mut s = State::default();
    let mut rows = vec![
        "Código\tProyecto\tAvance".to_owned(),
        "Fase inicial\tSeguimiento trimestral\t2026".into(),
    ];
    for i in 1usize..=52 {
        rows.push(format!(
            "P-{i:02}\t{} · etapa {}\t{} %",
            ["Editorial", "Diseño", "Investigación", "Desarrollo"][i % 4],
            i.div_ceil(4),
            30 + i
        ));
    }
    s.insert_table(&rows.join("\n"));
    s.go(rows[0].len() + 1, false);
    s.table_edit("Combinar").unwrap();
    for p in &mut s.doc().paras {
        if let Some(r) = &mut p.table {
            r.look = table_style::Look::preset(1);
            r.keep = true;
            r.height = 32.;
            r.widths = vec![1., 3., 1.];
        }
    }
    let d = roundtrip(&s.doc);
    assert_eq!(d.text, s.doc.text);
    let g = table::Grid::at(&d, 0).unwrap();
    assert_eq!(g.rows.len(), rows.len());
    assert!(g.rows[0].row.repeat);
    assert!(g.rows[1].row.keep);
    assert_eq!(g.rows[1].row.cells[0].span, 2);
    assert_eq!(g.rows[1].row.look, table_style::Look::preset(1));
    let b = Book::new(&d);
    let original = Book::new(&s.doc);
    assert_eq!(b.len(), 3);
    assert_eq!(original.len(), 3);
    for n in 0..3 {
        assert_eq!(b.start(n), original.start(n));
    }
    if let Ok(dir) = std::env::var("DOCS_FIXTURES") {
        let path = Path::new(&dir).join("Tablas.docx");
        fs::write(&path, word::encode(&s.doc).unwrap()).unwrap();
        fs::write(path.with_extension("pdf"), b.pdf(&d).unwrap()).unwrap();
    }
}

#[test]
#[ignore = "set WRITER_TABLE to the Writer round trip of Tablas.docx"]
fn writer_table() {
    let d = word::open(Path::new(&std::env::var("WRITER_TABLE").unwrap())).unwrap();
    let g = table::Grid::at(&d, d.text.find("Código").unwrap()).unwrap();
    assert_eq!(g.rows.len(), 54);
    assert!(g.rows[0].row.repeat);
    assert!(g.rows[1].row.keep);
    assert_eq!(g.rows[1].row.cells[0].span, 2);
    assert!(g.rows[1].row.widths[1] > 2. * g.rows[1].row.widths[0]);
    assert!(
        d.text
            .contains("Fase inicial\u{2029}Seguimiento trimestral")
    );
    assert!(d.text.contains("P-52"));
    assert_eq!(Book::new(&d).len(), 3);
}

#[test]
fn split_row_policy() {
    let mut s = State::default();
    s.insert_table("Referencia\tEstado\nParte 1\tDatos\nParte 2\tFin");
    s.doc().paras[1].table.as_mut().unwrap().height = 590.;
    let at = s.doc.text.find("Fin").unwrap();
    s.go(at, false);
    s.paste_text("Uno\nDos\nTres\nCuatro\nCinco\nSeis\n");
    assert_eq!(s.doc.paras.len(), 4);
    let b = Book::new(&s.doc);
    assert_eq!(b.lines[b.index(at)].page, 0);
    assert_eq!(b.len(), 2);
    s.doc().paras[2].table.as_mut().unwrap().keep = true;
    let b = Book::new(&s.doc);
    assert_eq!(b.lines[b.index(at)].page, 1);
    assert!(b.lines[b.index(at)].y > 95.);
    s.doc().paras[0].table.as_mut().unwrap().repeat = false;
    let b = Book::new(&s.doc);
    assert!(b.lines[b.index(at)].y < 90.);
}

#[test]
fn chart_materials_roundtrip() {
    let mut state = State::default();
    for kind in ["bars", "horizontalBars", "lineChart", "pie", "ring"] {
        let mut src = objects::Source::sample(kind);
        let flat = src.render().unwrap();
        src.material = Some(3);
        src.projection = crate::volume::Projection {
            depth: 41,
            angle: -127,
            light: 83,
            transparency: Some(34),
            rounding: Some(58),
            roughness: 77,
            shade: Some(false),
        };
        let solid = src.render().unwrap();
        assert!(flat.png != solid.png);
        state.insert_image(solid);
        state.enter(false);
    }
    let doc = roundtrip(&state.doc);
    assert_eq!(doc.images.len(), 5);
    for (at, image) in &doc.images {
        assert_eq!(image.source, state.doc.images[at].source);
        assert_eq!(image.source.as_ref().unwrap().material, Some(3));
    }
    if let Ok(dir) = std::env::var("DOCS_FIXTURES") {
        fs::write(
            Path::new(&dir).join("Graficos3D.docx"),
            word::encode(&doc).unwrap(),
        )
        .unwrap();
    }
}

#[test]
fn object_gallery() {
    for kind in shapes::ITEMS.iter().map(|t| t.0).chain([
        "text",
        "bars",
        "horizontalBars",
        "lineChart",
        "pie",
        "ring",
    ]) {
        let src = objects::Source::sample(kind);
        let im = src.render().unwrap();
        let mut state = State::default();
        state.insert_image(im);
        let v = roundtrip(&state.doc);
        assert_eq!(v.images[&0].source.as_ref(), Some(&src), "{kind}");
        assert_eq!(Book::new(&v).frames(0).count(), 1)
    }
    let mut bad = objects::Source::sample("ring");
    bad.text = "0 0".into();
    assert!(bad.render().is_err());
}
#[test]
fn picture_wrap_move() {
    use objects::Flow;
    let mut im = if let Ok(p) = std::env::var("DOCS_PHOTO") {
        word::image(&fs::read(p).unwrap(), 170.).unwrap()
    } else {
        objects::Source::sample("cloud").render().unwrap()
    };
    im.alt = "Foto <con> detalle & descripción".into();
    im.crop = [5000, 10000, 5000, 10000];
    im.h *= 0.8 / 0.9;
    im.flow = Flow::Left;
    let mut s = State::default();
    s.insert_image(im);
    s.replace(&"El sendero recorre el bosque antes de llegar al mirador. ".repeat(23));
    s.enter(false);
    s.replace("Figura 1 · Vista del sendero");
    let mut e = Editor::new((*s.doc).clone());
    assert_eq!(e.book.frames(0).next().unwrap().x, 72.);
    e.change(false, |s| s.move_image(0, 10, true));
    assert_eq!(e.now.doc.images[&0].flow, Flow::Right);
    e.history(false);
    assert_eq!(e.now.doc.images[&0].flow, Flow::Left);
    e.history(true);
    for (w, h, margin) in [(pt(210.), pt(297.), 72.), (612., 792., 88.)] {
        let paper = &mut e.now.doc().initial.paper;
        paper.w = w;
        paper.h = h;
        paper.margins = [margin; 4];
        let d = roundtrip(&e.now.doc);
        assert_eq!(d.text, e.now.doc.text);
        let pic = &d.images[&0];
        assert_eq!(pic.alt, e.now.doc.images[&0].alt);
        assert_eq!(pic.flow, Flow::Right);
        assert_eq!(pic.crop, [5000, 10000, 5000, 10000]);
        let b = Book::new(&d);
        let f = b.frames(0).next().unwrap();
        assert!((f.x + f.w + margin - w).abs() < 0.1);
        assert!(
            b.lines
                .iter()
                .filter(|l| l.y < f.y + f.h)
                .all(|l| l.cx(l.end) <= f.x + 0.1)
        );
        assert!(b.lines.iter().any(|l| l.y > f.y + f.h && l.cx(l.end) > f.x));
        assert_eq!(b.len(), 1);
        assert!(b.pdf(&d).unwrap().starts_with(b"%PDF"));
    }
}

#[test]
fn objects_report() {
    use objects::{Flow, Source};
    let mut s = State::default();
    s.style(1);
    s.replace("Observatorio editorial");
    s.enter(false);
    let mut ring = Source::sample("ring").render().unwrap();
    ring.resize(128.);
    ring.flow = Flow::Right;
    ring.alt = "Revisión 24, diseño 48, edición 36 y publicación 72".into();
    s.insert_image(ring);
    s.replace("En el primer trimestre, el equipo completó 180 tareas. Publicación concentró el 40 % del trabajo, seguida de diseño, edición y revisión. El gráfico muestra cómo se repartieron las tareas entre las cuatro áreas.");
    s.replace("\u{2028}\u{2028}Revisión     24      ·      Diseño     48\u{2028}Edición       36      ·      Publicación     72");
    s.enter(false);
    s.format(|f| {
        f.italic = true;
        f.ink = 0x536780;
        f.size = 10.
    });
    s.replace("Figura 1 · Distribución de tareas por área.");
    s.enter(false);
    s.style(2);
    s.replace("Evolución mensual");
    s.enter(false);
    let mut bars = Source::sample("bars");
    bars.text = "42 60 78".into();
    let mut im = bars.render().unwrap();
    im.flow = Flow::Block;
    im.alt = "Enero 42, febrero 60 y marzo 78".into();
    s.insert_image(im);
    s.paras(|p| p.align = 1);
    s.replace("Enero          Febrero          Marzo");
    s.enter(false);
    let mut note = Source::sample("text");
    note.text = "En marzo se completaron 36 tareas más que en enero.".into();
    s.insert_image(note.render().unwrap());
    let d = roundtrip(&s.doc);
    assert_eq!(d.text, s.doc.text);
    assert_eq!(d.images.len(), 3);
    let b = Book::new(&d);
    assert_eq!(b.frames(0).count(), 3);
    assert_eq!(b.len(), 1);
    if let Ok(dir) = std::env::var("DOCS_FIXTURES") {
        let p = Path::new(&dir).join("Objetos.docx");
        fs::write(&p, word::encode(&d).unwrap()).unwrap();
        fs::write(p.with_extension("pdf"), b.pdf(&d).unwrap()).unwrap()
    }
}

#[test]
#[ignore = "set WRITER_OBJECTS to a Writer round trip of Objetos.docx"]
fn writer_objects() {
    let doc = word::open(Path::new(&std::env::var("WRITER_OBJECTS").unwrap())).unwrap();
    assert_eq!(doc.images.len(), 3);
    let mut pics = doc.images.values();
    let ring = pics.next().unwrap();
    assert_eq!(ring.flow, objects::Flow::Right);
    assert!(ring.alt.contains("Revisión"));
    assert_eq!(pics.next().unwrap().flow, objects::Flow::Block);
    assert_eq!(pics.next().unwrap().flow, objects::Flow::Inline);
    let b = Book::new(&doc);
    assert_eq!(b.frames(0).count(), 3);
    assert_eq!(b.len(), 1);
}

#[test]
fn inline_and_floating_objects() {
    use objects::{Flow, Source};
    let mut s = State::default();
    s.replace("Antes ");
    for kind in ["ellipse", "rect", "heart"] {
        let mut im = Source::sample(kind).render().unwrap();
        im.resize(45.);
        im.flow = Flow::Left;
        s.insert_image(im);
    }
    s.replace(" Después");
    let d = roundtrip(&s.doc);
    let b = Book::new(&d);
    let frames: Vec<_> = b.frames(0).collect();
    assert_eq!(frames.len(), 3);
    assert!(frames.windows(2).all(|v| v[0].x + v[0].w <= v[1].x + 0.1));
    let f = frames[1];
    let ratio = f.w / f.h;
    let mut resized = d.images[&f.at].clone();
    resized.resize(f.w * f.drag_scale(3, f.w, f.h));
    assert!((resized.w - 90.).abs() < 0.1);
    assert!((resized.w / resized.h - ratio).abs() < 0.001);
    let mut s = State {
        doc: Rc::new(d),
        ..Default::default()
    };
    s.move_image(f.at, s.doc.text.len(), false);
    assert_eq!(s.doc.images.len(), 3);
    assert!(s.doc.text.ends_with('\u{fffc}'));
}

#[test]
fn outline_move() {
    let mut s = State::default();
    s.replace("Uno\nTexto\nDetalle\nImagen \nDos\nDatos\nTres");
    for i in [0, 2, 4, 6] {
        s.go(s.doc.ranges()[i].start, false);
        s.style(if i == 2 { 2 } else { 1 })
    }
    s.go(s.doc.ranges()[3].end, false);
    s.insert_image(objects::Source::sample("heart").render().unwrap());
    s.go(s.doc.ranges()[5].end, false);
    s.insert_field(refs::Field::Note(
        false,
        "Nota de datos".into(),
        refs::uid(),
    ));
    let before = s.doc.text.clone();
    assert!(s.move_heading(0, true));
    assert!(s.doc.text.starts_with("Dos\nDatos[1]\nUno\nTexto\nDetalle"));
    assert_eq!(
        *s.doc.images.keys().next().unwrap(),
        s.doc.text.find('\u{fffc}').unwrap()
    );
    assert!(s.move_heading(2, false));
    assert_eq!(s.doc.text, before);
    assert!(!s.move_heading(0, false));
}

#[test]
fn long_references() {
    use refs::{Field, uid};
    let mut s = State::default();
    s.doc().initial.normal.number = true;
    s.doc().initial.normal.header = "HELION   /   CUADERNO DE CAMPO".into();
    s.doc().initial.normal.footer = "Edición de prueba   ·   Seguimiento de aves".into();
    s.replace("Cuaderno de campo");
    s.style(1);
    s.enter(false);
    s.generated("toc", "Índice");
    s.go(s.doc.text.len(), false);
    s.replace("Consulta el último recorrido en la ");
    s.insert_field(Field::Cross("Fin".into(), true));
    s.go(s.doc.text.len(), false);
    for i in 1..=49 {
        s.enter(true);
        if (i - 1) % 5 == 0 || i == 49 {
            s.style(1);
            s.replace(&format!(
                "Recorrido {i:02} · {}",
                [
                    "Mirador", "Ribera", "Bosque", "Humedal", "Pradera", "Laguna", "Quebrada",
                    "Estuario", "Delta", "Costa", "Regreso"
                ][if i == 49 { 10 } else { i / 5 }]
            ));
            if i == 49 {
                s.paras(|p| p.bookmark = "Fin".into())
            }
            s.enter(false)
        }
        s.format(|f| {
            f.bold = true;
            f.ink = 0x194970;
            f.size = 16.
        });
        s.replace(&format!("Ficha {i:02}   /   Observación de aves"));
        s.enter(false);
        s.format(|f| {
            f.bold = false;
            f.ink = 0x182334;
            f.size = 12.
        });
        s.replace("Anota la hora de inicio y la de término. Cuenta cada individuo una sola vez, aunque vuelva a entrar en el área de observación.");
        if i == 1 {
            s.insert_field(Field::Note(
                false,
                "Se recomienda mantener el mismo punto de observación durante diez minutos.".into(),
                uid(),
            ));
        }
        if i == 49 {
            s.insert_field(Field::Cite(
                "Helion. Guía de registro en terreno. Material de ejemplo.".into(),
                uid(),
            ));
        }
        for title in [
            "Fecha y hora",
            "Coordenadas",
            "Condiciones del cielo",
            "Especie y número de individuos",
            "Comportamiento",
            "Observaciones adicionales",
        ] {
            s.enter(false);
            s.replace(title);
            s.enter(false);
            s.replace("_________________________________________________________");
            s.paras(|p| p.after = 22.);
        }
    }
    s.enter(false);
    s.generated("bib", "Bibliografía");
    s.refresh_fields();
    assert_eq!(Book::new(&s.doc).len(), 50);
    assert!(s.doc.text.contains("pág. 50"));
    let at = s
        .doc
        .targets()
        .into_iter()
        .find(|t| t.title.starts_with("Recorrido 01"))
        .unwrap()
        .at;
    s.go(at, false);
    s.block("Preparación del recorrido\nAntes de salir, revisa los binoculares y lleva una ficha por punto de observación.",|_|{});
    s.style(1);
    s.paras(|p| p.page = true);
    let k = s.doc.index(s.pos);
    assert!(s.doc.paras[k + 2].page);
    assert_eq!(s.doc.paras[k + 2].level, 1);
    s.go(s.doc.ranges()[k + 1].start, false);
    s.go(s.doc.ranges()[k + 1].end, true);
    s.format(|f| *f = Font::default());
    s.go(s.doc.ranges()[k + 1].end, false);
    s.insert_field(Field::Note(
        false,
        "Comprueba la fecha y carga la batería del GPS.".into(),
        uid(),
    ));
    let b = Book::new(&s.doc);
    assert_eq!(b.len(), 51);
    assert!(s.doc.text.contains("pág. 51"));
    assert!(s.doc.text.contains("observación.[2]"));
    assert!(s.doc.text.contains("Regreso\t51"));
    assert!(s.doc.text.contains("[1]   Helion."));
    let v = roundtrip(&s.doc);
    assert_eq!(v.text, s.doc.text);
    assert_eq!(v.targets().len(), s.doc.targets().len());
    let mut reopened = State {
        doc: Rc::new(v),
        ..Default::default()
    };
    reopened.refresh_fields();
    assert_eq!(reopened.doc.text, s.doc.text);
    let pdf = b.pdf(&s.doc).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
    if let Ok(dir) = std::env::var("DOCS_FIXTURES") {
        let p = Path::new(&dir).join("Memoria.docx");
        fs::write(&p, word::encode(&s.doc).unwrap()).unwrap();
        fs::write(p.with_extension("pdf"), pdf).unwrap()
    }
}

#[test]
fn notes_and_captions() {
    let mut s = State::default();
    s.replace("Texto");
    s.insert_field(refs::Field::Note(true, "Fuente final".into(), refs::uid()));
    s.enter(false);
    s.generated("Figura", "0 · Mapa");
    s.go(s.doc.text.len(), false);
    s.generated("Tabla", "0 · Datos");
    s.go(s.doc.text.len(), false);
    s.generated("Figura", "0 · Esquema");
    let d = roundtrip(&s.doc);
    assert!(d.text.contains("Figura 2 · Esquema"));
    assert!(d.text.contains("Tabla 1 · Datos"));
    assert!(
        d.spans.iter().any(
            |r| matches!(&r.style.field,Some(refs::Field::Note(true,t,_)) if t=="Fuente final")
        )
    );
    assert_eq!(Book::new(&d).len(), 2)
}

#[test]
#[ignore = "set WRITER_REFS to the Writer round trip of Memoria.docx"]
fn writer_references() {
    let d = word::open(Path::new(&std::env::var("WRITER_REFS").unwrap())).unwrap();
    let notes = d
        .spans
        .iter()
        .filter(|s| matches!(s.style.field, Some(refs::Field::Note(..))))
        .count();
    assert_eq!(notes, 2);
    assert!(d.text.contains("pág. 51"));
    assert!(d.targets().iter().any(|t| t.name == "Fin"));
    assert!(
        d.spans
            .iter()
            .any(|s| s.style.link.as_deref() == Some("#Fin"))
    );
}

#[test]
fn atomic_note_edits() {
    let mut s = State::default();
    s.replace("A");
    s.insert_field(refs::Field::Note(false, "Fuente".into(), refs::uid()));
    s.go(3, false);
    assert_eq!(s.pos, 1);
    s.go(2, false);
    assert_eq!(s.pos, 4);
    s.anchor = 3;
    s.replace("");
    assert_eq!(s.doc.text, "A");
    s.insert_field(refs::Field::Cite("Autor. Obra.".into(), refs::uid()));
    s.replace(" texto normal");
    s.refresh_fields();
    assert_eq!(s.doc.text, "A[1] texto normal");
}

#[test]
fn shared_review() {
    use revisions::*;
    let ana = By {
        author: "Ana Soto".into(),
        date: "2026-04-14T10:00:00Z".into(),
    };
    let luis = By {
        author: "Luis Vera".into(),
        date: "2026-04-14T11:20:00Z".into(),
    };
    let mut s = State::default();
    s.style(1);
    s.replace("Plan de publicación");
    s.enter(false);
    s.replace("El equipo enviará el borrador el martes. La edición final se publicará en mayo.");
    let start = s.doc.text.find("el borrador").unwrap();
    s.doc().review.comments.push(Thread {
        range: start..start + "el borrador".len(),
        posts: vec![Post {
            by: ana.clone(),
            text: "¿Incluimos también las ilustraciones?".into(),
        }],
        resolved: false,
    });
    s.doc().review.track = true;
    let at = s.doc.text.find("martes").unwrap();
    s.go(at, false);
    s.go(at + 6, true);
    s.replace("jueves");
    for change in &mut s.doc().review.changes {
        change.by = ana.clone()
    }
    let at = s.doc.text.find("mayo").unwrap() + 4;
    s.go(at, false);
    s.replace(" de 2027");
    s.doc().review.changes.last_mut().unwrap().by = luis.clone();
    let original = roundtrip(&s.doc);
    assert!(original.review.track);
    assert_eq!(original.review.changes.len(), 3);
    assert_eq!(original.review.comments, s.doc.review.comments);
    s.doc = Rc::new(original);
    s.doc().review.comments[0].posts.push(Post {
        by: luis.clone(),
        text: "Sí. El equipo de diseño ya las entregó.".into(),
    });
    s.doc().review.comments[0].resolved = true;
    s.resolve_edit(Some(2), true);
    let d = roundtrip(&s.doc);
    assert_eq!(d.review.comments, s.doc.review.comments);
    assert_eq!(d.review.changes.len(), 2);
    assert_eq!(d.review.changes[0].removed, "martes");
    assert_eq!(d.review.changes[1].by, ana);
    assert_eq!(&d.text[d.review.comments[0].range.clone()], "el borrador");
    let mut old = d.clone();
    old.decide_all(false, false);
    assert!(old.text.contains("martes."));
    assert!(old.text.ends_with("mayo de 2027."));
    let mut final_doc = d.clone();
    final_doc.decide_all(true, false);
    assert!(final_doc.text.contains("jueves."));
    assert!(final_doc.review.changes.is_empty());
    let mut markup = d.clone();
    markup.decide_all(false, true);
    assert!(markup.text.contains("martesjueves"));
    if let Ok(dir) = std::env::var("DOCS_FIXTURES") {
        let path = Path::new(&dir).join("Revision.docx");
        fs::write(&path, word::encode(&d).unwrap()).unwrap();
        fs::write(path.with_extension("pdf"), Book::new(&d).pdf(&d).unwrap()).unwrap();
    }
}
#[test]
fn review_anchors() {
    use revisions::*;
    let mut e = Editor::new(Doc::default());
    e.change(false, |s| {
        s.replace("Árbol y río");
        s.doc().review.comments.push(Thread {
            range: 9..13,
            posts: vec![Post {
                by: By::now(),
                text: "Agua".into(),
            }],
            resolved: false,
        });
        s.doc().review.track = true;
        s.go(0, false);
        s.replace("Un ");
        s.replace("gran ");
    });
    assert_eq!(e.now.doc.review.changes.len(), 1);
    let d = roundtrip(&e.now.doc);
    assert_eq!(&d.text[d.review.comments[0].range.clone()], "río");
    e.change(false, |s| s.resolve_edit(None, false));
    assert_eq!(e.now.doc.text, "Árbol y río");
    e.history(false);
    assert_eq!(e.now.doc.text, "Un gran Árbol y río");
    e.change(false, |s| s.generated("toc", "Índice"));
    let d = roundtrip(&e.now.doc);
    assert_eq!(&d.text[d.review.comments[0].range.clone()], "río");
    assert_eq!(&d.text[d.review.changes[0].range.clone()], "Un gran ");
}
#[test]
fn review_edits() {
    let mut s = State::default();
    s.replace("abcde");
    s.doc().review.track = true;
    for i in (1..4).rev() {
        s.go(i, false);
        s.go(i + 1, true);
        s.replace("")
    }
    assert_eq!(s.doc.text, "ae");
    s.resolve_edit(None, false);
    assert_eq!(s.doc.text, "abcde");
    s.go(1, false);
    s.replace("xx");
    s.go(1, true);
    s.replace("");
    assert!(s.doc.review.changes.is_empty());
}

#[test]
#[ignore = "set WRITER_REVIEW to a Writer round trip of Revision.docx"]
fn writer_review() {
    let d = word::open(Path::new(&std::env::var("WRITER_REVIEW").unwrap())).unwrap();
    assert_eq!(d.review.comments.len(), 1);
    let t = &d.review.comments[0];
    assert!(t.resolved);
    assert_eq!(t.posts.len(), 2);
    assert_eq!(t.posts[0].by.author, "Ana Soto");
    assert_eq!(t.posts[1].by.author, "Luis Vera");
    assert_eq!(&d.text[t.range.clone()], "el borrador");
    assert_eq!(d.review.changes.len(), 2);
    assert_eq!(d.review.changes[0].removed, "martes");
    assert_eq!(&d.text[d.review.changes[1].range.clone()], "jueves");
    assert!(d.text.contains("mayo de 2027."));
    let mut original = roundtrip(&d);
    original.decide_all(false, false);
    assert!(original.text.contains("el martes."));
    assert!(original.text.contains("mayo de 2027."));
}

#[test]
fn overlapping_review_deletions() {
    let mut s = State::default();
    s.replace("árbol");
    s.doc().review.track = true;
    s.go(2, false);
    s.go(3, true);
    s.replace("");
    s.go(0, false);
    s.go(5, true);
    s.replace("otro");
    let mut d = roundtrip(&s.doc);
    d.decide_all(false, false);
    assert_eq!(d.text, "árbol");
}

#[test]
#[ignore = "DOCS_PAGES=10, 100 or 300, run individually"]
fn benchmark_pages() {
    use std::time::Instant;
    let n: usize = std::env::var("DOCS_PAGES").unwrap().parse().unwrap();
    let mut d = Doc::default();
    let text =
        "El informe reúne las propuestas de cada equipo y detalla la evolución del trimestre. ";
    d.replace(
        0..0,
        &(0..n * 8)
            .map(|j| format!("{} · {}", j + 1, text.repeat(3)))
            .collect::<Vec<_>>()
            .join("\n"),
        &Font::default(),
    );
    for j in (8..n * 8).step_by(8) {
        d.paras[j].page = true;
    }
    let tmp = std::env::temp_dir().join(format!("{}.docx", glib::uuid_string_random()));
    fs::write(&tmp, word::encode(&d).unwrap()).unwrap();
    drop(d);
    let t = Instant::now();
    let mut e = Editor::new(word::open(&tmp).unwrap());
    let open = t.elapsed();
    fs::remove_file(tmp).unwrap();
    assert_eq!(e.book.len(), n);
    e.go(e.now.doc.text.len(), false);
    let t = Instant::now();
    for _ in 0..10 {
        e.change(true, |s| s.replace("x"))
    }
    let edit = t.elapsed() / 10;
    assert_eq!(e.book.recomposed, 1);
    let surface = gtk::cairo::ImageSurface::create(gtk::cairo::Format::ARgb32, 900, 1200).unwrap();
    let c = gtk::cairo::Context::new(&surface).unwrap();
    let t = Instant::now();
    for j in 0..n {
        let page = e.book.at_y(e.book.origin(j, 1.) + 1., 1.);
        e.book.paint(&c, &e.now.doc, page, 0..0, None);
    }
    let paint = t.elapsed() / n as u32;
    let t = Instant::now();
    let pdf = e.book.pdf(&e.now.doc).unwrap();
    let export = t.elapsed();
    assert!(pdf.len() > 100);
    let mem = fs::read_to_string("/proc/self/status").unwrap();
    println!(
        "BENCH {n} {open:?} {edit:?} {paint:?} {export:?} {}",
        mem.lines().find(|l| l.starts_with("VmHWM")).unwrap()
    );
}

#[test]
fn incremental_pages_match_full() {
    let mut d = Doc::default();
    d.replace(
        0..0,
        &(0..90)
            .map(|j| format!("{j} · {}", "Edición rápida. ".repeat(14)))
            .collect::<Vec<_>>()
            .join("\n"),
        &Font::default(),
    );
    d.initial.columns = 2;
    d.paras[30].page = true;
    d.paras[44].keep_next = true;
    let mut e = Editor::new(d);
    for (paragraph, txt) in [
        (89, "ñ"),
        (12, "ó"),
        (45, "un cambio que ocupa varias líneas ".repeat(24).as_str()),
        (5, ""),
        (87, "final"),
    ] {
        let r = e.now.doc.ranges()[paragraph].clone();
        e.go(r.end, false);
        if txt.is_empty() {
            e.go(r.start, true)
        }
        e.change(true, |s| s.replace(txt));
        if paragraph == 89 {
            assert_eq!(e.book.recomposed, 1)
        }
        if paragraph == 12 {
            assert!(e.book.recomposed < 78)
        }
        let full = Book::new(&e.now.doc);
        assert_eq!(full.len(), e.book.len());
        assert_eq!(full.lines.len(), e.book.lines.len());
        for (a, b) in full.lines.iter().zip(&e.book.lines) {
            assert_eq!(
                (a.start, a.end, a.x, a.y, a.page, a.cx(a.end)),
                (b.start, b.end, b.x, b.y, b.page, b.cx(b.end))
            );
        }
    }
}

#[test]
#[ignore = "isolated GTK display"]
fn keyboard_and_accessibility() {
    use gdk::{Key as K, ModifierType as M};
    use gtk::subclass::prelude::*;
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.DocsAccessTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let u = build(&app, Doc::default(), None);
    u.im.emit_by_name::<()>("commit", &[&"Árbol 🌿"]);
    let imp = u.area.imp();
    assert_eq!(imp.caret_position(), 7);
    assert!(u.key(K::Left, M::SHIFT_MASK));
    assert_eq!(imp.selection()[0].start(), 6);
    assert_eq!(imp.selection()[0].length(), 1);
    assert_eq!(imp.contents(6, 7).unwrap().as_ref(), "🌿\0".as_bytes());
    assert_eq!(
        imp.contents_at(1, gtk::AccessibleTextGranularity::Word)
            .unwrap()
            .2
            .as_ref(),
        "Árbol".as_bytes()
    );
    u.key(K::BackSpace, M::empty());
    u.key(K::Return, M::empty());
    u.change(false, |s| s.insert_table("A\tB\nC\tD"));
    assert!(u.key(K::Tab, M::empty()));
    assert!(imp.cell.borrow().ends_with("2 · B"));
    u.im.emit_by_name::<()>("commit", &[&"Ú"]);
    assert!(u.e.borrow().now.doc.text.contains("ÚB"));
    u.key(K::ISO_Left_Tab, M::SHIFT_MASK);
    assert!(imp.cell.borrow().ends_with("1 · A"));
    u.key(K::F6, M::empty());
    assert!(!u.area.is_focus());
    u.key(K::F6, M::empty());
    assert!(u.area.is_focus());
    u.command("Idioma de la interfaz");
}

#[test]
#[ignore = "isolated GTK display and DOCS_SHOTS"]
fn visual_matrix() {
    adw::init().unwrap();
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let app = adw::Application::builder()
        .application_id("io.github.exo273.DocsVisualTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let u = build(&app, sample::example(), None);
    let folder = PathBuf::from(std::env::var("DOCS_SHOTS").unwrap());
    let ctx = glib::MainContext::default();
    let settle = || {
        for _ in 0..35 {
            while ctx.pending() {
                ctx.iteration(false);
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let snap = |win: &gtk::Window, name: &str| {
        let widget = gtk::WidgetPaintable::new(Some(win));
        let snapshot = gtk::Snapshot::new();
        widget.snapshot(&snapshot, win.width() as f64, win.height() as f64);
        let node = snapshot.to_node().unwrap();
        let tex = win.renderer().unwrap().render_texture(&node, None);
        tex.save_to_png(folder.join(format!("{name}.png"))).unwrap();
    };
    for theme in ["Claro", "Oscuro"] {
        ribbon::theme(theme);
        settle();
        assert!(u.tabs.height() >= u.tabs.first_child().unwrap().height());
        assert!(u.rail.width() >= 132);
        snap(u.win.upcast_ref(), theme);
        u.command("Idioma de la interfaz");
        settle();
        let dialog = gtk::Window::list_toplevels()
            .into_iter()
            .filter_map(|v| v.downcast::<gtk::Window>().ok())
            .find(|w| w.is_visible() && w.is_modal())
            .unwrap();
        snap(&dialog, &format!("{theme}-dialog"));
        dialog.close();
    }
}

#[test]
fn release_corpus() {
    for name in [
        "fixtures/Word16",
        "fixtures/Writer",
        "Bienvenida",
        "Contrato",
        "Memoria",
        "Objetos",
        "Revision",
        "Secciones",
        "Tablas",
    ] {
        let path = format!("{name}.docx");
        let original = word::open(Path::new(&path)).unwrap();
        if name == "fixtures/Word16" {
            for t in [
                "Text before",
                "Table",
                "Between",
                "Text after",
                "Donec semper",
            ] {
                assert_eq!(original.text.matches(t).count(), 1, "{t}");
            }
            assert!(original.warnings.iter().any(|w| w.contains("anidada")));
        }
        if name == "fixtures/Writer" {
            assert!(original.text.contains("Edición con ñ y tildes."))
        }
        let mut e = Editor::new(original);
        let saved = e.now.doc.clone();
        e.go(saved.text.len(), false);
        e.change(true, |s| s.replace(" · OK"));
        e.history(false);
        assert_eq!(e.now.doc.text, saved.text);
        e.history(true);
        assert!(e.now.doc.text.ends_with(" · OK"));
        word::checked_docx(&e.now.doc).unwrap_or_else(|err| panic!("{name} {err}"));
        let copy = roundtrip(&e.now.doc);
        let d = &e.now.doc;
        assert_eq!(d.text, copy.text, "{name}");
        assert_eq!(
            copy.images.keys().collect::<Vec<_>>(),
            d.images.keys().collect::<Vec<_>>(),
            "{name}"
        );
        for (at, im) in &copy.images {
            assert_eq!(im.alt, d.images[at].alt);
            assert_eq!(im.png, d.images[at].png);
        }
        assert_eq!(copy.review.comments.len(), d.review.comments.len());
        assert_eq!(copy.review.changes.len(), d.review.changes.len());
        let pages = Book::new(&copy).len();
        println!(
            "{name} · {} páginas · {} imágenes · {} avisos",
            pages,
            copy.images.len(),
            d.warnings.len()
        );
        assert_eq!(pages, e.book.len(), "{name}");
    }
}

#[test]
#[ignore = "isolated GTK display and DOCS_BENCH"]
fn perf_scroll() {
    use gtk::subclass::prelude::*;
    use std::time::Instant;
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.DocsBench")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    let t = Instant::now();
    let doc = word::open(&PathBuf::from(std::env::var("DOCS_BENCH").unwrap())).unwrap();
    eprintln!("import {:?}", t.elapsed());
    let u = build(&app, doc, None);
    let ctx = glib::MainContext::default();
    for _ in 0..30 {
        while ctx.pending() {
            ctx.iteration(false);
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let adj = u.scroll.vadjustment();
    eprintln!(
        "pages {} height {} viewport {}",
        u.e.borrow().book.len(),
        u.area.height(),
        adj.page_size()
    );
    // Drive the real viewport once per frame, including GTK rendering and presentation.
    let frames = Rc::new(RefCell::new(Vec::new()));
    let ticks = frames.clone();
    let scroll = adj.clone();
    u.area.add_tick_callback(move |_, _| {
        let mut ticks = ticks.borrow_mut();
        ticks.push(Instant::now());
        if ticks.len() > 120 {
            return glib::ControlFlow::Break;
        }
        scroll.set_value((scroll.upper() - scroll.page_size()) * (ticks.len() - 1) as f64 / 119.);
        glib::ControlFlow::Continue
    });
    let start = Instant::now();
    while frames.borrow().len() < 121 {
        ctx.iteration(false);
        assert!(start.elapsed().as_secs() < 20);
    }
    let mut intervals = frames
        .borrow()
        .windows(2)
        .map(|w| w[1] - w[0])
        .collect::<Vec<_>>();
    intervals.sort();
    eprintln!(
        "GTK frame intervals median {:?} p95 {:?} max {:?}",
        intervals[60], intervals[113], intervals[119]
    );
    for mode in 0..3 {
        let mut times = vec![];
        for i in 0..30 {
            let t = Instant::now();
            if mode == 2 {
                u.change(true, |s| s.replace("x"));
            } else {
                if mode == 0 {
                    adj.set_value((adj.upper() - adj.page_size()) * i as f64 / 29.);
                }
                let snap = gtk::Snapshot::new();
                WidgetImpl::snapshot(u.area.imp(), &snap);
                let bounds = snap.to_node().unwrap().bounds();
                let e = u.e.borrow();
                let k = u.scale();
                let page = e.book.at_y(adj.value() + adj.page_size() * 0.5, k);
                let y = e.book.origin(page, k);
                assert!(
                    bounds.y() as f64 <= y
                        && (bounds.y() + bounds.height()) as f64 >= y + e.book.paper(page).h * k
                );
            }
            times.push(t.elapsed());
        }
        times.sort();
        eprintln!(
            "{} median {:?} p95 {:?} max {:?}",
            ["scroll recording", "steady recording", "edit"][mode],
            times[15],
            times[28],
            times[29]
        );
    }
}

#[test]
fn complex_reflow_matches_fresh_layout() {
    for file in ["Objetos.docx", "Tablas.docx", "Secciones.docx"] {
        let mut e = Editor::new(word::open(Path::new(file)).unwrap());
        for edit in ["á", " texto largo ", "\n", "otro párrafo"] {
            e.change(true, |s| s.replace(edit));
            let full = Book::new(&e.now.doc);
            assert_eq!(full.len(), e.book.len());
            assert_eq!(full.lines.len(), e.book.lines.len());
            for (a, b) in full.lines.iter().zip(&e.book.lines) {
                assert_eq!(
                    (a.start, a.end, a.x, a.y, a.page, a.cx(a.end)),
                    (b.start, b.end, b.x, b.y, b.page, b.cx(b.end))
                );
            }
        }
    }
}

#[test]
fn vertical_cell_hit_testing_and_pdf() {
    for mode in ["bt-lr", "tb-rl90", "tb-lr", "tb-rl"] {
        let mut d = Doc::default();
        d.append("Árbol de colores y más palabras", &Font::default());
        let mut row = table::GridRow {
            height: 68.,
            ..Default::default()
        }.normalized(1);
        row.cells[0].odt_box = Some(table::CellBox {
            writing_mode: Some(mode),
            ..Default::default()
        });
        d.paras[0].table = Some(row);
        let b = Book::new(&d);
        assert!(b.lines.len() >= 2);
        let l = &b.lines[0];
        let (x, y, w, h) = l.caret(2);
        assert!(w > h);
        assert_eq!(y < l.caret(0).1, mode == "bt-lr");
        assert_eq!(b.hit(0, x + w / 2., y), 2);
        assert_eq!(l.x > b.lines[1].x, mode.starts_with("tb-rl"));
        assert_eq!(l.y, b.lines[1].y);
        assert!(b.pdf(&d).is_ok());
    }
}

#[test]
fn vertical_paragraph_wraps_across_pages() {
    let mut d = Doc::default();
    d.initial.paper.margins = [20.; 4];
    d.initial.paper.w = 105.;
    d.initial.paper.h = 140.;
    d.append(&"abc ".repeat(120), &Font::default());
    d.paras[0].odt_direction = Some("tb-rl");
    let b = Book::new(&d);
    assert!(b.len() > 1);
    assert!(b.lines.iter().all(|l| l.y >= 20. && l.y + l.h <= 120.01));
    assert_eq!(b.lines.last().unwrap().end, d.text.len());
}

#[test]
fn partial_rotation_keeps_neighboring_text_and_cursor() {
    for angle in [90, 270] {
        for fixed in [true, false] {
            let mut d = Doc::default();
            d.append("Antes ", &Font::default());
            d.append(
                "Árbol",
                &Font {
                    odt_rotation: Some((angle as f64, fixed)),
                    ..Font::default()
                },
            );
            d.append(" fin", &Font::default());
            let b = Book::new(&d);
            let l = &b.lines[0];
            let (x, y, w, h) = l.caret(8);
            assert!(w > h);
            assert_eq!(y < l.caret(6).1, angle == 90);
            assert_eq!(b.hit(0, x + w / 2., y), 8);
            assert!(l.cx(12) > l.cx(6));
            assert!(l.cx(13) > l.cx(12));
            assert!(b.pdf(&d).is_ok());
        }
    }
}

#[test]
fn inline_picture_in_vertical_text_stays_upright() {
    for mode in ["tb-lr", "tb-rl", "bt-lr", "tb-rl90"] {
        let mut d = Doc::default();
        d.append("Á\u{fffc} fin", &Font::default());
        let surf = cairo::ImageSurface::create(cairo::Format::ARgb32, 80, 40).unwrap();
        let mut png = vec![];
        surf.write_to_png(&mut png).unwrap();
        d.images.insert(2, word::image(&png, 200.).unwrap());
        d.paras[0].odt_direction = Some(mode);
        let b = Book::new(&d);
        let f = b.frames(0).next().unwrap();
        let l = &b.lines[0];
        assert!(
            (f.w - 60.).abs() < 0.1 && (f.h - 30.).abs() < 0.1,
            "{mode} {} {}",
            f.w,
            f.h
        );
        assert!((f.y - l.caret(2).1.min(l.caret(5).1)).abs() < 0.1);
        assert!(b.pdf(&d).is_ok());
    }
}

#[test]
fn nested_quarter_turns_keep_utf8_hits() {
    for mode in ["tb-lr", "tb-rl", "bt-lr", "tb-rl90"] {
        for angle in [90, 270] {
            let mut d = Doc::default();
            d.paras[0].odt_direction = Some(mode);
            d.append("A ", &Font::default());
            d.append("Árbol", &Font {
                odt_rotation: Some((angle as f64, true)),
                ..Default::default()
            });
            d.append(" B", &Font::default());
            let b = Book::new(&d);
            let l = &b.lines[0];
            let (x, y, w, h) = l.caret(4);
            assert!(w < h);
            assert_eq!(x > l.caret(2).0, (mode == "bt-lr") == (angle == 270));
            assert_eq!(b.hit(0, x + w / 2., y + h / 2.), 4);
            assert!(b.pdf(&d).is_ok());
        }
    }
}

#[test]
fn oblique_text_hits_follow_the_glyph_axis() {
    for mode in [None, Some("tb-rl"), Some("bt-lr")] {
        for angle in [12.5, 45., 123., 180., 238., 345.] {
            let mut d = Doc::default();
            d.paras[0].odt_direction = mode;
            d.append("A ", &Font::default());
            d.append("Árbol", &Font {
                odt_rotation: Some((angle, true)),
                ..Default::default()
            });
            d.append(" B", &Font::default());
            let b = Book::new(&d);
            for at in [4, 5, 6] {
                let (x, y, w, h) = b.lines[0].caret(at);
                assert_eq!(b.hit(0, x + w / 2., y + h / 2.), at, "{angle} {mode:?}");
            }
            assert!(b.pdf(&d).is_ok());
        }
    }
}
