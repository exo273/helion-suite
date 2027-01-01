use super::*;
use helion_core::home::{Template, show};

fn workbook(i: usize) -> Res<Book> {
    match i {
        0 => Ok(empty()),
        1 => sample(),
        2 => orders(),
        3 => overview(),
        _ => dashboards::create(i - 4),
    }
}
pub fn welcome(app: &adw::Application) {
    let cards = ["En blanco", "Presupuesto", "Pedidos", "Panel de ventas"]
        .into_iter()
        .chain(dashboards::DESIGNS.iter().map(|d| d.name))
        .enumerate()
        .map(|(i, name)| {
            let preview = DrawingArea::new();
            preview.set_draw_func(move |_, c, w, h| {
                if i >= 4 {
                    return dashboards::preview(i - 4, c, w, h);
                }
                let k = (w as f64 / 150.).min(h as f64 / 96.);
                c.translate((w as f64 - 150. * k) / 2., (h as f64 - 96. * k) / 2.);
                c.scale(k, k);
                c.set_source_rgb(1., 1., 1.);
                c.rectangle(0., 0., 150., 96.);
                let _ = c.fill();
                for r in 0..8 {
                    for col in 0..5 {
                        let color = if i == 0 {
                            "#f8fbfa"
                        } else if r == 0 {
                            "#13544c"
                        } else if i == 1 && r == 1 {
                            "#008766"
                        } else if i == 1 && r == 7 {
                            "#c5f4de"
                        } else if r % 2 == 1 {
                            "#e4f4ef"
                        } else {
                            "#f7fcfa"
                        };
                        grid::color(c, color);
                        c.rectangle(col as f64 * 30., r as f64 * 12., 29., 11.);
                        let _ = c.fill();
                        if i > 0 {
                            grid::color(c, if r == 0 { "#ffffff" } else { "#72a99c" });
                            c.rectangle(
                                col as f64 * 30. + 4.,
                                r as f64 * 12. + 5.,
                                (9 + (col + r) % 4 * 3) as f64,
                                2.,
                            );
                            let _ = c.fill();
                        }
                    }
                }
                if i == 3 {
                    c.set_source_rgb(1., 1., 1.);
                    c.rectangle(34., 19., 110., 70.);
                    let _ = c.fill();
                    for (j, v) in [25., 44., 31., 58.].into_iter().enumerate() {
                        grid::color(c, if j % 2 == 0 { "#00785e" } else { "#53bfac" });
                        c.rectangle(46. + j as f64 * 23., 82. - v, 14., v);
                        let _ = c.fill();
                    }
                }
            });
            let app = app.clone();
            Template {
                name,
                preview,
                create: Box::new(move || match workbook(i) {
                    Ok(m) => {
                        let u = build(&app, m, None);
                        recovery::offer(&u)
                    }
                    Err(e) => build(&app, empty(), None).alert(&e),
                }),
            }
        })
        .collect();
    let a = app.clone();
    show(
        app,
        "Helion Sheets",
        include_bytes!("../helion-sheets-sticker.svg"),
        cards,
        vec![],
        move |p| files::open(&a, p),
    )
}
#[test]
fn templates_with_calculations() {
    assert_eq!(value(&workbook(0).unwrap(), 0, 1, 1), "");
    assert_eq!(
        value(&workbook(1).unwrap(), 0, 1, 1),
        tr("Presupuesto trimestral")
    );
    assert!(value(&workbook(2).unwrap(), 0, 2, 6).contains("96"));
    assert!(workbook(3).is_ok());
}
