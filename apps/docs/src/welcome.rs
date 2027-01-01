use super::*;
use helion_core::home::{Template, show};

pub fn welcome(app: &adw::Application) {
    let cards = std::iter::once("En blanco")
        .chain(templates::NAMES)
        .enumerate()
        .map(|(i, name)| {
            let page = if i == 0 {
                Doc::default()
            } else {
                templates::example(i - 1)
            };
            let book = layout::Book::new(&page);
            let preview = DrawingArea::new();
            let copy = page.clone();
            preview.set_draw_func(move |_, cr, w, h| {
                let paper = book.paper(0);
                let k = (w as f64 / paper.w).min(h as f64 / paper.h);
                cr.translate((w as f64 - paper.w * k) / 2., (h as f64 - paper.h * k) / 2.);
                cr.scale(k, k);
                cr.set_source_rgb(1., 1., 1.);
                cr.rectangle(0., 0., paper.w, paper.h);
                let _ = cr.fill();
                book.paint(cr, &copy, 0, 0..0, None);
            });
            let app = app.clone();
            Template {
                name,
                preview,
                create: Box::new(move || {
                    build(&app, page.clone(), None);
                }),
            }
        })
        .collect();
    let a = app.clone();
    show(
        app,
        "Helion Docs",
        include_bytes!("../helion-docs-sticker.svg"),
        cards,
        vec![],
        move |p| files::load(&a, p),
    )
}
