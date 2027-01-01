use super::*;

pub(super) fn write(
    d: &Deck,
    z: &mut Archive,
    manifest: &mut String,
) -> Res<(String, String, Vec<String>)> {
    let mut styles = String::new();
    let mut masters = String::new();
    let mut names = vec![];
    let mut locals: Vec<usize> = vec![];
    for (i, s) in d.slides.iter().enumerate() {
        let n = if s.local.is_none() && s.odp_paper.is_none() {
            0
        } else {
            locals
                .iter()
                .position(|&j| d.slides[j].local == s.local && d.slides[j].odp_paper == s.odp_paper)
                .unwrap_or_else(|| {
                    locals.push(i);
                    locals.len() - 1
                })
                + 1
        };
        names.push(format!("Helion{n}"));
    }
    for n in 0..=locals.len() {
        let index = n.checked_sub(1).map(|k| locals[k]);
        let local = index.and_then(|i| d.local_style(i));
        let deck = local.as_ref().unwrap_or(d);
        let mut layout = "size".to_owned();
        if let Some([w, h]) = index
            .and_then(|i| d.slides[i].odp_paper)
            .filter(|size| size.iter().all(|v| (10.0..=18900.).contains(v)))
        {
            layout = format!("Paper{n}");
            styles += &format!(
                r#"<style:page-layout style:name="{layout}"><style:page-layout-properties fo:page-width="{:.4}cm" fo:page-height="{:.4}cm" style:print-orientation="{}"/></style:page-layout>"#,
                w * 2.54 / 96.,
                h * 2.54 / 96.,
                if w > h { "landscape" } else { "portrait" }
            );
        }
        masters += &format!(
            r#"<style:master-page style:name="Helion{n}" style:page-layout-name="{layout}">"#
        );
        if !deck.master_svg.is_empty()
            && let Some(svg) = master_svg::clean(&glib::base64_decode(deck.master_svg.as_str()))
        {
            let [x, y, w, h] = deck.master_bounds();
            let path = format!("Pictures/Master{n}.svg");
            put(z, &path, svg)?;
            *manifest += &format!(
                r#"<manifest:file-entry manifest:full-path="{path}" manifest:media-type="image/svg+xml"/>"#
            );
            masters += &format!(
                r#"<draw:frame draw:layer="backgroundobjects" svg:x="{}pt" svg:y="{}pt" svg:width="{}pt" svg:height="{}pt"><draw:image xlink:href="{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#,
                x * 0.75,
                y * 0.75,
                w * 0.75,
                h * 0.75
            );
        }
        for o in deck.decorations(0, false) {
            let key = &o.slot;
            let id = format!("Master{n}{key}");
            styles += &format!(
                r##"<style:style style:name="{id}" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="none" draw:auto-grow-height="false"/><style:text-properties fo:font-family="{}" fo:font-size="{}pt" fo:color="#{}"/></style:style>"##,
                esc(&deck.font),
                o.size * 0.75,
                hex(deck, &o.ink)
            );
            masters += &format!(
                r#"<draw:frame draw:name="Helion.{key}" draw:style-name="{id}" svg:x="{}pt" svg:y="{}pt" svg:width="{}pt" svg:height="{}pt">"#,
                o.x * 0.75,
                o.y * 0.75,
                o.w * 0.75,
                o.h * 0.75
            );
            match key.as_str() {
                "logo" => {
                    let path = format!("Pictures/{id}.png");
                    put(z, &path, raster(deck, &o, 0)?)?;
                    *manifest += &format!(
                        r#"<manifest:file-entry manifest:full-path="{path}" manifest:media-type="image/png"/>"#
                    );
                    masters += &format!(
                        r#"<draw:image xlink:href="{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
                    );
                }
                "number" => {
                    masters += r#"<draw:text-box><text:p><text:page-number text:select-page="current">1</text:page-number></text:p></draw:text-box>"#
                }
                _ => masters += &format!("<draw:text-box>{}</draw:text-box>", odtext(&o.text)),
            }
            masters += "</draw:frame>";
        }
        masters += "</style:master-page>";
    }
    Ok((styles, masters, names))
}

pub(super) fn read(doc: &Document, z: &mut Z, d: &Deck) -> Res<HashMap<String, Deck>> {
    let mut masters = HashMap::new();
    let styles: HashMap<_, _> = doc
        .descendants()
        .filter(|n| n.has_tag_name("style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    for m in doc.descendants().filter(|n| n.has_tag_name("master-page")) {
        let mut deck = d.style_only();
        for frame in m.children().filter(|n| n.has_tag_name("frame")) {
            if deck.master_svg.is_empty()
                && attr(frame, "layer") == "backgroundobjects"
                && let Some(svg) = master_svg::load(z, frame, d)
            {
                let [x, y, w, h] = ["x", "y", "width", "height"].map(|k| unit(attr(frame, k)));
                deck.frames.insert(
                    "master_svg".into(),
                    [x / d.w, y / d.h, w / d.w, h / d.h, 0.01],
                );
                deck.master_svg = svg;
                continue;
            }
            let key = match attr(frame, "name") {
                "Helion.footer" => {
                    deck.footer = od_content(frame)?;
                    "footer"
                }
                "Helion.number" => {
                    deck.numbers = true;
                    "number"
                }
                "Helion.logo" => {
                    let Some(image) = find(frame, "image") else {
                        continue;
                    };
                    let data = bytes(z, attr(image, "href").trim_start_matches("./"))?;
                    deck.logo = Arc::new(glib::base64_encode(&data).into());
                    "logo"
                }
                _ if attr(frame, "class") == "footer" => "footer",
                _ if attr(frame, "class") == "page-number" => "number",
                _ if find(frame, "page-number").is_some() => {
                    deck.numbers = true;
                    "number"
                }
                _ => continue,
            };
            let size = styles
                .get(attr(frame, "style-name"))
                .and_then(|s| find(*s, "text-properties"))
                .map(|s| unit(attr(s, "font-size")))
                .filter(|v| *v > 0.)
                .unwrap_or(16.);
            let [x, y, w, h] = ["x", "y", "width", "height"].map(|k| unit(attr(frame, k)));
            if w > 0. && h > 0. {
                deck.frames.insert(
                    key.into(),
                    [x / d.w, y / d.h, w / d.w, h / d.h, size / d.w.min(d.h)],
                );
                if !design::valid(&deck.frames) {
                    deck.frames.remove(key);
                }
            }
        }
        masters.insert(attr(m, "name").to_owned(), deck);
    }
    Ok(masters)
}

#[cfg(test)]
pub(super) fn check(d: &Deck) {
    assert_eq!(d.slides.len(), 3);
    assert_eq!(d.footer, "Helion & datos");
    assert!(d.numbers);
    assert!(!d.logo.is_empty());
    assert!((d.frames["footer"][0] - 0.1).abs() < 0.001);
    assert!(d.slides[1].local.is_none());
    let local = d.local_style(2).unwrap();
    assert_eq!(local.footer, "Apéndice");
    assert!(!local.numbers);
    assert_eq!(d.slides[0].objects.len(), 1);
}

#[test]
fn shared() {
    let mut d = Deck {
        footer: "Helion & datos".into(),
        numbers: true,
        ..Default::default()
    };
    d.logo=Arc::new(glib::base64_encode(br##"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32"><circle cx="16" cy="16" r="15" fill="#ee7733"/></svg>"##).to_string());
    d.frames
        .insert("footer".into(), [0.1, 0.9, 0.6, 0.06, 0.024]);
    let mut local = d.style_only();
    local.footer = "Apéndice".into();
    local.numbers = false;
    d.slides = (0..3)
        .map(|i| Slide {
            objects: vec![Obj::text(
                ["Inicio", "Indicadores", "Apéndice"][i],
                120.,
                200.,
                900.,
                100.,
                48.,
                true,
            )],
            local: (i == 2).then(|| local.brand()),
            ..Default::default()
        })
        .collect();
    let path = super::exchange::dir().join("Master.odp");
    super::write(&d, &path, true).unwrap();
    check(&super::read(&path).unwrap());
}

// Page styles and master styles live in separate XML parts.
pub(super) fn backgrounds<'a>(doc: &'a Document<'_>) -> HashMap<&'a str, &'a str> {
    let colors: HashMap<_, _> = doc
        .descendants()
        .filter(|s| s.has_tag_name("style") && attr(*s, "family") == "drawing-page")
        .filter_map(|s| {
            let props = find(s, "drawing-page-properties")?;
            if attr(props, "fill") == "none" {
                return Some((attr(s, "name"), "#ffffff"));
            }
            let color = attr(props, "fill-color");
            (attr(props, "fill") == "solid"
                && color.len() == 7
                && color.starts_with('#')
                && color[1..].bytes().all(|b| b.is_ascii_hexdigit()))
            .then_some((attr(s, "name"), color))
        })
        .collect();
    doc.descendants()
        .filter(|m| m.has_tag_name("master-page"))
        .filter_map(|m| Some((attr(m, "name"), *colors.get(attr(m, "style-name"))?)))
        .collect()
}

#[test]
fn master_color_is_scoped_to_its_page() {
    let doc=parse(r##"<root><style name="s" family="drawing-page"><drawing-page-properties fill="solid" fill-color="#128AFE"/></style><master-page name="A" style-name="s"/><master-page name="B" style-name="other"/></root>"##).unwrap();
    assert_eq!(backgrounds(&doc), HashMap::from([("A", "#128AFE")]));
}
