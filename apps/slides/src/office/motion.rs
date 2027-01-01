use super::*;

const TYPES: [&str; 4] = ["", "fade", "slideWipe", "pushWipe"];
const TRIGGERS: [&str; 3] = ["on-click", "with-previous", "after-previous"];
const PRESETS: [&str; 6] = [
    "",
    "ooo-entrance-appear",
    "ooo-entrance-fade",
    "ooo-entrance-fly-in",
    "ooo-exit-fade-out",
    "ooo-emphasis-pulse",
];

pub(super) fn transition(s: &Slide) -> String {
    let Some(&kind) = TYPES.get(s.transition).filter(|k| !k.is_empty()) else {
        return String::new();
    };
    let sub = if s.transition == 1 {
        "crossfade"
    } else {
        "fromRight"
    };
    format!(r#"smil:type="{kind}" smil:subtype="{sub}""#)
}

pub(super) fn write(s: &Slide, i: usize, out: &mut String) {
    let seq = animation::sequence(s);
    if seq.is_empty() && s.transition == 0 {
        return;
    }
    *out += r#"<anim:par presentation:node-type="timing-root">"#;
    if s.transition != 0 {
        *out += &format!(
            r#"<anim:par smil:begin="page{i}.begin"><anim:transitionFilter smil:dur="{}s" {}/></anim:par>"#,
            s.duration,
            transition(s)
        );
    }
    let mut ids = vec![None; s.objects.len()];
    for (j, (k, _)) in s
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| s.visible(o))
        .enumerate()
    {
        ids[k] = Some(j);
    }
    let mut open = false;
    let mut start = 0.;
    let mut end = 0.;
    for (k, e) in seq {
        let Some(j) = ids[k] else { continue };
        if !e.valid() {
            continue;
        }
        if !open {
            *out += r#"<anim:seq presentation:node-type="main-sequence">"#;
        }
        if !open || e.trigger == 0 {
            if open {
                *out += "</anim:par></anim:par>";
            }
            let begin = if e.trigger == 0 { "next" } else { "0s" };
            *out += &format!(r#"<anim:par smil:begin="{begin}"><anim:par smil:begin="0s">"#);
            open = true;
            start = 0.;
        } else if e.trigger == 2 {
            start = end;
        }
        start += e.delay;
        end = start + e.duration;
        let target = target(&s.objects[k], i, j);
        let class = match e.kind {
            4 => "exit",
            5 => "emphasis",
            _ => "entrance",
        };
        *out += &format!(
            r#"<anim:par smil:begin="{start}s" smil:fill="hold" presentation:node-type="{}" presentation:preset-class="{class}" presentation:preset-id="{}">"#,
            TRIGGERS[e.trigger], PRESETS[e.kind]
        );
        let dur = e.duration;
        if e.kind <= 3 {
            *out += &format!(
                r#"<anim:set smil:begin="0s" smil:dur="{}s" smil:fill="hold" smil:targetElement="{target}" smil:attributeName="visibility" smil:to="visible"/>"#,
                if e.kind == 1 { dur } else { 0.001 }
            );
        }
        match e.kind {
            2 | 4 => {
                let mode = if e.kind == 4 { "out" } else { "in" };
                *out += &format!(
                    r#"<anim:transitionFilter smil:begin="0s" smil:dur="{dur}s" smil:targetElement="{target}" smil:type="fade" smil:subtype="crossfade" smil:mode="{mode}"/>"#
                );
                if e.kind == 4 {
                    *out += &format!(
                        r#"<anim:set smil:begin="{dur}s" smil:dur="0.001s" smil:fill="hold" smil:targetElement="{target}" smil:attributeName="visibility" smil:to="hidden"/>"#
                    );
                }
            }
            3 => {
                *out += &format!(
                    r#"<anim:animate smil:begin="0s" smil:dur="{dur}s" smil:targetElement="{target}" smil:attributeName="x" smil:values="0-width/2;x" smil:keyTimes="0;1"/>"#
                )
            }
            5 => {
                // Impress 24.2 needs key times for value lists, but ODF 1.3
                // excludes keyTimes on animateTransform. Reverse a single ramp.
                let half = dur / 2.;
                *out += &format!(
                    r#"<anim:animateTransform smil:begin="0s" smil:dur="{half}s" smil:targetElement="{target}" smil:attributeName="transform" svg:type="scale" smil:from="1,1" smil:to="1.12,1.12" smil:autoReverse="true"/>"#
                )
            }
            _ => (),
        }
        *out += "</anim:par>";
    }
    if open {
        *out += "</anim:par></anim:par></anim:seq>";
    }
    *out += "</anim:par>";
}

fn seconds(v: &str) -> Option<f64> {
    let n = if let Some(ms) = v.strip_suffix("ms") {
        ms.parse::<f64>().ok()? / 1000.
    } else {
        v.trim_end_matches('s').parse::<f64>().ok()?
    };
    (n.is_finite() && n >= 0.).then_some(n)
}
pub(super) fn read(
    page: N,
    slide: &mut Slide,
    ids: &HashMap<&str, usize>,
    idx: usize,
    report: &mut Report,
) {
    let mut last = 0.;
    let mut end = 0.;
    let mut order = 0;
    for n in page.descendants().filter(Node::is_element) {
        if n.has_tag_name("transitionFilter") && attr(n, "targetElement").is_empty() {
            if let Some(t) = TYPES
                .iter()
                .position(|&v| v == attr(n, "type") && !v.is_empty())
            {
                slide.transition = t;
                if let Some(d) = seconds(attr(n, "dur")) {
                    slide.duration = d.min(60.);
                }
            } else {
                report.unsupported(idx, attr(n, "type"))
            }
        }
        if !n.has_tag_name("par") {
            continue;
        }
        let Some(trigger) = TRIGGERS.iter().position(|&v| v == attr(n, "node-type")) else {
            continue;
        };
        let preset = attr(n, "preset-id");
        let Some(kind) = PRESETS.iter().position(|&v| v == preset && !v.is_empty()) else {
            report.unsupported(idx, preset);
            continue;
        };
        let Some(effect) = n.descendants().find(|x| {
            !attr(*x, "targetElement").is_empty() && (kind == 1 || !x.has_tag_name("set"))
        }) else {
            report.unsupported(idx, preset);
            continue;
        };
        let Some(obj) = ids
            .get(attr(effect, "targetElement"))
            .and_then(|&k| slide.objects.get_mut(k))
        else {
            report.unsupported(idx, preset);
            continue;
        };
        let factor = if kind == 5 && matches!(attr(effect, "autoReverse"), "true" | "1") {
            2.
        } else {
            1.
        };
        let duration = seconds(attr(effect, "dur"))
            .map(|d| d * factor)
            .unwrap_or(0.45)
            .clamp(0.01, 60.);
        let start = seconds(attr(n, "begin")).unwrap_or(0.);
        let base = match trigger {
            1 => last,
            2 => end,
            _ => 0.,
        };
        let delay = (start - base).clamp(0., 60.);
        last = start;
        end = start + duration;
        order += 1;
        obj.effects.push(animation::Effect {
            kind,
            order,
            trigger,
            duration,
            delay,
        });
    }
}

#[cfg(test)]
fn check_pulses(path: &std::path::Path) {
    let mut archive = ZipArchive::new(fs::File::open(path).unwrap()).unwrap();
    let content = xml(&mut archive, "content.xml").unwrap();
    let doc = roxmltree::Document::parse(&content).unwrap();
    let pulses: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("animateTransform") && attr(*n, "type") == "scale")
        .collect();
    assert_eq!(pulses.len(), 3);
    for pulse in pulses {
        assert_eq!(attr(pulse, "autoReverse"), "true");
        assert_eq!(attr(pulse, "from"), "1,1");
        assert_eq!(attr(pulse, "to"), "1.12,1.12");
        assert_eq!(seconds(attr(pulse, "dur")), Some(0.25));
    }
}

#[cfg(test)]
fn check(d: &Deck) {
    assert_eq!(d.slides.len(), 3);
    for (i, s) in d.slides.iter().enumerate() {
        assert_eq!(s.transition, i + 1);
        assert!((s.duration - 0.85).abs() < 0.001);
        let rows = animation::sequence(s);
        assert_eq!(rows.len(), 5, "{rows:?}");
        for (j, (k, e)) in rows.iter().enumerate() {
            assert_eq!(*k, j % 2);
            assert_eq!(e.kind, j + 1);
            assert_eq!(e.trigger, j % 3);
            assert!((e.delay - 0.125).abs() < 0.01, "{e:?}");
            assert!((e.duration - 0.5).abs() < 0.01);
        }
    }
}
#[test]
fn effects() {
    let mut d = Deck::default();
    d.slides.clear();
    for t in 1..=3 {
        let mut s = Slide {
            transition: t,
            duration: 0.85,
            ..Default::default()
        };
        s.objects
            .push(Obj::text("Helion", 120., 130., 500., 120., 50., true));
        s.objects
            .push(Obj::text("Datos", 120., 300., 500., 100., 32., false));
        for j in 0..5 {
            s.objects[j % 2].effects.push(animation::Effect {
                kind: j + 1,
                order: j + 1,
                trigger: j % 3,
                duration: 0.5,
                delay: 0.125,
            });
        }
        d.slides.push(s);
    }
    let file = super::exchange::dir().join("Motion.odp");
    super::write(&d, &file, true).unwrap();
    check_pulses(&file);
    check(&super::read(&file).unwrap());
}

pub(super) fn target(o: &Obj, i: usize, j: usize) -> String {
    match o.surface.rounding {
        Some(r) => format!("radius-{r}-s{i}_{j}"),
        None => format!("obj{i}_{j}"),
    }
}
pub(super) fn page_style(bg: N, s: &mut Slide, i: usize, report: &mut Report) {
    let kind = bg
        .attribute((
            "urn:oasis:names:tc:opendocument:xmlns:smil-compatible:1.0",
            "type",
        ))
        .unwrap_or("");
    if kind.is_empty() {
        return;
    }
    if let Some(t) = TYPES.iter().position(|&v| v == kind) {
        s.transition = t;
        s.duration = match attr(bg, "transition-speed") {
            "slow" => 2.,
            "medium" => 1.,
            _ => 0.5,
        };
    } else {
        report.unsupported(i, kind);
    }
}
#[test]
#[ignore = "requires Impress export"]
fn impress() {
    check_pulses(&super::exchange::dir().join("external/Motion.odp"));
    master::check(&super::read(&super::exchange::dir().join("external/Master.odp")).unwrap());
    od::chart_check(&super::read(&super::exchange::dir().join("external/Charts.odp")).unwrap());
    check(&super::read(&super::exchange::dir().join("external/Motion.odp")).unwrap());
}
