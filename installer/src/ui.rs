use super::*;
use gtk::{
    Box as Row,
    Orientation::{Horizontal, Vertical},
    glib,
    prelude::*,
};
use std::sync::mpsc;
fn tr(en: &'static str, es: &'static str) -> &'static str {
    if ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .filter_map(|s| env::var(s).ok())
        .find(|s| !s.is_empty())
        .is_some_and(|s| s.starts_with("es"))
    {
        es
    } else {
        en
    }
}
fn logo(name: &str, size: i32) -> gtk::Image {
    let bytes = glib::Bytes::from_static(icon(name));
    let input = gtk::gio::MemoryInputStream::from_bytes(&bytes);
    let pix = gtk::gdk_pixbuf::Pixbuf::from_stream_at_scale(
        &input,
        size,
        size,
        true,
        None::<&gtk::gio::Cancellable>,
    )
    .ok();
    let image = gtk::Image::from_pixbuf(pix.as_ref());
    image.set_pixel_size(size);
    image
}
pub fn show() -> Result<()> {
    gtk::init()?;
    let window = gtk::Window::builder()
        .title("Helion Suite Installer")
        .default_width(470)
        .resizable(false)
        .build();
    let body = Row::new(Vertical, 14);
    body.set_margin_top(20);
    body.set_margin_bottom(20);
    body.set_margin_start(24);
    body.set_margin_end(24);
    let head = Row::new(Horizontal, 12);
    head.append(&logo("Installer", 42));
    let title = gtk::Label::new(Some("Helion Suite"));
    title.add_css_class("title-1");
    title.set_hexpand(true);
    title.set_xalign(0.);
    head.append(&title);
    let all = gtk::Button::with_label(tr("Select all", "Elegir todas"));
    all.add_css_class("flat");
    head.append(&all);
    body.append(&head);
    let list = gtk::ListBox::new();
    list.add_css_class("boxed-list");
    list.set_selection_mode(gtk::SelectionMode::None);
    let mut choices = vec![];
    let fresh = !APPS.iter().any(|a| installed(a));
    for (name, desc) in APPS.into_iter().zip([
        tr("Documents", "Documentos"),
        tr("Spreadsheets", "Hojas de cálculo"),
        tr("Presentations", "Presentaciones"),
        tr("Notebooks", "Cuadernos"),
        tr(
            "Terminal and MCP · uses selected apps",
            "Terminal y MCP · usa las apps elegidas",
        ),
    ]) {
        let row = Row::new(Horizontal, 12);
        row.set_margin_start(12);
        row.set_margin_end(12);
        row.set_margin_top(9);
        row.set_margin_bottom(9);
        row.append(&logo(name, 40));
        let text = Row::new(Vertical, 2);
        text.set_hexpand(true);
        let label = gtk::Label::new(Some(&format!("Helion {name}")));
        label.add_css_class("heading");
        label.set_xalign(0.);
        text.append(&label);
        let detail = gtk::Label::new(Some(desc));
        detail.add_css_class("dim-label");
        detail.set_xalign(0.);
        text.append(&detail);
        row.append(&text);
        let check = gtk::CheckButton::new();
        check.set_active(fresh || installed(name));
        check.set_tooltip_text(Some(name));
        row.append(&check);
        let item = gtk::ListBoxRow::new();
        item.set_child(Some(&row));
        let toggle = check.clone();
        item.connect_activate(move |_| toggle.set_active(!toggle.is_active()));
        list.append(&item);
        choices.push((name, check));
    }
    body.append(&list);
    let select = choices.clone();
    all.connect_clicked(move |_| {
        for (_, c) in &select {
            c.set_active(true)
        }
    });
    let daily = gtk::CheckButton::with_label(tr(
        "Update selected apps automatically each day",
        "Actualizar automáticamente las apps seleccionadas cada día",
    ));
    let preferences = policy::read()?;
    let count = choices
        .iter()
        .filter(|(app, c)| c.is_active() && preferences.contains_key(*app))
        .count();
    daily.set_active(count > 0);
    daily.set_inconsistent(
        count > 0 && count < choices.iter().filter(|(_, c)| c.is_active()).count(),
    );
    daily.connect_toggled(|b| b.set_inconsistent(false));
    body.append(&daily);
    let status = gtk::Label::new(Some(tr(
        "Unchecked apps will not be removed.",
        "Las apps desmarcadas no se desinstalan.",
    )));
    status.set_wrap(true);
    status.set_max_width_chars(48);
    status.add_css_class("dim-label");
    body.append(&status);
    let action = gtk::Button::with_label(tr("Install or update", "Instalar o actualizar"));
    action.add_css_class("suggested-action");
    action.set_height_request(40);
    body.append(&action);
    window.set_child(Some(&body));
    let view = window.downgrade();
    action.connect_clicked(move |button| {
        let apps = choices
            .iter()
            .filter_map(|(n, c)| c.is_active().then_some(*n))
            .collect::<Vec<_>>();
        let cli_selected = apps.contains(&"CLI");
        if apps.is_empty() {
            status.set_text(tr("Select an app", "Selecciona una app"));
            return;
        }
        let enabled = if daily.is_inconsistent() {
            Choice::Keep
        } else {
            Choice::Set(daily.is_active())
        };
        let Some(window) = view.upgrade() else { return };
        window.set_deletable(false);
        list.set_sensitive(false);
        daily.set_sensitive(false);
        all.set_sensitive(false);
        button.set_sensitive(false);
        status.set_text(tr("Verifying updates…", "Verificando actualizaciones…"));
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let outcome = apply(apps, Some(enabled), |s| {
                let _ = tx.send(s);
            });
            let _ = tx.send(match outcome {
                Ok(()) if cli_selected => {
                    let bin = root().join("helion");
                    let normal =
                        PathBuf::from(env::var_os("HOME").unwrap()).join(".local/bin/helion");
                    let name = if fs::read_link(normal).ok() == Some(bin) {
                        "helion"
                    } else {
                        "helion-suite-cli"
                    };
                    format!("CLI · ~/.local/bin/{name} --help")
                }
                Ok(()) => tr(
                    "Ready. Open your apps from the application menu.",
                    "Listo. Abre las apps desde el menú de aplicaciones.",
                )
                .to_string(),
                Err(e) => e.to_string(),
            });
        });
        let status = status.clone();
        let button = button.clone();
        let list = list.clone();
        let daily = daily.clone();
        let all = all.clone();
        glib::timeout_add_local(std::time::Duration::from_millis(120), move || {
            loop {
                match rx.try_recv() {
                    Ok(s) => status.set_text(&s),
                    Err(mpsc::TryRecvError::Empty) => return glib::ControlFlow::Continue,
                    Err(_) => {
                        window.set_deletable(true);
                        button.set_sensitive(true);
                        daily.set_sensitive(true);
                        all.set_sensitive(true);
                        list.set_sensitive(true);
                        return glib::ControlFlow::Break;
                    }
                }
            }
        });
    });
    let main = glib::MainLoop::new(None, false);
    let stop = main.clone();
    window.connect_close_request(move |_| {
        stop.quit();
        glib::Propagation::Proceed
    });
    window.present();
    main.run();
    Ok(())
}
