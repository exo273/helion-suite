use super::*;
use blocks::{Block, Data};
use sourceview5::{LanguageManager, StyleSchemeManager, prelude::*};
const LANGS: [&str; 15] = [
    "rust",
    "python3",
    "js",
    "typescript",
    "json",
    "sh",
    "html",
    "css",
    "sql",
    "c",
    "cpp",
    "java",
    "go",
    "markdown",
    "text",
];
pub fn build(u: &Rc<Ui>, tools: &Row, body: &Row, data: &Data, lang: &str, source: &str) {
    let b = sourceview5::Buffer::new(None);
    let manager = LanguageManager::default();
    b.set_language(manager.language(lang).as_ref());
    b.set_style_scheme(
        StyleSchemeManager::default()
            .scheme(if adw::StyleManager::default().is_dark() {
                "Adwaita-dark"
            } else {
                "Adwaita"
            })
            .as_ref(),
    );
    b.set_text(source);
    let v = sourceview5::View::with_buffer(&b);
    v.set_monospace(true);
    v.set_show_line_numbers(true);
    v.set_auto_indent(true);
    v.set_tab_width(4);
    v.set_insert_spaces_instead_of_tabs(true);
    v.set_top_margin(10);
    v.set_bottom_margin(10);
    let pane = ScrolledWindow::builder()
        .min_content_height(102)
        .max_content_height(350)
        .propagate_natural_height(true)
        .child(&v)
        .build();
    body.append(&pane);
    let select = gtk::DropDown::from_strings(&LANGS);
    select.set_selected(LANGS.iter().position(|x| *x == lang).unwrap_or(14) as u32);
    tools.append(&select);
    let weak = Rc::downgrade(u);
    let d = data.clone();
    let buf = b.clone();
    select.connect_selected_notify(move |dd| {
        if let Some(u) = weak.upgrade()
            && let Some(k) = LANGS.get(dd.selected() as usize)
        {
            u.checkpoint(true);
            buf.set_language(manager.language(k).as_ref());
            if let Block::Code(lang, _) = &mut *d.borrow_mut() {
                *lang = k.to_string()
            }
            u.dirty.set(true)
        }
    });
    let weak = Rc::downgrade(u);
    let d = data.clone();
    b.connect_changed(move |b| {
        if let Some(u) = weak.upgrade() {
            u.checkpoint(false);
            if let Block::Code(_, s) = &mut *d.borrow_mut() {
                *s = b.text(&b.start_iter(), &b.end_iter(), true).to_string()
            }
            u.dirty.set(true)
        }
    });
}
