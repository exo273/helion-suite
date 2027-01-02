// Style selection is shared across suite applications. Keep action handlers,
// accelerators and focus on their original buttons when switching layouts.
use super::*;
use gtk::{
    Box as Row,
    Orientation::{Horizontal, Vertical},
};
use std::cell::{Cell, RefCell};
mod icons;
struct Command {
    button: glib::WeakRef<gtk::Button>,
    caption: String,
    symbol: &'static str,
    original: Option<String>,
    label: Option<String>,
    inspector: bool,
    compact_icon: bool,
}
thread_local! {
 static ACTIVE:Cell<Option<bool>>=const{Cell::new(None)};
 static PROVIDER:gtk::CssProvider=gtk::CssProvider::new();
 static COMMANDS:RefCell<Vec<Command>>=const{RefCell::new(Vec::new())};
}
const COMPACT: &str = r#"
.tabs {padding: 3px 9px 1px;}
.tabs button {padding:3px 9px;min-height:24px;border-radius:7px;box-shadow:none;font-weight:500;}
.tabs button:hover {background:alpha(@window_fg_color,.055);}
.tabs button:checked {color:mix(@accent_color,@window_fg_color,.33);background:alpha(@accent_color,.12);font-weight:600;}
.ribbon {padding:3px 9px 4px;border-bottom:1px solid alpha(@window_fg_color,.10);}
.ribbon button {padding:3px 6px;min-height:24px;border-radius:6px;font-weight:500;box-shadow:none;}
.ribbon button:hover {background:alpha(@accent_color,.10);}
.ribbon button.chosen {background:alpha(@accent_color,.16);}
.ribbon button.helion-field {background:alpha(@window_fg_color,.045);border:1px solid alpha(@window_fg_color,.10);padding:2px 7px;}
.ribbon separator {margin:5px 4px;background:alpha(@window_fg_color,.15);}
.ribbon .compact-symbol {color:mix(@accent_color,@window_fg_color,.22);-gtk-icon-size:16px;}
"#;
const RIBBON: &str = r#"
.tabs {padding: 3px 10px 0;}
.tabs button {border-radius: 8px 8px 0 0; padding: 4px 10px; box-shadow:none;font-weight:500;}
.tabs button:hover {background:alpha(@window_fg_color,.05);}
.tabs button:checked, .tabs button.selected-tab {background:alpha(@accent_color,.085);box-shadow:inset 0 -2px @accent_color;font-weight:600;}
.ribbon {padding:4px 10px; background:alpha(@window_fg_color,.024);border-bottom:1px solid alpha(@window_fg_color,.12);min-height:54px;}
.ribbon button {border-radius:7px;box-shadow:none; padding:4px 6px;min-height:24px;}
.ribbon button:hover {background:alpha(@accent_color,.11);}
.ribbon button.chosen, .ribbon button:active {background:alpha(@accent_color,.15);color:mix(@accent_color,@window_fg_color,.28);}
.ribbon button.helion-command {padding:3px 7px;min-width:35px;}
.helion-command .helion-caption {font-size:.86em;font-weight:500;padding:0;}
.helion-command .helion-symbol, .helion-menu-symbol {color:mix(@accent_color,@window_fg_color,.12);-gtk-icon-size:21px;min-height:24px;padding:0;}
.helion-command .ribbon-type {font-weight:700;font-size:1.18em;}
.helion-command .ribbon-small-type {font-weight:700;font-size:.91em;}
.ribbon button.helion-field {background:alpha(@window_fg_color,.045);border:1px solid alpha(@window_fg_color,.105);font-weight:500;padding:2px 7px;}
.ribbon button.helion-field:hover {background:alpha(@accent_color,.12);border-color:alpha(@accent_color,.4);}
.ribbon separator {margin:5px 5px;background:alpha(@window_fg_color,.15);}
.helion-notes-tabs button {padding:4px 3px;}
.helion-notes-tabs .helion-caption {font-size:.84em;}
"#;
impl Command {
    fn render(&self, b: &gtk::Button, ribbon: bool) {
        if ribbon {
            let col = Row::new(Vertical, 2);
            col.set_valign(gtk::Align::Center);
            let icon = icons::widget(self.symbol, b);
            icon.add_css_class("helion-symbol");
            icon.set_halign(gtk::Align::Center);
            col.append(&icon);
            let label = gtk::Label::new(Some(&self.caption));
            label.add_css_class("helion-caption");
            if self.inspector {
                label.set_ellipsize(gtk::pango::EllipsizeMode::End);
                label.set_max_width_chars(10);
            }
            col.append(&label);
            b.add_css_class("helion-command");
            b.set_child(Some(&col));
        } else {
            b.remove_css_class("helion-command");
            if let Some(name) = &self.original {
                b.set_icon_name(name)
            } else if let Some(label) = &self.label {
                if self.compact_icon {
                    let row = Row::new(Horizontal, 5);
                    row.set_valign(gtk::Align::Center);
                    let icon = icons::sized(self.symbol, b, 16);
                    icon.add_css_class("compact-symbol");
                    row.append(&icon);
                    row.append(&gtk::Label::new(Some(label)));
                    b.set_child(Some(&row));
                } else {
                    b.set_label(label)
                }
            }
        }
    }
}
fn activate(enabled: bool) {
    if ACTIVE.replace(Some(enabled)) == Some(enabled) {
        return;
    }
    PROVIDER.with(|p| {
        if let Some(display) = gtk::gdk::Display::default() {
            gtk::style_context_remove_provider_for_display(&display, p);
            p.load_from_string(
                &[
                    if enabled { RIBBON } else { COMPACT },
                    include_str!("documents/strip.css"),
                ]
                .concat(),
            );
            gtk::style_context_add_provider_for_display(
                &display,
                p,
                gtk::STYLE_PROVIDER_PRIORITY_APPLICATION + 1,
            );
        }
    });
    COMMANDS.with_borrow_mut(|all| {
        all.retain(|cmd| {
            if let Some(b) = cmd.button.upgrade() {
                cmd.render(&b, enabled);
                true
            } else {
                false
            }
        })
    });
}
fn selected() -> bool {
    std::fs::read_to_string(cfg().join("toolbar-style")).is_ok_and(|s| s.trim() == "ribbon")
}
pub fn init() {
    activate(selected());
}
pub fn command(b: &gtk::Button, key: &str) {
    named(b, key, tr(key))
}
pub fn named(b: &gtk::Button, key: &str, caption: &str) {
    if matches!(key, "Tamaño" | "Fuente" | "Papel") {
        b.add_css_class("helion-field");
    }
    if matches!(
        key,
        "Tamaño"
            | "Fuente"
            | "Papel"
            | "Negrita"
            | "Cursiva"
            | "Subrayado"
            | "Tachado"
            | "Izquierda"
            | "Centro"
            | "Centrar"
            | "Derecha"
            | "Justificar"
            | "Viñetas"
            | "Lista numerada"
            | "Enlace"
            | "Aumentar fuente"
            | "Reducir fuente"
            | "Limpiar formato"
            | "Color de texto"
            | "Relleno"
    ) || key == "Numeración" && b.icon_name().is_some()
    {
        b.set_valign(gtk::Align::Center);
        return;
    }
    let Some(symbol) = icons::symbol(key) else {
        return;
    };
    let original = b.icon_name().map(|n| n.to_string());
    let label = b.label().map(|v| v.to_string());
    if original.is_none() && label.is_none() {
        return;
    }
    if b.tooltip_text().is_none() {
        b.set_tooltip_text(Some(caption))
    }
    b.update_property(&[gtk::accessible::Property::Label(caption)]);
    let cmd = Command {
        compact_icon: matches!(
            key,
            "Tabla"
                | "Imagen"
                | "Gráfico"
                | "Forma"
                | "Tabla dinámica"
                | "Nueva hoja"
                | "Estilos"
                | "Comentario"
                | "Combinar"
                | "Condicional"
                | "Recalcular"
                | "Ordenar"
                | "Filtro"
                | "Buscar"
                | "Reemplazar"
                | "Imprimir"
                | "Guardar como"
                | "Márgenes"
                | "Columnas"
                | "Estilos de tabla"
                | "Plantillas"
                | "Texto"
        ),
        inspector: matches!(key, "Insertar" | "Formato" | "Estilo" | "Info"),
        button: b.downgrade(),
        caption: caption.to_owned(),
        symbol,
        original,
        label,
    };
    if ACTIVE.get() == Some(true) || cmd.compact_icon {
        cmd.render(b, ACTIVE.get() == Some(true))
    }
    COMMANDS.with_borrow_mut(|all| {
        if all.len() >= 128 {
            all.retain(|cmd| cmd.button.upgrade().is_some())
        }
        all.push(cmd)
    });
}
pub fn menu_icon(b: &gtk::Button, key: &str) {
    if ACTIVE.get() != Some(true) {
        return;
    }
    let Some(symbol) = icons::symbol(key) else {
        return;
    };
    let Some(label) = b.child().and_downcast::<gtk::Label>() else {
        return;
    };
    let row = Row::new(Horizontal, 9);
    let icon = icons::widget(symbol, b);
    icon.add_css_class("helion-menu-symbol");
    icon.set_size_request(26, 24);
    row.append(&icon);
    b.set_child(None::<&gtk::Widget>);
    row.append(&label);
    b.set_child(Some(&row));
}
/// Read on each save so a change in one app reaches the other editors.
/// Headless jobs can request a profile without changing desktop preferences.
pub fn strict_odf() -> bool {
    match std::env::var("HELION_ODF_PROFILE").as_deref() {
        Ok("strict") => true,
        Ok("fidelity") => false,
        _ => saved_strict_odf(),
    }
}
fn saved_strict_odf() -> bool {
    std::fs::read(cfg().join("odf-profile")).is_ok_and(|v| v == b"strict")
}
fn save_odf(strict: bool) -> Res<()> {
    save(
        &cfg().join("odf-profile"),
        if strict { b"strict" } else { b"fidelity" },
    )
}
#[test]
fn odf_preference_roundtrip() {
    save_odf(true).unwrap();
    assert!(saved_strict_odf());
    save_odf(false).unwrap();
    assert!(!saved_strict_odf());
}

pub struct Picker(gtk::ToggleButton, gtk::CheckButton);
impl Picker {
    pub fn append(stack: &gtk::Stack) -> Self {
        let page = Row::new(Vertical, 10);
        stack.add_titled(&page, Some("styles"), tr("Estilos"));
        let cards = Row::new(Horizontal, 10);
        cards.set_homogeneous(true);
        page.append(&cards);
        let compact = gtk::ToggleButton::new();
        let ribbon = gtk::ToggleButton::new();
        ribbon.set_group(Some(&compact));
        for (button, label, tall) in [(&compact, "Compacto", false), (&ribbon, "Cinta", true)] {
            let col = Row::new(Vertical, 8);
            let preview = gtk::DrawingArea::new();
            preview.set_content_width(126);
            preview.set_content_height(84);
            preview.set_draw_func(move |_, c, w, h| {
                c.scale(f64::from(w) / 160., f64::from(h) / 84.);
                c.set_source_rgb(0.93, 0.95, 0.98);
                c.rectangle(4., 4., 152., 76.);
                let _ = c.fill();
                c.set_source_rgb(0.16, 0.37, 0.71);
                c.rectangle(4., 4., 152., 10.);
                let _ = c.fill();
                for x in [12., 46., 80., 114.] {
                    c.rectangle(x, 18., 24., 3.);
                }
                let _ = c.fill();
                if tall {
                    c.rectangle(12., 23., 24., 2.);
                    let _ = c.fill();
                }
                for i in 0..5 {
                    let x = 14. + i as f64 * 28.;
                    c.set_source_rgb(0.22, 0.46, 0.8);
                    c.rectangle(
                        x,
                        30.,
                        if tall { 13. } else { 6. },
                        if tall { 13. } else { 6. },
                    );
                    let _ = c.fill();
                    c.set_source_rgb(0.4, 0.45, 0.53);
                    c.rectangle(
                        if tall { x - 3. } else { x + 8. },
                        if tall { 46. } else { 32. },
                        if tall { 19. } else { 13. },
                        3.,
                    );
                    let _ = c.fill();
                }
                let top = if tall { 54. } else { 41. };
                c.set_source_rgb(1., 1., 1.);
                c.rectangle(10., top, 140., 76. - top);
                let _ = c.fill();
            });
            col.append(&preview);
            col.append(&gtk::Label::new(Some(tr(label))));
            button.set_child(Some(&col));
            cards.append(button);
        }
        if selected() {
            ribbon.set_active(true)
        } else {
            compact.set_active(true)
        }
        let strict = gtk::CheckButton::with_label(tr("Guardar en ODF 1.3 estricto"));
        strict.set_active(saved_strict_odf());
        page.append(&strict);
        let note = gtk::Label::new(Some(tr(
            "Puede cambiar la apariencia de bordes, barras de datos y ecuaciones.",
        )));
        note.set_wrap(true);
        note.set_xalign(0.);
        note.set_max_width_chars(54);
        note.add_css_class("dim-label");
        page.append(&note);
        Self(ribbon, strict)
    }
    pub fn changed(&self, f: impl Fn() + 'static) {
        let f = std::rc::Rc::new(f);
        let other = f.clone();
        self.1.connect_toggled(move |_| other());
        self.0.connect_toggled(move |_| f());
    }
    pub fn apply(&self) -> Res<()> {
        let enabled = self.0.is_active();
        save(
            &cfg().join("toolbar-style"),
            if enabled { b"ribbon" } else { b"compact" },
        )?;
        save_odf(self.1.is_active())?;
        activate(enabled);
        Ok(())
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires GTK display"]
fn style_switch_preserves_actions() {
    gtk::init().unwrap();
    let stack = gtk::Stack::new();
    let picker = Picker::append(&stack);
    let button = gtk::Button::from_icon_name("edit-copy-symbolic");
    command(&button, "Copiar");
    let formula = gtk::Button::with_label("ƒx");
    named(&formula, "Funciones", "Functions");
    let chart = gtk::Button::with_label("Chart");
    named(&chart, "Gráfico", "Chart");
    let font = gtk::Button::with_label("Liberation Sans");
    named(&font, "Fuente", "Font");
    let calls = Rc::new(Cell::new(0));
    let n = calls.clone();
    button.connect_clicked(move |_| n.set(n.get() + 1));
    picker.1.set_active(true);
    picker.0.set_active(true);
    picker.apply().unwrap();
    assert!(saved_strict_odf());
    assert!(selected() && button.has_css_class("helion-command"));
    assert_ne!(icons::symbol("Gráfico"), icons::symbol("Tabla"));
    assert!(
        chart
            .child()
            .unwrap()
            .first_child()
            .unwrap()
            .is::<gtk::DrawingArea>()
    );
    let title = formula
        .child()
        .unwrap()
        .last_child()
        .unwrap()
        .downcast::<gtk::Label>()
        .unwrap();
    assert_eq!(title.text(), "Functions");
    assert_eq!(font.label().as_deref(), Some("Liberation Sans"));
    button.emit_clicked();
    picker.1.set_active(false);
    picker.0.set_active(false);
    picker.apply().unwrap();
    assert!(!saved_strict_odf());
    assert!(!selected() && !button.has_css_class("helion-command"));
    assert_eq!(button.icon_name().as_deref(), Some("edit-copy-symbolic"));
    button.emit_clicked();
    assert_eq!(calls.get(), 2);
    assert_eq!(formula.label().as_deref(), Some("ƒx"));
    let compact = chart.child().unwrap();
    assert!(
        compact
            .first_child()
            .unwrap()
            .has_css_class("compact-symbol")
    );
    let caption = compact
        .last_child()
        .unwrap()
        .downcast::<gtk::Label>()
        .unwrap();
    assert_eq!(caption.text(), "Chart");
}

pub fn arrows(scroll: &gtk::ScrolledWindow) -> Row {
    let row = Row::new(Horizontal, 0);
    let adj = scroll.hadjustment();
    let buttons = [("go-previous-symbolic", -1.), ("go-next-symbolic", 1.)].map(|(icon, dir)| {
        let b = gtk::Button::from_icon_name(icon);
        b.set_tooltip_text(Some(tr(if dir < 0. { "Anterior" } else { "Siguiente" })));
        b.set_visible(false);
        b.add_css_class("flat");
        b.set_focus_on_click(false);
        let a = adj.downgrade();
        b.set_valign(gtk::Align::Center);
        b.connect_clicked(move |_| {
            if let Some(a) = a.upgrade() {
                a.set_value(a.value() + dir * a.page_size() * 0.65)
            }
        });
        b
    });
    row.append(&buttons[0]);
    row.append(scroll);
    row.append(&buttons[1]);
    let weak = row.downgrade();
    let refresh = move |a: &gtk::Adjustment| {
        if let Some(r) = weak.upgrade() {
            let show = r.width() > 0 && a.upper() > r.width() as f64 + 1.;
            // Adjustment changes can arrive during size allocation.
            if buttons[0].is_visible() != show {
                let pair = buttons.clone();
                glib::idle_add_local_once(move || {
                    for b in pair {
                        b.set_visible(show);
                    }
                });
            }
            buttons[0].set_sensitive(a.value() > 0.5);
            buttons[1].set_sensitive(a.value() + a.page_size() < a.upper() - 0.5);
        }
    };
    let update = refresh.clone();
    adj.connect_changed(refresh);
    adj.connect_value_changed(update);
    row
}
