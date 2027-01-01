//! Translate statements into a line-numbered reading guide. Expressions stay verbatim.
use super::*;
use regex::Regex;
use std::{fmt::Write, sync::LazyLock};

static CELL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r#"(?ix)^((?:(?:[a-z_]\w*)\s*\.\s*)?(?:(?:WorkSheets|Sheets)\s*\(\s*(?:"(?:[^"]|"")*"|\d+)\s*\)\s*\.\s*)?)"#,
        r#"(?:Range\s*\(\s*"([^"]+)"\s*\)|Cells\s*\(\s*([a-z_]\w*|\d+)\s*,\s*([a-z_]\w*|\d+)\s*\))"#,
        r#"\s*(?:\.\s*([a-z.0-9]+))?\s*(?:=\s*(.+))?$"#
    ))
    .unwrap()
});
static ROUTINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)^(?:(?:public|private|friend|static)\s+)*(sub|function)\s+(.+)$").unwrap()
});

static LITERAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(r#"^"((?:[^"]|"")*)"$"#).unwrap());
static METHOD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)^((?:[a-z_]\w*|(?:sheets|worksheets|range|workbooks)\("(?:[^"]|"")*"\))(?:(?:\.[a-z_]\w*)|(?:\("(?:[^"]|"")*"\)))*)\.(hyperlinks\.add|followhyperlink|workbooks\.open|saveas|save|close|calculate|refreshall|autofilter|copy|pastespecial|delete|insert|printout)(?:\s+(.*)|\((.*)\))?$"#).unwrap()
});
fn method(s: &str) -> Option<String> {
    let c = METHOD.captures(s)?;
    let label = match c[2].to_ascii_lowercase().as_str() {
        "hyperlinks.add" => "Crear enlace",
        "followhyperlink" => "Seguir enlace",
        "workbooks.open" => "Abrir libro",
        "saveas" => "Guardar como",
        "save" => "Guardar",
        "close" => "Cerrar",
        "calculate" => "Recalcular",
        "refreshall" => "Actualizar conexiones",
        "autofilter" => "Filtrar",
        "copy" => "Copiar",
        "pastespecial" => "Pegado especial",
        "delete" => "Eliminar",
        "insert" => "Insertar",
        "printout" => "Imprimir",
        _ => return None,
    };
    let args = c.get(3).or_else(|| c.get(4)).map_or("", |m| m.as_str());
    Some(format!("{label} · {} {args}", &c[1]).trim_end().to_string())
}

fn cell_op(s: &str, model: &mut Option<Book>) -> Option<String> {
    let caps = CELL.captures(s)?;
    let mut target = String::new();
    if let Some(sheet) = caps.get(1)
        && !sheet.as_str().is_empty()
    {
        write!(target, "{} → ", sheet.as_str().trim().trim_end_matches('.')).ok()?
    }
    if let Some(range) = caps.get(2) {
        let clean = range.as_str().replace('$', "");
        let parts = clean.split(':').collect::<Vec<_>>();
        if parts.len() > 2 || parts.iter().any(|v| parse(v).is_none()) {
            return None;
        }
        target.push_str(range.as_str());
    } else {
        let index = |t: &str, limit: i32| -> Option<Option<i32>> {
            if t.starts_with(|c: char| c.is_ascii_digit()) {
                let n = t.parse().ok()?;
                (1..=limit).contains(&n).then_some(Some(n))
            } else {
                Some(None)
            }
        };
        match (index(&caps[3], ROWS)?, index(&caps[4], COLS)?) {
            (Some(r), Some(c)) => target.push_str(&addr(r, c)),
            _ => write!(target, "[fila {}, columna {}]", &caps[3], &caps[4]).ok()?,
        }
    }
    let property = caps.get(5).map_or("", |m| m.as_str()).to_ascii_lowercase();
    if let Some(expr) = caps.get(6) {
        let what = match property.as_str() {
            "" | "value" | "value2" => "Valor",
            "formula" | "formula2" | "formulaarray" => "Fórmula",
            "formulalocal" | "formula2local" => "Fórmula local",
            "formular1c1" | "formula2r1c1" | "formular1c1local" => "Fórmula F1C1",
            "font.size" => "Tamaño de letra",
            "font.name" => "Fuente",
            "font.underline" => "Subrayado",
            "wraptext" => "Ajuste de texto",
            "columnwidth" => "Ancho de columna",
            "rowheight" => "Alto de fila",
            "horizontalalignment" => "Alineación horizontal",
            "verticalalignment" => "Alineación vertical",
            "font.bold" => "Negrita",
            "font.italic" => "Cursiva",
            "font.color" => "Color del texto",
            "interior.color" => "Relleno",
            "numberformat" | "numberformatlocal" => "Formato numérico",
            _ => return None,
        };
        let mut result = format!("{what} en {target} ← {}", expr.as_str());
        if matches!(property.as_str(), "formula" | "formula2" | "formulaarray")
            && let Some(v) = LITERAL.captures(expr.as_str())
        {
            let raw = v[1].replace("\"\"", "\"");
            if raw.starts_with('=') && raw.len() <= 8192 {
                let local =
                    crate::formulas::translate(model.get_or_insert_with(empty), 0, (1, 1), &raw);
                if local != raw {
                    write!(result, "   ·   En Sheets  {local}").ok()?;
                }
            }
        }
        Some(result)
    } else {
        let op = match property.as_str() {
            "clearcontents" => "Borrar contenido de",
            "clear" => "Borrar contenido y formato de",
            "clearformats" => "Borrar formato de",
            "select" | "activate" => "Seleccionar",
            "merge" => "Combinar",
            "unmerge" => "Separar",
            "entirecolumn.autofit" => "Autoajustar columnas de",
            "entirerow.autofit" => "Autoajustar filas de",
            "sort" => "Ordenar",
            "copy" => "Copiar",
            _ => return None,
        };
        Some(format!("{op} {target}"))
    }
}

#[derive(Default)]
pub struct Guide {
    pub text: String,
    pub unknown: usize,
    pub count: usize,
    scopes: Vec<String>,
    model: Option<Book>,
}
impl Guide {
    fn statement(&mut self, n: usize, line: &str) {
        let s = line.trim();
        let lower = s.to_ascii_lowercase();
        if s.is_empty()
            || lower.starts_with("attribute ")
            || lower == "rem"
            || lower.starts_with("rem ")
        {
            return;
        }
        self.count += 1;
        // Resolve only explicit leading dots. Never evaluate a VBA expression.
        let resolved = if s.starts_with('.') {
            self.scopes
                .last()
                .filter(|base| !base.is_empty() && base.len() + s.len() <= 2048)
                .map(|base| format!("{base}{s}"))
        } else {
            None
        };
        let scoped = resolved.as_deref().unwrap_or(s);
        let explanation = if lower == "end with" && self.scopes.pop().is_none() {
            self.unknown += 1;
            "Sin traducir  ·  End With sin apertura".into()
        } else if lower.starts_with("with ") {
            let arg = s[5..].trim();
            let base = if arg.starts_with('.') {
                self.scopes
                    .last()
                    .filter(|base| !base.is_empty() && base.len() + arg.len() <= 512)
                    .map(|base| format!("{base}{arg}"))
                    .unwrap_or_default()
            } else if arg.len() <= 512 {
                arg.into()
            } else {
                String::new()
            };
            self.scopes.push(base);
            format!("Usar objeto  ·  {arg}")
        } else if let Some(m) = ROUTINE.captures(s) {
            format!(
                "{}  {}",
                if m[1].eq_ignore_ascii_case("sub") {
                    "Procedimiento"
                } else {
                    "Función"
                },
                &m[2]
            )
        } else if let Some(op) = cell_op(scoped, &mut self.model).or_else(|| method(scoped)) {
            op
        } else if matches!(
            lower.as_str(),
            "end select"
                | "end sub"
                | "end function"
                | "end if"
                | "end with"
                | "next"
                | "loop"
                | "wend"
        ) {
            format!("Fin de bloque  ·  {s}")
        } else if lower == "do" {
            "Comenzar bucle".into()
        } else if lower == "on error resume next" {
            "Continuar tras un error".into()
        } else if lower == "else" {
            "En caso contrario".into()
        } else if lower == "option explicit" {
            "Exigir variables declaradas".into()
        } else if let Some((prefix, desc)) = [
            ("workbooks.open ", "Abrir libro"),
            ("application.run ", "Llamar a macro"),
            ("hyperlinks.add ", "Crear enlace"),
            ("option compare ", "Comparación de texto"),
            ("erase ", "Vaciar matriz"),
            ("for each ", "Recorrer"),
            ("for ", "Repetir"),
            ("next ", "Siguiente"),
            ("do while ", "Repetir mientras"),
            ("while ", "Mientras"),
            ("if ", "Condición"),
            ("elseif ", "Otra condición"),
            ("select case ", "Evaluar casos de"),
            ("case ", "Caso"),
            ("do until ", "Repetir hasta"),
            ("loop until ", "Terminar cuando"),
            ("loop while ", "Continuar mientras"),
            ("exit ", "Salir de"),
            ("redim ", "Redimensionar"),
            ("on error goto ", "En caso de error ir a"),
            ("dim ", "Declarar"),
            ("const ", "Constante"),
            ("set ", "Asignar objeto"),
            ("msgbox ", "Mostrar mensaje"),
            ("wscript.echo ", "Mostrar texto"),
            ("call ", "Llamar a"),
        ]
        .iter()
        .find(|(p, _)| lower.starts_with(p))
        {
            format!("{desc}  ·  {}", s[prefix.len()..].trim())
        } else if let Some((key, expr)) = s.split_once('=')
            && key.trim().starts_with(|c: char| c.is_alphabetic())
            && key.trim().chars().all(|c| c.is_alphanumeric() || c == '_')
            && !expr.trim().is_empty()
        {
            format!("Asignar a {} ← {}", key.trim(), expr.trim())
        } else {
            self.unknown += 1;
            format!("Sin traducir  ·  {s}")
        };
        writeln!(self.text, "{n:>4}   {explanation}").unwrap();
    }
}

pub fn guide(source: &str) -> Guide {
    let mut g = Guide::default();
    let mut pending = String::new();
    let mut start = 1;
    for (i, line) in source.lines().enumerate() {
        if pending.is_empty() {
            start = i + 1
        }
        if pending.is_empty()
            && line
                .trim_start()
                .get(..4)
                .is_some_and(|s| s.eq_ignore_ascii_case("rem "))
        {
            continue;
        }
        let mut quoted = false;
        let mut begin = 0;
        let mut end = line.len();
        for (idx, ch) in line.char_indices() {
            match ch {
                '"' => quoted = !quoted,
                '\'' if !quoted => {
                    end = idx;
                    break;
                }
                ':' if !quoted && !line[idx..].starts_with(":=") => {
                    pending.push_str(&line[begin..idx]);
                    g.statement(start, &pending);
                    pending.clear();
                    start = i + 1;
                    begin = idx + 1;
                }
                _ => (),
            }
        }
        let rest = line[begin..end].trim_end();
        if !quoted && let Some(part) = rest.strip_suffix(" _") {
            pending.push_str(part);
            pending.push(' ');
        } else {
            pending.push_str(rest);
            g.statement(start, &pending);
            pending.clear()
        }
    }
    if !pending.is_empty() {
        g.statement(start, &format!("_ {pending}"))
    }
    if g.text.is_empty() {
        g.text = "Sin instrucciones visibles en este módulo.".into()
    }
    g
}

#[test]
fn translates_mixed_source() {
    let g = guide(
        r#"Private Sub Libro()
    Worksheets("Resumen").Cells(3, 27).Value2 = _
      "L'été: ""sol""" ' comentario
    Range("$A$2:B3").ClearContents : Range("C2").Formula = "=SUM(A1:A3)"
    UnknownThing
End Sub"#,
    );
    assert!(g.text.contains("AA3 ← \"L'été: \"\"sol\"\"\""));
    assert!(g.text.contains("Borrar contenido de $A$2:B3"));
    assert!(g.text.contains("Fórmula en C2"));
    assert_eq!((g.count, g.unknown), (6, 1));
}
#[test]
fn unrecognized_is_explicit() {
    let g = guide(
        "REM ignored\nCells(0,2) = 1\nRange(\"XFE1\").Select\nWScript.Echo \"hola\"\nCells(i,j).Delete",
    );
    assert_eq!((g.count, g.unknown), (4, 3));
}

#[test]
fn script_object_qualifiers() {
    let g = guide("hoja.Cells(2, 3).Value = 4\nThisWorkbook.Sheets(1).Range(\"B5\").Select");
    assert_eq!(g.unknown, 0);
    assert!(g.text.contains("hoja → C2"));
    assert!(g.text.contains("ThisWorkbook.Sheets(1) → B5"));
}

#[test]
fn scopes_and_loops() {
    let g = guide(
        r#"With Worksheets("Ventas")
    For i = 1 To 10
      .Cells(i,2).Value = i
    Next i
    With .Range("B1:B10")
      .Font.Size = 14
      .EntireColumn.AutoFit
    End With
    .Range("A1").Merge
End With
.Range("A1").Merge
REM Nota: no procesar
total = 3"#,
    );
    assert!(g.text.contains("Ventas\") → [fila i, columna 2]"));
    assert!(
        g.text
            .contains("Tamaño de letra en Worksheets(\"Ventas\") → B1:B10")
    );
    assert!(g.text.contains("Asignar a total ← 3"));
    assert_eq!(g.unknown, 1);
}

#[test]
fn formula_and_links() {
    let g = guide(
        r#"With Worksheets("Ventas")
.Range("B1").Formula2 = "=IF(A1>1.5,SUM(A1:A3),""No"")"
.Hyperlinks.Add Anchor:=Range("A1"), Address:="https://example.org"
End With
libro.SaveAs "ventas.xlsx"
Range("D2").Formula = "=SUM(" & rango & ")""#,
    );
    assert_eq!(g.unknown, 0, "{}", g.text);
    assert!(g.text.contains(r#"=SI(A1>1,5;SUMA(A1:A3);"No")"#));
    assert_eq!(g.text.matches("En Sheets").count(), 1);
    assert!(g.text.contains("Crear enlace"));
}
