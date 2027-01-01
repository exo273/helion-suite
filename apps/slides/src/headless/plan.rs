use super::*;
use helion_core::cli::plan::{Build, color, matrix};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::Path;

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(tag = "op", rename_all = "kebab-case", deny_unknown_fields)]
enum Op {
    /// Expand {{name}} placeholders once in existing text.
    Render {
        variables: serde_json::Map<String, Value>,
    },
    /// List the current structure and one-based indexes.
    Inspect,
    /// Locate literal matches. Offsets count Unicode characters from zero, end exclusive.
    Find {
        #[schemars(length(min = 1))]
        query: String,
        #[serde(default)]
        case_sensitive: bool,
        notes: Option<bool>,
        #[schemars(range(min = 1))]
        slide: Option<usize>,
    },
    /// Replace all literal matches in scope, ignoring case by default.
    Replace {
        #[schemars(length(min = 1))]
        query: String,
        with: String,
        #[serde(default)]
        case_sensitive: bool,
        notes: Option<bool>,
        #[schemars(range(min = 1))]
        slide: Option<usize>,
    },
    /// Select the copy. Default position is after the source.
    DuplicateSlide {
        #[schemars(range(min = 1))]
        index: usize,
        #[schemars(range(min = 1))]
        to: Option<usize>,
    },
    /// Remove a slide and select its successor or the last remaining slide.
    DeleteSlide {
        #[schemars(range(min = 1))]
        index: usize,
    },
    /// Move a slide to its final one-based position and select it.
    MoveSlide {
        #[schemars(range(min = 1))]
        index: usize,
        #[schemars(range(min = 1))]
        to: usize,
    },
    /// Update slide properties and select that slide.
    UpdateSlide {
        #[schemars(range(min = 1))]
        index: usize,
        notes: Option<String>,
        background: Option<String>,
        hidden: Option<bool>,
        #[schemars(range(max = 3))]
        transition: Option<usize>,
        #[schemars(range(min = 0, max = 60))]
        duration: Option<f64>,
    },
    /// Update an object on the currently selected slide.
    EditObject {
        #[schemars(range(min = 1))]
        index: usize,
        text: Option<String>,
        bounds: Option<[f64; 4]>,
        color: Option<String>,
        size: Option<f64>,
        fill: Option<String>,
        rows: Option<Vec<Vec<Value>>>,
    },
    /// Remove an object from the currently selected slide.
    DeleteObject {
        #[schemars(range(min = 1))]
        index: usize,
    },

    Deck {
        size: Option<[f64; 2]>,
        palette: Option<[String; 4]>,
        font: Option<String>,
        footer: Option<String>,
        numbers: Option<bool>,
    },
    /// Insert at a one-based position or append. Select the new slide.
    Slide {
        #[schemars(range(min = 1))]
        at: Option<usize>,
        title: Option<String>,
        subtitle: Option<String>,
        background: Option<String>,
        notes: Option<String>,
        #[schemars(range(max = 3))]
        transition: Option<usize>,
        #[schemars(range(min = 0, max = 60))]
        duration: Option<f64>,
    },
    /// Select a slide by one-based index.
    Select {
        #[schemars(range(min = 1))]
        index: usize,
    },
    Text {
        bounds: [f64; 4],
        text: String,
        size: Option<f64>,
        color: Option<String>,
        font: Option<String>,
        align: Option<String>,
        #[serde(default)]
        bold: bool,
        #[serde(default)]
        italic: bool,
        #[serde(default)]
        underline: bool,
        #[serde(default)]
        bullets: bool,
    },
    Shape {
        bounds: [f64; 4],
        kind: String,
        fill: String,
        border: Option<String>,
        angle: Option<f64>,
        surface: Option<surface::Finish>,
    },
    Table {
        bounds: [f64; 4],
        rows: Vec<Vec<Value>>,
        size: Option<f64>,
    },
    Chart {
        bounds: [f64; 4],
        kind: String,
        rows: Vec<Vec<Value>>,
        surface: Option<surface::Finish>,
    },
    Image {
        bounds: [f64; 4],
        base64: String,
        alt: Option<String>,
    },
}
fn paint(s: String) -> Res<String> {
    color(&s)?;
    Ok(s)
}
fn finish(o: &mut Obj, s: Option<surface::Finish>) -> Res<()> {
    if let Some(s) = s {
        if s.depth > 100
            || s.light > 100
            || s.roughness > 100
            || s.transparency.unwrap_or(0) > 100
            || s.rounding.unwrap_or(0) > 100
            || s.palette > 3
            || s.angle.unsigned_abs() > 360
        {
            return Err("Invalid surface settings".into());
        }
        o.surface = s;
    }
    Ok(())
}
fn object(op: Op) -> Res<Obj> {
    let o = match op {
        Op::Text {
            bounds: [x, y, w, h],
            text,
            size,
            color,
            font,
            align,
            bold,
            italic,
            underline,
            bullets,
        } => {
            let mut o = Obj::text(&text, x, y, w, h, size.unwrap_or(32.), bold);
            if let Some(c) = color {
                o.ink = paint(c)?
            }
            o.font = font.unwrap_or_default();
            o.italic = italic;
            o.underline = underline;
            o.list = usize::from(bullets);
            o.align = match align.as_deref().unwrap_or("left") {
                "left" => 0,
                "center" => 1,
                "right" => 2,
                _ => return Err("Invalid text alignment".into()),
            };
            o
        }
        Op::Shape {
            bounds: [x, y, w, h],
            kind,
            fill,
            border,
            angle,
            surface,
        } => {
            if shapes::lookup(&kind).is_none() {
                return Err(format!("Unknown shape {kind}"));
            }
            let mut o = Obj::new(&kind, x, y, w, h);
            o.fill = paint(fill)?;
            if let Some(c) = border {
                o.border = paint(c)?;
                o.stroke = 2.
            }
            if kind == "line" && o.border.is_empty() {
                o.border = o.fill.clone();
                o.stroke = 2.
            }
            o.angle = angle.unwrap_or(0.);
            finish(&mut o, surface)?;
            o
        }
        Op::Table {
            bounds: [x, y, w, h],
            rows,
            size,
        } => {
            let mut o = Obj::new("table", x, y, w, h);
            o.size = size.unwrap_or(22.);
            o.text = matrix(rows, 80)?.join("\n");
            o
        }
        Op::Chart {
            bounds: [x, y, w, h],
            kind,
            rows,
            surface,
        } => {
            if !surface::chart(&kind) {
                return Err("Expected column, bar, pie or plot".into());
            }
            let mut o = Obj::new(&kind, x, y, w, h);
            o.text = matrix(rows, 80)?.join("\n");
            if sheet::chart(&o).is_none() {
                return Err("Expected a category and numeric series in each row".into());
            }
            finish(&mut o, surface)?;
            o
        }
        Op::Image {
            bounds: [x, y, w, h],
            base64,
            alt,
        } => {
            let mut o = Obj::new("image", x, y, w, h);
            o.data = base64.into();
            render::pix(&o.data).ok_or("Invalid embedded image")?;
            o.name = alt.unwrap_or_default();
            o
        }
        _ => return Err("Expected slide object".into()),
    };
    if o.w <= 0. || o.h <= 0. {
        return Err("Expected positive width and height".into());
    }
    Ok(o)
}

fn position(index: usize, len: usize) -> Res<usize> {
    if index == 0 || index > len {
        return Err(format!("Index {index} outside 1..{len}"));
    }
    Ok(index - 1)
}
fn search_plan(
    d: &mut Deck,
    query: &str,
    value: Option<&str>,
    case: bool,
    notes: Option<bool>,
    slide: Option<usize>,
) -> Res<Value> {
    if query.is_empty()
        || query.contains(['\t', '\n', '\r'])
        || value.is_some_and(|s| s.contains(['\t', '\n', '\r']))
    {
        return Err("Expected a nonempty query and single-line text".into());
    }
    let scope = slide.map(|n| position(n, d.slides.len())).transpose()?;
    let mut hits = search::find(d, query, case, notes.unwrap_or(true));
    hits.retain(|h| scope.is_none_or(|s| h.slide == s));
    let locations = hits
        .iter()
        .map(|h| json!({"slide":h.slide+1,"object":h.id.map(|id|id+1),"start":h.start,"end":h.end}))
        .collect::<Vec<_>>();
    if let Some(v) = value {
        search::replace(d, &hits, v)
    }
    Ok(
        json!({"op":if value.is_some(){"replace"}else{"find"},"count":hits.len(),"matches":locations}),
    )
}
fn apply(d: &mut Deck, current: &mut Option<usize>, op: Op, results: &mut Vec<Value>) -> Res<()> {
    match op {
        Op::Render { variables } => {
            let count = render(d, current, &variables)?;
            results.push(json!({"op":"render","count":count}));
        }
        Op::Inspect => {
            let items=d.slides.iter().enumerate().map(|(i,s)|{
 let objects=s.objects.iter().enumerate().map(|(j,o)|json!({"index":j+1,"kind":o.kind,"text":o.text,"locked":o.locked,"bounds":[o.x,o.y,o.w,o.h]})).collect::<Vec<_>>();
 json!({"slide":i+1,"hidden":s.hidden,"notes":s.notes,"objects":objects})
 }).collect::<Vec<_>>();
            results.push(json!({"op":"inspect","items":items}));
        }
        Op::Find {
            query,
            case_sensitive,
            notes,
            slide,
        } => results.push(search_plan(d, &query, None, case_sensitive, notes, slide)?),
        Op::Replace {
            query,
            with,
            case_sensitive,
            notes,
            slide,
        } => results.push(search_plan(
            d,
            &query,
            Some(&with),
            case_sensitive,
            notes,
            slide,
        )?),
        Op::DuplicateSlide { index, to } => {
            let i = position(index, d.slides.len())?;
            let target = position(to.unwrap_or(i + 2), d.slides.len() + 1)?;
            let mut copy = d.slides[i].clone();
            copy.page_name.clear();
            d.slides.insert(target, copy);
            *current = Some(target)
        }
        Op::MoveSlide { index, to } => {
            let i = position(index, d.slides.len())?;
            let target = position(to, d.slides.len())?;
            let slide = d.slides.remove(i);
            d.slides.insert(target, slide);
            *current = Some(target)
        }
        Op::DeleteSlide { index } => {
            let i = position(index, d.slides.len())?;
            if d.slides.len() == 1 {
                return Err("Cannot delete the last slide".into());
            }
            d.slides.remove(i);
            *current = Some(i.min(d.slides.len() - 1))
        }
        Op::UpdateSlide {
            index,
            notes,
            background,
            hidden,
            transition,
            duration,
        } => {
            let i = position(index, d.slides.len())?;
            let s = &mut d.slides[i];
            if let Some(v) = notes {
                s.notes = v
            }
            if let Some(v) = background {
                s.bg = paint(v)?
            }
            if let Some(v) = hidden {
                s.hidden = v
            }
            if let Some(v) = transition {
                s.transition = v
            }
            if let Some(v) = duration {
                s.duration = v
            }
            *current = Some(i)
        }
        Op::DeleteObject { index } => {
            let s = &mut d.slides[current.ok_or("Select a slide first")?];
            let j = position(index, s.objects.len())?;
            if s.objects[j].locked {
                return Err("Locked object".into());
            }
            let keep = (0..s.objects.len()).filter(|&i| i != j).collect::<Vec<_>>();
            s.remap(&keep)
        }
        Op::EditObject {
            index,
            text,
            bounds,
            color,
            size,
            fill,
            rows,
        } => {
            let s = &mut d.slides[current.ok_or("Select a slide first")?];
            let j = position(index, s.objects.len())?;
            let o = &mut s.objects[j];
            if o.locked {
                return Err("Locked object".into());
            }
            if let Some(v) = text {
                if o.kind != "text" && shapes::lookup(&o.kind).is_none() {
                    return Err("Expected text or shape".into());
                }
                let style = o.style_at(0);
                o.splice(0, o.text.chars().count(), &v);
                if !v.is_empty() {
                    o.format_range(0, v.chars().count(), |f| *f = style.clone())
                }
            }
            if let Some(rows) = rows {
                if !sheet::supported(o) {
                    return Err("Expected chart or table".into());
                }
                let rows = matrix(rows, 80)?
                    .iter()
                    .map(|s| s.split('\t').map(str::to_owned).collect())
                    .collect();
                sheet::set(o, rows)?;
                if o.kind != "table" && sheet::chart(o).is_none() {
                    return Err("Invalid chart data".into());
                }
            }
            if let Some([x, y, w, h]) = bounds {
                o.x = x;
                o.y = y;
                o.w = w;
                o.h = h
            }
            if let Some(v) = color {
                o.ink = paint(v)?;
                for r in &mut o.runs {
                    r.style.ink = None
                }
            }
            if let Some(v) = size {
                o.size = v;
                for r in &mut o.runs {
                    r.style.size = None
                }
            }
            if let Some(v) = fill {
                o.fill = paint(v)?
            }
        }

        Op::Deck {
            size,
            palette,
            font,
            footer,
            numbers,
        } => {
            if let Some([w, h]) = size {
                if ![w, h].iter().all(|n| (10.0..=8192.).contains(n)) {
                    return Err("Invalid slide size".into());
                }
                d.size(w, h)
            }
            if let Some(p) = palette {
                for c in &p {
                    color(c)?;
                }
                d.palette = p
            }
            if let Some(f) = font {
                d.font = f
            }
            if let Some(f) = footer {
                d.footer = f
            }
            if let Some(n) = numbers {
                d.numbers = n
            }
        }
        Op::Slide {
            at,
            title,
            subtitle,
            background,
            notes,
            transition,
            duration,
        } => {
            let mut slide = Slide {
                bg: background.map(paint).transpose()?.unwrap_or_default(),
                notes: notes.unwrap_or_default(),
                transition: transition.unwrap_or(0),
                duration: duration.unwrap_or(0.5),
                ..Default::default()
            };
            for (t, y, size, b) in [(title, 0.07, 0.072, true), (subtitle, 0.21, 0.04, false)] {
                if let Some(t) = t {
                    slide.objects.push(Obj::text(
                        &t,
                        d.w * 0.06,
                        d.h * y,
                        d.w * 0.88,
                        d.h * 0.13,
                        d.h * size,
                        b,
                    ))
                }
            }
            let i = position(at.unwrap_or(d.slides.len() + 1), d.slides.len() + 1)?;
            *current = Some(i);
            d.slides.insert(i, slide);
        }
        Op::Select { index } => {
            if !(1..=d.slides.len()).contains(&index) {
                return Err("Slide index out of range".into());
            }
            *current = Some(index - 1)
        }
        op => {
            let i = current.ok_or("Add or select a slide before placing objects")?;
            d.slides[i].objects.push(object(op)?)
        }
    }
    Ok(())
}
fn render(
    d: &mut Deck,
    current: &mut Option<usize>,
    vars: &serde_json::Map<String, Value>,
) -> Res<usize> {
    use helion_core::cli::plan::native;
    let mut budget = native::Budget::default();
    let mut slides = vec![];
    let mut seen = std::collections::HashSet::new();
    let mut selected = None;
    let mut markers = vec![];
    for s in &d.slides {
        let mut texts = s.objects.iter().filter(|o| !o.text.trim().is_empty());
        let tag = match texts.next() {
            Some(o) if texts.next().is_none() && native::marker(&o.text) => {
                if o.locked {
                    return Err("Locked slide directive".into());
                }
                o.text.as_str()
            }
            _ => "",
        };
        markers.push(tag);
    }
    native::blocks(
        &markers,
        &native::scope(vars),
        &mut budget,
        |i, scope, b| {
            if slides.len() >= 3000 {
                return Err("Too many slides".into());
            }
            let src = &d.slides[i];
            b.charge(1 + src.objects.len() * 256)?;
            let mut s = src.clone();
            if !seen.insert(i) {
                s.page_name.clear()
            }
            if *current == Some(i) {
                selected = Some(slides.len())
            }
            s.notes.clear();
            native::inline(&src.notes, scope, b, |r, v| {
                s.notes.push_str(v.unwrap_or(&src.notes[r]));
                Ok(())
            })?;
            for (j, o) in s.objects.iter_mut().enumerate() {
                if !matches!(o.kind.as_str(), "text" | "table") && shapes::lookup(&o.kind).is_none()
                {
                    continue;
                }
                if !o.text.contains("{{") {
                    b.charge(o.text.len())?;
                    continue;
                }
                if o.locked {
                    return Err(format!(
                        "Locked placeholder on slide {}, object {}",
                        i + 1,
                        j + 1
                    ));
                }
                let original = &src.objects[j];
                let text = &original.text;
                o.text.clear();
                o.runs.clear();
                let offsets = text
                    .char_indices()
                    .map(|(i, _)| i)
                    .chain([text.len()])
                    .collect::<Vec<_>>();
                let mut dest = 0;
                native::inline(text, scope, b, |r, v| {
                    let a = offsets.partition_point(|&p| p < r.start);
                    let z = offsets.partition_point(|&p| p < r.end);
                    let chunk = v.unwrap_or(&text[r]);
                    let len = chunk.chars().count();
                    if v.is_some() {
                        let style = original.style_at(a);
                        if len > 0 && style != Default::default() {
                            o.runs.push(crate::rich::Run {
                                start: dest,
                                end: dest + len,
                                style,
                            })
                        }
                    } else {
                        for run in &original.runs {
                            let lo = a.max(run.start);
                            let hi = z.min(run.end);
                            if hi > lo {
                                o.runs.push(crate::rich::Run {
                                    start: dest + (lo - a),
                                    end: dest + (hi - a),
                                    style: run.style.clone(),
                                })
                            }
                        }
                    }
                    dest += len;
                    o.text.push_str(chunk);
                    Ok(())
                })?;
                if o.kind == "table"
                    && o.text.matches(['\t', '\n']).collect::<Vec<_>>()
                        != text.matches(['\t', '\n']).collect::<Vec<_>>()
                {
                    return Err("Block crosses table cells".into());
                }
            }
            slides.push(s);
            Ok(())
        },
    )?;
    if slides.is_empty() {
        return Err("Template removed every slide".into());
    }
    if current.is_some() {
        *current = selected.or(Some(slides.len() - 1))
    }
    d.slides = slides;
    Ok(budget.count)
}

pub(super) fn build(input: Option<&Path>, ext: &str, data: &[u8]) -> Build {
    let ops: Vec<Op> = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    if ops.is_empty() {
        return Err("Empty plan".into());
    }
    let mut d = if let Some(p) = input {
        office::read(p)?
    } else {
        Deck {
            slides: vec![],
            ..Deck::default()
        }
    };
    let mut current = None;
    let mut results = vec![];
    for (i, op) in ops.into_iter().enumerate() {
        apply(&mut d, &mut current, op, &mut results)
            .map_err(|e| format!("Operation {}: {e}", i + 1))?
    }
    let d = d.validate()?;
    let bytes = match ext {
        "" => vec![],
        "pptx" => office::encode(&d, false)?,
        "odp" => office::encode(&d, true)?,
        "mslide" => files::native(&d)?,
        "pdf" => files::pdf_bytes(&d)?,
        _ => return Err("Expected PPTX, ODP, MSLIDE or PDF".into()),
    };
    Ok((
        bytes,
        json!({"results":results,"slides":d.slides.len(),"objects":d.slides.iter().map(|s|s.objects.len()).sum::<usize>(),"width":d.w,"height":d.h}),
    ))
}

pub(super) fn schema() -> Value {
    serde_json::to_value(schemars::schema_for!(Vec<Op>)).unwrap()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reject_bad_objects() {
        for plan in [
            r#"[{"op":"select","index":0}]"#,
            r#"[{"op":"slide"},{"op":"chart","kind":"pie","bounds":[1,1,40,20],"rows":[["A",-2]]}]"#,
            r#"[{"op":"slide"},{"op":"text","bounds":[0,0,0,20],"text":"x"}]"#,
            r#"[{"op":"slide"},{"op":"shape","bounds":[0,0,10,20],"kind":"bad","fill":"red"}]"#,
            r#"[{"op":"slide","transition":9}]"#,
        ] {
            assert!(build(None, "mslide", plan.as_bytes()).is_err(), "{plan}");
        }
    }
    #[test]
    fn selected_slide_receives_editable_chart() {
        let mut d = Deck {
            slides: vec![],
            ..Default::default()
        };
        let mut i = None;
        for op in serde_json::from_str::<Vec<Op>>(r#"[{"op":"slide"},{"op":"slide"},{"op":"select","index":1},{"op":"chart","kind":"column","bounds":[1,2,300,200],"rows":[["A",10],["B",20]]}]"#).unwrap(){apply(&mut d,&mut i,op,&mut vec![]).unwrap()}
        assert!(d.slides[1].objects.is_empty());
        let chart = &d.slides[0].objects[0];
        assert!(sheet::chart(chart).is_some());
        assert_eq!(chart.rows()[1][1], "20");
    }
}
