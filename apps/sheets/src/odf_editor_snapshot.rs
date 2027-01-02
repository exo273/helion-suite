use super::*;

#[test]
#[ignore = "Needs an isolated GTK display, HELION_VIEW_INPUT and HELION_VIEW_OUTPUT"]
fn first_view() {
    use gtk::prelude::*;
    let input = std::path::PathBuf::from(std::env::var_os("HELION_VIEW_INPUT").unwrap());
    let output = std::path::PathBuf::from(std::env::var_os("HELION_VIEW_OUTPUT").unwrap());
    adw::init().unwrap();
    let app = adw::Application::builder()
        .application_id("io.github.exo273.SheetsVisualTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(gio::Cancellable::NONE).unwrap();
    adw::StyleManager::default().set_color_scheme(adw::ColorScheme::ForceLight);
    let css = gtk::CssProvider::new();
    css.load_from_string(include_str!("style.css"));
    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().unwrap(),
        &css,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
    let u = build(
        &app,
        ods::read(&std::fs::read(input).unwrap(), &|_| Ok(())).unwrap(),
        None,
    );
    u.win.set_default_size(1360, 920);
    let ctx = glib::MainContext::default();
    for step in 0..100 {
        for _ in 0..64 {
            if !ctx.iteration(false) {
                break;
            }
        }
        let widget = &u.grid;
        if step >= 20 && widget.width() > 0 && widget.height() > 0 {
            let shot = gtk::WidgetPaintable::new(Some(widget));
            let snap = gtk::Snapshot::new();
            shot.snapshot(&snap, widget.width() as f64, widget.height() as f64);
            if let Some(node) = snap.to_node() {
                let texture = u.win.renderer().unwrap().render_texture(node, None);
                let png = texture.save_to_png_bytes();
                use std::io::Write;
                std::fs::File::create_new(output)
                    .unwrap()
                    .write_all(png.as_ref())
                    .unwrap();
                u.page.close();
                return;
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("Editor viewport did not render");
}
