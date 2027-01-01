mod plan;
pub fn author() {
    helion_core::cli::plan::dispatch("docs", plan::schema, plan::build);
}
use super::*;
pub fn run(j: helion_core::cli::Job) -> helion_core::cli::Output {
    if j.index.is_some() {
        return Err("Docs does not use --index".into());
    }
    let d = match j.input.as_deref() {
        Some(p) => word::open(p)?,
        None => Doc::default(),
    };
    if j.action == "info" {
        return Ok(
            serde_json::json!({"paragraphs":d.paras.len(),"characters":d.text.chars().count()})
                .to_string()
                .into_bytes(),
        );
    }
    if j.action == "text" {
        return Ok(d.text.into_bytes());
    }
    if j.images() {
        let book = layout::Book::new(&d);
        return j.render(
            book.len(),
            |n| {
                let p = book.paper(n);
                (p.w, p.h)
            },
            |c, n| book.paint(c, &d, n, 0..0, None),
        );
    }
    match j.extension().as_str() {
        "docx" => word::encode(&d),
        "odt" => odt::encode(&d),
        "pdf" => layout::Book::new(&d).pdf_with_options(&d, Some(&j)),
        "txt" => Ok(d.text.into_bytes()),
        _ => Err("Expected DOCX, ODT, TXT or PDF".into()),
    }
}
