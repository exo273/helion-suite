use super::*;
use lopdf::{Bookmark, Document, Object, ObjectId, dictionary};

pub(super) struct Chapter {
    pub page: Page,
    parent: Option<usize>,
    depth: usize,
}

// Use the same visible tree as the editor. Parent indices below refer to
// the snapshot, not the original library slots.
pub(super) fn branch(lib: &Library, recursive: bool) -> Vec<Chapter> {
    let mut children = vec![vec![]; lib.pages.len()];
    if recursive {
        for i in lib.current + 1..lib.pages.len() {
            if let Some(parent) = lib.visible_parent(i) {
                children[parent].push(i)
            }
        }
    }
    let mut result = Vec::new();
    let mut pending = vec![(lib.current, None, 0)];
    while let Some((id, parent, depth)) = pending.pop() {
        let index = result.len();
        result.push(Chapter {
            page: lib.pages[id].clone(),
            parent,
            depth,
        });
        pending.extend(
            children[id]
                .iter()
                .rev()
                .map(|&child| (child, Some(index), depth + 1)),
        );
    }
    result
}

// Padding percentages resolve against the printable width, independent
// of WebKit's print scale. A4 minus two 18 mm side margins is 174 mm.
const ROWS: usize = 20;
const TOP: i32 = 17;
const HEIGHT: i32 = 6;
const MARGIN: i32 = 17;

fn contents(chapters: &[Chapter], starts: &[usize]) -> String {
    use glib::markup_escape_text as esc;
    let title = esc(chapters[0].page.name());
    let language = crate::i18n::language();
    let heading = esc(tr("Índice"));
    let mut s = format!(
        r#"<!doctype html><html lang='{language}'><meta charset='utf-8'><title>{title}</title>{PRINT}
    <style>
    section+section{{page-break-before:always;break-before:page}}
    header{{position:relative;padding-top:{TOP}%}}
    header aside,.line{{position:absolute;inset:0}}
    header div,.name{{white-space:nowrap;overflow:hidden;text-overflow:ellipsis}}
    header div{{font-size:10pt;color:#625c76}}
    h2{{margin:1mm 0;font-size:23pt}}
    .row{{position:relative;padding-top:{HEIGHT}%}}
    .line{{display:flex;align-items:center;border-bottom:1px solid #e7e4f0}}
    .name{{flex:1}}
    b{{color:#6744bd;font-size:10pt;padding-left:4mm}}
    </style>"#
    );
    for (chunk, items) in chapters.chunks(ROWS).enumerate() {
        s += &format!(
            "<section><header><aside><div>{title}</div><h2>{heading}</h2></aside></header>"
        );
        for (j, ch) in items.iter().enumerate() {
            let i = chunk * ROWS + j;
            let indent = ch.depth.min(10) * 5;
            let weight = if ch.depth <= 1 { 600 } else { 400 };
            s += &format!(
                "<div class='row'><div class='line' style='padding-left:{indent}mm'><span class='name' style='font-weight:{weight}'>{}</span><b>{}</b></div></div>",
                esc(ch.page.name()),
                starts[i]
            );
        }
        s += "</section>";
    }
    s + "</html>"
}

fn link(doc: &mut Document, page: ObjectId, rect: [i32; 4], target: ObjectId) -> lopdf::Result<()> {
    let id = doc.add_object(dictionary! {
        "Type"=>"Annot","Subtype"=>"Link",
        "Rect"=>rect.into_iter().map(Object::from).collect::<Vec<_>>(),
        "Border"=>vec![0.into(),0.into(),0.into()],
        "Dest"=>vec![target.into(),"Fit".into()]
    });
    let p = doc.get_dictionary_mut(page)?;
    if !p.has(b"Annots") {
        p.set("Annots", Vec::<Object>::new());
    }
    p.get_mut(b"Annots")?.as_array_mut()?.push(id.into());
    Ok(())
}

fn footer(
    doc: &mut Document,
    page: ObjectId,
    font: ObjectId,
    number: usize,
    total: usize,
    index: Option<ObjectId>,
    parent: Option<ObjectId>,
) -> lopdf::Result<()> {
    let resources = doc.get_or_create_resources(page)?.as_dict_mut()?;
    if !resources.has(b"Font") {
        resources.set("Font", dictionary! {});
    }
    resources
        .get_mut(b"Font")?
        .as_dict_mut()?
        .set("HelionNav", font);
    let mut text = format!(
        "Q q 0.38 0.35 0.47 rg BT /HelionNav 9 Tf 1 0 0 1 495 25 Tm ({number} / {total}) Tj "
    );
    if let Some(target) = index {
        text += r"0.39 0.24 0.73 rg 1 0 0 1 51 25 Tm (Volver al \355ndice) Tj ";
        link(doc, page, [48, 17, 118, 39], target)?;
    }
    if let Some(target) = parent {
        text += r"1 0 0 1 140 25 Tm (P\341gina superior) Tj ";
        link(doc, page, [136, 17, 211, 39], target)?;
    }
    text += "ET Q";
    // Isolate the WebKit transform (top-left origin) from the PDF footer.
    let save = doc.add_object(lopdf::Stream::new(dictionary! {}, b"q\n".to_vec()));
    doc.add_page_contents(page, text.into_bytes())?;
    doc.get_dictionary_mut(page)?
        .get_mut(b"Contents")?
        .as_array_mut()?
        .insert(0, save.into());
    Ok(())
}

fn assemble(
    mut doc: Document,
    parts: Vec<Document>,
    chapters: &[Chapter],
) -> lopdf::Result<Vec<u8>> {
    let index: Vec<_> = doc.page_iter().collect();
    if index.len() != chapters.len().div_ceil(ROWS) {
        return Err(std::io::Error::other(tr("Número de páginas inesperado")).into());
    }
    // Preserve each original page tree, including inherited resources.
    let root = doc.new_object_id();
    let toc = doc.catalog()?.get(b"Pages")?.as_reference()?;
    let mut kids = vec![toc.into()];
    doc.get_dictionary_mut(toc)?.set("Parent", root);
    let mut pages = Vec::new();
    for mut part in parts {
        part.renumber_objects_with(doc.max_id + 1);
        let tree = part.catalog()?.get(b"Pages")?.as_reference()?;
        part.get_dictionary_mut(tree)?.set("Parent", root);
        kids.push(tree.into());
        let ids: Vec<_> = part.page_iter().collect();
        if ids.is_empty() {
            return Err(std::io::Error::other(tr("Número de páginas inesperado")).into());
        }
        pages.push(ids);
        doc.max_id = part.max_id;
        doc.objects.append(&mut part.objects);
    }
    let total = index.len() + pages.iter().map(Vec::len).sum::<usize>();
    doc.objects.insert(
        root,
        dictionary! {"Type"=>"Pages","Kids"=>kids,"Count"=>total as i64}.into(),
    );
    doc.catalog_mut()?.set("Pages", root);
    let font=doc.add_object(dictionary!{"Type"=>"Font","Subtype"=>"Type1","BaseFont"=>"Helvetica","Encoding"=>"WinAnsiEncoding"});
    doc.add_bookmark(
        Bookmark::new(tr("Índice").into(), [0.; 3], 2, index[0]),
        None,
    );
    for (i, &id) in index.iter().enumerate() {
        footer(&mut doc, id, font, i + 1, total, None, None)?;
    }
    let mut marks = Vec::new();
    let mut number = index.len();
    for (i, ch) in chapters.iter().enumerate() {
        let target = pages[i][0];
        let toc_page = index[i / ROWS];
        // WebKit prints the rows but drops HTML fragment links. Use the
        // same A4 dimensions and row geometry for native PDF annotations.
        let y = |row: i32| {
            842 - (((MARGIN as f32 + (TOP + row * HEIGHT) as f32 * 1.74) * 72. / 25.4).round()
                as i32)
        };
        let row = (i % ROWS) as i32;
        link(&mut doc, toc_page, [50, y(row + 1), 545, y(row)], target)?;
        let mark = doc.add_bookmark(
            Bookmark::new(ch.page.name().into(), [0.; 3], 0, target),
            ch.parent.map(|p| marks[p]),
        );
        marks.push(mark);
        for &id in &pages[i] {
            number += 1;
            footer(
                &mut doc,
                id,
                font,
                number,
                total,
                Some(toc_page),
                ch.parent.map(|p| pages[p][0]),
            )?;
        }
    }
    if let Some(outline) = doc.build_outline() {
        doc.catalog_mut()?.set("Outlines", outline);
    }
    doc.prune_objects();
    let mut data = Vec::new();
    doc.save_to(&mut data)?;
    Ok(data)
}

pub(super) async fn render(chapters: &[Chapter]) -> Result<Vec<u8>, String> {
    let name = printer()?;
    let mut parts = Vec::new();
    let mut starts = Vec::new();
    let mut next = chapters.len().div_ceil(ROWS) + 1;
    for ch in chapters {
        let bytes = print_html(&html(&ch.page), &name).await?;
        if chapters.len() == 1 {
            return Ok(bytes);
        }
        let part = Document::load_mem(&bytes).map_err(|e| e.to_string())?;
        starts.push(next);
        next += part.page_iter().count();
        parts.push(part);
    }
    let bytes = print_html(&contents(chapters, &starts), &name).await?;
    let doc = Document::load_mem(&bytes).map_err(|e| e.to_string())?;
    assemble(doc, parts, chapters).map_err(|e| format!("{} {e}", tr("No se pudo crear el índice.")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_visible_descendants_in_reading_order() {
        let mut lib = Library::parse(include_bytes!("../../engines/samples.json")).unwrap();
        lib.current = 1;
        lib.pages = [
            None,
            Some(0),
            Some(1),
            Some(1),
            Some(2),
            Some(1),
            Some(5),
            Some(1),
        ]
        .into_iter()
        .enumerate()
        .map(|(i, parent)| Page {
            parent,
            title: format!("Nota {i}"),
            card: i == 2,
            trash: i == 5,
            space: usize::from(i == 7),
            ..Default::default()
        })
        .collect();
        let chapters = branch(&lib, true);
        assert_eq!(
            chapters
                .iter()
                .map(|c| (c.page.name(), c.parent, c.depth))
                .collect::<Vec<_>>(),
            vec![
                ("Nota 1", None, 0),
                ("Nota 2", Some(0), 1),
                ("Nota 4", Some(1), 2),
                ("Nota 3", Some(0), 1)
            ]
        );
        assert_eq!(branch(&lib, false).len(), 1);
    }
    fn sheets(n: usize) -> Document {
        let mut doc = Document::with_version("1.4");
        let tree = doc.new_object_id();
        let mut kids = vec![];
        for _ in 0..n {
            let page=doc.add_object(dictionary!{"Type"=>"Page","Parent"=>tree,"Resources"=>dictionary!{},"MediaBox"=>vec![0.into(),0.into(),595.into(),842.into()]});
            kids.push(page.into());
        }
        doc.objects.insert(
            tree,
            dictionary! {"Type"=>"Pages","Kids"=>kids,"Count"=>n as i64}.into(),
        );
        let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>tree});
        doc.trailer.set("Root", root);
        doc
    }

    #[test]
    fn links_include_continuations_and_second_index_sheet() {
        let chapters = (0..=ROWS)
            .map(|i| Chapter {
                page: Page::default(),
                parent: i.checked_sub(1).map(|_| 0),
                depth: usize::from(i > 0),
            })
            .collect::<Vec<_>>();
        let parts = (0..=ROWS)
            .map(|i| sheets(if i == 0 { 2 } else { 1 }))
            .collect();
        let pdf = assemble(sheets(2), parts, &chapters).unwrap();
        let doc = Document::load_mem(&pdf).unwrap();
        let ids = doc.page_iter().collect::<Vec<_>>();
        assert_eq!(ids.len(), ROWS + 4);
        assert!(doc.catalog().unwrap().has(b"Outlines"));
        let destinations = |id| {
            doc.get_dictionary(id)
                .unwrap()
                .get(b"Annots")
                .unwrap()
                .as_array()
                .unwrap()
                .iter()
                .map(|a| {
                    doc.get_dictionary(a.as_reference().unwrap())
                        .unwrap()
                        .get(b"Dest")
                        .unwrap()
                        .as_array()
                        .unwrap()[0]
                        .as_reference()
                        .unwrap()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(destinations(ids[0])[1], ids[4]);
        assert_eq!(destinations(ids[3]), vec![ids[0]]);
        let last = *ids.last().unwrap();
        assert_eq!(destinations(ids[1]), vec![last]);
        assert_eq!(destinations(last), vec![ids[1], ids[2]]);
    }
}
