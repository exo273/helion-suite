use super::*;
pub(super) const NS: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const SHEET: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
use crate::sheet::Chart as Series;
fn column(i: usize) -> String {
    if i < 26 {
        ((b'A' + i as u8) as char).to_string()
    } else {
        format!("A{}", (b'A' + (i - 26) as u8) as char)
    }
}
fn workbook(rows: &Series) -> Res<Vec<u8>> {
    let mut z = ZipWriter::new(Cursor::new(vec![]));
    put(
        &mut z,
        "[Content_Types].xml",
        format!(
            r#"<Types xmlns="{TYPES}">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#
        ),
    )?;
    put(
        &mut z,
        "_rels/.rels",
        rels(relation(1, "officeDocument", "xl/workbook.xml")),
    )?;
    put(
        &mut z,
        "xl/_rels/workbook.xml.rels",
        rels(relation(1, "worksheet", "worksheets/sheet1.xml")),
    )?;
    put(
        &mut z,
        "xl/workbook.xml",
        format!(
            r#"<workbook xmlns="{SHEET}" xmlns:r="{REL}"><sheets><sheet name="Datos" sheetId="1" r:id="rId1"/></sheets></workbook>"#
        ),
    )?;
    let mut cells =
        String::from(r#"<row r="1"><c r="A1" t="inlineStr"><is><t>Categoría</t></is></c>"#);
    for (j, name) in rows.names.iter().enumerate() {
        let col = column(j + 1);
        cells += &format!(
            r#"<c r="{col}1" t="inlineStr"><is><t>{}</t></is></c>"#,
            esc(name)
        )
    }
    cells += "</row>";
    for (i, row) in rows.values.iter().enumerate() {
        let n = i + 2;
        cells += &format!(
            r#"<row r="{n}"><c r="A{n}" t="inlineStr"><is><t xml:space="preserve">{}</t></is></c>"#,
            esc(&rows.categories[i])
        );
        for (j, v) in row.iter().enumerate() {
            let col = column(j + 1);
            cells += &format!(r#"<c r="{col}{n}"><v>{v}</v></c>"#)
        }
        cells += "</row>";
    }
    put(
        &mut z,
        "xl/worksheets/sheet1.xml",
        format!(r#"<worksheet xmlns="{SHEET}"><sheetData>{cells}</sheetData></worksheet>"#),
    )?;
    Ok(z.finish().map_err(msg)?.into_inner())
}

pub(super) fn write_chart(z: &mut Archive, d: &Deck, o: &Obj, key: &str, rows: &Series) -> Res<()> {
    put(z, &format!("ppt/embeddings/{key}.xlsx"), workbook(rows)?)?;
    put(
        z,
        &format!("ppt/charts/_rels/{key}.xml.rels"),
        rels(relation(1, "package", &format!("../embeddings/{key}.xlsx"))),
    )?;
    let kind = o.kind.as_str();
    let opt = &o.sheet;
    let count = rows.categories.len();
    let end = count + 1;
    let cats = rows
        .categories
        .iter()
        .enumerate()
        .map(|(i, v)| format!(r#"<c:pt idx="{i}"><c:v>{}</c:v></c:pt>"#, esc(v)))
        .collect::<String>();
    let mut series = String::new();
    let code = if opt.unit.is_empty() {
        "General".to_owned()
    } else {
        format!("0.##&quot;{}&quot;", esc(&opt.unit.replace('"', "")))
    };
    for (j, name) in rows.names.iter().enumerate() {
        let col = column(j + 1);
        let vals = rows
            .values
            .iter()
            .enumerate()
            .map(|(i, v)| format!(r#"<c:pt idx="{i}"><c:v>{}</c:v></c:pt>"#, v[j]))
            .collect::<String>();
        let color = fill(d, surface::series(o, j));
        let mut style = match kind {
            "plot" => format!(r#"<c:spPr><a:ln w="28575">{color}</a:ln></c:spPr>"#),
            _ => format!("<c:spPr>{color}</c:spPr>"),
        };
        if kind == "pie" || (o.surface.palette != 0 && rows.names.len() == 1 && kind != "plot") {
            for i in 0..count {
                let color = fill(d, surface::series(o, i));
                style += &format!(r#"<c:dPt><c:idx val="{i}"/><c:spPr>{color}</c:spPr></c:dPt>"#)
            }
        }
        let name = esc(name);
        series += &format!(
            r#"<c:ser><c:idx val="{j}"/><c:order val="{j}"/><c:tx><c:strRef><c:f>Datos!${col}$1</c:f><c:strCache><c:ptCount val="1"/><c:pt idx="0"><c:v>{name}</c:v></c:pt></c:strCache></c:strRef></c:tx>{style}
<c:cat><c:strRef><c:f>Datos!$A$2:$A${end}</c:f><c:strCache><c:ptCount val="{count}"/>{cats}</c:strCache></c:strRef></c:cat>
<c:val><c:numRef><c:f>Datos!${col}$2:${col}${end}</c:f><c:numCache><c:formatCode>{code}</c:formatCode><c:ptCount val="{count}"/>{vals}</c:numCache></c:numRef></c:val>
</c:ser>"#
        )
    }
    let (tag, options) = match kind {
        "pie" if o.surface.ring => ("doughnutChart", ""),
        "pie" => ("pieChart", ""),
        "plot" => ("lineChart", r#"<c:grouping val="standard"/>"#),
        "bar" => (
            "barChart",
            r#"<c:barDir val="bar"/><c:grouping val="clustered"/>"#,
        ),
        _ => (
            "barChart",
            r#"<c:barDir val="col"/><c:grouping val="clustered"/>"#,
        ),
    };
    let stacked = tag == "barChart" && opt.stacked;
    let options = if stacked {
        options.replace("clustered", "stacked")
    } else {
        options.into()
    };
    let overlap = if tag == "doughnutChart" {
        r#"<c:holeSize val="56"/>"#
    } else if stacked {
        r#"<c:overlap val="100"/>"#
    } else {
        ""
    };
    let hide = (!opt.axes) as u8;
    let legend = if opt.legend {
        r#"<c:legend><c:legendPos val="t"/><c:layout/></c:legend>"#
    } else {
        ""
    };
    let labels = (!opt.hide_labels) as u8;
    let (mut ids, mut axes) = ("", String::new());
    if kind != "pie" {
        ids = r#"<c:axId val="1"/><c:axId val="2"/>"#;
        let (cat, val) = if kind == "bar" {
            ("l", "b")
        } else {
            ("b", "l")
        };
        axes = format!(
            r#"<c:catAx><c:axId val="1"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="{hide}"/><c:axPos val="{cat}"/><c:crossAx val="2"/></c:catAx>
<c:valAx><c:axId val="2"/><c:scaling><c:orientation val="minMax"/></c:scaling><c:delete val="{hide}"/><c:axPos val="{val}"/><c:numFmt formatCode="{code}" sourceLinked="0"/><c:crossAx val="1"/></c:valAx>"#
        );
    }
    let chart = format!(
        r#"<c:chartSpace xmlns:c="{NS}" xmlns:r="{REL}" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main">
<c:chart><c:autoTitleDeleted val="1"/><c:plotArea><c:layout/>
<c:{tag}>{options}{series}<c:dLbls><c:numFmt formatCode="{code}" sourceLinked="0"/><c:showLegendKey val="0"/><c:showVal val="{labels}"/><c:showSerName val="0"/><c:showPercent val="0"/></c:dLbls>{overlap}{ids}</c:{tag}>{axes}</c:plotArea>{legend}</c:chart>
<c:spPr><a:noFill/><a:ln><a:noFill/></a:ln></c:spPr><c:externalData r:id="rId1"><c:autoUpdate val="0"/></c:externalData></c:chartSpace>"#
    );
    put(z, &format!("ppt/charts/{key}.xml"), chart)
}

pub(super) fn read_chart(src: &str, o: &mut Obj) -> Res<()> {
    let doc = parse(src)?;
    let err = || tr("Datos no válidos").to_owned();
    let mut series = doc.descendants().filter(|n| n.has_tag_name("ser"));
    let s = series.next().ok_or_else(err)?;
    let chart = s.parent().ok_or_else(err)?;

    o.kind = match chart.tag_name().name() {
        "lineChart" => "plot",
        "doughnutChart" => {
            o.surface.ring = true;
            "pie"
        }
        "pieChart" => "pie",
        "barChart" if find(chart, "barDir").is_some_and(|v| attr(v, "val") == "bar") => "bar",
        "barChart" => "column",
        _ => return Err(err()),
    }
    .into();
    let mut lines = std::collections::BTreeMap::new();
    let mut names_list = vec![];
    for (j, s) in std::iter::once(s).chain(series).enumerate() {
        if j >= 31 {
            return Err(tr(sheet::LIMIT).into());
        }
        if s.parent() != Some(chart) || j > 0 && o.kind == "pie" {
            return Err(err());
        }
        let label = find(s, "tx")
            .and_then(|n| find(n, "v"))
            .and_then(|v| v.text())
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{} {}", tr("Serie"), j + 1));
        names_list.push(label);
        let points = |key: &str| {
            let mut map = std::collections::BTreeMap::new();
            if let Some(node) = find(s, key) {
                for pt in node.descendants().filter(|v| v.has_tag_name("pt")) {
                    let i = attr(pt, "idx").parse::<usize>().map_err(msg)?;
                    let v = find(pt, "v").and_then(|v| v.text()).unwrap_or("");
                    map.insert(i, v.replace(['\t', '\n', '\r'], " "));
                }
            }
            Ok::<_, String>(map)
        };
        let names = points("cat")?;
        let values = points("val")?;
        if values.is_empty() {
            return Err(err());
        }
        if values.len() > 80 {
            return Err(tr(sheet::LIMIT).into());
        }
        if j > 0 && values.len() != lines.len() {
            return Err(err());
        }
        for (i, v) in values {
            if !v.parse::<f64>().is_ok_and(f64::is_finite) {
                return Err(err());
            }
            let label = names
                .get(&i)
                .cloned()
                .unwrap_or_else(|| i.saturating_add(1).to_string());
            if j == 0 {
                lines.insert(i, vec![label]);
            }
            let row = lines.get_mut(&i).ok_or_else(err)?;
            if names.get(&i).is_some_and(|v| v != &row[0]) {
                return Err(err());
            }
            row.push(v);
        }
    }
    o.sheet.series = names_list;
    o.sheet.stacked = find(chart, "grouping").is_some_and(|v| attr(v, "val") == "stacked");
    o.sheet.hide_labels =
        !find(chart, "showVal").is_some_and(|v| matches!(attr(v, "val"), "1" | "true"));
    o.sheet.legend = find(doc.root(), "legend").is_some();
    o.sheet.axes = find(doc.root(), "valAx").is_some_and(|ax| {
        !find(ax, "delete").is_some_and(|v| matches!(attr(v, "val"), "1" | "true"))
    });
    if let Some(code) = find(chart, "formatCode").and_then(|n| n.text())
        && let Some(v) = code
            .strip_prefix("0.##\"")
            .and_then(|v| v.strip_suffix('"'))
    {
        o.sheet.unit = v.to_string()
    }
    sheet::set(o, lines.into_values().collect())?;
    o.size = 20.;
    Ok(())
}
