pub use crate::records::Book;
pub use ironcalc::base::{cell::CellValue, expressions::types::Area};
use ironcalc::{
    base::{
        Model, UserModel,
        expressions::utils::number_to_column,
        language::{Errors, get_language},
        types::CellType,
    },
    export::save_xlsx_to_writer,
    import::load_from_xlsx_bytes,
};
use std::io::Cursor;
pub type Res<T> = Result<T, String>;
pub const ROWS: i32 = 1048576;
pub const COLS: i32 = 16384;
pub const LIMIT: i64 = 250000;
pub fn col(c: i32) -> String {
    number_to_column(c).unwrap_or_default()
}
pub fn addr(r: i32, c: i32) -> String {
    format!("{}{r}", col(c))
}
pub fn parse(s: &str) -> Option<(i32, i32)> {
    let s = s.trim().to_ascii_uppercase();
    let i = s.find(|c: char| c.is_ascii_digit())?;
    if i == 0 || i > 3 {
        return None;
    }
    let mut c = 0;
    for ch in s[..i].bytes() {
        if !ch.is_ascii_uppercase() {
            return None;
        }
        c = 26 * c + i32::from(ch - b'A' + 1)
    }
    let r = s[i..].parse().ok()?;
    ((1..=ROWS).contains(&r) && (1..=COLS).contains(&c)).then_some((r, c))
}
pub fn empty() -> Book {
    Book::new(UserModel::new_empty("Libro", "es", "UTC", "es").unwrap())
}
/// Name for a new sheet in the interface language, for example "Sheet2".
/// The engine language stays Spanish because it also controls formula parsing.
pub fn sheet_name(m: &Book) -> String {
    next_sheet_name(m, crate::tr("Hoja"))
}

fn next_sheet_name(m: &Book, base: &str) -> String {
    // Match IronCalc's Unicode comparison in get_sheet_index_by_name.
    let names: std::collections::HashSet<_> = m
        .get_worksheets_properties()
        .iter()
        .map(|sheet| sheet.name.to_uppercase())
        .collect();
    (1..)
        .map(|i| format!("{base}{i}"))
        .find(|name| !names.contains(&name.to_uppercase()))
        .unwrap()
}
/// Blank workbook for the window. Headless commands and tests keep `empty()`,
/// so their sheet names do not depend on the interface language.
pub fn blank() -> Book {
    let mut model = Model::new_empty("Libro", "es", "UTC", "es").unwrap();
    let name = format!("{}1", crate::tr("Hoja"));
    model.rename_sheet_by_index(0, &name).unwrap();
    Book::new(UserModel::from_model(model))
}
pub fn value(m: &Book, s: u32, r: i32, c: i32) -> String {
    m.get_formatted_cell_value(s, r, c).unwrap_or_default()
}
/// Cell text to show to the user. The engine always names errors in Spanish
/// (for example "#¿NOMBRE?"), so an error shows in the interface language.
pub fn shown(m: &Book, s: u32, r: i32, c: i32) -> String {
    let text = value(m, s, r, c);
    if m.get_model().get_cell_type(s, r, c) == Ok(CellType::ErrorValue) {
        error_name(&text, crate::i18n::active_language()).to_string()
    } else {
        text
    }
}
/// The name of a Spanish engine error in the language `code`. The engine has
/// error names for English, Spanish, French, German and Italian. Other
/// languages use the English names.
pub fn error_name<'a>(spanish: &'a str, code: &str) -> &'a str {
    let names = |e: &'static Errors| {
        [
            &e.r#ref, &e.name, &e.value, &e.div, &e.na, &e.num, &e.nimpl, &e.spill, &e.calc,
            &e.circ, &e.error, &e.null,
        ]
    };
    let (Ok(es), Ok(to)) = (
        get_language("es"),
        get_language(code).or_else(|_| get_language("en")),
    ) else {
        return spanish;
    };
    names(&es.errors)
        .into_iter()
        .zip(names(&to.errors))
        .find(|(from, _)| from.as_str() == spanish)
        .map_or(spanish, |(_, to)| to.as_str())
}
pub fn matches_search(m: &Book, s: u32, r: i32, c: i32, lowercase_query: &str) -> bool {
    shown(m, s, r, c).to_lowercase().contains(lowercase_query)
}

pub fn dim(m: &Book, s: u32) -> (i32, i32) {
    let v = m.get_model().workbook.worksheets[s as usize].dimension();
    (v.max_row.max(1), v.max_column.max(1))
}
pub fn area(s: u32, r: i32, c: i32, h: i32, w: i32) -> Area {
    Area {
        sheet: s,
        row: r,
        column: c,
        height: h,
        width: w,
    }
}
pub fn check(a: &Area) -> Res<()> {
    if i64::from(a.width) * i64::from(a.height) > LIMIT
        || a.width <= 0
        || a.height <= 0
        || a.width > COLS - a.column + 1
        || a.height > ROWS - a.row + 1
    {
        return Err("Selección demasiado grande o fuera de la hoja".into());
    }
    Ok(())
}
pub fn encode(m: &Book) -> Res<Vec<u8>> {
    encode_named(m, "Libro.xlsx")
}
pub fn encode_named(m: &Book, filename: &str) -> Res<Vec<u8>> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let bytes = save_xlsx_to_writer(m.get_model(), Cursor::new(Vec::new()))
            .map_err(|e| e.to_string())?
            .into_inner();
        crate::validation::write(m, bytes, filename)
    }))
    .map_err(|_| "No se pudo generar el archivo XLSX")?
}
pub fn decode(data: &[u8]) -> Res<Book> {
    read_xlsx(data, &|_| Ok(()))
}
pub type Progress<'a> = dyn Fn(&'static str) -> Res<()> + 'a;
pub fn read_xlsx(data: &[u8], stage: &Progress<'_>) -> Res<Book> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Res<Book> {
        stage("Leyendo hojas y fórmulas…")?;
        let local = crate::external::localize(data)?;
        let mut wb = load_from_xlsx_bytes(local.as_deref().unwrap_or(data), "Libro", "es", "UTC")
            .map_err(|e| e.to_string())?;
        if local.is_none() {
            crate::external::remove_projections(data, &mut wb);
            crate::external::expand_projections(&mut wb)?;
        }
        if wb.worksheets.is_empty() {
            return Err("Libro sin hojas".into());
        }
        stage("Preparando el libro…")?;
        let mut m = Book::new(UserModel::from_model(Model::from_workbook(wb, "es")?));
        stage("Calculando fórmulas…")?;
        m.evaluate();
        stage("Cargando filtros y gráficos…")?;
        crate::validation::read(&mut m, data, stage)?;
        if local.is_some() {
            m.compatibility.push(
                "Vínculos externos convertidos a hojas locales con datos guardados, sin actualización externa",
            );
        }
        Ok(m)
    }))
    .map_err(|_| "No se pudo interpretar este libro")?
}
pub fn paste(m: &mut Book, s: u32, r: i32, c: i32, src: &str, delimiter: u8) -> Res<(i32, i32)> {
    paste_checked(m, s, r, c, src, delimiter, &|_| Ok(()))
}
fn paste_checked(
    m: &mut Book,
    s: u32,
    r: i32,
    c: i32,
    src: &str,
    delimiter: u8,
    stage: &Progress<'_>,
) -> Res<(i32, i32)> {
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .delimiter(delimiter)
        .from_reader(src.trim_start_matches('\u{feff}').as_bytes());
    let mut rows = vec![];
    let mut width = 0;
    for record in reader.records() {
        if rows.len().is_multiple_of(2048) {
            stage("Leyendo registros…")?;
        }
        let v = record.map_err(|e| e.to_string())?;
        width = width.max(v.len());
        rows.push(v);
        check(&area(s, r, c, rows.len() as i32, width as i32))?;
    }
    let h = rows.len() as i32;
    let w = width as i32;
    if h == 0 {
        return Err("No hay datos para pegar".into());
    }
    let mut writer = csv::WriterBuilder::new()
        .delimiter(b'\t')
        .from_writer(vec![]);
    for (i, row) in rows.into_iter().enumerate() {
        if i.is_multiple_of(2048) {
            stage("Preparando celdas…")?;
        }
        for (j, text) in row.iter().enumerate() {
            m.validate(s, r + i as i32, c + j as i32, text)?;
        }
        writer
            .write_record((0..width).map(|i| row.get(i).unwrap_or("")))
            .map_err(|e| e.to_string())?;
    }
    let data = String::from_utf8(writer.into_inner().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    m.set_selected_sheet(s)?;
    m.set_selected_cell(r, c)?;
    stage("Creando la hoja…")?;
    m.paste_csv_string(&area(s, r, c, h, w), &data)?;
    Ok((r + h - 1, c + w - 1))
}
pub fn csv_book(data: &[u8], tsv: bool, stage: &Progress<'_>) -> Res<Book> {
    let src = std::str::from_utf8(data)
        .map_err(|_| "Convierte el CSV a UTF-8")?
        .trim_start_matches('\u{feff}');
    let (sep, src) = if tsv { (b'\t', src) } else { detect_csv(src) };
    csv_records(src, sep, b'"', 0, false, stage)
}
pub fn csv_records(
    src: &str,
    sep: u8,
    quote: u8,
    skip: usize,
    as_text: bool,
    stage: &Progress<'_>,
) -> Res<Book> {
    if sep == quote {
        return Err("CSV delimiter and quote must differ".into());
    }
    let mut reader = csv::ReaderBuilder::new()
        .has_headers(false)
        .flexible(true)
        .quote(quote)
        .delimiter(sep)
        .from_reader(src.as_bytes());
    // This model is private until import succeeds. Avoid clipboard history and a second parse.
    let mut model = Model::new_empty("Libro", "es", "UTC", "es")?;
    let mut row = csv::StringRecord::new();
    for _ in 0..skip {
        if !reader.read_record(&mut row).map_err(|e| e.to_string())? {
            return Err("No records after --skip-rows".into());
        }
    }
    let (mut height, mut width) = (0, 0);
    while reader.read_record(&mut row).map_err(|e| e.to_string())? {
        if height % 1024 == 0 {
            stage("Leyendo registros…")?;
        }
        height += 1;
        width = width.max(i32::try_from(row.len()).map_err(|_| "Demasiadas columnas")?);
        check(&area(0, 1, 1, height, width))?;
        for (j, text) in row.iter().enumerate() {
            if !text.is_empty() {
                if as_text {
                    model.update_cell_with_text(0, height, j as i32 + 1, text)?;
                } else {
                    model.set_user_input(0, height, j as i32 + 1, text.to_owned())?;
                }
            }
        }
    }
    if height == 0 {
        return Err("No hay datos para importar".into());
    }
    stage("Calculando fórmulas…")?;
    model.evaluate();
    Ok(Book::new(UserModel::from_model(model)))
}

fn detect_csv(src: &str) -> (u8, &str) {
    detect_with_quote(src, b'"', 0)
}
pub fn detect_with_quote(src: &str, quote: u8, mut skip: usize) -> (u8, &str) {
    if let Some((header, body)) = src.split_once('\n') {
        let h = header.trim_end_matches('\r').as_bytes();
        if h.len() == 5
            && h[..4].eq_ignore_ascii_case(b"sep=")
            && matches!(h[4], b';' | b',' | b'\t' | b'|')
        {
            return (h[4], body);
        }
    }
    let mut quoted = false;
    let mut counts = [0usize; 4];
    let candidates = b",;|\t";
    for ch in src.bytes() {
        if ch == quote {
            quoted = !quoted
        } else if !quoted {
            if skip > 0 {
                if ch == b'\n' {
                    skip -= 1;
                }
                continue;
            }
            if matches!(ch, b'\r' | b'\n') {
                break;
            }
            if let Some(i) = candidates.iter().position(|&c| c == ch) {
                counts[i] += 1
            }
        }
    }
    let i = (0..counts.len()).max_by_key(|&i| counts[i]).unwrap();
    (candidates[i], src)
}

#[test]
fn excel_csv() {
    let m = csv_book(
        b"\xef\xbb\xbfsep=|\r\nA|B|C\r\n2|3|=A2+B2\r\n4",
        false,
        &|_| Ok(()),
    )
    .unwrap();
    assert_eq!(value(&m, 0, 2, 3), "5");
    assert_eq!(value(&m, 0, 3, 1), "4");
    let m = csv_book(b"\"Hello, a,b\nc\";Id\nTest;3", false, &|_| Ok(())).unwrap();
    assert_eq!(value(&m, 0, 2, 2), "3");
}
pub fn delimited(m: &Book, a: &Area, delimiter: u8) -> Res<Vec<u8>> {
    write_records(m, a, delimiter, b'"', false, false)
}
pub fn write_records(
    m: &Book,
    a: &Area,
    delimiter: u8,
    quote: u8,
    all: bool,
    crlf: bool,
) -> Res<Vec<u8>> {
    check(a)?;
    if delimiter == quote {
        return Err("CSV delimiter and quote must differ".into());
    }
    let mut w = csv::WriterBuilder::new()
        .quote(quote)
        .quote_style(if all {
            csv::QuoteStyle::Always
        } else {
            csv::QuoteStyle::Necessary
        })
        .terminator(if crlf {
            csv::Terminator::CRLF
        } else {
            csv::Terminator::Any(b'\n')
        })
        .delimiter(delimiter)
        .from_writer(vec![]);
    for r in a.row..a.row + a.height {
        w.write_record((a.column..a.column + a.width).map(|c| value(m, a.sheet, r, c)))
            .map_err(|e| e.to_string())?;
    }
    w.into_inner().map_err(|e| e.to_string())
}
// Only translate built-in labels. Formulas, numbers and IDs must stay intact.
fn template_label(cell: &str) -> &str {
    let key = match cell {
        "Pendiente" => "Pedido pendiente",
        "Listo" => "Pedido listo",
        "Enviado" => "Pedido enviado",
        _ => return crate::tr(cell),
    };
    let text = crate::tr(key);
    if text == key { cell } else { text }
}

pub fn template_cells(source: &str) -> String {
    source
        .lines()
        .map(|row| {
            row.split('\t')
                .map(|cell| {
                    if cell.starts_with('=')
                        || cell.starts_with("P-")
                        || cell.parse::<f64>().is_ok()
                    {
                        cell
                    } else {
                        template_label(cell)
                    }
                })
                .collect::<Vec<_>>()
                .join("\t")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn sample() -> Res<Book> {
    let mut m = empty();
    m.rename_sheet(0, crate::tr("Presupuesto"))?;
    paste(
        &mut m,
        0,
        1,
        1,
        &template_cells(
            "Presupuesto trimestral\t\t\t\t\nConcepto\tEnero\tFebrero\tMarzo\tTotal\nAlquiler\t850\t850\t850\t=SUMA(B3:D3)\nTransporte\t95\t120\t84\t=SUMA(B4:D4)\nMateriales\t165\t130\t230\t=SUMA(B5:D5)\nServicios\t112\t135\t112\t=SUMA(B6:D6)\nTotal\t=SUMA(B3:B6)\t=SUMA(C3:C6)\t=SUMA(D3:D6)\t=SUMA(E3:E6)",
        ),
        b'\t',
    )?;
    m.set_columns_width(0, 1, 1, 214.)?;
    m.set_columns_width(0, 2, 5, 128.)?;
    m.set_rows_height(0, 1, 1, 42.)?;
    m.merge_cells(&area(0, 1, 1, 1, 5))?;
    for (r, h, bg, fg) in [
        (1, 1, "#123C37", "#FFFFFF"),
        (2, 1, "#008766", "#FFFFFF"),
        (7, 1, "#C5F4DE", "#154D40"),
    ] {
        let a = area(0, r, 1, h, 5);
        for (k, v) in [("font.b", "true"), ("fill.color", bg), ("font.color", fg)] {
            m.update_range_style(&a, k, v)?;
        }
    }
    m.update_range_style(&area(0, 1, 1, 1, 5), "font.size", "16")?;
    m.update_range_style(&area(0, 3, 2, 5, 4), "num_fmt", "#,##0.00")?;
    decode(&encode(&m)?)
}
pub fn orders() -> Res<Book> {
    orders_with(template_label, template_cells)
}

// Pivot fixtures refer to Spanish field names in literal Excel formulas.
#[cfg(test)]
pub fn spanish_orders() -> Res<Book> {
    orders_with(|label| label, |tsv| tsv.to_owned())
}

fn orders_with(label: fn(&str) -> &str, cells: fn(&str) -> String) -> Res<Book> {
    let mut m = empty();
    m.rename_sheet(0, label("Pedidos"))?;
    paste(
        &mut m,
        0,
        1,
        1,
        &cells(
            "Pedido\tZona\tProducto\tCantidad\tPrecio\tImporte\tEstado\nP-101\tCentro\tLámpara\t3\t32\t=D2*E2\tEnviado\nP-102\tNorte\tSilla\t6\t75\t=D3*E3\tPendiente\nP-103\tSur\tEscritorio\t2\t180\t=D4*E4\tListo\nP-104\tNorte\tLámpara\t8\t32\t=D5*E5\tEnviado\nP-105\tCentro\tEstante\t2\t94\t=D6*E6\tListo\nP-106\tSur\tSilla\t12\t75\t=D7*E7\tPendiente\nP-107\tNorte\tEstante\t5\t94\t=D8*E8\tListo\nP-108\tCentro\tEscritorio\t3\t180\t=D9*E9\tEnviado",
        ),
        b'\t',
    )?;
    m.set_columns_width(0, 1, 7, 145.)?;
    m.set_rows_height(0, 1, 9, 34.)?;
    let a = area(0, 1, 1, 9, 7);
    for (k, v) in [
        ("fill.color", "#00785E"),
        ("font.b", "true"),
        ("font.color", "#FFFFFF"),
    ] {
        m.update_range_style(&area(0, 1, 1, 1, 7), k, v)?
    }
    m.update_range_style(&area(0, 2, 5, 8, 2), "num_fmt", "\"$\" #,##0.00")?;
    m.set_frozen_rows_count(0, 1)?;
    m.set_frozen_columns_count(0, 1)?;
    m.set_rule(
        &area(0, 2, 7, 8, 1),
        Some(crate::records::Rule::List(vec![
            label("Pendiente").into(),
            label("Listo").into(),
            label("Enviado").into(),
        ])),
    );
    m.set_rule(
        &area(0, 2, 4, 8, 1),
        Some(crate::records::Rule::Between(true, 1., 500.)),
    );
    m.settings_mut(0).filter = Some(crate::records::Filter {
        block: crate::records::Block::from(&a),
        keep: Default::default(),
    });
    decode(&encode(&m)?)
}

pub fn overview() -> Res<Book> {
    use crate::{charts::Chart, styles};
    let mut m = orders()?;
    styles::style_table(&mut m, &area(0, 1, 1, 9, 7), 7, [true, true, false, false])?;
    styles::conditional_rule(&mut m, &area(0, 2, 4, 8, 1), Some(styles::rule(1, 0, "")?))?;
    styles::conditional_rule(&mut m, &area(0, 2, 6, 8, 1), Some(styles::rule(0, 0, "")?))?;
    for (title, kind, palette, finish, values, column) in [
        ("Importe por pedido", 0, 2, 3, 6, 1),
        ("Unidades por pedido", 4, 1, 1, 4, 5),
    ] {
        m.settings_mut(0).charts.push(Chart {
            pivot: None,
            title: crate::tr(title).into(),
            kind,
            palette,
            finish,
            depth: true,
            projection: Default::default(),
            labels: true,
            category: 1,
            values,
            start: 2,
            end: 9,
            anchor: (10, column),
        });
    }
    decode(&encode(&m)?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn references() {
        for (r, c) in [(1, 1), (4, 27), (ROWS, COLS)] {
            assert_eq!(parse(&addr(r, c)), Some((r, c)))
        }
        assert!(parse("XFE1").is_none());
        assert!(parse("A0").is_none())
    }
    #[test]
    fn roundtrip() {
        let mut m = sample().unwrap();
        assert_eq!(m.get_cell_content(0, 7, 5).unwrap(), "=SUMA(E3:E6)");
        assert_eq!(
            m.get_model().get_cell_value_by_index(0, 7, 5).unwrap(),
            CellValue::Number(3733.)
        );
        assert!(m.get_cell_style(0, 2, 2).unwrap().font.b);
        m.set_user_input(0, 3, 2, "900").unwrap();
        assert_eq!(
            m.get_model().get_cell_value_by_index(0, 7, 5).unwrap(),
            CellValue::Number(3783.)
        );
        m.undo().unwrap();
        assert_eq!(value(&m, 0, 3, 2), value(&sample().unwrap(), 0, 3, 2));
    }
    #[test]
    fn localized_sheet_names_skip_unicode_case_collisions() {
        for base in ["Лист", "Φύλλο", "Аркуш", "Sheet"] {
            let mut m = empty();
            m.rename_sheet(0, &format!("{}1", base.to_lowercase())).unwrap();
            let name = next_sheet_name(&m, base);
            assert_eq!(name, format!("{base}2"));
            m.new_sheet().unwrap();
            m.rename_sheet(1, &name).unwrap();
            assert_eq!(next_sheet_name(&m, base), format!("{base}3"));
        }
    }

    #[test]
    fn blank_uses_interface_language() {
        let mut m = blank();
        let base = crate::tr("Hoja");
        assert_eq!(m.get_worksheets_properties()[0].name, format!("{base}1"));
        m.new_sheet().unwrap();
        m.rename_sheet(1, &format!("{base}3")).unwrap();
        assert_eq!(sheet_name(&m), format!("{base}2"));
    }
    #[test]
    fn errors_use_interface_language() {
        assert_eq!(error_name("#¿NOMBRE?", "en"), "#NAME?");
        assert_eq!(error_name("#¡REF!", "en"), "#REF!");
        assert_eq!(error_name("#N/A", "de"), "#NV");
        assert_eq!(error_name("#N/A", "it"), "#N/D");
        assert_eq!(error_name("#¡NUM!", "fr"), "#NOMBRE!");
        assert_eq!(error_name("#¡VALOR!", "de"), "#WERT!");
        assert_eq!(error_name("#¿NOMBRE?", "es"), "#¿NOMBRE?");
        // Languages without engine error names use the English names.
        assert_eq!(error_name("#¿NOMBRE?", "pt"), "#NAME?");
        assert_eq!(error_name("hola", "en"), "hola");
        let mut m = empty();
        m.set_user_input(0, 1, 1, "=NOEXISTE()").unwrap();
        m.set_user_input(0, 2, 1, "'#¿NOMBRE?").unwrap();
        m.set_user_input(0, 3, 1, "=1/0").unwrap();
        let code = crate::i18n::active_language();
        assert_eq!(shown(&m, 0, 1, 1), error_name("#¿NOMBRE?", code));
        assert_eq!(shown(&m, 0, 3, 1), error_name("#¡DIV/0!", code));
        let query = error_name("#¿NOMBRE?", code).to_lowercase();
        assert!(matches_search(&m, 0, 1, 1, &query));
        assert_eq!(value(&m, 0, 1, 1), "#¿NOMBRE?");
        assert_eq!(matches_search(&m, 0, 2, 1, &query), query == "#¿nombre?");
        // Text that looks like an error code stays as typed.
        assert_eq!(shown(&m, 0, 2, 1), "#¿NOMBRE?");
    }
    #[test]
    fn sheets() {
        let mut m = empty();
        m.rename_sheet(0, "Ventas").unwrap();
        m.set_user_input(0, 1, 1, "25").unwrap();
        m.new_sheet().unwrap();
        m.set_user_input(1, 1, 1, "=Ventas!A1*2").unwrap();
        assert_eq!(value(&decode(&encode(&m).unwrap()).unwrap(), 1, 1, 1), "50");
    }
    #[test]
    fn csv() {
        let m = csv_book(b"Nombre;Precio\n\"Pan; integral\";1,50\n", false, &|_| {
            Ok(())
        })
        .unwrap();
        assert_eq!(value(&m, 0, 2, 1), "Pan; integral");
        assert_eq!(
            m.get_model().get_cell_value_by_index(0, 2, 2).unwrap(),
            CellValue::Number(1.5)
        );
    }
}

#[test]
fn localized_template() {
    let budget = sample().unwrap();
    assert_eq!(value(&budget, 0, 1, 1), crate::tr("Presupuesto trimestral"));
    let orders = orders().unwrap();
    assert_eq!(value(&orders, 0, 2, 7), template_label("Enviado"));
    assert_eq!(value(&orders, 0, 3, 7), template_label("Pendiente"));
    let data = "P-101\t3.25\t=D2*E2\t=SUMA(B3:D3)";
    assert_eq!(template_cells(data), data);
}
