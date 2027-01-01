use super::*;
use ironcalc::base::{Function, expressions::types::CellReferenceRC, language::get_language};

fn catalog() -> Vec<(String, String)> {
    let es = get_language("es").unwrap();
    let en = get_language("en").unwrap();
    let mut rows = Function::into_iter()
        .map(|f| (f.to_localized_name(es), f.to_localized_name(en)))
        .collect::<Vec<_>>();
    rows.sort();
    rows
}
pub fn translate(m: &Book, s: u32, pos: Pos, formula: &str) -> String {
    let context = CellReferenceRC {
        sheet: m.get_model().workbook.worksheets[s as usize].name.clone(),
        row: pos.0,
        column: pos.1,
    };
    m.get_model().internal_formula_to_display(formula, &context)
}
pub fn browser(u: &Rc<Ui>, d: &gtk::Window, area: &Row) {
    let search = Entry::builder()
        .placeholder_text(tr("Buscar en español o inglés, o pegar =SUM(A1:A5)"))
        .margin_start(14)
        .margin_end(14)
        .margin_bottom(8)
        .max_length(8192)
        .build();
    area.append(&search);
    let rows = Row::new(Vertical, 2);
    let view = gtk::ScrolledWindow::builder()
        .min_content_height(270)
        .min_content_width(460)
        .child(&rows)
        .build();
    area.append(&view);
    let data = catalog();
    let ui = Rc::downgrade(u);
    let window = d.downgrade();
    let results = rows.clone();
    let update = move |entry: &Entry| {
        let Some(u) = ui.upgrade() else { return };
        while let Some(w) = rows.first_child() {
            rows.remove(&w)
        }
        let query = entry.text();
        let q = query.trim();
        let make = |primary: &str, secondary: &str, formula: String| {
            let b = Button::new();
            b.add_css_class("flat");
            let line = Row::new(Horizontal, 12);
            let left = label(primary);
            left.set_hexpand(true);
            left.set_xalign(0.);
            left.set_max_width_chars(30);
            let right = label(secondary);
            right.add_css_class("dim-label");
            line.append(&left);
            line.append(&right);
            b.set_child(Some(&line));
            b.set_tooltip_text(Some(&formula));
            let dialog = window.clone();
            bind(&b, &u, move |u| {
                if let Some(d) = dialog.upgrade() {
                    d.close()
                }
                u.edit(Some(&formula))
            });
            rows.append(&b)
        };
        if q.starts_with('=') {
            let local = translate(&u.book.borrow(), u.sheet.get(), u.anchor.get(), q);
            make(
                &local,
                if local == q {
                    "Insertar sin cambios"
                } else {
                    "Insertar traducción"
                },
                local.clone(),
            );
        } else {
            let key = q.to_uppercase();
            for (local, english) in &data {
                if local.contains(&key) || english.contains(&key) {
                    let secondary = if diagnostics::provider(english) {
                        format!("{english} · {}", tr("Proveedor externo no conectado"))
                    } else if english.starts_with("FORECAST.ETS") {
                        format!("{english} · {}", tr("Estimación ETS"))
                    } else {
                        english.clone()
                    };
                    make(local, &secondary, format!("={local}("))
                }
            }
            if rows.first_child().is_none() {
                rows.append(&label("Sin coincidencias en el catálogo local"))
            }
        }
        view.vadjustment().set_value(0.);
    };
    update(&search);
    search.connect_changed(update);
    search.connect_activate(move |_| {
        if let Some(b) = results.first_child().and_downcast::<Button>() {
            b.emit_clicked()
        }
    });
    d.set_default_widget(None::<&Button>);
    search.grab_focus();
}

#[test]
fn bilingual_names() {
    let entries = catalog();
    let es = get_language("es").unwrap();
    for (local, en) in entries {
        let f = es.functions.lookup(&local).unwrap();
        assert_eq!(
            f.to_localized_name(get_language("en").unwrap()),
            en,
            "{local}"
        );
    }
    let book = empty();
    assert_eq!(
        translate(&book, 0, (1, 1), r#"=IF(A2>1.5,SUM(B2:D2),"SUM, IF")"#),
        r#"=SI(A2>1,5;SUMA(B2:D2);"SUM, IF")"#
    );
}

#[test]
fn excel_edge_cases() {
    let mut m = empty();
    for (i, (formula, want)) in [
        ("=YEAR(1)", 1900.),
        ("=DAY(60)", 29.),
        ("=MONTH(0)", 1.),
        ("=SUMXMY2(2,4)", 4.),
        ("=VAR(TRUE,FALSE,TRUE)", 1. / 3.),
        ("=SUMSQ(TRUE,TRUE,FALSE)", 2.),
        ("=AVEDEV(TRUE,FALSE)", 0.5),
        ("=DEVSQ(\"1\",\"2\",2)", 2. / 3.),
    ]
    .into_iter()
    .enumerate()
    {
        let row = i as i32 + 1;
        let local = translate(&m, 0, (row, 1), formula);
        m.set_user_input(0, row, 1, &local).unwrap();
        let CellValue::Number(v) = m.get_model().get_cell_value_by_index(0, row, 1).unwrap() else {
            panic!("{local}")
        };
        assert!((v - want).abs() < 1e-9, "{local} {v}");
    }
    for (r, c, t) in [(1, 2, "A"), (2, 2, "B"), (2, 3, "4"), (2, 4, "5")] {
        m.set_user_input(0, r, c, t).unwrap();
    }
    m.set_user_input(0, 1, 6, r#"=BUSCARX("B";B1:B2;C1:D2)"#)
        .unwrap();
    assert_eq!(value(&m, 0, 1, 6), "4");
    assert_eq!(value(&m, 0, 1, 7), "5");
    m.set_user_input(0, 2, 6, r#"=BUSCARV("B";B:D;3;FALSO)"#)
        .unwrap();
    assert_eq!(value(&m, 0, 2, 6), "5");
}

#[test]
fn forecast_ets_linear() {
    let mut m = empty();
    for row in 1..=4 {
        m.set_user_input(0, row, 1, &row.to_string()).unwrap();
        m.set_user_input(0, row, 2, &(row * 10).to_string())
            .unwrap();
    }
    let expected = ["50", "0", "1", "1"];
    for (row, input) in [
        "=FORECAST.ETS(5,B1:B4,A1:A4)",
        "=FORECAST.ETS.CONFINT(5,B1:B4,A1:A4)",
        "=FORECAST.ETS.SEASONALITY(B1:B4,A1:A4)",
        "=FORECAST.ETS.STAT(B1:B4,A1:A4,8)",
    ]
    .iter()
    .enumerate()
    {
        let row = row as i32 + 1;
        let formula = translate(&m, 0, (row, 3), input);
        assert!(formula.starts_with("=PRONOSTICO.ETS"), "{formula}");
        m.set_user_input(0, row, 3, &formula).unwrap();
        assert_eq!(
            value(&m, 0, row, 3),
            expected[row as usize - 1],
            "{formula}"
        );
    }
}

#[cfg(test)]
mod aggregate_tests {
    use super::*;
    fn check(m: &Book, row: i32, want: f64) {
        let v = m.get_model().get_cell_value_by_index(0, row, 2).unwrap();
        let CellValue::Number(n) = v else {
            panic!("B{row}: {}", value(m, 0, row, 2))
        };
        assert!((n - want).abs() < 1e-10, "B{row}: {n} vs {want}");
    }
    #[test]
    fn operations_and_roundtrip() {
        let mut m = empty();
        for (r, v) in ["1", "2", "2", "3", "7"].iter().enumerate() {
            m.set_user_input(0, r as i32 + 1, 1, v).unwrap()
        }
        let cases = [
            3.,
            5.,
            5.,
            7.,
            1.,
            84.,
            5.5_f64.sqrt(),
            4.4_f64.sqrt(),
            15.,
            5.5,
            4.4,
            2.,
            2.,
            3.,
            2.,
            2.,
            2.,
            2.,
            1.5,
        ];
        for op in 1..=19 {
            let extra = match op {
                14 | 15 => ",2",
                16 | 18 => ",0.5",
                17 | 19 => ",1",
                _ => "",
            };
            let en = format!("=AGGREGATE({op},0,A1:A5{extra})");
            let local = translate(&m, 0, (op, 2), &en);
            assert!(local.starts_with("=AGREGADO("), "{local}");
            m.set_user_input(0, op, 2, &local).unwrap();
            check(&m, op, cases[op as usize - 1]);
        }
        let data = encode(&m).unwrap();
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&data)).unwrap();
        let sheet =
            std::io::read_to_string(zip.by_name("xl/worksheets/sheet1.xml").unwrap()).unwrap();
        assert!(sheet.contains("_xlfn.AGGREGATE("));
        let mut n = decode(&data).unwrap();
        for (i, x) in cases.into_iter().enumerate() {
            check(&n, i as i32 + 1, x)
        }
        n.set_user_input(0, 5, 1, "12").unwrap();
        check(&n, 9, 20.);
    }

    #[test]
    fn errors_and_arrays() {
        let mut m = empty();
        for (i, x) in [
            "=1/0",
            "72",
            "30",
            "=RAIZ(-1)",
            "31",
            "96",
            "32",
            "81",
            "33",
            "53",
            "34",
        ]
        .iter()
        .enumerate()
        {
            m.set_user_input(0, i as i32 + 1, 1, x).unwrap();
        }
        for (i, (args, result)) in [
            ("4;6;A1:A11", "96"),
            ("14;6;A1:A11;3", "72"),
            ("15;6;A1:A11", "#¡VALOR!"),
            ("12;4;A1:A11", "#¡DIV/0!"),
            ("15;6;A1:A11;0", "#¡NUM!"),
            ("2;0;A:A", "9"),
            ("3;4;A1:A11", "11"),
            ("3;6;A1:A11", "9"),
            ("9;8;A1:A11", "#¡VALOR!"),
            ("14;6;A1:A11/(A1:A11<90);1", "81"),
            ("9;;A2:A3;A5", "133"),
            ("19;6;A1:A11;4", "#¡NUM!"),
            ("13;6;A1:A11", "#N/A"),
        ]
        .into_iter()
        .enumerate()
        {
            let row = i as i32 + 1;
            m.set_user_input(0, row, 2, &format!("=AGREGADO({args})"))
                .unwrap();
            assert_eq!(value(&m, 0, row, 2), result, "{args}");
        }
    }
    #[test]
    fn ignore_errors_and_preserve_small_amounts() {
        let mut m = empty();
        for (i, v) in [
            "100000000000000",
            "0,01",
            "-100000000000000",
            "=1/0",
            "=SUBTOTALES(9;A2:A2)*2",
        ]
        .iter()
        .enumerate()
        {
            m.set_user_input(0, i as i32 + 1, 1, v).unwrap();
        }
        m.set_rows_hidden(0, 2, 2, true).unwrap();
        for opt in 0..8 {
            m.set_user_input(0, opt + 1, 2, &format!("=AGREGADO(9;{opt};A:A)"))
                .unwrap();
            if opt & 2 == 0 {
                assert_eq!(value(&m, 0, opt + 1, 2), "#¡DIV/0!")
            } else {
                check(
                    &m,
                    opt + 1,
                    (if opt & 1 == 0 { 0.01 } else { 0. }) + (if opt >= 4 { 0.02 } else { 0. }),
                );
            }
        }
    }

    #[test]
    fn visibility_and_nested_totals() {
        let mut m = empty();
        for (i, x) in [
            "2",
            "4",
            "6",
            "=SUBTOTALES(9;A1:A3)",
            "=AGREGADO(9;0;A1:A3)",
            "=1/0",
        ]
        .iter()
        .enumerate()
        {
            m.set_user_input(0, i as i32 + 1, 1, x).unwrap();
        }
        for opts in 0..8 {
            m.set_user_input(0, opts + 1, 2, &format!("=AGREGADO(9;{opts};A1:A5)"))
                .unwrap();
        }
        m.set_user_input(0, 9, 2, "=SUBTOTALES(110;A1:A3)").unwrap();
        m.set_user_input(0, 10, 2, "=SUBTOTALES(111;A1:A3)")
            .unwrap();
        m.set_rows_hidden(0, 2, 2, true).unwrap();
        for (i, x) in [12., 8., 12., 8., 36., 32., 36., 32., 8., 4.]
            .into_iter()
            .enumerate()
        {
            check(&m, i as i32 + 1, x)
        }
        m.set_rows_hidden(0, 2, 2, false).unwrap();
        check(&m, 2, 12.);
        check(&m, 9, 4.);
        m.undo().unwrap();
        check(&m, 2, 8.);
        m.redo().unwrap();
        check(&m, 2, 12.);
    }
}

#[cfg(test)]
mod compatibility_rc6 {
    use super::*;
    fn formula(m: &mut Book, row: i32, expr: &str) {
        let local = translate(m, 0, (row, 5), expr);
        m.set_user_input(0, row, 5, &local).unwrap();
    }

    #[test]
    fn regional_text_dates_and_amounts() {
        let mut m = empty();
        let cases = [
            (r#"=FIXED(1234.5,2)"#, "1.234,50", "1,234.50"),
            (r#"=DOLLAR(1234.5,2)"#, "$1.234,50", "$1,234.50"),
            (r#"=VALUE(FIXED(1234.5,2))"#, "1234,5", "1234,5"),
            (r#"=VALUE("1,,000")"#, "#¡VALOR!", "#¡VALOR!"),
            (r#"=VALUE("1..000")"#, "#¡VALOR!", "#¡VALOR!"),
            (r#"=DAY(DATEVALUE("03/04/2025"))"#, "3", "4"),
            (r#"=MONTH(DATEVALUE("2025-04-03"))"#, "4", "4"),
            (r#"=DAY(DATEVALUE("27/02/2024"))"#, "27", "27"),
            (r#"=DATEVALUE("29/02/1900")"#, "60", "60"),
            (r#"=NUMBERVALUE("1,000")"#, "1", "1000"),
            (r#"=NUMBERVALUE("1.234,50")"#, "1234,5", "#¡VALOR!"),
            (r#"=NUMBERVALUE("1,234.50")"#, "#¡VALOR!", "1234,5"),
            (r#"=NUMBERVALUE("1 234,50",",a",".b")"#, "1234,5", "1234,5"),
            (r#"=NUMBERVALUE("300%%")"#, "0,03", "0,03"),
            (r#"=NUMBERVALUE("")"#, "0", "0"),
            (r#"=NUMBERVALUE("1,2,3",",",".")"#, "#¡VALOR!", "#¡VALOR!"),
        ];
        for (i, (expr, _, _)) in cases.iter().enumerate() {
            formula(&mut m, i as i32 + 1, expr);
        }
        for us in [false, true] {
            m.set_us_text_numbers(us);
            let copy = decode(&m.snapshot()().unwrap()).unwrap();
            for (i, (expr, es, en)) in cases.iter().enumerate() {
                let expected = if us { en } else { es };
                for book in [&m, &copy] {
                    assert_eq!(value(book, 0, i as i32 + 1, 5), *expected, "{expr} US={us}");
                }
            }
        }
    }

    #[test]
    fn numeric_text_region_follows_book() {
        let mut m = empty();
        formula(&mut m, 1, r#"=VALUE("$1,000")"#);
        formula(&mut m, 2, r#"=TEXT(534,"$#,##0.00")"#);
        formula(&mut m, 3, r#"=DOLLAR(DOLLAR(1))"#);
        assert_eq!(value(&m, 0, 1, 5), "1");
        assert_eq!(value(&m, 0, 2, 5), "$534,00");
        assert_eq!(value(&m, 0, 3, 5), "$1,00");
        m.set_us_text_numbers(true);
        m.record(0);
        assert_eq!(value(&m, 0, 1, 5), "1000");
        m.travel(true).unwrap();
        assert_eq!(value(&m, 0, 1, 5), "1");
        m.travel(false).unwrap();
        let mut copy = decode(&m.snapshot()().unwrap()).unwrap();
        assert!(copy.us_text_numbers());
        assert_eq!(value(&copy, 0, 1, 5), "1000");
        assert_eq!(value(&copy, 0, 2, 5), "$534.00");
        assert_eq!(value(&copy, 0, 3, 5), "$1.00");
        copy.set_user_input(0, 4, 5, "=SUMA(1,5;2)").unwrap();
        assert_eq!(value(&copy, 0, 4, 5), "3,5");
    }

    #[test]
    fn scalar_and_area_rules() {
        let mut m = empty();
        for (r, c, v) in [
            (1, 1, "texto"),
            (2, 1, "2"),
            (1, 2, "1"),
            (2, 2, "4"),
            (1, 3, "0"),
            (2, 3, "0"),
        ] {
            m.set_user_input(0, r, c, v).unwrap();
        }
        let cases = [
            (r#"="a"&(2<3)&"b""#, "aTRUEb"),
            ("=SUMPRODUCT(A1:A1,B1:B1)", "#¡VALOR!"),
            ("=SUMPRODUCT(A1:A2,B1:B2)", "8"),
            ("=MODE(A2,2,D2)", "#¡VALOR!"),
            ("=MODE(A2,2,D2:D3)", "2"),
            ("=SUMX2MY2(A1:A1,B1:B1)", "#¡DIV/0!"),
            ("=SUMX2PY2(A1:A1,B1:B1)", "#¡DIV/0!"),
            ("=SUMXMY2(A1:A1,B1:B1)", "#¡DIV/0!"),
            ("=SUMXMY2(C1:C2,C1:C2)", "0"),
            ("=SUMX2PY2(A1:A2,B1:B2)", "20"),
            ("=T(A1:B2)", "texto"),
            ("=T(B1:B2)", ""),
            ("=SUMIF(A1:A2,2,B1)", "4"),
            ("=SUMIF(A1:A1,\"texto\",B1:B2)", "1"),
        ];
        for (i, (expr, _)) in cases.iter().enumerate() {
            formula(&mut m, i as i32 + 1, expr)
        }
        let n = decode(&encode(&m).unwrap()).unwrap();
        for book in [&m, &n] {
            for (i, (expr, want)) in cases.iter().enumerate() {
                assert_eq!(value(book, 0, i as i32 + 1, 5), *want, "{expr}");
            }
        }
    }
}

#[test]
fn roundtrip_rc9() {
    let mut m = empty();
    for (r, v) in ["東京駅", "C", "C"].iter().enumerate() {
        m.set_user_input(0, r as i32 + 1, 1, v).unwrap();
        m.set_user_input(0, r as i32 + 1, 2, &(r + 1).to_string())
            .unwrap();
    }
    m.set_phonetics(std::collections::HashMap::from([(
        0,
        vec![(0, 2, "トウキョウ".into())],
    )]));
    let cases = [
        (r#"=ENTITY("A","Age",3)"#, "A"),
        (r#"=FIELDVALUE(D1,"Age")"#, "3"),
        (r#"=FORMATNUMBER(12.5,"0.00")"#, "12,50"),
        ("=PHONETIC(A1)", "トウキョウ駅"),
        ("=FORECAST.ETS(4,B1:B3,B1:B3)", "4"),
        (r#"=EUROCONVERT(1,"EUR","DEM")"#, "1,96"),
        (r#"=FILTERXML("<a><c>dog</c></a>","//c")"#, "dog"),
        ("=GROUPBY(A1:A3,B1:B3,SUM,0,0)", "C"),
    ];
    for (i, (expr, _)) in cases.iter().enumerate() {
        let row = i as i32 + 1;
        let f = translate(&m, 0, (row, 4), expr);
        m.set_user_input(0, row, 4, &f).unwrap();
    }
    let copy = decode(&m.snapshot()().unwrap()).unwrap();
    for book in [&m, &copy] {
        assert_eq!(value(book, 0, 1, 1), "東京駅");
        for (i, (expr, expected)) in cases.iter().enumerate() {
            assert_eq!(value(book, 0, i as i32 + 1, 4), *expected, "{expr}");
        }
        assert_eq!(value(book, 0, 8, 5), "5");
    }
}
