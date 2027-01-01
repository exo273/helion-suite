use super::*;

pub(super) fn paragraph(p: N, lists: &HashMap<&str, N>) -> Para {
    let Some(item) = p.parent_element().filter(|n| n.has_tag_name("list-item")) else {
        return Para::default();
    };
    let mut stack = item.ancestors().filter(|n| n.has_tag_name("list"));
    let Some(list) = stack.next() else {
        return Para::default();
    };
    let level = stack.clone().take(8).count();
    if p.prev_sibling_element().is_some() {
        return Para { list: 0, level };
    }
    let style = std::iter::once(list)
        .chain(stack)
        .find_map(|n| lists.get(attr(n, "style-name")));
    let kind = style
        .and_then(|s| {
            s.children()
                .find(|v| attr(*v, "level").parse::<usize>().ok() == Some(level + 1))
        })
        .map_or(1, |rule| {
            if rule.has_tag_name("list-level-style-number") {
                2
            } else {
                1
            }
        });
    Para { list: kind, level }
}

// Paragraphs with one text span can override the frame font independently.
pub(super) fn read_fonts(frame: N, styles: &HashMap<&str, N>, o: &mut Obj) {
    let mut start = 0;
    for (p, line) in frame
        .descendants()
        .filter(|v| v.has_tag_name("p") || v.has_tag_name("h"))
        .zip(o.text.split('\n'))
    {
        let end = start + line.chars().count();
        if end > start
            && let Some(span) = p
                .first_element_child()
                .filter(|v| v.has_tag_name("span") && v.next_sibling_element().is_none())
            && !p
                .children()
                .any(|n| n.is_text() && !n.text().unwrap_or("").is_empty())
            && let Some(def) = styles
                .get(attr(span, "style-name"))
                .and_then(|s| find(*s, "text-properties"))
        {
            let font = [attr(def, "font-family"), attr(def, "font-name")]
                .into_iter()
                .find(|f| !f.is_empty())
                .map(|f| f.trim_matches(['\'', '"']))
                .filter(|f| *f != o.font)
                .map(str::to_owned);
            let size = unit(attr(def, "font-size"));
            let ink = attr(def, "color");
            let flag = |name: &str, value: &str, base: bool| {
                let raw = attr(def, name);
                (!raw.is_empty() && (raw == value) != base).then_some(raw == value)
            };
            let style = Style {
                font,
                size: ((4.0..=1000.).contains(&size) && (size - o.size).abs() > 0.001)
                    .then_some(size),
                ink: (!ink.is_empty() && ink != o.ink).then(|| ink.to_owned()),
                italic: flag("font-style", "italic", o.italic),
                bold: flag("font-weight", "bold", o.bold),
                ..Default::default()
            };
            if style != Style::default() {
                o.runs.push(Run { start, end, style });
            }
        }
        start = end + 1;
    }
}
pub(super) fn write(o: &Obj, id: &str, styles: &mut String, d: &Deck) -> String {
    let mut out = String::new();
    let mut stack = Vec::new();
    let mut start = 0;
    let chars: Vec<_> = o.text.chars().collect();
    let mut defined = [false; 3];
    for (i, line) in o.text.split('\n').enumerate() {
        let para = o.para(i);
        let kind = para.list.min(2);
        let depth = if kind == 0 { 0 } else { para.level.min(8) + 1 };
        while stack.len() > depth
            || (depth > 0 && stack.len() == depth && stack.last() != Some(&kind))
        {
            out += "</text:list-item></text:list>";
            stack.pop();
        }
        if depth > 0 {
            let name = format!("List{id}_{kind}");
            if !defined[kind] {
                defined[kind] = true;
                *styles += &format!(r#"<text:list-style style:name="{name}">"#);
                for level in 1..=9 {
                    if kind == 1
                        && let Some((_, w, h, levels)) = &o.odp_marker
                        && levels[level - 1]
                    {
                        let [left, label, w, h] = o
                            .odp_marker_layout
                            .as_ref()
                            .and_then(|v| v[level - 1])
                            .unwrap_or([((level - 1) * 27) as f64, 27., *w, *h]);
                        *styles += &format!(
                            r#"<text:list-level-style-image text:level="{level}" xlink:href="Pictures/{id}_marker.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"><style:list-level-properties text:space-before="{left}pt" text:min-label-width="{label}pt" style:vertical-pos="middle" style:vertical-rel="line" fo:width="{w}pt" fo:height="{h}pt"/></text:list-level-style-image>"#,
                        );
                        continue;
                    }
                    let mark = esc(&o.bullet(level - 1).to_string());
                    let mut left = ((level - 1) * 27) as f64;
                    let mut width = 27.;
                    let mut percent = 100;
                    let mut family = String::from(r#" fo:font-family="Arial""#);
                    let (tag, props) = if kind == 2 {
                        let attrs = if let Some(num) =
                            o.odp_numbers.as_ref().and_then(|m| m[level - 1].as_ref())
                        {
                            left = num.left;
                            width = num.width;
                            family.clear();
                            format!(
                                r#"style:num-format="{}" style:num-prefix="{}" style:num-suffix="{}""#,
                                esc(&num.kind.to_string()),
                                esc(&num.prefix),
                                esc(&num.suffix)
                            )
                        } else {
                            r#"style:num-format="1" style:num-suffix=".""#.into()
                        };
                        ("number", attrs)
                    } else {
                        if let Some(style) = o
                            .odp_bullet_styles
                            .as_ref()
                            .and_then(|m| m[level - 1].as_ref())
                        {
                            left = style.left;
                            width = style.width;
                            percent = style.percent;
                            if !style.font.is_empty() {
                                family = format!(r#" fo:font-family="{}""#, esc(&style.font));
                            }
                        }
                        ("bullet", format!(r#"text:bullet-char="{mark}""#))
                    };
                    *styles += &format!(
                        r#"<text:list-level-style-{tag} text:level="{level}" {props}><style:list-level-properties text:space-before="{left}pt" text:min-label-width="{width}pt"/><style:text-properties{family} fo:font-size="{percent}%"/></text:list-level-style-{tag}>"#
                    );
                }
                *styles += "</text:list-style>";
            }
            if stack.len() == depth {
                out += "</text:list-item><text:list-item>";
            }
            while stack.len() < depth {
                out += &format!(r#"<text:list text:style-name="{name}"><text:list-item>"#);
                stack.push(kind);
            }
        }
        let end = start + line.chars().count();
        if o.align != 0
            || !o.paragraph_margins.is_empty()
            || o.text_indent_left > 0.
            || o.odp_shrink
        {
            let left = o.text_indent_left * 0.75;
            let align = if o.odp_frame_align {
                "left"
            } else {
                ["left", "center", "right"][o.align.min(2)]
            };
            let [before, after] = o.paragraph_margins.get(i).copied().unwrap_or_default();
            *styles += &format!(
                r#"<style:style style:name="P{id}_{i}" style:family="paragraph"><style:paragraph-properties fo:text-align="{align}" fo:margin-left="{left}pt" fo:margin-top="{}pt" fo:margin-bottom="{}pt" fo:line-height="{}%"/></style:style>"#,
                before * 0.75,
                after * 0.75,
                o.spacing * 100.
            );
            out += &format!(r#"<text:p text:style-name="P{id}_{i}">"#);
        } else {
            out += "<text:p>";
        }
        if start == end {
            out += &format!(r#"<text:span text:style-name="t{id}"/>"#);
        }
        for (a, b, style) in o.segments(start, end) {
            let mut key = format!("t{id}");
            if style != Style::default() {
                key = format!("t{id}_{a}");
                let family = esc(style.font.as_deref().unwrap_or(if o.font.is_empty() {
                    &d.font
                } else {
                    &o.font
                }));
                let size = style.size.unwrap_or(o.size) * 0.75;
                let weight = if style.bold.unwrap_or(o.bold) {
                    "bold"
                } else {
                    "normal"
                };
                let slant = if style.italic.unwrap_or(o.italic) {
                    "italic"
                } else {
                    "normal"
                };
                let ink = hex(d, style.ink.as_deref().unwrap_or(&o.ink));
                *styles += &format!(
                    r##"<style:style style:name="{key}" style:family="text"><style:text-properties fo:font-family="{family}" fo:font-size="{size}pt" fo:font-weight="{weight}" fo:font-style="{slant}" fo:color="#{ink}"/></style:style>"##
                );
            }
            out += &format!(
                r#"<text:span text:style-name="{key}">{}</text:span>"#,
                o.odp_fields
                    .get(&i)
                    .filter(|_| a == start && b == end)
                    .and_then(|f| f.write(line, &format!("Field{id}_{i}"), styles))
                    .unwrap_or_else(|| od_inline(&chars[a..b].iter().collect::<String>()))
            );
        }
        out += "</text:p>";
        start = end + 1;
    }
    for _ in stack {
        out += "</text:list-item></text:list>";
    }
    out
}

#[test]
fn mixed_levels_roundtrip() {
    let mut o = Obj::default();
    o.text = "Intro\nOne\nChild\nTwo\nEnd".into();
    o.paras = [(0, 0), (2, 0), (1, 1), (2, 0), (0, 0)]
        .map(|(list, level)| Para { list, level })
        .to_vec();
    let mut styles = String::new();
    let body = write(&o, "A", &mut styles, &Deck::default());
    let xml = format!(r#"<doc {NS}>{styles}<box>{body}</box></doc>"#);
    let doc = parse(&xml).unwrap();
    let lists = doc
        .descendants()
        .filter(|n| n.has_tag_name("list-style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let mut paras = vec![];
    assert_eq!(
        od_paragraphs(find(doc.root(), "box").unwrap(), &lists, &mut paras).unwrap(),
        o.text
    );
    assert_eq!(paras, o.paras);
}

#[test]
fn second_item_preserves_its_font_and_unicode_range() {
    let doc=parse(r#"<doc><style name="small"><text-properties font-name="Arial Black" font-size="16pt"/></style><box><p>Árbol</p><p><span style-name="small">Dos</span></p></box></doc>"#).unwrap();
    let styles = HashMap::from([("small", find(doc.root(), "style").unwrap())]);
    let mut obj = Obj::default();
    obj.text = "Árbol\nDos".into();
    obj.size = 42.;
    read_fonts(find(doc.root(), "box").unwrap(), &styles, &mut obj);
    assert_eq!((obj.runs[0].start, obj.runs[0].end), (6, 9));
    let mut xml = String::new();
    let body = write(&obj, "A", &mut xml, &Deck::default());
    assert!(body.contains(">Dos</text:span>"));
    assert!(xml.contains("Arial Black") && xml.contains("16pt"));
}

const PADDING: [&str; 4] = [
    "padding-left",
    "padding-top",
    "padding-right",
    "padding-bottom",
];
pub(super) fn read_position(
    n: N,
    frame: N,
    styles: &HashMap<&str, N>,
    named: &inherit::Named,
    o: &mut Obj,
) {
    o.font_independent_spacing = styles
        .get(attr(n, "text-style-name"))
        .and_then(|s| find(*s, "paragraph-properties"))
        .is_some_and(|p| attr(p, "font-independent-line-spacing") == "true");
    let metric = |v: &str| {
        let f = unit(v);
        if f.is_finite() {
            f.clamp(0., 10000.)
        } else {
            0.
        }
    };
    if let Some(g) = styles
        .get(attr(n, "style-name"))
        .and_then(|s| find(*s, "graphic-properties"))
    {
        if let Some(pos) = ["left", "center", "right"]
            .iter()
            .position(|v| *v == attr(g, "textarea-horizontal-align"))
        {
            o.odp_frame_align = true;
            o.align = pos;
        }
        o.odp_auto_width = attr(g, "auto-grow-width") == "true";
        if !attr(g, "shrink-to-fit").is_empty() {
            o.fit = attr(g, "shrink-to-fit") == "true";
            o.odp_shrink = o.fit;
        }
        o.text_vertical = match attr(g, "textarea-vertical-align") {
            "middle" => 1,
            "bottom" => 2,
            "top" => 0,
            _ => o.text_vertical,
        };
        if !attr(g, "padding").is_empty() || PADDING.iter().any(|key| !attr(g, key).is_empty()) {
            o.text_insets = Some(PADDING.map(|key| {
                let v = attr(g, key);
                metric(if v.is_empty() { attr(g, "padding") } else { v })
            }));
        }
    }
    // Impress names master outline levels independently, even when the
    // frame refers to a derived automatic presentation style.
    let mut base = attr(n, "style-name");
    for _ in 0..16 {
        if base.ends_with("outline1") {
            break;
        }
        let Some(st) = named.get(&("presentation", base)) else {
            break;
        };
        base = attr(*st, "parent-style-name");
    }
    let prefix = base
        .strip_suffix("outline1")
        .filter(|_| attr(n, "class") == "outline");
    let mut start = 0;
    let mut lines = o.text.split('\n');
    for (i, p) in frame
        .descendants()
        .filter(|p| p.has_tag_name("p") || p.has_tag_name("h"))
        .enumerate()
    {
        let mut margin = [0.; 2];
        let depth = p
            .ancestors()
            .filter(|a| a.has_tag_name("list"))
            .take(9)
            .count();
        let end = start + lines.next().unwrap_or_default().chars().count();
        if depth > 1
            && let Some(prefix) = prefix
            && let Some(st) =
                named.get(&("presentation", format!("{prefix}outline{depth}").as_str()))
        {
            if let Some(prop) = st
                .children()
                .find(|v| v.has_tag_name("paragraph-properties"))
            {
                margin = [
                    metric(attr(prop, "margin-top")),
                    metric(attr(prop, "margin-bottom")),
                ];
            }
            if end > start
                && let Some(t) = st.children().find(|v| v.has_tag_name("text-properties"))
                && !p
                    .descendants()
                    .filter_map(|v| styles.get(attr(v, "style-name")))
                    .any(|s| find(*s, "text-properties").is_some())
            {
                let size = unit(attr(t, "font-size"));
                if (4.0..=1000.).contains(&size) && (size - o.size).abs() > 0.001 {
                    o.runs.push(Run {
                        start,
                        end,
                        style: Style {
                            size: Some(size),
                            ..Default::default()
                        },
                    });
                }
            }
        }
        start = end + 1;
        if let Some(prop) = styles
            .get(attr(p, "style-name"))
            .and_then(|s| find(*s, "paragraph-properties"))
        {
            if i == 0 {
                if depth == 0
                    && attr(prop, "text-indent").starts_with('-')
                    && !o.text.contains('\n')
                {
                    o.text_indent_left = (metric(attr(prop, "margin-left"))
                        - metric(&attr(prop, "text-indent")[1..]))
                    .max(0.);
                } else if o.odp_shrink || (depth == 0 && !o.text.contains('\n')) {
                    o.text_indent_left = metric(attr(prop, "margin-left"));
                }
                if matches!(attr(prop, "text-align"), "center" | "right" | "end") {
                    o.odp_frame_align = false;
                }
                o.align = match attr(prop, "text-align") {
                    "left" | "start" if o.odp_frame_align => o.align,
                    "center" => 1,
                    "right" | "end" => 2,
                    "start" | "left" => 0,
                    _ => o.align,
                };
                if let Some(h) = attr(prop, "line-height")
                    .strip_suffix('%')
                    .and_then(|s| s.parse::<f64>().ok())
                    .filter(|v| (10.0..=1000.).contains(v))
                {
                    o.spacing = h / 100.;
                }
            }
            margin = [
                metric(attr(prop, "margin-top")),
                metric(attr(prop, "margin-bottom")),
            ];
        }
        o.paragraph_margins.push(margin);
    }
    if o.paragraph_margins.iter().all(|v| *v == [0.; 2]) {
        o.paragraph_margins.clear();
    }
}
pub(super) fn graphic(o: &Obj) -> String {
    let mut s = String::new();
    if o.odp_frame_align {
        s += &format!(
            r#" draw:textarea-horizontal-align="{}""#,
            ["left", "center", "right"][o.align.min(2)]
        );
    }
    if o.odp_auto_width && !(o.odp_shrink && o.fit) {
        s += r#" draw:auto-grow-width="true""#;
    }
    if o.odp_shrink && o.fit {
        s += r#" style:shrink-to-fit="true" draw:auto-grow-width="false""#;
        if o.text_insets.is_none() && o.text_vertical == 0 {
            s += r#" draw:auto-grow-height="false""#;
        }
    }
    if let Some(v) = o.text_insets {
        for (key, n) in PADDING.iter().zip(v) {
            s += &format!(r#" fo:{key}="{}pt""#, n * 0.75);
        }
    }
    if o.text_insets.is_some() || o.text_vertical > 0 {
        let pos = ["top", "middle", "bottom"][o.text_vertical.min(2) as usize];
        s += &format!(r#" draw:textarea-vertical-align="{pos}" draw:auto-grow-height="false""#);
    }
    s
}

#[test]
fn frame_position_and_empty_paragraph_spacing() {
    let doc=parse(r#"<root><style name="g"><graphic-properties shrink-to-fit="true" padding="3pt" padding-left="6pt" textarea-vertical-align="middle"/></style><style name="p"><paragraph-properties font-independent-line-spacing="true" margin-left="12pt" margin-top="9pt" line-height="120%" text-align="center"/></style><frame style-name="g" text-style-name="p"><text-box><p style-name="p"/><p>Second</p></text-box></frame></root>"#).unwrap();
    let styles = doc
        .descendants()
        .filter(|n| n.has_tag_name("style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let mut o = Obj::default();
    let f = find(doc.root(), "frame").unwrap();
    read_position(
        f,
        find(f, "text-box").unwrap(),
        &styles,
        &HashMap::new(),
        &mut o,
    );
    assert!(o.font_independent_spacing);
    assert!(o.odp_shrink && o.fit);
    assert_eq!(o.text_indent_left, 16.);
    assert_eq!(o.text_insets, Some([8., 4., 4., 4.]));
    assert_eq!(o.paragraph_margins, vec![[12., 0.], [0., 0.]]);
    assert_eq!((o.align, o.spacing), (1, 1.2));
    assert!(graphic(&o).contains(r#"draw:textarea-vertical-align="middle""#));
    assert!(graphic(&o).contains(r#"fo:padding-left="6pt""#));
}

pub(super) fn bullets(frame: N, lists: &HashMap<&str, N>) -> Option<[Option<char>; 9]> {
    let mut marks = [None; 9];
    for list in frame.descendants().filter(|v| v.has_tag_name("list")) {
        let Some(style) = lists.get(attr(list, "style-name")) else {
            continue;
        };
        for rule in style
            .children()
            .filter(|v| v.has_tag_name("list-level-style-bullet"))
        {
            if let Ok(level @ 1..=9) = attr(rule, "level").parse::<usize>()
                && let Some(mark) = attr(rule, "bullet-char").chars().next()
                && mark != ['•', '◦', '▪'][(level - 1) % 3]
            {
                marks[level - 1] = Some(mark);
            }
        }
    }
    marks.iter().any(Option::is_some).then_some(marks)
}

// Keep the first local PNG shared across levels. External links are never fetched.
pub(super) fn decorations(frame: N, lists: &HashMap<&str, N>, z: &mut Z, o: &mut Obj) {
    let mut key = String::new();
    for list in frame.descendants().filter(|n| n.has_tag_name("list")) {
        let Some(style) = lists.get(attr(list, "style-name")) else {
            continue;
        };
        for rule in style.children() {
            let Ok(level @ 1..=9) = attr(rule, "level").parse::<usize>() else {
                continue;
            };
            let measure = |name, default| {
                find(rule, "list-level-properties")
                    .filter(|p| !attr(*p, name).is_empty())
                    .map(|p| unit(attr(p, name)) * 0.75)
                    .filter(|x| x.is_finite())
                    .unwrap_or(default)
            };

            if rule.has_tag_name("list-level-style-bullet")
                && let Some(props) = find(rule, "text-properties")
            {
                let font = attr(props, "font-family").to_string();
                let percent = attr(props, "font-size")
                    .strip_suffix('%')
                    .and_then(|v| v.parse::<u16>().ok())
                    .unwrap_or(100)
                    .clamp(1, 1000);
                o.odp_bullet_styles.get_or_insert_with(Default::default)[level - 1] =
                    Some(BulletStyle {
                        font,
                        percent,
                        left: measure("space-before", 0.),
                        width: measure("min-label-width", 27.).max(0.),
                    });
            }
            let fmt = attr(rule, "num-format");
            if rule.has_tag_name("list-level-style-number")
                && matches!(fmt, "1" | "i" | "I" | "a" | "A")
            {
                o.odp_numbers.get_or_insert_with(Default::default)[level - 1] = Some(OdpNumber {
                    kind: fmt.chars().next().unwrap(),
                    prefix: attr(rule, "num-prefix").into(),
                    suffix: attr(rule, "num-suffix").into(),
                    left: measure("space-before", ((level - 1) * 27) as f64),
                    width: measure("min-label-width", 27.).max(0.),
                });
            }
            if !rule.has_tag_name("list-level-style-image") {
                continue;
            }
            let path = attr(rule, "href").trim_start_matches("./");
            if !path.starts_with("Pictures/") || path.contains("..") {
                continue;
            }
            if o.odp_marker.is_none() {
                let Some(props) = find(rule, "list-level-properties") else {
                    continue;
                };
                let (w, h) = (
                    unit(attr(props, "width")) * 0.75,
                    unit(attr(props, "height")) * 0.75,
                );
                if !(0.01..=720.).contains(&w) || !(0.01..=720.).contains(&h) {
                    continue;
                }
                let Ok(f) = z.by_name(path) else { continue };
                let mut png = vec![];
                if f.take(65537).read_to_end(&mut png).is_err()
                    || png.len() > 65536
                    || !png.starts_with(b"\x89PNG\r\n\x1a\n")
                {
                    continue;
                }
                key = path.into();
                o.odp_marker = Some((png, w, h, [false; 9]));
            }
            if key == path
                && let Some((_, w, h, levels)) = &mut o.odp_marker
            {
                let width = measure("width", *w);
                let height = measure("height", *h);
                if (0.01..=720.).contains(&width) && (0.01..=720.).contains(&height) {
                    levels[level - 1] = true;
                    o.odp_marker_layout.get_or_insert_with(Default::default)[level - 1] = Some([
                        measure("space-before", ((level - 1) * 27) as f64),
                        measure("min-label-width", 27.),
                        width,
                        height,
                    ]);
                }
            }
        }
    }
}

#[test]
fn nested_outline_uses_master_metrics() {
    let doc=parse(r#"<doc><style name="pr" parent-style-name="Blue-outline1"/><style name="Blue-outline2"><paragraph-properties margin-top="6pt"/><text-properties font-size="18pt"/></style><frame class="outline" style-name="pr"><text-box><list><list-item><p>Á</p><list><list-item><p>Uno</p></list-item></list></list-item></list></text-box></frame></doc>"#).unwrap();
    let named = doc
        .descendants()
        .filter(|v| v.has_tag_name("style"))
        .map(|s| (("presentation", attr(s, "name")), s))
        .collect();
    let f = find(doc.root(), "frame").unwrap();
    let mut o = Obj::default();
    o.text = "Á\nUno".into();
    o.size = 40.;
    read_position(
        f,
        find(f, "text-box").unwrap(),
        &HashMap::new(),
        &named,
        &mut o,
    );
    assert_eq!(o.paragraph_margins[1], [8., 0.]);
    assert_eq!(
        (o.runs[0].start, o.runs[0].end, o.runs[0].style.size),
        (2, 5, Some(24.))
    );
}

#[test]
fn single_line_hanging_indent_survives_flattening() {
    for (margin, indent) in [(20, -13), (7, 0)] {
        let xml = format!(
            r#"<root><style name="p"><paragraph-properties margin-left="{margin}pt" text-indent="{indent}pt"/></style><frame><text-box><p style-name="p">One</p></text-box></frame></root>"#
        );
        let doc = parse(&xml).unwrap();
        let f = find(doc.root(), "frame").unwrap();
        let styles = HashMap::from([("p", find(doc.root(), "style").unwrap())]);
        let mut o = Obj::default();
        o.text = "One".into();
        read_position(
            f,
            find(f, "text-box").unwrap(),
            &styles,
            &HashMap::new(),
            &mut o,
        );
        assert!((o.text_indent_left * 0.75 - 7.).abs() < 0.001);
    }
}
