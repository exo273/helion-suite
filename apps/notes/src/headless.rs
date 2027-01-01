use super::*;
pub fn run(j: helion_core::cli::Job) -> helion_core::cli::Output {
    let lib = match j.input.as_deref() {
        Some(p) => Library::parse(&std::fs::read(p).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?,
        None => Library::parse(br#"{"spaces":["Personal"],"pages":[{}],"current":0}"#)
            .map_err(|e| e.to_string())?,
    };
    if j.action == "info" {
        return Ok(serde_json::json!({"spaces":lib.spaces,"pages":lib.pages.len(),"current":lib.current+1}).to_string().into_bytes());
    }
    if j.extension() == "json" && j.index.is_none() {
        return serde_json::to_vec(&lib).map_err(|e| e.to_string());
    }
    let page = lib
        .pages
        .get(j.index.unwrap_or(lib.current))
        .ok_or("Page not found")?;
    if j.visual() {
        return render_note(&j, page);
    }
    if j.action == "text" || j.extension() == "txt" {
        return Ok(plain(page).into_bytes());
    }
    if j.extension() == "html" {
        return Ok(page.html().into_bytes());
    }
    Err("Expected library JSON or a page in HTML or TXT".into())
}

// A text-first print layout, independent of the desktop WebKit renderer.
fn render_note(j: &helion_core::cli::Job, page: &crate::model::Page) -> helion_core::cli::Output {
    use gtk::{cairo, pango};
    use pangocairo::functions::{create_layout, show_layout_line};
    let s = cairo::ImageSurface::create(cairo::Format::Rgb24, 1, 1).map_err(|e| e.to_string())?;
    let ctx = cairo::Context::new(&s).map_err(|e| e.to_string())?;
    let mut pages = vec![vec![]];
    let mut y = 48.;
    let body = plain(page);
    let mut layouts = vec![];
    for (text, font, step) in [
        (page.name(), "Sans Bold 23px", 34.),
        (body.as_str(), "Sans 12px", 19.),
    ] {
        let layout = create_layout(&ctx);
        layout.set_font_description(Some(&pango::FontDescription::from_string(font)));
        layout.set_width(499 * pango::SCALE);
        layout.set_wrap(pango::WrapMode::WordChar);
        layout.set_text(text);
        for line in layout.lines_readonly() {
            if y + step > 794. {
                pages.push(vec![]);
                y = 48.;
            }
            y += step;
            pages.last_mut().unwrap().push((line, y));
        }
        y += 12.;
        layouts.push(layout);
    }
    j.render(
        pages.len(),
        |_| (595., 842.),
        |c, n| {
            c.set_source_rgb(0.13, 0.14, 0.17);
            for (line, baseline) in &pages[n] {
                c.move_to(48., *baseline);
                show_layout_line(c, line)
            }
        },
    )
}

fn plain(page: &Page) -> String {
    let mut out = String::new();
    let mut blocks = page.blocks.iter().peekable();
    for (pos, ch) in page.text.chars().enumerate() {
        if let Some((_, block)) = blocks.next_if(|(at, _)| *at as usize == pos) {
            match block {
                crate::blocks::Block::Media(_) => out.push_str("[…]"),
                _ => out.push_str(&block.plain()),
            }
        } else {
            out.push(ch)
        }
    }
    out
}
