use super::*;
use gtk::TextBuffer as Buf;
#[derive(Debug, Clone)]
struct Prefix {
    kind: &'static str,
    indent: usize,
    len: i32,
    done: bool,
}
fn parse(s: &str) -> Option<Prefix> {
    let t = s.trim_start_matches(' ');
    let indent = s.len() - t.len();
    let (kind, n) = if t.starts_with("☐ ") || t.starts_with("☑ ") {
        ("task", 1)
    } else if t.starts_with("• ")
        || t.starts_with("◦ ")
        || t.starts_with("▪ ")
        || t.starts_with("- ")
    {
        ("bullet", 1)
    } else {
        let (num, _) = t.split_once(". ")?;
        if num.is_empty() || num.len() > 8 || !num.bytes().all(|x| x.is_ascii_digit()) {
            return None;
        }
        ("number", num.len() + 1)
    };
    let ws = t.chars().skip(n).take_while(|&x| x == ' ').count();
    Some(Prefix {
        kind,
        indent,
        len: (indent + n + ws) as i32,
        done: t.starts_with('☑'),
    })
}
fn prefix(kind: &str, indent: usize, num: usize, done: bool) -> String {
    let marker = match kind {
        "task" => {
            if done {
                "☑  ".into()
            } else {
                "☐  ".into()
            }
        }
        "number" => format!("{num}. "),
        _ => ["•  ", "◦  ", "▪  "][indent / 2 % 3].into(),
    };
    " ".repeat(indent) + &marker
}
fn read(b: &Buf, i: i32) -> String {
    let a = b.iter_at_line(i).unwrap();
    let mut z = a;
    if !z.ends_line() {
        z.forward_to_line_end();
    }
    b.slice(&a, &z, true).into()
}
fn replace(b: &Buf, i: i32, len: i32, s: &str) {
    let mut a = b.iter_at_line(i).unwrap();
    let mut end = a;
    end.forward_chars(len);
    if len > 0 {
        b.delete(&mut a, &mut end);
    }
    if !s.is_empty() {
        b.insert(&mut a, s);
    }
}
pub fn normalize(b: &Buf, first: i32, last: i32) {
    let mut i = first.max(0);
    while i > 0 && parse(&read(b, i - 1)).is_some() {
        i -= 1
    }
    let mut levels = std::collections::BTreeMap::<usize, usize>::new();
    while i < b.line_count() {
        let text = read(b, i);
        if let Some(p) = parse(&text) {
            levels.retain(|&k, _| k <= p.indent);
            if p.kind == "number" {
                let num = levels.entry(p.indent).or_default();
                *num += 1;
                let target = prefix("number", p.indent, *num, false);
                if !text.starts_with(&target) {
                    replace(b, i, p.len, &target)
                }
            } else {
                levels.remove(&p.indent);
            }
        } else {
            if i > last {
                break;
            }
            levels.clear();
        }
        i += 1;
    }
}
pub fn format(b: &Buf, key: &str) -> bool {
    let pos = b.iter_at_offset(b.cursor_position());
    let selected = b.selection_bounds().is_some();
    let (a, z) = b.selection_bounds().unwrap_or((pos, pos));
    let first = a.line();
    let last = if z.starts_line() && z.line() > first {
        z.line() - 1
    } else {
        z.line()
    };
    let indent = matches!(key, "indent" | "outdent");
    let lines = (first..=last).map(|n| read(b, n)).collect::<Vec<_>>();
    if indent && lines.iter().all(|s| parse(s).is_none()) {
        return false;
    }
    let remove = lines
        .iter()
        .all(|s| parse(s).is_some_and(|p| p.kind == key));
    b.begin_user_action();
    for (j, text) in lines.iter().enumerate().rev() {
        if text.contains('\u{fffc}') {
            continue;
        }
        let i = first + j as i32;
        let old = parse(text);
        let len = old.as_ref().map_or(0, |o| o.len);
        let d = old.as_ref().map_or(0, |o| o.indent);
        let new = if indent {
            let Some(p) = old else { continue };
            prefix(
                p.kind,
                if key == "indent" {
                    (d + 2).min(24)
                } else {
                    d.saturating_sub(2)
                },
                1,
                p.done,
            )
        } else if remove {
            String::new()
        } else {
            prefix(key, d, 1, old.is_some_and(|o| o.done))
        };
        replace(b, i, len, &new);
    }
    normalize(b, first, last + 1);
    if selected {
        let start = b.iter_at_line(first).unwrap();
        let mut end = b.iter_at_line(last).unwrap();
        if !end.ends_line() {
            end.forward_to_line_end();
        }
        b.select_range(&end, &start);
    }
    b.end_user_action();
    true
}
fn handle(b: &Buf, key: gdk::Key, mods: gdk::ModifierType) -> bool {
    use gdk::{Key as K, ModifierType as M};
    if mods.intersects(M::ALT_MASK | M::SUPER_MASK) {
        return false;
    }
    let shift = mods.contains(M::SHIFT_MASK);
    let ctrl = mods.contains(M::CONTROL_MASK);
    if ctrl && shift {
        let k = match key {
            K::_7 | K::ampersand | K::slash => "number",
            K::_8 | K::asterisk | K::parenleft => "bullet",
            K::_9 | K::parenright => "task",
            _ => return false,
        };
        return format(b, k);
    }
    if matches!(key, K::Tab | K::ISO_Left_Tab) && !ctrl {
        return format(
            b,
            if shift || key == K::ISO_Left_Tab {
                "outdent"
            } else {
                "indent"
            },
        );
    }
    if shift
        || b.selection_bounds().is_some()
        || !matches!(key, K::Return | K::KP_Enter | K::BackSpace | K::space)
    {
        return false;
    }
    let pos = b.iter_at_offset(b.cursor_position());
    let i = pos.line();
    let text = read(b, i);
    let before = text
        .chars()
        .take(pos.line_offset() as usize)
        .collect::<String>();
    if key == K::space && !ctrl {
        let kind = match before.trim_start_matches(' ') {
            "-" | "*" | "+" => "bullet",
            "1." => "number",
            "[]" | "[ ]" | "- [ ]" | "•  []" => "task",
            _ => return false,
        };
        let spaces = before.len() - before.trim_start_matches(' ').len();
        b.begin_user_action();
        replace(b, i, pos.line_offset(), &prefix(kind, spaces, 1, false));
        normalize(b, i, i);
        b.end_user_action();
        return true;
    }
    let Some(p) = parse(&text) else { return false };
    if ctrl {
        if p.kind != "task" || !matches!(key, K::Return | K::KP_Enter) {
            return false;
        }
        let at = b.iter_at_line_offset(i, p.indent as i32).unwrap();
        crate::editor::toggle(b, at);
        return true;
    }
    if key == K::BackSpace && pos.line_offset() != p.len {
        return false;
    }
    if pos.line_offset() < p.len {
        return false;
    }
    b.begin_user_action();
    if key == K::BackSpace || text.chars().skip(p.len as usize).all(char::is_whitespace) {
        let new = if p.indent >= 2 {
            prefix(p.kind, p.indent - 2, 1, p.done)
        } else {
            String::new()
        };
        replace(b, i, p.len, &new);
    } else {
        b.insert_at_cursor(&format!("\n{}", prefix(p.kind, p.indent, 1, false)));
    }
    normalize(b, i, i + 1);
    b.end_user_action();
    true
}
// Only consume complete headings and quotes. Shift+Enter keeps the literal markup.
fn markdown(u: &Rc<Ui>, key: gdk::Key, mods: gdk::ModifierType) -> bool {
    use gdk::{Key as K, ModifierType as M};
    if !matches!(key, K::Return | K::KP_Enter)
        || mods.intersects(M::SHIFT_MASK | M::ALT_MASK | M::CONTROL_MASK | M::SUPER_MASK)
    {
        return false;
    }
    let b = u.view.buffer();
    let at = b.iter_at_offset(b.cursor_position());
    if b.has_selection() || !at.ends_line() {
        return false;
    }
    let line = at.line();
    let text = read(&b, line);
    if text.contains('\u{fffc}') {
        return false;
    }
    let Some((prefix, key)) = markdown_prefix(&text) else {
        return false;
    };
    u.checkpoint(true);
    b.begin_user_action();
    replace(&b, line, prefix, "");
    editor::format(&b, key);
    b.insert_at_cursor("\n");
    b.end_user_action();
    true
}
fn markdown_prefix(text: &str) -> Option<(i32, &'static str)> {
    [("# ", "h1"), ("## ", "h2"), ("### ", "h3"), ("> ", "quote")]
        .into_iter()
        .find_map(|(marker, tag)| {
            let body = text.strip_prefix(marker)?;
            (!body.trim().is_empty()).then_some((marker.len() as i32, tag))
        })
}
#[test]
fn heading_markers() {
    assert_eq!(markdown_prefix("## Análisis"), Some((3, "h2")));
    assert_eq!(markdown_prefix("> Cita"), Some((2, "quote")));
    for text in ["#etiqueta", "#### ejemplo", "> ", "C# ejemplo"] {
        assert!(markdown_prefix(text).is_none());
    }
}
pub fn wire(u: &Rc<Ui>) {
    let keys = gtk::EventControllerKey::new();
    keys.set_propagation_phase(gtk::PropagationPhase::Capture);
    let weak = Rc::downgrade(u);
    keys.connect_key_pressed(move |_, k, _, m| {
        let Some(u) = weak.upgrade() else {
            return glib::Propagation::Proceed;
        };
        if u.view.is_focus() && (markdown(&u, k, m) || handle(&u.view.buffer(), k, m)) {
            glib::Propagation::Stop
        } else {
            glib::Propagation::Proceed
        }
    });
    u.view.add_controller(keys);
}
pub fn check(b: &Buf) {
    use gdk::{Key as K, ModifierType as M};
    b.set_text("1. Uno\n2. Dos");
    b.place_cursor(&b.iter_at_offset(6));
    assert!(handle(b, K::Return, M::empty()));
    assert_eq!(read(b, 2), "3. Dos");
    handle(b, K::Tab, M::empty());
    assert_eq!(read(b, 1), "  1. ");
    assert_eq!(read(b, 2), "2. Dos");
    handle(b, K::ISO_Left_Tab, M::SHIFT_MASK);
    assert_eq!(read(b, 1), "2. ");
    handle(b, K::Return, M::empty());
    assert_eq!(read(b, 1), "");
    b.set_text("☑  Leer");
    b.place_cursor(&b.end_iter());
    handle(b, K::Return, M::empty());
    assert_eq!(read(b, 1), "☐  ");
    b.set_text("-");
    b.place_cursor(&b.end_iter());
    handle(b, K::space, M::empty());
    assert_eq!(read(b, 0), "•  ");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn markers() {
        assert_eq!(parse("    ☑  uno").unwrap().len, 7);
        assert_eq!(parse("32. hola").unwrap().len, 4);
        assert!(parse("3.14").is_none());
        assert_eq!(prefix("bullet", 2, 1, false), "  ◦  ");
    }
}
