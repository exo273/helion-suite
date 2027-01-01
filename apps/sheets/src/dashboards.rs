use super::*;
use crate::charts::Chart;

pub struct Design {
    pub name: &'static str,
    title: &'static str,
    headers: &'static str,
    rows: &'static str,
    formulas: [&'static str; 2],
    totals: [&'static str; 4],
    colors: [&'static str; 3],
    chart: &'static str,
    kind: usize,
    palette: usize,
}
const SUM: [&str; 4] = [
    "=SUMA(B4:B9)",
    "=SUMA(C4:C9)",
    "=SUMA(D4:D9)",
    "=SUMA(E4:E9)",
];
const MONTHS: &str = "Enero\t42000\t31500\nFebrero\t38500\t30700\nMarzo\t51000\t35400\nAbril\t49800\t36900\nMayo\t55600\t39000\nJunio\t62500\t41200";
pub const DESIGNS: [Design; 6] = [
    Design {
        name: "Flujo de caja",
        title: "Tesorería    /    Primer semestre",
        headers: "Mes\tCobros\tPagos\tFlujo neto\tAcumulado",
        rows: MONTHS,
        formulas: ["=B@-C@", "=SUMA(D4:D@)"],
        totals: [SUM[0], SUM[1], SUM[2], "=E9"],
        colors: ["#132943", "#1B628E", "#E6F3FD"],
        chart: "Flujo neto mensual",
        kind: 2,
        palette: 2,
    },
    Design {
        name: "Inventario",
        title: "Almacén    /    Control de existencias",
        headers: "Producto\tUnidades\tCoste unitario\tValor\tPeso",
        rows: "Escritorio\t18\t145\nSilla\t34\t65\nEstante\t12\t120\nLámpara\t28\t44\nArchivador\t14\t90\nMesa auxiliar\t22\t48",
        formulas: ["=B@*C@", r#"=SI($D$10=0;"";D@/$D$10)"#],
        totals: [SUM[0], "", SUM[2], SUM[3]],
        colors: ["#133E37", "#17745C", "#DEF5E9"],
        chart: "Valor por producto",
        kind: 4,
        palette: 0,
    },
    Design {
        name: "Costes de obra",
        title: "Construcción    /    Control de obra",
        headers: "Partida\tPresupuesto\tGasto real\tDisponible\tEjecución",
        rows: "Preparación\t8600\t8100\nEstructura\t32500\t29000\nInstalaciones\t22000\t19800\nCarpintería\t12500\t8900\nAcabados\t18500\t12200\nIluminación\t9700\t4600",
        formulas: ["=B@-C@", r#"=SI(B@=0;"";C@/B@)"#],
        totals: [SUM[0], SUM[1], SUM[2], r#"=SI(B10=0;"";C10/B10)"#],
        colors: ["#432B24", "#9F432C", "#FBEAE1"],
        chart: "Saldo por partida",
        kind: 1,
        palette: 1,
    },
    Design {
        name: "Horas facturables",
        title: "Consultoría    /    Registro de horas",
        headers: "Proyecto\tHoras\tTarifa por hora\tHonorarios\tPeso",
        rows: "Aurora\t34\t85\nNorte\t18\t110\nFaro\t26\t95\nOrigen\t42\t90\nCosta\t15\t105\nAlba\t22\t80",
        formulas: ["=B@*C@", r#"=SI($D$10=0;"";D@/$D$10)"#],
        totals: [SUM[0], "", SUM[2], SUM[3]],
        colors: ["#302349", "#6945A5", "#F1EBFC"],
        chart: "Honorarios por proyecto",
        kind: 0,
        palette: 3,
    },
    Design {
        name: "Plan de medios",
        title: "Marketing    /    Rendimiento por canal",
        headers: "Canal\tInversión\tVentas\tRetorno neto\tROI",
        rows: "Búsqueda\t3200\t7800\nRedes\t2800\t5300\nCorreo\t600\t3100\nEventos\t4300\t6900\nAfiliados\t1550\t2600\nPrensa\t1950\t2800",
        formulas: ["=C@-B@", r#"=SI(B@=0;"";D@/B@)"#],
        totals: [SUM[0], SUM[1], SUM[2], r#"=SI(B10=0;"";D10/B10)"#],
        colors: ["#442038", "#99395A", "#FBE9F0"],
        chart: "Retorno neto por canal",
        kind: 0,
        palette: 3,
    },
    Design {
        name: "Plan de ahorro",
        title: "Ahorro    /    Evolución semestral",
        headers: "Mes\tIngresos\tGastos\tAhorro\tTasa de ahorro",
        rows: "Enero\t2400\t1950\nFebrero\t2400\t1910\nMarzo\t2600\t2040\nAbril\t2600\t1770\nMayo\t2600\t1910\nJunio\t2800\t1840",
        formulas: ["=B@-C@", r#"=SI(B@=0;"";D@/B@)"#],
        totals: [SUM[0], SUM[1], SUM[2], r#"=SI(B10=0;"";D10/B10)"#],
        colors: ["#183641", "#156778", "#E1F4F6"],
        chart: "Ahorro mensual",
        kind: 2,
        palette: 0,
    },
];

pub fn create(index: usize) -> Res<Book> {
    let d = &DESIGNS[index];
    let mut m = empty();
    m.rename_sheet(0, tr(d.name))?;
    let mut lines = vec![d.headers.to_owned()];
    for (i, row) in d.rows.lines().enumerate() {
        let [a, b] = d.formulas.map(|f| f.replace('@', &(i + 4).to_string()));
        lines.push(format!("{row}\t{a}\t{b}"));
    }
    lines.push(format!("Total\t{}", d.totals.join("\t")));
    paste(
        &mut m,
        0,
        3,
        1,
        &crate::book::template_cells(&lines.join("\n")),
        b'\t',
    )?;
    m.set_columns_width(0, 1, 1, 207.)?;
    m.set_columns_width(0, 2, 5, 156.)?;
    m.set_rows_height(0, 1, 1, 48.)?;
    m.set_rows_height(0, 2, 10, 30.)?;
    let [dark, accent, tint] = d.colors;
    for (r, label) in [
        (1, d.title),
        (
            2,
            "Datos sobre fondo blanco     /     Resultados en color     •     Datos de ejemplo",
        ),
    ] {
        m.set_user_input(0, r, 1, tr(label))?;
        m.merge_cells(&area(0, r, 1, 1, 5))?;
    }
    for (row, fill, ink, size) in [
        (1, dark, "#FFFFFF", "17"),
        (2, tint, dark, "10"),
        (3, accent, "#FFFFFF", "11"),
        (10, dark, "#FFFFFF", "12"),
    ] {
        for (key, v) in [
            ("font.b", "true"),
            ("fill.color", fill),
            ("font.color", ink),
            ("font.size", size),
        ] {
            m.update_range_style(&area(0, row, 1, 1, 5), key, v)?;
        }
    }
    for (col, width, bg, fg) in [(1, 3, "#FFFFFF", dark), (4, 2, tint, accent)] {
        let a = area(0, 4, col, 6, width);
        m.update_range_style(&a, "fill.color", bg)?;
        m.update_range_style(&a, "font.color", fg)?;
    }
    m.update_range_style(&area(0, 4, 2, 7, 4), "num_fmt", "#,##0.00")?;
    if index != 0 {
        m.update_range_style(&area(0, 4, 5, 7, 1), "num_fmt", "0.0%")?;
    }
    if index == 1 {
        m.update_range_style(&area(0, 4, 2, 7, 1), "num_fmt", "#,##0")?;
    }
    m.set_frozen_rows_count(0, 3)?;
    m.settings_mut(0).charts.push(Chart {
        pivot: None,
        title: tr(d.chart).into(),
        kind: d.kind,
        palette: d.palette,
        finish: 1,
        depth: false,
        projection: Default::default(),
        labels: true,
        category: 1,
        values: 4,
        start: 4,
        end: 9,
        anchor: (12, 2),
    });
    decode(&encode(&m)?)
}

pub fn preview(index: usize, c: &gtk::cairo::Context, w: i32, h: i32) {
    let d = &DESIGNS[index];
    let k = (w as f64 / 160.).min(h as f64 / 112.);
    c.translate((w as f64 - 160. * k) / 2., (h as f64 - 112. * k) / 2.);
    c.scale(k, k);
    let [dark, accent, tint] = d.colors;
    let rect = |x, y, w, h, color: &str| {
        grid::color(c, color);
        c.rectangle(x, y, w, h);
        let _ = c.fill();
    };
    rect(0., 0., 160., 112., "#FFFFFF");
    rect(0., 0., 160., 14., dark);
    rect(5., 6., 84., 2., "#FFFFFF");
    rect(0., 14., 160., 5., tint);
    rect(0., 19., 160., 7., accent);
    rect(96., 26., 64., 30., tint);
    rect(0., 56., 160., 6., dark);
    for r in 0..6 {
        for col in 0..5 {
            rect(
                5. + col as f64 * 32.,
                28. + r as f64 * 5.,
                12. + ((col + r) % 3) as f64 * 4.,
                1.,
                accent,
            );
        }
    }
    grid::color(c, accent);
    c.set_line_width(3.);
    match d.kind {
        4 => {
            c.set_line_width(9.);
            for j in 0..4 {
                grid::color(c, charts::COLORS[d.palette][j]);
                let a = j as f64 * std::f64::consts::FRAC_PI_2;
                c.arc(80., 87., 15., a, a + 1.5);
                let _ = c.stroke();
            }
        }
        2 => {
            for (j, y) in [99., 91., 95., 78., 84., 70.].into_iter().enumerate() {
                c.line_to(18. + j as f64 * 25., y);
            }
            let _ = c.stroke();
        }
        1 => {
            for j in 0..6 {
                rect(
                    22.,
                    67. + j as f64 * 7.,
                    40. + (j * 37 % 80) as f64,
                    5.,
                    accent,
                );
            }
        }
        _ => {
            for (j, v) in [17., 27., 15., 38., 21., 31.].into_iter().enumerate() {
                rect(18. + j as f64 * 22., 105. - v, 15., v, accent);
            }
        }
    }
}
#[test]
fn working_dashboards() {
    for i in 0..DESIGNS.len() {
        let mut m = create(i).unwrap();
        assert_eq!(m.settings_mut(0).charts.len(), 1);
        let number = |m: &Book, r, c| match m.get_model().get_cell_value_by_index(0, r, c).unwrap()
        {
            CellValue::Number(v) => v,
            other => panic!("{i} {r} {c} {other:?}"),
        };
        let first = number(&m, 4, 4);
        let total = number(&m, 10, 4);
        number(&m, 10, 5);
        m.set_user_input(0, 4, 2, "1000").unwrap();
        let change = number(&m, 4, 4) - first;
        assert_ne!(change, 0.);
        assert_eq!(number(&m, 10, 4), total + change);
        m.range_clear_contents(&area(0, 4, 2, 6, 2)).unwrap();
        if i != 0 {
            assert_eq!(value(&m, 0, 4, 5), "");
        }
    }
}
