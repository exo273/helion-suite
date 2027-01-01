// Emit independent worksheet pivot definitions and workbook caches (SpreadsheetML).
mod calendar;
mod refresh;
mod slicers;
mod source;
mod time;
use super::*;
use crate::{drawing::Parts, validation::xml};
const NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const OPS_XML: [&str; 9] = [
    "sum",
    "count",
    "average",
    "min",
    "max",
    "countNums",
    "product",
    "stdDev",
    "var",
];
const ITEMS: [&str; 9] = [
    "sum", "countA", "avg", "min", "max", "count", "product", "stdDev", "var",
];

fn link(parts: &mut Parts, file: String, id: &str, kind: &str, target: &str) {
    let rels=parts.files.entry(file).or_insert_with(||r#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"></Relationships>"#.into());
    rels.insert_str(
        rels.len() - "</Relationships>".len(),
        &format!(r#"<Relationship Id="{id}" Type="{REL}/{kind}" Target="{target}"/>"#),
    );
}
fn part(parts: &mut Parts, path: String, kind: &str, body: String) {
    parts.types += &format!(
        r#"<Override PartName="/{path}" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.{kind}+xml"/>"#
    );
    parts.files.insert(path, body);
}
pub(crate) fn build(m: &Book, parts: &mut Parts, filename: &str) -> String {
    let mut caches = String::new();
    let mut exports = BTreeMap::new();
    let mut members = BTreeMap::<u32, Vec<u32>>::new();
    for s in 0..m.get_model().workbook.worksheets.len() as u32 {
        let Some(p) = m.settings(s).and_then(|d| d.pivot.as_ref()) else {
            continue;
        };
        let Some(out) = serialize(m, s, p, parts) else {
            continue;
        };
        // A cache can only be shared when the physical source, grouping and
        // calculated field definitions agree. Filters belong to each table.
        let owner = if p.shared.is_empty() {
            s
        } else {
            members
                .keys()
                .copied()
                .find(|&other| {
                    let q = m.settings(other).unwrap().pivot.as_ref().unwrap();
                    let prior: &Export = &exports[&other];
                    p.data == q.data
                        && p.source == q.source
                        && !q.shared.is_empty()
                        && out.cache == prior.cache
                        && out.records == prior.records
                })
                .unwrap_or(s)
        };
        members.entry(owner).or_default().push(s);
        exports.insert(s, out);
    }
    for (owner, sheets) in members {
        let cache_id = owner + 1;
        for &s in &sheets {
            let Some(p) = m.settings(s).and_then(|d| d.pivot.as_ref()) else {
                continue;
            };
            let id = s + 1;
            let Export {
                mut table,
                mut cache,
                records,
                timelines,
                fields,
            } = exports.remove(&s).unwrap();
            table = table.replacen(
                &format!(r#"cacheId="{id}""#),
                &format!(r#"cacheId="{cache_id}""#),
                1,
            );
            slicers::write(m, s, p, &fields, parts, &sheets);
            time::write(m, s, p, &timelines, &fields, parts, &sheets);
            if s == owner
                && sheets.iter().any(|&i| {
                    m.settings(i).unwrap().pivot.as_ref().is_some_and(|q| {
                        !q.floating.is_empty()
                            || !q.timeline.is_empty()
                            || !q.time_panels.is_empty()
                    })
                })
            {
                slicers::attach_cache(&mut cache, cache_id);
            }
            if let Some(charts) = parts.pivot_charts.get(&s) {
                let mut formats = String::new();
                for (fmt, path) in charts {
                    let xml = parts.files.get_mut(path).expect("registered chart part");
                    let book = validation::xml(filename);
                    let sheet = validation::xml(&m.get_worksheets_properties()[s as usize].name);
                    let source = format!(
                        r#"<c:pivotSource><c:name>[{book}]{sheet}!HelionPivot{id}</c:name><c:fmtId val="{fmt}"/></c:pivotSource><c:chart>"#
                    );
                    *xml=xml.replacen("<c:chart>",&source,1).replacen("<c:plotArea>",r#"<c:pivotFmts><c:pivotFmt><c:idx val="0"/></c:pivotFmt></c:pivotFmts><c:plotArea>"#,1);
                    formats += &format!(
                        r#"<chartFormat chart="{fmt}" format="0" series="1"><pivotArea type="all"/></chartFormat>"#
                    );
                }
                table = table.replace(
                "</pivotTableDefinition>",
                &format!(
                    r#"<chartFormats count="{}">{formats}</chartFormats></pivotTableDefinition>"#,
                    charts.len()
                ),
            );
            }
            link(
                parts,
                format!("xl/worksheets/_rels/sheet{id}.xml.rels"),
                "pivot",
                "pivotTable",
                &format!("../pivotTables/pivotTable{id}.xml"),
            );
            link(
                parts,
                format!("xl/pivotTables/_rels/pivotTable{id}.xml.rels"),
                "cache",
                "pivotCacheDefinition",
                &format!("../pivotCache/pivotCacheDefinition{cache_id}.xml"),
            );
            part(
                parts,
                format!("xl/pivotTables/pivotTable{id}.xml"),
                "pivotTable",
                table,
            );
            if owner != s {
                continue;
            }
            caches += &format!(r#"<pivotCache cacheId="{id}" r:id="pivot{id}"/>"#);
            link(
                parts,
                "xl/_rels/workbook.xml.rels".into(),
                &format!("pivot{id}"),
                "pivotCacheDefinition",
                &format!("pivotCache/pivotCacheDefinition{id}.xml"),
            );
            link(
                parts,
                format!("xl/pivotCache/_rels/pivotCacheDefinition{id}.xml.rels"),
                "records",
                "pivotCacheRecords",
                &format!("pivotCacheRecords{id}.xml"),
            );
            part(
                parts,
                format!("xl/pivotCache/pivotCacheDefinition{id}.xml"),
                "pivotCacheDefinition",
                cache,
            );
            part(
                parts,
                format!("xl/pivotCache/pivotCacheRecords{id}.xml"),
                "pivotCacheRecords",
                records,
            );
        }
    }
    if caches.is_empty() {
        caches
    } else {
        format!("<pivotCaches>{caches}</pivotCaches>")
    }
}
#[derive(Default)]
struct Field {
    indices: BTreeMap<String, usize>,
    labels: BTreeMap<String, usize>,
    hidden: BTreeSet<usize>,
    items: String,
    kinds: BTreeSet<char>,
    numeric: Option<(f64, f64, bool)>,
}
impl Field {
    fn add(&mut self, key: String, label: &str, hidden: bool) -> usize {
        if let Some(&i) = self.indices.get(&key) {
            return i;
        }
        let i = self.indices.len();
        let kind = key.chars().next().unwrap();
        self.kinds.insert(kind);
        let v = &key[1..];
        if kind == 'n'
            && let Ok(n) = v.parse::<f64>()
            && n.is_finite()
        {
            let (lo, hi, integers) = self.numeric.unwrap_or((n, n, true));
            self.numeric = Some((lo.min(n), hi.max(n), integers && n.fract() == 0.));
        }
        self.items += &match kind {
            'm' => "<m/>".into(),
            'b' => format!(r#"<b v="{}"/>"#, u8::from(v == "true")),
            _ => format!(r#"<{kind} v="{}"/>"#, xml(v)),
        };
        if hidden {
            self.hidden.insert(i);
        }
        self.labels.entry(group(label).to_uppercase()).or_insert(i);
        self.indices.insert(key, i);
        i
    }
    fn cache(&self, name: &str) -> String {
        let has = |k| u8::from(self.kinds.contains(&k));
        let blank = has('m');
        let numeric = self
            .numeric
            .map(|(lo, hi, integers)| {
                format!(
                    r#" containsInteger="{}" minValue="{lo}" maxValue="{hi}""#,
                    u8::from(integers)
                )
            })
            .unwrap_or_default();
        let mixed = u8::from(self.kinds.len() > 1 + blank as usize);
        format!(
            r#"<cacheField name="{}"><sharedItems count="{}" containsBlank="{blank}" containsString="{}" containsNumber="{}"{numeric} containsMixedTypes="{mixed}" containsSemiMixedTypes="{}">{}</sharedItems></cacheField>"#,
            xml(name),
            self.indices.len(),
            has('s'),
            has('n'),
            u8::from(self.kinds.len() != 1 || has('n') == 0),
            self.items
        )
    }
}
#[test]
fn shared_item_bounds_are_numeric() {
    let mut field = Field::default();
    field.add("m".into(), "", false);
    assert!(!field.cache("X").contains("minValue"));
    for value in ["10", "2", "-3"] {
        field.add(format!("n{value}"), value, false);
    }
    assert!(
        field
            .cache("X")
            .contains(r#"containsInteger="1" minValue="-3" maxValue="10""#)
    );
    field.add("n-3.5".into(), "-3,5", false);
    assert!(
        field
            .cache("X")
            .contains(r#"containsInteger="0" minValue="-3.5" maxValue="10""#)
    );
}
struct Export {
    table: String,
    cache: String,
    records: String,
    timelines: Vec<i32>,
    fields: Vec<Field>,
}
fn serialize(m: &Book, s: u32, p: &Spec, parts: &mut Parts) -> Option<Export> {
    if !p.valid() || p.height < 2 || p.width < 2 {
        return None;
    }
    let source = p.sheet(m).ok()?;
    let dates = dates::axes(m, source, p);
    // Text dates and blanks cannot be reliably refreshed as Excel date groups.
    let whole_dates = |col| {
        (p.data.top + 1..=p.data.bottom).all(|r| {
            matches!(m.get_model().get_cell_value_by_index(source,r,col),
            Ok(CellValue::Number(v)) if v.floor()!=60.)
        })
    };
    let mut native = dates
        .iter()
        .filter(|&(&col, &mode)| mode <= 4 && whole_dates(col))
        .map(|(&c, &mode)| (c, mode))
        .collect::<BTreeMap<_, _>>();
    let project = native.len() != dates.len();
    let timelines = (p.data.left..=p.data.right)
        .filter(|&c| {
            let eligible = p.timeline.get(&c).map_or_else(
                || p.time_panels.get(&c).is_some_and(|v| v.1 <= 5),
                |t| t.mode <= 5 && timeline::bounds(t).is_some(),
            );
            !project
                && eligible
                && whole_dates(c)
                && (p.data.top + 1..=p.data.bottom)
                    .all(|r| dates::timestamp(m, source, r, c).is_some())
        })
        .collect::<Vec<_>>();
    if project {
        native.clear();
    }
    let b = p.data;
    let id = s + 1;
    let n = b.right - b.left + 1;
    // Filtering a single day within a projected month needs a separate
    // source field. Otherwise every row shares the first day's visibility.
    let finer = p
        .timeline
        .iter()
        .filter(|(c, t)| project && dates.get(c).is_some_and(|&unit| unit < t.mode))
        .map(|(&c, t)| (c, t.mode))
        .collect::<BTreeMap<_, _>>();
    let physical = n + finer.len() as i32;
    let levels = p.levels();
    let all = p.all();
    let ix = |c: i32| (c - b.left) as usize;
    let mut fields = (0..physical).map(|_| Field::default()).collect::<Vec<_>>();
    let base_count = physical as usize + all.iter().filter(|m| m.calc.is_some()).count();
    let count = base_count
        + native
            .values()
            .map(|&mode| if mode == 2 { 1 } else { 2 })
            .sum::<usize>();
    let (sheet, left) = if project {
        (refresh::project(m, source, p, &dates, &finer, parts)?, 1)
    } else {
        (
            xml(&m.get_worksheets_properties()[source as usize].name),
            b.left,
        )
    };
    let origin = format!(
        r#"<worksheetSource ref="{}:{}" sheet="{sheet}"/>"#,
        addr(b.top, left),
        addr(b.bottom, left + physical - 1)
    );
    let mut cache = format!(
        r#"<pivotCacheDefinition xmlns="{NS}" xmlns:r="{REL}" r:id="records" recordCount="{}" saveData="1" refreshOnLoad="0" createdVersion="6" refreshedVersion="6" minRefreshableVersion="3"><cacheSource type="worksheet">{origin}</cacheSource><cacheFields count="{count}">"#,
        b.bottom - b.top,
    );
    let mut records = format!(
        r#"<pivotCacheRecords xmlns="{NS}" count="{}">"#,
        b.bottom - b.top
    );
    let filter = m
        .settings(source)
        .and_then(|d| d.filter.as_ref())
        .filter(|_| p.visible);
    for r in b.top + 1..=b.bottom {
        records += "<r>";
        for c in b.left..=b.right {
            let k = native::key(m, source, r, c)?;
            let v = value(m, source, r, c);
            let hidden = !timelines.contains(&c)
                && !finer.contains_key(&c)
                && p.timeline
                    .get(&c)
                    .is_some_and(|t| !t.includes(m, source, r, c))
                || p.slices.get(&c).is_some_and(|set| !set.contains(&v))
                || p.excluded.get(&c).is_some_and(|set| set.contains(&k))
                || p.filter
                    .as_ref()
                    .is_some_and(|(col, w)| *col == c && *w != v)
                || filter.is_some_and(|f| {
                    r > f.block.top
                        && r <= f.block.bottom
                        && f.keep.get(&c).is_some_and(|set| !set.contains(&v))
                });
            let idx = if native.contains_key(&c) || timelines.contains(&c) {
                let CellValue::Number(serial) =
                    m.get_model().get_cell_value_by_index(source, r, c).ok()?
                else {
                    return None;
                };
                let date = ironcalc::base::formatter::dates::from_excel_date(serial as i64).ok()?;
                let sec = ((serial.fract() * 86400.).round() as u32).min(86399);
                fields[ix(c)].add(
                    format!(
                        "d{date}T{:02}:{:02}:{:02}",
                        sec / 3600,
                        sec / 60 % 60,
                        sec % 60
                    ),
                    &v,
                    hidden,
                )
            } else if dates.contains_key(&c) {
                let bucket = dates::label(&dates, m, source, r, c);
                let bucket = group(&bucket);
                fields[ix(c)].add(format!("s{bucket}"), bucket, hidden)
            } else {
                fields[ix(c)].add(k, &v, hidden)
            };
            records += &format!(r#"<x v="{idx}"/>"#);
        }
        for (i, (&col, &mode)) in finer.iter().enumerate() {
            let key = dates::period(m, source, r, col, mode)
                .unwrap_or_else(|| group(&value(m, source, r, col)).to_string());
            let idx = fields[n as usize + i].add(
                format!("s{key}"),
                &key,
                !p.timeline[&col].includes(m, source, r, col),
            );
            records += &format!(r#"<x v="{idx}"/>"#);
        }
        records += "</r>";
    }
    records += "</pivotCacheRecords>";
    let (r, c) = p.offset;
    let headers = 1 + i32::from(p.extra_header);
    let totals = u8::from(p.totals);
    let mut table = format!(
        r#"<pivotTableDefinition xmlns="{NS}" name="HelionPivot{id}" cacheId="{id}" dataCaption="Valores" rowGrandTotals="{totals}" colGrandTotals="{totals}" compact="1" compactData="1" createdVersion="6" updatedVersion="6" minRefreshableVersion="3"><location ref="{}:{}" firstHeaderRow="1" firstDataRow="{headers}" firstDataCol="1"/><pivotFields count="{count}">"#,
        addr(r + 1, c + 1),
        addr(r + p.height, c + p.width)
    );
    let mut names = BTreeSet::new();
    let mut pages = vec![];
    let mut groups = BTreeMap::new();
    let mut next = base_count;
    for (&col, &mode) in &native {
        groups.insert(col, calendar::Calendar::new(&fields[ix(col)], next, mode)?);
        next += if mode == 2 { 1 } else { 2 };
    }
    for col in b.left..=b.right {
        let field = &mut fields[ix(col)];
        let name = value(m, source, b.top, col);
        if name.trim().is_empty() || !names.insert(name.to_uppercase()) {
            return None;
        }
        if groups.contains_key(&col) || timelines.contains(&col) {
            let min = &field.indices.first_key_value()?.0[1..];
            let max = &field.indices.last_key_value()?.0[1..];
            cache += &format!(
                r#"<cacheField name="{}" numFmtId="14"><sharedItems containsNonDate="0" minDate="{min}" maxDate="{max}" containsDate="1" containsString="0" containsSemiMixedTypes="0" count="{}">{}</sharedItems>{}</cacheField>"#,
                xml(&name),
                field.indices.len(),
                field.items,
                groups.get(&col).map(|g| g.base()).unwrap_or_default()
            );
        } else {
            cache += &field.cache(&name);
        }
        let axis = if groups.contains_key(&col) {
            if field.hidden.is_empty() {
                ""
            } else {
                pages.push(ix(col));
                "axisPage"
            }
        } else if levels.contains(&col) {
            "axisRow"
        } else if Some(col) == p.column {
            "axisCol"
        } else if !field.hidden.is_empty() {
            pages.push(ix(col));
            "axisPage"
        } else {
            ""
        };
        let data = if all.iter().any(|a| a.field == col && a.calc.is_none()) {
            r#" dataField="1""#
        } else {
            ""
        };
        table += &format!(r#"<pivotField defaultSubtotal="0" showAll="0"{data}"#);
        if axis.is_empty() {
            table += "/>";
            continue;
        }
        table += &format!(r#" axis="{axis}" subtotalTop="0""#);
        if axis == "axisPage" {
            table += r#" multipleItemSelectionAllowed="1""#;
        }
        let mut items = String::new();
        // Record indices refer to sharedItems. Axis indices instead refer
        // to the ordered pivotField items, including imported manual order.
        let mut order = field.labels.iter().collect::<Vec<_>>();
        if let Some(rank) = p.rank.get(&col) {
            order.sort_by_key(|(key, _)| rank.get(*key).copied().unwrap_or(usize::MAX));
        }
        let mut ordered = order.iter().map(|(_, index)| **index).collect::<Vec<_>>();
        let known = ordered.iter().copied().collect::<BTreeSet<_>>();
        ordered.extend((0..field.indices.len()).filter(|i| !known.contains(i)));
        let mut position = vec![0; ordered.len()];
        for (pos, i) in ordered.into_iter().enumerate() {
            position[i] = pos;
            let h = u8::from(field.hidden.contains(&i));
            items += &format!(r#"<item x="{i}" h="{h}"/>"#);
        }
        for i in field.labels.values_mut() {
            *i = position[*i];
        }
        let mut count = field.indices.len();
        if axis == "axisRow" && levels.last() != Some(&col) {
            for &op in &p.subtotals {
                let kind = ITEMS[op];
                table += &format!(r#" {kind}Subtotal="1""#);
                items += &format!(r#"<item t="{kind}"/>"#);
                count += 1;
            }
        }
        table += &format!(r#"><items count="{count}">{items}</items></pivotField>"#);
    }
    for (i, col) in finer.keys().enumerate() {
        let index = n as usize + i;
        let field = &fields[index];
        let title = refresh::timeline_name(m, source, b, *col);
        names.insert(title.to_uppercase());
        cache += &field.cache(&title);
        pages.push(index);
        table += &format!(
            r#"<pivotField axis="axisPage" multipleItemSelectionAllowed="1" defaultSubtotal="0" showAll="0"><items count="{}">"#,
            field.indices.len()
        );
        for j in 0..field.indices.len() {
            table += &format!(
                r#"<item x="{j}" h="{}"/>"#,
                u8::from(field.hidden.contains(&j))
            );
        }
        table += "</items></pivotField>";
    }
    let mut measure_fields = vec![];
    for (i, a) in all.iter().enumerate() {
        if let Some(calc) = &a.calc {
            let mut name = format!("HelionCalc{}", i + 1);
            while !names.insert(name.to_uppercase()) {
                name.push('_');
            }
            let quote = |c| {
                format!(
                    "'{}'",
                    value(m, source, b.top, c).replace(char::from(39), "''")
                )
            };
            let formula = format!(
                "{}{}{}",
                quote(a.field),
                MATH[calc.operator],
                quote(calc.right)
            );
            cache += &format!(
                r#"<cacheField name="{name}" databaseField="0" formula="{}"/>"#,
                xml(&formula)
            );
            table += r#"<pivotField dataField="1" showAll="0"/>"#;
            measure_fields.push(fields.len());
            fields.push(Field::default());
        } else {
            measure_fields.push(ix(a.field));
        }
    }
    for (&col, group) in &groups {
        group.append(
            ix(col),
            levels.contains(&col),
            &mut cache,
            &mut table,
            &mut names,
        );
    }
    let extra = |col: &i32| usize::from(native.get(col).is_some_and(|&v| v != 2));
    let axis_fields = |col: i32| {
        groups.get(&col).map_or_else(
            || format!(r#"<field x="{}"/>"#, ix(col)),
            calendar::Calendar::fields,
        )
    };
    cache += "</cacheFields></pivotCacheDefinition>";
    table += &format!(
        r#"</pivotFields><rowFields count="{}">"#,
        levels.len() + levels.iter().map(extra).sum::<usize>()
    );
    for &col in &levels {
        table += &axis_fields(col);
    }
    table += &format!(r#"</rowFields><rowItems count="{}">"#, p.height - headers);
    let mut path = vec![0; levels.len()];
    for i in 0..p.height - headers {
        if p.totals && i == p.height - headers - 1 {
            table += r#"<i t="grand"><x/></i>"#;
            continue;
        }
        let role = p.layout.get(i as usize).copied().unwrap_or(-1);
        let depth = match role {
            -1 => levels.len() - 1,
            d if d < 0 => d.unsigned_abs() as usize - 2,
            d => d as usize / 16,
        };
        let field = &fields[ix(*levels.get(depth)?)];
        let attr = if role >= 0 {
            format!(r#" t="{}""#, ITEMS.get(role as usize % 16)?)
        } else {
            let label = value(m, s, r + headers + i + 1, c + 1);
            path[depth] = *field
                .labels
                .get(
                    &label
                        .strip_prefix(&"    ".repeat(depth))
                        .unwrap_or(&label)
                        .to_uppercase(),
                )
                .unwrap_or(&0);
            String::new()
        };
        let skip = depth + levels[..depth].iter().map(extra).sum::<usize>();
        let indices = if let Some(group) = groups.get(&levels[depth]) {
            group.indices(value(m, s, r + headers + i + 1, c + 1).trim())
        } else {
            format!(r#"<x v="{}"/>"#, path[depth])
        };
        table += &format!(r#"<i r="{skip}"{attr}>{indices}</i>"#);
    }
    table += "</rowItems>";
    let multi = all.len() > 1;
    let axes =
        usize::from(p.column.is_some()) + usize::from(multi) + p.column.as_ref().map_or(0, extra);
    if axes > 0 {
        table += &format!(r#"<colFields count="{axes}">"#);
        if let Some(col) = p.column {
            table += &axis_fields(col);
        }
        if multi {
            table += r#"<field x="-2"/>"#;
        }
        table += "</colFields>";
    }
    table += &format!(r#"<colItems count="{}">"#, p.width - 1);
    for i in 0..p.width - 1 {
        let j = i as usize % all.len();
        let grand = p.column.is_some() && p.totals && i >= p.width - 1 - all.len() as i32;
        let kind = if grand { r#" t="grand""# } else { "" };
        table += &format!(r#"<i i="{j}"{kind}>"#);
        if let Some(col) = p.column {
            let label = value(m, s, r + headers, c + 2 + i);
            let text = if multi {
                label
                    .rmatch_indices(" · ")
                    .map(|(i, _)| &label[..i])
                    .find(|v| fields[ix(col)].labels.contains_key(&v.to_uppercase()))
                    .unwrap_or(&label)
            } else {
                &label
            };
            let x = if grand {
                0
            } else {
                *fields[ix(col)]
                    .labels
                    .get(&text.to_uppercase())
                    .unwrap_or(&0)
            };
            if let Some(group) = groups.get(&col)
                && !grand
            {
                table += &group.indices(&label);
            } else {
                table += &format!(r#"<x v="{x}"/>"#);
            }
        }
        if multi || p.column.is_none() {
            table += &format!(r#"<x v="{j}"/>"#);
        }
        table += "</i>";
    }
    table += "</colItems>";
    if !pages.is_empty() {
        table += &format!(r#"<pageFields count="{}">"#, pages.len());
        for col in pages {
            table += &format!(r#"<pageField fld="{col}" hier="-1"/>"#);
        }
        table += "</pageFields>";
    }
    table += &format!(r#"<dataFields count="{}">"#, all.len());
    for (a, fld) in all.into_iter().zip(measure_fields) {
        let title = a
            .caption
            .unwrap_or_else(|| format!("{} · {}", OPS[a.op], value(m, source, b.top, a.field)));
        let mut name = title.clone();
        let mut k = 1;
        while !names.insert(name.to_uppercase()) {
            k += 1;
            name = format!("{title} {k}");
        }
        let show = ["normal", "percentOfTotal", "percentOfRow", "percentOfCol"][p.show];
        table += &format!(
            r#"<dataField name="{}" fld="{}" subtotal="{}" showDataAs="{show}"/>"#,
            xml(&name),
            fld,
            OPS_XML[a.op]
        );
    }
    table += "</dataFields>";
    table += &time::filters(p, &timelines);
    table += "</pivotTableDefinition>";
    if let Some((name, _)) = parts.dynamic_sources.get(&sheet).filter(|_| project) {
        cache = cache.replacen(
            &origin,
            &format!(r#"<worksheetSource name="{name}" sheet="{sheet}"/>"#),
            1,
        );
    } else if !project
        && !p.fixed_range
        && let Some(name) = source::register(m, source, b, parts)
    {
        cache = cache.replacen(
            &origin,
            &format!(r#"<worksheetSource name="{name}" sheet="{sheet}"/>"#),
            1,
        );
    }
    Some(Export {
        table,
        cache,
        records,
        fields,
        timelines,
    })
}
