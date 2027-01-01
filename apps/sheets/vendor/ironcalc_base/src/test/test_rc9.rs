use crate::test::util::new_empty_model;
#[test]
fn local_workbook_functions() {
    let mut m = new_empty_model();
    for (a, v) in [
        ("A1", "B"),
        ("A2", "A"),
        ("A3", "B"),
        ("B1", "10"),
        ("B2", "20"),
        ("B3", "30"),
        ("C1", "Q1"),
        ("C2", "Q2"),
        ("C3", "Q2"),
    ] {
        m._set(a, v);
    }
    let cases = [
        ("D1", "=GROUPBY(A1:A3,B1:B3,SUM,0,0)", "A"),
        ("E1", "", "20"),
        ("E2", "", "40"),
        ("G1", "=PIVOTBY(A1:A3,C1:C3,B1:B3,SUM,0,0,1,0)", ""),
        ("H1", "", "Q1"),
        ("I2", "", "20"),
        ("H3", "", "10"),
        ("I3", "", "30"),
        ("K1", r#"=EUROCONVERT(1.2,"DEM","EUR")"#, "0.61"),
        ("K2", r#"=EUROCONVERT(1,"FRF","EUR",TRUE,3)"#, "0.152"),
        ("K3", "=BAHTTEXT(21.25)", "ยี่สิบเอ็ดบาทยี่สิบห้าสตางค์"),
        ("K4", r#"=DBCS("A1ｶﾞ")"#, "Ａ１ガ"),
        ("K5", r#"=JIS("123")"#, "１２３"),
        ("K6", "=PHONETIC(A1:A3)", "BAB"),
        (
            "K7",
            r#"=FILTERXML("<a><b>dog</b><b>cat</b></a>","//b")"#,
            "dog",
        ),
        ("K8", "", "cat"),
        ("K9", r#"=ENTITY("Dog","Age",3,"Name","Bailey")"#, "Dog"),
        ("K10", r#"=FIELDVALUE(K9,"Age")+1"#, "4"),
        ("K11", r#"=FORMATNUMBER(12.5,"0.00")"#, "12.50"),
        ("K12", "=K11*2", "25"),
        ("K13", "=SHEETS(A1:B2)", "1"),
        ("K14", "=SUM(1E16,1,-1E16)", "1"),
        ("K15", "=ROUND(-1.005,2)", "-1.01"),
        ("K16", "=ROUND(2.675,2)", "2.68"),
        ("K17", "=SUM(1E308,1E308)", "#NUM!"),
        ("K18", "=SUM(K19,1)", "#CIRC!"),
        ("K19", "=K18+1", "#CIRC!"),
        ("K20", "=ROUND(0.1+0.2-0.3,12)", "0"),
        ("K21", "=ROUNDUP(1.001,2)", "1.01"),
        ("K22", "=ROUNDDOWN(-12.99,0)", "-12"),
        ("K23", "=ROUND(150,-2)", "200"),
        ("K24", "=SUM(B1:B3,1/0)", "#DIV/0!"),
        ("K25", r#"=FILTERXML("<a>","//b")"#, "#VALUE!"),
        ("K26", r#"=EUROCONVERT(12,"USD","EUR")"#, "#VALUE!"),
    ];
    for (a, v, _) in cases {
        if !v.is_empty() {
            m._set(a, v)
        }
    }
    m.evaluate();
    let failures = cases
        .iter()
        .filter_map(|(a, v, w)| {
            let got = m._get_text(a);
            (got != *w).then(|| format!("{a} {v}: {got:?} != {w:?}"))
        })
        .collect::<Vec<_>>();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    m._set("K19", "7");
    m._set("B1", "11");
    m.evaluate();
    assert_eq!(m._get_text("K18"), "8");
    assert_eq!(m._get_text("E2"), "41");
}
#[test]
fn additive_ets() {
    let mut m = new_empty_model();
    for (i, v) in [8, 12, 8, 12, 8, 12, 8, 12].iter().enumerate() {
        m._set(&format!("A{}", i + 1), &(i + 1).to_string());
        m._set(&format!("B{}", i + 1), &v.to_string());
    }
    for (i, expr) in [
        "FORECAST.ETS(9,B1:B8,A1:A8,2)",
        "FORECAST.ETS(10,B1:B8,A1:A8)",
        "FORECAST.ETS.SEASONALITY(B1:B8,A1:A8)",
        "FORECAST.ETS.CONFINT(10,B1:B8,A1:A8,0.95,2)",
        "FORECAST.ETS.STAT(B1:B8,A1:A8,8)",
        "FORECAST.ETS(3,B1:B8,A1:A8)",
        "FORECAST.ETS(10,B1:B8,A1:A7)",
        "FORECAST.ETS.CONFINT(10,B1:B8,A1:A8,1)",
        "FORECAST.ETS(6,{10,20,40,50},{1,2,4,5},0)",
        "FORECAST.ETS(5,{40,30,10,15,25},{4,3,1,2,2},0)",
    ]
    .iter()
    .enumerate()
    {
        m._set(&format!("C{}", i + 1), &format!("={expr}"));
    }
    m.evaluate();
    for (i, want) in [
        "8", "12", "2", "0", "1", "#NUM!", "#N/A", "#NUM!", "60", "50",
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(m._get_text(&format!("C{}", i + 1)), *want, "case {i}");
    }
}
#[test]
fn financial_precision() {
    use crate::cell::CellValue;
    let mut m = new_empty_model();
    m._set("A1", "=FV(2.95,13,13000,-17406.785214815642,1)");
    m._set("A2", "=FV(1E-17,10,-1)");
    m._set("A3", "=FV(0,1E308,100)");
    m.evaluate();
    assert_eq!(
        m.get_cell_value_by_ref("Sheet1!A1"),
        Ok(CellValue::Number(333891.23010253906))
    );
    assert!(
        matches!(m.get_cell_value_by_ref("Sheet1!A2"),Ok(CellValue::Number(n)) if (n-10.).abs()<1e-12)
    );
    assert_eq!(m._get_text("A3"), "#NUM!");
}
#[test]
fn grouping_filters_and_lambda() {
    let mut m = new_empty_model();
    for (i, v) in ["Group", "B", "A", "B"].iter().enumerate() {
        m._set(&format!("A{}", i + 1), v);
        m._set(&format!("B{}", i + 1), ["Amount", "2", "3", "4"][i]);
    }
    m._set(
        "D1",
        "=GROUPBY(A1:A4,B1:B4,SUM,3,1,-1,{TRUE;TRUE;TRUE;FALSE})",
    );
    m._set("G1", "=GROUPBY(A2:A4,B2:B4,LAMBDA(x,SUM(x)*2),0,0)");
    m.evaluate();
    assert_eq!(m._get_text("D1"), "Group");
    assert_eq!(m._get_text("D2"), "B");
    assert_eq!(m._get_text("E2"), "2");
    assert_eq!(m._get_text("E4"), "5");
    assert_eq!(m._get_text("H2"), "12");
}

#[test]
fn monthly_ets() {
    let mut m = new_empty_model();
    for i in 1..=4 {
        m._set(&format!("A{i}"), &format!("=DATE(2024,{i},1)"));
        m._set(&format!("B{i}"), &(i * 10).to_string());
    }
    m._set("C1", "=FORECAST.ETS(DATE(2024,5,1),B1:B4,A1:A4,0)");
    m.evaluate();
    assert_eq!(m._get_text("C1"), "50");
}
#[test]
fn providers_are_explicit_and_inert() {
    let mut model = new_empty_model();
    let names = [
        "IMAGE",
        "WEBSERVICE",
        "STOCKHISTORY",
        "TRANSLATE",
        "DETECTLANGUAGE",
        "CUBEKPIMEMBER",
        "CUBEMEMBER",
        "CUBEMEMBERPROPERTY",
        "CUBERANKEDMEMBER",
        "CUBESET",
        "CUBESETCOUNT",
        "CUBEVALUE",
        "CALL",
        "REGISTER.ID",
        "RTD",
    ];
    for (i, f) in names.iter().enumerate() {
        model._set(&format!("A{}", i + 1), &format!(r#"={f}("offline")"#));
    }
    model.evaluate();
    for (i, f) in names.iter().enumerate() {
        assert_eq!(model._get_text(&format!("A{}", i + 1)), "#N/IMPL!", "{f}");
    }
    assert_eq!(model.notices.len(), names.len());
}

#[test]
fn ets_gaps_and_dates() {
    let mut m = new_empty_model();
    m._set("E1", "=DATE(2024,12,28)");
    m._set("E2", "=DATE(2025,1,28)");
    m._set("E3", "=DATE(2025,2,28)");
    for i in 1..=10 {
        m._set(&format!("A{i}"), &i.to_string());
        if !matches!(i, 3 | 4 | 7) {
            m._set(&format!("B{i}"), &(10 * i).to_string());
        }
    }
    for (a, f) in [
        ("D1", "=FORECAST.ETS(11,B1:B10,A1:A10,0)"),
        ("D2", "=FORECAST.ETS(11,B1:B9,A1:A9,0)"),
        ("D3", "=FORECAST.ETS(DATE(2025,3,28),{10,20,30},E1:E3,0)"),
        ("D4", "=FORECAST.ETS(6,{10,20,40,50},{1,2,4,5},0,0)"),
    ] {
        m._set(a, f);
    }
    m.evaluate();
    assert_eq!(m._get_text("D1"), "110");
    assert_eq!(m._get_text("D2"), "#NUM!");
    assert_eq!(m._get_text("D3"), "40");
    assert_ne!(m._get_text("D4"), "60");
    assert!(m._get_text("D4").parse::<f64>().is_ok());
}

#[test]
fn ets_seasonal_trend_and_uncertainty() {
    let mut m = new_empty_model();
    for i in 0..48 {
        m._set(&format!("A{}", i + 1), &(i + 1).to_string());
        let v = 100 + i * 2 + [10, -8, 0, 6, -7, -1][(i % 6) as usize];
        m._set(&format!("B{}", i + 1), &v.to_string());
        m._set(&format!("C{}", i + 1), &(v + (i * 7 % 5)).to_string());
    }
    m._set("D1", "=FORECAST.ETS.SEASONALITY(C1:C48,A1:A48)");
    m._set("D2", "=FORECAST.ETS(49,B1:B48,A1:A48)");
    m._set("D3", "=FORECAST.ETS.CONFINT(49,C1:C48,A1:A48,0.8,6)");
    m._set("D4", "=FORECAST.ETS.CONFINT(60,C1:C48,A1:A48,0.95,6)");
    m.evaluate();
    assert_eq!(m._get_text("D1"), "6");
    assert_eq!(m._get_text("D2"), "206");
    let width = |a| m._get_text(a).parse::<f64>().unwrap();
    assert!(width("D3") > 0. && width("D4") > width("D3"));
}

#[test]
fn ets_empty_pairs_and_calendar_step() {
    let mut m = new_empty_model();
    for i in 2..=6 {
        m._set(&format!("A{i}"), &format!("=DATE(2025,{},1)", i - 1));
        m._set(&format!("B{i}"), &(10 * i).to_string());
    }
    m._set("C1", "=FORECAST.ETS(DATE(2025,6,1),B1:B10,A1:A10,0)");
    m._set("C2", "=FORECAST.ETS.STAT(B2:B6,A2:A6,8)");
    m._set("D7", "10");
    m._set("C3", "=FORECAST.ETS(DATE(2025,6,1),D2:D7,A2:A7,0)");
    m.evaluate();
    assert_eq!(m._get_text("C1"), "70");
    assert_eq!(m._get_text("C2"), "31");
    assert_eq!(m._get_text("C3"), "#VALUE!");
}
