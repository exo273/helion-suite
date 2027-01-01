use super::*;
pub(super) fn table(d: &Deck, o: &Obj, id: &str, styles: &mut String, strict: bool) -> String {
    let rows = o.rows();
    let n = rows.iter().map(Vec::len).max().unwrap_or(1);
    let boxes = sheet::boxes(o, &rows);
    let mut body = String::from("<table:table>");
    let grid_width = o
        .sheet
        .odp_grid_width
        .filter(|v| (*v - o.w).abs() <= n as f64 * 0.02)
        .unwrap_or(o.w);
    for (k, w) in sheet::lengths(&o.sheet.widths, n, grid_width)
        .iter()
        .enumerate()
    {
        *styles += &format!(
            r#"<style:style style:name="{id}c{k}" style:family="table-column"><style:table-column-properties style:column-width="{}pt"/></style:style>"#,
            w * 0.75
        );
        body += &format!(r#"<table:table-column table:style-name="{id}c{k}"/>"#);
    }
    for (r, h) in sheet::lengths(&o.sheet.heights, rows.len(), o.h)
        .iter()
        .enumerate()
    {
        *styles += &format!(
            r#"<style:style style:name="{id}r{r}" style:family="table-row"><style:table-row-properties style:row-height="{}pt"/></style:style>"#,
            h * 0.75
        );
        body += &format!(r#"<table:table-row table:style-name="{id}r{r}">"#);
        for k in 0..n {
            let Some(c) = boxes.iter().find(|v| v.r == r && v.k == k) else {
                body += "<table:covered-table-cell/>";
                continue;
            };
            let paint = o.sheet.look.paint(d, r, k, rows.len(), &c.bg);
            let (ink, bg) = (&paint.ink, &paint.bg);
            let weight = if paint.bold { "bold" } else { "normal" };
            let prefix = if c.edges.is_none() {
                "HelionGrid"
            } else {
                "Cell"
            };
            let key = format!("{prefix}{id}x{r}_{k}");
            let align = o
                .sheet
                .alignment
                .iter()
                .find(|v| (v.0, v.1) == (r, k))
                .map_or("middle", |v| if v.2 { "bottom" } else { "top" });
            let metrics = o.sheet.metrics.iter().find(|m| (m.row, m.col) == (r, k));
            let special = metrics.and_then(|m| m.fill.as_ref());
            let extension = special
                .filter(|_| !strict)
                .map(|f| fills::properties(f, &format!("Fill{id}x{r}_{k}")))
                .unwrap_or_default();
            let cell_end = if let Some(sheet::CellFill::Tile { stretch, .. }) = special {
                let repeat = if *stretch { "stretch" } else { "repeat" };
                format!(
                    r#"><style:background-image xlink:type="simple" xlink:href="Pictures/Fill{id}x{r}_{k}.png" xlink:show="embed" xlink:actuate="onLoad" style:repeat="{repeat}"/></style:table-cell-properties>"#
                )
            } else {
                "/>".into()
            };
            let background = match special {
                Some(
                    fill @ (sheet::CellFill::Gradient { start, .. }
                    | sheet::CellFill::Linear { start, .. }),
                ) if !strict || fills::uniform(fill) => esc(start),
                Some(_) => "transparent".into(),
                None => format!("#{}", hex(d, bg)),
            };
            let mut border = String::new();
            for (i, side) in ["top", "right", "bottom", "left"].iter().enumerate() {
                if let Some(p) = metrics.and_then(|m| m.padding[i]) {
                    border += &format!(r#" fo:padding-{side}="{p}pt""#);
                }
                let v = c
                    .edges
                    .as_ref()
                    .map_or(o.sheet.look.line(&o.border, i), |e| e[i].as_str());
                let line = if v.is_empty() {
                    "none".into()
                } else {
                    format!(
                        "{}pt solid #{}",
                        metrics.and_then(|m| m.widths[i]).unwrap_or(0.75),
                        hex(d, v)
                    )
                };
                border += &format!(r#" fo:border-{side}="{line}""#)
            }
            *styles += &format!(
                r##"<style:style style:name="{key}" style:family="table-cell"><style:table-cell-properties fo:background-color="{background}" {border} style:vertical-align="{align}"{cell_end}{extension}<style:text-properties fo:font-weight="{weight}" fo:color="#{}" fo:font-size="{}pt"/></style:style>"##,
                hex(d, ink),
                o.size * 0.75
            );
            *styles += &format!(
                r##"<style:style style:family="text" style:name="ink{key}"><style:text-properties fo:font-weight="{weight}" fo:color="#{}" fo:font-size="{}pt"/></style:style>"##,
                hex(d, ink),
                o.size * 0.75
            );
            body += &format!(
                r#"<table:table-cell table:style-name="{key}" table:number-columns-spanned="{}" table:number-rows-spanned="{}">{}</table:table-cell>"#,
                c.w,
                c.h,
                format!(
                    r#"<text:p><text:span text:style-name="ink{key}">{}</text:span></text:p>"#,
                    od_inline(&c.content(&rows))
                )
            );
        }
        body += "</table:table-row>";
    }
    body + "</table:table>"
}
fn col(mut k: usize) -> String {
    let mut text = String::new();
    while k > 0 {
        k -= 1;
        text.insert(0, (b'A' + (k % 26) as u8) as char);
        k /= 26;
    }
    text
}
pub(super) fn chart(
    z: &mut Archive,
    manifest: &mut String,
    id: &str,
    o: &Obj,
    d: &Deck,
    data: sheet::Chart,
) -> Res<String> {
    let path = format!("Object_{id}");
    *manifest += &format!(
        r#"<manifest:file-entry manifest:full-path="{path}/" manifest:media-type="application/vnd.oasis.opendocument.chart"/><manifest:file-entry manifest:full-path="{path}/content.xml" manifest:media-type="text/xml"/>"#
    );
    let kind = match o.kind.as_str() {
        "pie" if o.surface.ring => "ring",
        "pie" => "circle",
        "plot" => "line",
        _ => "bar",
    };
    let circular = matches!(kind, "circle" | "ring");
    let series_kind = if circular { "circle" } else { kind };
    let legend = if o.sheet.legend {
        r#"<chart:legend chart:style-name="clear" chart:legend-position="bottom"/>"#
    } else {
        ""
    };
    let last = data.categories.len() + 1;
    let mut series = String::new();
    let mut table = String::from(
        r#"<table:table table:name="local-table"><table:table-header-columns><table:table-column/></table:table-header-columns><table:table-columns>"#,
    );
    table += &"<table:table-column/>".repeat(data.names.len());
    table += "</table:table-columns><table:table-header-rows><table:table-row><table:table-cell/>";
    for (j, name) in data.names.iter().enumerate() {
        let c = col(j + 2);
        series += &format!(
            r#"<chart:series chart:class="chart:{series_kind}" chart:style-name="series{j}" chart:values-cell-range-address="local-table.{c}2:.{c}{last}" chart:label-cell-address="local-table.{c}1"/>"#
        );
        table += &format!(
            r#"<table:table-cell office:value-type="string">{}</table:table-cell>"#,
            odtext(name)
        );
    }
    table += "</table:table-row></table:table-header-rows><table:table-rows>";
    for (label, row) in data.categories.iter().zip(&data.values) {
        table += &format!(
            r#"<table:table-row><table:table-cell office:value-type="string">{}</table:table-cell>"#,
            odtext(label)
        );
        for v in row {
            table += &format!(
                r#"<table:table-cell office:value-type="float" office:value="{v}"><text:p>{v}</text:p></table:table-cell>"#
            );
        }
        table += "</table:table-row>";
    }
    table += "</table:table-rows></table:table>";
    let (w, h) = (o.w * 0.75, o.h * 0.75);
    let (vertical, stack, axes, labels) = (
        o.kind == "bar",
        o.sheet.stacked,
        o.sheet.axes && !circular,
        if o.sheet.hide_labels { "none" } else { "value" },
    );
    let mut series_styles = String::new();
    for j in 0..data
        .names
        .len()
        .max(if circular { data.categories.len() } else { 0 })
    {
        let color = hex(d, surface::series(o, j));
        let stroke = if kind == "line" { "solid" } else { "none" };
        series_styles += &format!(
            r##"<style:style style:name="series{j}" style:family="chart" style:data-style-name="unit"><style:chart-properties chart:data-label-number="{labels}" chart:link-data-style-to-source="false"/><style:graphic-properties draw:stroke="{stroke}" svg:stroke-width="1.5pt" svg:stroke-color="#{color}" draw:fill="solid" draw:fill-color="#{color}"/></style:style>"##
        );
    }
    if circular {
        let points = (0..data.categories.len())
            .map(|i| format!(r#"<chart:data-point chart:style-name="series{i}"/>"#))
            .collect::<String>();
        series = series.replace("/>", &format!(">{points}</chart:series>"));
    }
    let unit = esc(&o.sheet.unit);
    put(
        z,
        &format!("{path}/content.xml"),
        format!(
            r#"<office:document-content {NS}><office:automatic-styles>
 <style:style style:name="plot" style:family="chart"><style:chart-properties chart:vertical="{vertical}" chart:stacked="{stack}" chart:series-source="columns"/></style:style>
 <style:style style:name="axis" style:family="chart"><style:chart-properties chart:visible="{axes}" chart:display-label="{axes}"/></style:style>
 <number:number-style style:name="unit"><number:number number:min-integer-digits="1"/><number:text>{unit}</number:text></number:number-style>
 <style:style style:name="clear" style:family="chart"><style:graphic-properties draw:stroke="none" draw:fill="none"/></style:style>
 {series_styles}
 </office:automatic-styles><office:body><office:chart><chart:chart chart:style-name="clear" chart:class="chart:{kind}" svg:width="{w}pt" svg:height="{h}pt" xlink:href="." xlink:type="simple">{legend}<chart:plot-area chart:style-name="plot" chart:data-source-has-labels="both"><chart:axis chart:dimension="x" chart:name="primary-x" chart:style-name="axis"><chart:categories table:cell-range-address="local-table.A2:.A{last}"/></chart:axis><chart:axis chart:dimension="y" chart:name="primary-y" chart:style-name="axis"/>{series}<chart:wall chart:style-name="clear"/></chart:plot-area>{table}</chart:chart></office:chart></office:body></office:document-content>"#
        ),
    )?;
    Ok(format!(
        r#"<draw:object xlink:href="./{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
    ))
}
fn prop<'a>(n: N<'a>, styles: &HashMap<&str, N<'a>>, key: &str, field: &str) -> &'a str {
    styles
        .get(attr(n, "style-name"))
        .and_then(|s| find(*s, key))
        .map_or("", |v| attr(v, field))
}
fn count(n: N, k: &str) -> usize {
    (num(n, k) as usize).max(1)
}
pub(super) fn read_table(
    t: N,
    o: &mut Obj,
    styles: &HashMap<&str, N>,
    chart: bool,
    mut resources: Option<(&mut fills::Library, &mut Z)>,
) -> Res<sheet::Rows> {
    let mut rows = vec![];
    let mut defaults = Vec::new();
    let mut plain_header = true;
    let mut inks = [None; 5];
    let mut mixed = [false; 5];
    let mut sizes = Vec::new();
    let max = 80 + usize::from(chart);
    for c in t.descendants().filter(|n| n.has_tag_name("table-column")) {
        let w = unit(prop(c, styles, "table-column-properties", "column-width")).max(1.);
        let times = count(c, "number-columns-repeated");
        if times > 32 - o.sheet.widths.len() {
            return Err(tr(sheet::LIMIT).into());
        }
        defaults.extend(std::iter::repeat_n(
            attr(c, "default-cell-style-name"),
            times,
        ));
        o.sheet.widths.extend(std::iter::repeat_n(w, times));
    }
    for row in t.descendants().filter(|n| n.has_tag_name("table-row")) {
        let times = count(row, "number-rows-repeated");
        if times > max - rows.len() {
            return Err(tr(sheet::LIMIT).into());
        }
        for _ in 0..times {
            let r = rows.len();
            let mut values = vec![];
            o.sheet
                .heights
                .push(unit(prop(row, styles, "table-row-properties", "row-height")).max(1.));
            for c in row
                .children()
                .filter(|n| matches!(n.tag_name().name(), "table-cell" | "covered-table-cell"))
            {
                let repeat = count(c, "number-columns-repeated");
                if repeat > 32 - values.len() {
                    return Err(tr(sheet::LIMIT).into());
                }
                for _ in 0..repeat {
                    let k = values.len();
                    let v = if chart && !attr(c, "value").is_empty() {
                        attr(c, "value").to_string()
                    } else {
                        let text = od_content(c)?.replace('\t', " ");
                        if chart {
                            text.replace('\n', " ")
                        } else {
                            text.replace('\n', "\u{2028}")
                        }
                    };
                    values.push(v);
                    if chart || c.has_tag_name("covered-table-cell") {
                        continue;
                    }
                    let w = count(c, "number-columns-spanned").min(32 - k);
                    let h = count(c, "number-rows-spanned").min(80 - r);
                    let name = [
                        attr(c, "style-name"),
                        attr(row, "default-cell-style-name"),
                        defaults.get(k).copied().unwrap_or(""),
                    ]
                    .into_iter()
                    .find(|s| !s.is_empty())
                    .unwrap_or("");
                    let property = |family: &str, key: &str| {
                        let mut current = name;
                        for _ in 0..32 {
                            let Some(style) = styles.get(current) else {
                                break;
                            };
                            if let Some(p) = style.children().find(|v| v.has_tag_name(family)) {
                                let value = attr(p, key);
                                if !value.is_empty() {
                                    return value;
                                }
                            }
                            current = attr(*style, "parent-style-name");
                            if current.is_empty() {
                                break;
                            }
                        }
                        ""
                    };
                    let size = unit(property("text-properties", "font-size"));
                    if (1.0..=1500.).contains(&size) {
                        sizes.push(size);
                    }
                    // Impress also stores fills and borders on graphic and paragraph properties.
                    let field = |key: &str| {
                        let v = property("table-cell-properties", key);
                        if !v.is_empty() {
                            return v;
                        }
                        match key {
                            "background-color"
                                if property("graphic-properties", "fill") == "solid" =>
                            {
                                property("graphic-properties", "fill-color")
                            }
                            "vertical-align" => {
                                property("graphic-properties", "textarea-vertical-align")
                            }
                            _ => property("paragraph-properties", key),
                        }
                    };
                    match field("vertical-align") {
                        "bottom" => o.sheet.alignment.push((r, k, true)),
                        "top" => o.sheet.alignment.push((r, k, false)),
                        "" if !property("graphic-properties", "fill").is_empty() => {
                            o.sheet.alignment.push((r, k, false))
                        }
                        _ => (),
                    }
                    // Keep uniform header and body inks without guessing on mixed roles.
                    let ink = find(c, "span")
                        .map_or("", |span| prop(span, styles, "text-properties", "color"));
                    let ink = if ink.is_empty() {
                        property("text-properties", "color")
                    } else {
                        ink
                    };
                    let ink = if ink.is_empty()
                        && property("text-properties", "use-window-font-color") == "true"
                    {
                        "#000000"
                    } else {
                        ink
                    };
                    if let Some(rgb) = ink
                        .strip_prefix('#')
                        .filter(|v| v.len() == 6 && v.bytes().all(|b| b.is_ascii_hexdigit()))
                        .and_then(|v| u32::from_str_radix(v, 16).ok())
                    {
                        let role = if r == 0 { 0 } else { 2 };
                        let [_, red, green, blue] = rgb.to_be_bytes();
                        let value = [red, green, blue];
                        mixed[role] |= inks[role].is_some_and(|old| old != value);
                        inks[role] = Some(value);
                    }
                    let bg = field("background-color");
                    if r == 0 {
                        plain_header &= bg.starts_with('#')
                            && (property("text-properties", "font-weight") == "normal"
                                || (!property("graphic-properties", "fill").is_empty()
                                    && property("text-properties", "font-weight").is_empty()))
                            && find(c, "span").is_none_or(|n| {
                                prop(n, styles, "text-properties", "font-weight") != "bold"
                            });
                    }
                    if w > 1 || bg.starts_with('#') {
                        o.cells.push((
                            r,
                            k,
                            w,
                            if bg.starts_with('#') {
                                bg.into()
                            } else {
                                String::new()
                            },
                        ))
                    }
                    if h > 1 {
                        o.sheet.vertical.push((r, k, h))
                    }
                    let edges =
                        ["border-top", "border-right", "border-bottom", "border-left"].map(|key| {
                            let v = field(key);
                            if v.is_empty() { field("border") } else { v }
                        });
                    let points = |v: &str| {
                        let n = unit(v) * 0.75;
                        (["pt", "cm", "mm", "in", "px"]
                            .iter()
                            .any(|suffix| v.ends_with(suffix))
                            && (0.0..=1000.).contains(&n)
                            && (n > 0. || v.starts_with('0')))
                        .then_some(n)
                    };
                    let widths = edges.map(|v| {
                        points(v.split_whitespace().next().unwrap_or("")).filter(|n| *n != 0.75)
                    });
                    let padding = [
                        "padding-top",
                        "padding-right",
                        "padding-bottom",
                        "padding-left",
                    ]
                    .map(|key| {
                        ["table-cell-properties", "graphic-properties"]
                            .into_iter()
                            .find_map(|family| {
                                points(property(family, key))
                                    .or_else(|| points(property(family, "padding")))
                            })
                    });
                    let fill = resources
                        .as_mut()
                        .and_then(|(lib, z)| {
                            lib.resolve(z, |key| property("graphic-properties", key))
                                .or_else(|| {
                                    if !property("graphic-properties", "fill").is_empty() {
                                        return None;
                                    }
                                    let mut id = name;
                                    for _ in 0..32 {
                                        let style = styles.get(id)?;
                                        if let Some(bg) = style
                                            .children()
                                            .find(|n| n.has_tag_name("table-cell-properties"))
                                            .and_then(|p| {
                                                p.children()
                                                    .find(|n| n.has_tag_name("background-image"))
                                            })
                                        {
                                            return lib.background(z, bg);
                                        }
                                        id = attr(*style, "parent-style-name");
                                        if id.is_empty() {
                                            break;
                                        }
                                    }
                                    None
                                })
                        })
                        .or_else(|| {
                            (property("table-cell-properties", "background-color") == "transparent")
                                .then_some(sheet::CellFill::Clear)
                        });
                    if fill.is_some() || padding.iter().chain(&widths).any(Option::is_some) {
                        o.sheet.metrics.push(sheet::CellMetrics {
                            fill,
                            row: r,
                            col: k,
                            widths,
                            padding,
                        });
                    }
                    if !name.starts_with("HelionGrid")
                        && !name.starts_with("MeridianGrid")
                        && edges.iter().any(|v| !v.is_empty())
                    {
                        o.sheet.edges.push((
                            r,
                            k,
                            edges.map(|v| {
                                v.split_whitespace()
                                    .find(|s| s.starts_with('#'))
                                    .unwrap_or("")
                                    .into()
                            }),
                        ))
                    }
                }
            }
            if values.is_empty() {
                values.push(String::new())
            }
            rows.push(values)
        }
    }
    if rows.is_empty() {
        return Err(tr("Datos no válidos").into());
    }
    if let Some(&size) = sizes.first()
        && sizes.iter().all(|v| *v == size)
    {
        o.size = size;
    }
    for (ink, conflict) in inks.iter_mut().zip(mixed) {
        if conflict {
            *ink = None;
        }
    }
    if !chart && plain_header && inks[0].is_some() && (rows.len() == 1 || inks[0] == inks[2]) {
        o.sheet.look.header = false;
        inks[2] = inks[0];
    }
    if !chart && o.sheet.look.stripes {
        inks[1] = inks[2];
    }
    if inks.iter().any(Option::is_some) {
        o.sheet.look.inks = Some(inks);
    }
    if !chart {
        // Impress may update the tracks but retain the previous frame size.
        // Only trust complete, explicit tracks in our hybrid groups.
        if t.ancestors()
            .any(|v| v.has_tag_name("g") && attr(v, "name").starts_with("Helion.table."))
        {
            let reconcile = |tracks: &[f64], count: usize, size: &mut f64| {
                let total = tracks.iter().sum::<f64>();
                if tracks.len() == count
                    && tracks.iter().all(|v| *v > 1.)
                    && total.is_finite()
                    && (total - *size).abs() > 0.02 * count as f64
                {
                    *size = total;
                }
            };
            reconcile(&o.sheet.widths, rows.first().map_or(0, Vec::len), &mut o.w);
            reconcile(&o.sheet.heights, rows.len(), &mut o.h);
        }
        let total = o.sheet.widths.iter().sum::<f64>();
        // Half of 0.01 mm per column, in editor pixels.
        if (total - o.w).abs() <= o.sheet.widths.len() as f64 * 0.02 && total > 0. {
            o.sheet.odp_grid_width = Some(total);
        }
    }
    for sizes in [&mut o.sheet.widths, &mut o.sheet.heights] {
        let mean = sizes.iter().sum::<f64>() / sizes.len().max(1) as f64;
        if mean > 0. && mean.is_finite() {
            for v in sizes {
                *v = (*v / mean).clamp(0.1, 100.)
            }
        }
    }
    Ok(rows)
}
pub(super) fn read_chart(src: &str, o: &mut Obj) -> Res<()> {
    let doc = parse(src)?;
    let chart = doc
        .descendants()
        .find(|n| n.has_tag_name("chart") && !attr(*n, "class").is_empty())
        .ok_or(tr("Gráfico"))?;
    let styles = doc
        .descendants()
        .filter(|n| n.has_tag_name("style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let plot = find(chart, "plot-area").ok_or(tr("Gráfico"))?;
    let opt = |n, key: &str| prop(n, &styles, "chart-properties", key);

    o.kind = match attr(chart, "class").split(':').next_back() {
        Some("bar") if opt(plot, "vertical") == "true" => "bar",
        Some("bar") => "column",
        Some("line") => "plot",
        Some("ring") => {
            o.surface.ring = true;
            "pie"
        }
        Some("circle") => "pie",
        _ => return Err(tr("Gráfico").into()),
    }
    .into();
    let mut rows = read_table(
        find(chart, "table").ok_or(tr("Gráfico"))?,
        o,
        &styles,
        true,
        None,
    )?;
    if opt(plot, "series-source") == "rows" {
        rows = transpose(rows)?;
    }
    let number_style = find(plot, "series")
        .and_then(|serie| styles.get(attr(serie, "style-name")))
        .map(|style| attr(*style, "data-style-name"))
        .filter(|id| !id.is_empty())
        .unwrap_or("unit");
    let color = |node| {
        let key = if o.kind == "plot" {
            "stroke-color"
        } else {
            "fill-color"
        };
        let raw = prop(node, &styles, "graphic-properties", key);
        if raw
            .strip_prefix('#')
            .is_some_and(|s| s.len() == 6 && s.bytes().all(|b| b.is_ascii_hexdigit()))
        {
            raw.to_owned()
        } else {
            String::new()
        }
    };
    let mut series_colors = Vec::new();
    for series in plot
        .children()
        .filter(|n| n.has_tag_name("series"))
        .take(32)
    {
        if o.kind == "pie" {
            for point in series.children().filter(|n| n.has_tag_name("data-point")) {
                series_colors.extend(std::iter::repeat_n(
                    color(point),
                    count(point, "repeated").min(80 - series_colors.len()),
                ));
                if series_colors.len() == 80 {
                    break;
                }
            }
            break;
        }
        series_colors.push(color(series));
    }
    if series_colors.iter().all(String::is_empty) {
        series_colors.clear();
    }
    o.sheet = sheet::Style {
        series_colors,
        unit: doc
            .descendants()
            .find(|n| n.has_tag_name("number-style") && attr(*n, "name") == number_style)
            .and_then(|n| find(n, "text"))
            .and_then(|n| n.text())
            .unwrap_or("")
            .into(),
        series: rows.remove(0).into_iter().skip(1).collect(),
        stacked: opt(plot, "stacked") == "true",
        legend: find(chart, "legend").is_some(),
        axes: find(plot, "axis")
            .is_some_and(|n| opt(n, "visible") != "false" && opt(n, "display-label") != "false"),
        hide_labels: find(plot, "series")
            .is_none_or(|n| matches!(opt(n, "data-label-number"), "" | "none")),
        ..Default::default()
    };
    if rows.is_empty() {
        return Err(tr("Gráfico").into());
    }
    sheet::set(o, rows)?;
    sheet::chart(o).ok_or(tr("Gráfico"))?;
    Ok(())
}

fn transpose(rows: sheet::Rows) -> Res<sheet::Rows> {
    let width = rows.first().map_or(0, Vec::len);
    if width < 2 || rows.len() < 2 || rows.iter().any(|r| r.len() != width) {
        return Err(tr("Datos no válidos").into());
    }
    let mut cols = vec![Vec::with_capacity(rows.len()); width];
    for row in rows {
        for (col, value) in cols.iter_mut().zip(row) {
            col.push(value);
        }
    }
    Ok(cols)
}
#[test]
fn series_by_row() {
    let xml = r#"<root><style name="plot"><chart-properties series-source="rows"/></style><chart class="chart:line"><plot-area style-name="plot"/><table><table-row><table-cell/><table-cell><p>Ene</p></table-cell><table-cell><p>Feb</p></table-cell></table-row><table-row><table-cell><p>Ventas</p></table-cell><table-cell value="53"/><table-cell value="78"/></table-row></table></chart></root>"#;
    let mut o = Obj::default();
    read_chart(xml, &mut o).unwrap();
    assert_eq!(o.text, "Ene\t53\nFeb\t78");
    assert_eq!(o.sheet.series, ["Ventas"]);
}

#[cfg(test)]
pub(super) fn chart_check(d: &Deck) {
    for (i, k) in ["column", "bar", "plot", "pie", "pie"].iter().enumerate() {
        let o = d.slides[i].objects.iter().find(|o| o.kind == *k).unwrap();
        assert_eq!(o.surface.ring, i == 4);
        let data = sheet::chart(o).unwrap();
        assert_eq!(data.categories, ["Ene", "Feb", "Mar"]);
        assert_eq!(data.names[0], "Ventas");
        assert_eq!(data.values[1][0], 35.);
        if i < 3 {
            assert_eq!(data.names[1], "Costes");
            assert_eq!(data.values[2][1], 18.);
        }
    }
}
#[test]
fn charts() {
    let mut d = Deck::default();
    d.slides.clear();
    for (i, k) in ["column", "bar", "plot", "pie", "pie"].iter().enumerate() {
        let mut o = Obj::new(k, 160., 130., 960., 500.);
        o.text = if i < 3 {
            "Ene\t22\t12\nFeb\t35\t15\nMar\t51\t18"
        } else {
            "Ene\t22\nFeb\t35\nMar\t51"
        }
        .into();
        o.sheet.series = if i < 3 {
            vec!["Ventas".into(), "Costes".into()]
        } else {
            vec!["Ventas".into()]
        };
        o.surface.ring = i == 4;
        let mut s = Slide::default();
        s.objects.push(o);
        d.slides.push(s);
    }
    let path = super::exchange::dir().join("Charts.odp");
    super::write(&d, &path, true).unwrap();
    chart_check(&super::read(&path).unwrap());
}

#[test]
fn impress_row_colors_and_alignment() {
    let xml = r##"<doc><style name="Blue"><graphic-properties fill="solid" fill-color="#123456" textarea-vertical-align="bottom" padding-top="4pt"/><paragraph-properties border="1pt solid #010203"/><text-properties color="#ffeeaa"/></style><table><table-row default-cell-style-name="Blue"><table-cell><p>Text</p></table-cell></table-row></table></doc>"##;
    let doc = parse(xml).unwrap();
    let styles = HashMap::from([("Blue", find(doc.root(), "style").unwrap())]);
    let mut o = Obj::new("table", 0., 0., 400., 200.);
    let rows = read_table(
        find(doc.root(), "table").unwrap(),
        &mut o,
        &styles,
        false,
        None,
    )
    .unwrap();
    sheet::set(&mut o, rows).unwrap();
    assert!(!o.sheet.look.header);
    assert_eq!(o.sheet.alignment, [(0, 0, true)]);
    assert_eq!(o.sheet.edges[0].2[0], "#010203");
    let mut out = String::new();
    table(&Deck::default(), &o, "test", &mut out, false);
    for expected in [
        r#"padding-top="4pt""#,
        "1pt solid #010203",
        "#123456",
        "#ffeeaa",
        "vertical-align=\"bottom\"",
    ] {
        assert!(out.contains(expected), "{out}");
    }
}

#[test]
fn imported_chart_palette_can_be_overridden() {
    let xml = r##"<root><style name="Blue"><graphic-properties fill-color="#123456"/></style><chart class="chart:bar"><plot-area><series style-name="Blue"/></plot-area><table><table-row><table-cell/><table-cell><p>Value</p></table-cell></table-row><table-row><table-cell><p>A</p></table-cell><table-cell value="7"/></table-row></table></chart></root>"##;
    let mut obj = Obj::default();
    read_chart(xml, &mut obj).unwrap();
    assert_eq!(surface::series(&obj, 0), "#123456");
    assert_eq!(surface::series(&obj, 1), render::series_color(1));
    obj.surface.palette = 1;
    assert_ne!(surface::series(&obj, 0), "#123456");
}

#[test]
fn merged_cell_paragraphs_and_inherited_size() {
    let doc=parse(r#"<root><style name="base"><text-properties font-size="18pt"/><graphic-properties textarea-vertical-align="top"/></style><style name="child" parent-style-name="base"/><table><table-row default-cell-style-name="child"><table-cell number-columns-spanned="2"><p>A</p><p>B</p></table-cell><covered-table-cell/></table-row></table></root>"#).unwrap();
    let mut o = Obj::default();
    let styles = doc
        .descendants()
        .filter(|v| v.has_tag_name("style"))
        .map(|v| (attr(v, "name"), v))
        .collect();
    let rows = read_table(
        find(doc.root(), "table").unwrap(),
        &mut o,
        &styles,
        false,
        None,
    )
    .unwrap();
    assert_eq!(rows[0][0], "A\u{2028}B");
    assert_eq!(o.size, 24.);
    assert_eq!(o.sheet.alignment, [(0, 0, false)]);
}

#[test]
fn hybrid_tracks_override_stale_frame() {
    let xml = r#"<g name="Helion.table.s0_0"><style name="a"><table-row-properties row-height="39mm"/><table-column-properties column-width="54mm"/></style><style name="b"><table-row-properties row-height="12mm"/><table-column-properties column-width="70mm"/></style><frame><table><table-column style-name="a"/><table-column style-name="b"/><table-row style-name="a"><table-cell/><table-cell/></table-row><table-row style-name="b"><table-cell/><table-cell/></table-row></table></frame></g>"#;
    let doc = parse(xml).unwrap();
    let styles = doc
        .descendants()
        .filter(|n| n.has_tag_name("style"))
        .map(|n| (attr(n, "name"), n))
        .collect();
    let mut o = Obj::new("table", 0., 0., 500., 100.);
    let rows = read_table(
        find(doc.root(), "table").unwrap(),
        &mut o,
        &styles,
        false,
        None,
    )
    .unwrap();
    let last = sheet::boxes(&o, &rows).pop().unwrap();
    for (v, mm) in last.xywh.into_iter().zip(["54mm", "39mm", "70mm", "12mm"]) {
        assert!((v - unit(mm)).abs() < 0.001 && v > 1.);
    }
}
