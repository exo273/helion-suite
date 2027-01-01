use crate::i18n::tr;
use crate::model::Page;
use gtk::{TextBuffer, TextIter, TextTag, pango, prelude::*};

pub const COLORS: [(&str, &str); 24] = [
    ("snow", "#ffffff"),
    ("mist", "#d1d5db"),
    ("gray", "#6b7280"),
    ("graphite", "#374151"),
    ("black", "#171717"),
    ("slate", "#8893ab"),
    ("scarlet", "#b91c1c"),
    ("rose", "#db2777"),
    ("peach", "#ffb682"),
    ("indigo", "#7776e8"),
    ("cyan", "#21b8ce"),
    ("red", "#eb555d"),
    ("gold", "#cca029"),
    ("purple", "#a783f7"),
    ("blue", "#4f9cf8"),
    ("green", "#22b48f"),
    ("orange", "#ea9949"),
    ("pink", "#eb6999"),
    ("mint", "#86efac"),
    ("pine", "#15803d"),
    ("ocean", "#0369a1"),
    ("navy", "#1d4ed8"),
    ("violet", "#7c3aed"),
    ("lemon", "#fde047"),
];
pub const MARKS: [&str; 24] = [
    "#ffe097", "#fef08a", "#fed7aa", "#fecaca", "#fbcfe8", "#e9d5ff", "#c7d2fe", "#bfdbfe",
    "#a5f3fc", "#99f6e4", "#bbf7d0", "#d9f99d", "#805915", "#645811", "#884526", "#913342",
    "#88295c", "#713c91", "#443a90", "#204d86", "#145770", "#125750", "#205738", "#40561b",
];
pub fn paint(key: &str) -> Option<(bool, &str)> {
    if key == "highlight" {
        return Some((true, MARKS[0]));
    }
    if let Some((_, c)) = COLORS.iter().find(|(n, _)| *n == key) {
        return Some((false, *c));
    }
    let c = key
        .strip_prefix("bg")
        .or_else(|| key.strip_prefix("hl"))
        .or_else(|| key.strip_prefix("fg"))?;
    (c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|v| v.is_ascii_hexdigit()))
        .then_some((!key.starts_with("fg"), c))
}
pub fn contrast(c: &str) -> &'static str {
    let rgb = u32::from_str_radix(&c[1..], 16).unwrap();
    let channel = |n: u32| {
        let v = ((rgb >> n) & 255) as f64 / 255.;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    if 0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0) > 0.179 {
        "#101014"
    } else {
        "#ffffff"
    }
}
pub fn ensure(b: &TextBuffer, key: &str) -> bool {
    let table = b.tag_table();
    if table.lookup(key).is_some() {
        return true;
    }
    if crate::navigation::target(key).is_some() {
        return table.add(
            &TextTag::builder()
                .name(key)
                .underline(pango::Underline::Single)
                .foreground("#7586ed")
                .build(),
        );
    }
    if crate::decor::ensure(b, key) {
        return true;
    }
    let Some((bg, c)) = paint(key) else {
        return false;
    };
    let t = TextTag::builder().name(key);
    let tag = if key.starts_with("hl") {
        let mut color = gtk::gdk::RGBA::parse(c).unwrap();
        color.set_alpha(0.4);
        t.background_rgba(&color).build()
    } else if bg {
        t.background(c).foreground(contrast(c)).build()
    } else {
        t.foreground(c).build()
    };
    table.add(&tag);
    // Explicit ink must always override the marker's automatic contrast.
    if bg {
        tag.set_priority(table.lookup("quote").unwrap().priority() + 1)
    }
    true
}
pub fn init(b: &TextBuffer) {
    for t in [
        TextTag::builder().name("h3").scale(1.1).weight(720).build(),
        TextTag::builder().name("strong").weight(750).build(),
        TextTag::builder().name("caption").scale(0.82).build(),
        TextTag::builder()
            .name("center")
            .justification(gtk::Justification::Center)
            .build(),
        TextTag::builder()
            .name("right")
            .justification(gtk::Justification::Right)
            .build(),
        TextTag::builder().name("indent").left_margin(32).build(),
        TextTag::builder().name("bold").weight(750).build(),
        TextTag::builder()
            .name("italic")
            .style(pango::Style::Italic)
            .build(),
        TextTag::builder()
            .name("underline")
            .underline(pango::Underline::Single)
            .build(),
        TextTag::builder()
            .name("strike")
            .strikethrough(true)
            .build(),
        TextTag::builder()
            .name("h1")
            .weight(800)
            .scale(1.65)
            .pixels_above_lines(9)
            .build(),
        TextTag::builder()
            .name("h2")
            .weight(700)
            .scale(1.27)
            .pixels_above_lines(6)
            .build(),
        TextTag::builder()
            .name("quote")
            .left_margin(16)
            .style(pango::Style::Italic)
            .foreground("#9886d9")
            .build(),
        TextTag::builder()
            .name("code")
            .family("monospace")
            .scale(0.95)
            .build(),
    ] {
        b.tag_table().add(&t);
    }
    for (key, c) in COLORS {
        b.tag_table()
            .add(&TextTag::builder().name(key).foreground(c).build());
    }
}
pub fn capture(b: &TextBuffer, p: &mut Page) {
    let (start, end) = b.bounds();
    p.text = b.slice(&start, &end, true).into();
    p.styles.clear();
    b.tag_table().foreach(|tag| {
        let Some(name) = tag.name() else { return };
        let mut it = start;
        while it.offset() < end.offset() {
            let from = it.offset();
            let enabled = it.has_tag(tag);
            if !it.forward_to_tag_toggle(Some(tag)) {
                it = end
            }
            if it.offset() == from {
                break;
            }
            if enabled {
                p.styles.push((name.to_string(), from, it.offset()));
            }
        }
    });
    p.styles.sort();
}
pub fn populate(b: &TextBuffer, p: &Page) {
    b.set_text(&p.text);
    styles(b, p);
}
pub fn styles(b: &TextBuffer, p: &Page) {
    for (key, a, z) in &p.styles {
        if *a >= 0 && a < z && *z <= b.char_count() && ensure(b, key) {
            b.apply_tag_by_name(key, &b.iter_at_offset(*a), &b.iter_at_offset(*z));
        }
    }
    b.place_cursor(&b.start_iter());
}
pub fn line(b: &TextBuffer) -> (TextIter, TextIter) {
    let pos = b.iter_at_offset(b.cursor_position());
    let (mut a, mut z) = b.selection_bounds().unwrap_or((pos, pos));
    a.set_line_offset(0);
    if z.starts_line() && z.offset() > a.offset() {
        z.backward_char();
    }
    if !z.ends_line() {
        z.forward_to_line_end();
    }
    (a, z)
}
pub fn format(b: &TextBuffer, key: &str) {
    if key.starts_with("deco:") {
        return crate::decor::apply(b, key);
    }
    let block = ["h1", "h2", "h3", "strong", "caption", "quote", "body"];

    let (mut a, mut z) = line(b);
    if matches!(key, "bullet" | "number" | "task" | "indent" | "outdent")
        && crate::lists::format(b, key)
    {
        return;
    }
    if ["left", "center", "right", "indent", "outdent"].contains(&key) {
        if key == "indent" || key == "outdent" {
            b.remove_tag_by_name("indent", &a, &z);
        } else {
            for name in ["center", "right"] {
                b.remove_tag_by_name(name, &a, &z)
            }
        }
        if !matches!(key, "left" | "outdent") {
            b.apply_tag_by_name(key, &a, &z)
        }
        return;
    }
    if !block.contains(&key) {
        if let Some(sel) = b.selection_bounds() {
            (a, z) = sel
        } else {
            let mut pos = b.iter_at_offset(b.cursor_position());
            if pos.inside_word() || pos.ends_word() {
                if !pos.starts_word() {
                    pos.backward_word_start();
                }
                a = pos;
                z = pos;
                z.forward_word_end();
            } else if paint(key).is_some() || matches!(key, "reset-mark" | "reset-ink") {
                return;
            }
        }
    }
    let empty = a == z;
    let color = paint(key);
    if color.is_some() || matches!(key, "reset-ink" | "reset-mark") {
        if empty {
            return;
        }
        let bg = color.map(|x| x.0).unwrap_or(key == "reset-mark");
        let mut remove = Vec::new();
        b.tag_table().foreach(|t| {
            if t.name()
                .is_some_and(|n| paint(&n).is_some_and(|x| x.0 == bg))
            {
                remove.push(t.clone())
            }
        });
        for t in remove {
            b.remove_tag(&t, &a, &z)
        }
        if color.is_some() && ensure(b, key) {
            b.apply_tag_by_name(key, &a, &z)
        }
        return;
    }
    if empty {
        if key == "body" || key == "clear" {
            return;
        }
        let at = a.offset();
        b.insert(
            &mut a,
            match key {
                "h1" => tr("Título"),
                "h2" => tr("Subtítulo"),
                "quote" => tr("Cita"),
                _ => tr("Texto"),
            },
        );
        z = a;
        a = b.iter_at_offset(at);
        b.select_range(&z, &a);
    }
    if key == "clear" {
        b.remove_all_tags(&a, &z);
        return;
    }
    if block.contains(&key) {
        for t in block.into_iter().filter(|s| *s != "body") {
            b.remove_tag_by_name(t, &a, &z);
        }
        if key == "body" {
            return;
        }
    }
    let on = b.tag_table().lookup(key).is_some_and(|tag| a.has_tag(&tag));
    if on {
        b.remove_tag_by_name(key, &a, &z);
    } else {
        b.apply_tag_by_name(key, &a, &z);
    }
}
pub fn toggle(b: &TextBuffer, mut at: TextIter) {
    let old = at.char();
    if !matches!(old, '☐' | '☑') {
        return;
    }
    b.begin_user_action();
    let mut end = at;
    end.forward_char();
    b.delete(&mut at, &mut end);
    b.insert(&mut at, if old == '☐' { "☑" } else { "☐" });
    b.end_user_action();
}

#[test]
fn color_keys() {
    assert_eq!(paint("fg#4d558a"), Some((false, "#4d558a")));
    assert_eq!(paint("highlight"), Some((true, "#ffe097")));
    assert_eq!(paint("bg#abc;xy"), None);
    assert_eq!(contrast("#101010"), "#ffffff");
    assert_eq!(contrast("#ffe097"), "#101014");
}
