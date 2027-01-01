mod plan;
pub fn author() {
    helion_core::cli::plan::dispatch("slides", plan::schema, plan::build);
}
use super::*;
pub fn run(j: helion_core::cli::Job) -> helion_core::cli::Output {
    if j.index.is_some() {
        return Err("Slides does not use --index".into());
    }
    let d = match j.input.as_deref() {
        Some(p) => office::read(p)?,
        None => Deck::default(),
    };
    if j.action == "info" {
        return Ok(
            serde_json::json!({"slides":d.slides.len(),"width":d.w,"height":d.h})
                .to_string()
                .into_bytes(),
        );
    }
    if j.action == "text" || j.extension() == "txt" {
        return Ok(d
            .slides
            .iter()
            .map(|s| {
                s.objects
                    .iter()
                    .filter(|o| o.kind == "text")
                    .map(|o| o.text.as_str())
                    .collect::<Vec<_>>()
                    .join("\n")
            })
            .collect::<Vec<_>>()
            .join("\n\n")
            .into_bytes());
    }
    if j.visual() && !j.default_pdf() {
        return j.render(
            d.slides.len(),
            |_| (d.w * 0.75, d.h * 0.75),
            |c, n| {
                c.scale(0.75, 0.75);
                render::scene(c, &d, n, None)
            },
        );
    }
    match j.extension().as_str() {
        "pptx" => office::encode(&d, false),
        "odp" => office::encode(&d, true),
        "mslide" => files::native(&d),
        "pdf" => files::pdf_bytes(&d),
        _ => Err("Expected MSLIDE, PPTX, ODP, PDF or TXT".into()),
    }
}
