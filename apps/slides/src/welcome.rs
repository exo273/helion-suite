use super::*;
use helion_core::home::{Template, show};
fn deck(i: usize) -> Deck {
    if i >= 5 {
        return collections::deck(i - 5);
    }
    let layouts: &[usize] = match i {
        0 => &[5],
        1 => &[0, 1, 6],
        2 => &[0, 3, 1, 6],
        3 => &[0, 2, 3, 6],
        _ => &[0, 6, 1, 2, 6],
    };
    Deck {
        palette: THEMES[i.saturating_sub(1)].1.map(String::from),
        slides: layouts.iter().copied().map(Slide::layout).collect(),
        ..Default::default()
    }
}
pub fn welcome(app: &adw::Application) {
    let cards = (0..5 + collections::NAMES.len())
        .map(|i| {
            let name = if i == 0 {
                "En blanco"
            } else if i < 5 {
                THEMES[i - 1].0
            } else {
                collections::NAMES[i - 5]
            };
            let preview = DrawingArea::new();
            let d = deck(i);
            preview.set_draw_func(move |_, c, w, h| {
                canvas::fit(c, &d, w, h, 0.);
                render::scene(c, &d, 0, None)
            });
            let app = app.clone();
            Template {
                name,
                preview,
                create: Box::new(move || {
                    let u = build(&app);
                    files::load(&u, deck(i), None, i != 0);
                    library::startup();
                }),
            }
        })
        .collect();
    let a = app.clone();
    show(
        app,
        "Helion Slides",
        include_bytes!("../helion-slides-sticker.svg"),
        cards,
        library::recent(),
        move |p| {
            library::open(&a, &p);
            library::startup()
        },
    )
}
#[test]
fn blank_and_themed_decks() {
    assert!(deck(0).slides[0].objects.is_empty());
    for i in 1..5 {
        assert!(deck(i).slides.len() >= 3);
        assert!(!deck(i).slides[0].objects.is_empty())
    }
}
