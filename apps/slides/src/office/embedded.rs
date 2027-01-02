mod preview;
use super::*;

const MATH: &str = "http://www.w3.org/1998/Math/MathML";
const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";

// Only reconstruct plain Writer paragraphs and supported presentation MathML. Never retain scripts,
// foreign XML, object paths or active links from the embedded package.
pub(super) fn read(xml: &str, o: &mut Obj) -> Option<()> {
    let doc = Document::parse(xml).ok()?;
    let root = doc.root_element();
    read_node(root, o)?;
    // Accept a merge hint only if it recreates the exact current MathML.
    // An external equation edit must always take precedence.
    if root.has_tag_name((MATH, "math"))
        && let Some(hint) = doc
            .root()
            .children()
            .filter_map(|n| n.pi())
            .find(|v| v.target == "helion-matrix")
            .and_then(|v| v.value)
        && hint.len() <= 21848
        && hint
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"+/=".contains(&c))
        && let Ok(source) = String::from_utf8(glib::base64_decode(hint))
        && source.len() <= 16384
        && let Some(tokens) = presentation(&source, o.italic, 0)
        && let Some(expanded) = expanded_math(&tokens)
        && expanded == xml[root.range()]
    {
        o.text = source;
    }
    Some(())
}
pub(super) fn read_node(root: N, o: &mut Obj) -> Option<()> {
    let (text, kind) = if root.has_tag_name((MATH, "math")) {
        let value = notation(root, 0)?;
        if value.is_empty() || value.len() > 16384 {
            return None;
        }
        (value, "formula")
    } else {
        let body = root.children().find(|n| n.has_tag_name((OFFICE, "body")))?;
        let text = body.children().find(|n| n.has_tag_name((OFFICE, "text")))?;
        if text.descendants().any(|n| {
            matches!(
                n.tag_name().name(),
                "table" | "frame" | "tracked-changes" | "section"
            )
        }) {
            return None;
        }
        (
            od_paragraphs(text, &HashMap::new(), &mut Vec::new()).ok()?,
            "text",
        )
    };
    if text.is_empty() || text.len() > 100_000 {
        return None;
    }
    o.kind = "text".into();
    o.size = (o.h * 0.65).clamp(6., 24.);
    if kind == "text" {
        if let Some(paragraph) = find(root, "p") {
            let id = attr(paragraph, "style-name");
            if let Some(props) = root
                .descendants()
                .find(|n| {
                    n.has_tag_name("style")
                        && attr(*n, "name") == id
                        && attr(*n, "family") == "paragraph"
                })
                .and_then(|style| find(style, "text-properties"))
            {
                let size = unit(attr(props, "font-size"));
                if (1.0..=1024.).contains(&size) {
                    o.size = size;
                }
            }
        }
    } else {
        o.italic = root
            .descendants()
            .any(|n| n.has_tag_name("mi") && attr(n, "mathvariant") == "italic");
    }
    o.odp_embedded = Some(kind.into());
    o.text = text;
    Some(())
}

fn linear(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| c.is_alphanumeric() || "+-=×÷−±∓∑∏∫∞∂∇≤≥≠≈·∈→()[]".contains(c))
}

// A small editable notation. Rebuild from a closed vocabulary instead of
// copying foreign markup, annotations, styles or references from the source.
const STRUCTURES: [(&str, &str, usize); 9] = [
    ("msubsup", r"\subsup", 3),
    ("munderover", r"\limits", 3),
    ("munder", r"\under", 2),
    ("mover", r"\over", 2),
    ("mfrac", r"\frac", 2),
    ("msqrt", r"\sqrt", 1),
    ("msup", r"\sup", 2),
    ("msub", r"\sub", 2),
    ("mroot", r"\root", 2),
];
// Impress discards the formula package margins when reading inline MathML.
// Recognize only the symmetric padding wrapper, never arbitrary inner spaces.
fn padded_body<'a>(n: N<'a>) -> Option<impl Iterator<Item = N<'a>>> {
    if !n.has_tag_name((MATH, "mrow")) {
        return None;
    }
    let mut items = n.children().filter(Node::is_element);
    let space =
        |v: N| v.has_tag_name((MATH, "mspace")) && attr(v, "width") == "0.5em" && !v.has_children();
    if !space(items.next()?) {
        return None;
    }
    // After editing, Impress may flatten the inner mrow into several tokens.
    if !space(items.next_back()?) || items.clone().next().is_none() {
        return None;
    }
    Some(items)
}

fn default_math_margins(settings: &str) -> bool {
    let Ok(doc) = Document::parse(settings) else {
        return false;
    };
    ["LeftMargin", "RightMargin"].iter().all(|key| {
        doc.descendants().any(|n| {
            n.has_tag_name((
                "urn:oasis:names:tc:opendocument:xmlns:config:1.0",
                "config-item",
            )) && attr(n, "name") == *key
                && n.text() == Some("100")
        })
    })
}

fn notation(n: N, depth: usize) -> Option<String> {
    if depth > 32 || n.tag_name().namespace() != Some(MATH) {
        return None;
    }
    // Only unwrap the relative size adjustment on our symmetric inline
    // layout. Never discard arbitrary user-supplied MathML styling.
    if n.has_tag_name((MATH, "mstyle"))
        && n.attributes().len() == 1
        && n.attribute("mathsize") == Some("101%")
        && let Some(row) = n.first_element_child()
        && row.next_sibling_element().is_none()
        && padded_body(row).is_some()
    {
        return notation(row, depth + 1);
    }
    if let Some(body) = padded_body(n) {
        let mut text = String::new();
        for child in body {
            text.push_str(&notation(child, depth + 1)?);
            if text.len() > 16384 {
                return None;
            }
        }
        return Some(text);
    }
    let tag = n.tag_name().name();
    let children = n.children().filter(Node::is_element);
    match tag {
        "mi" | "mo" | "mn" if n.children().all(|v| v.is_text()) && linear(n.text()?) => {
            Some(n.text()?.into())
        }
        "mtable" => {
            let mut rows = Vec::new();
            let mut grid = MatrixGrid::default();
            for row in children {
                if !row.has_tag_name((MATH, "mtr")) || rows.len() >= 64 {
                    return None;
                }
                let mut cells = Vec::new();
                for cell in row.children().filter(Node::is_element) {
                    if !cell.has_tag_name((MATH, "mtd")) || cells.len() >= 64 {
                        return None;
                    }
                    let h = span(cell.attribute("rowspan").unwrap_or("1"))?;
                    let w = span(cell.attribute("columnspan").unwrap_or("1"))?;
                    grid.place(h, w)?;
                    // Impress expands spans into a grid of occupied and blank
                    // positions. Preserve those positions without guessing spans.
                    let mut contents = cell.children().filter(Node::is_element);
                    let blank = contents.next().is_some_and(|child| {
                        child.has_tag_name((MATH, "mrow")) && !child.has_children()
                    }) && contents.next().is_none()
                        && cell
                            .children()
                            .filter(Node::is_text)
                            .all(|t| t.text().unwrap_or("").trim().is_empty());
                    let expr = if blank {
                        r"\empty".to_owned()
                    } else {
                        notation(cell, depth + 1)?
                    };
                    cells.push(if (h, w) == (1, 1) {
                        expr
                    } else {
                        format!(r"\span{{{h}}}{{{w}}}{{{expr}}}")
                    });
                }
                grid.next_row()?;
                rows.push(cells.join(","));
            }
            grid.complete()
                .then(|| format!(r"\matrix{{{}}}", rows.join(";")))
        }
        "math" | "mrow" | "msqrt" | "mtd" => {
            let mut out = String::new();
            for child in children {
                out += &notation(child, depth + 1)?;
                if out.len() > 16384 {
                    return None;
                }
            }
            if tag == "msqrt" {
                out = format!(r"\sqrt{{{out}}}")
            }
            (!out.is_empty()).then_some(out)
        }
        "semantics" => notation(children.into_iter().next()?, depth + 1),
        _ => {
            let (_, op, count) = STRUCTURES.iter().find(|(t, _, _)| *t == tag)?;
            if children.clone().count() != *count {
                return None;
            }
            let mut out = op.to_string();
            for child in children {
                out += &format!("{{{}}}", notation(child, depth + 1)?);
            }
            Some(out)
        }
    }
}
fn argument(input: &str) -> Option<(&str, &str)> {
    let body = input.strip_prefix('{')?;
    let mut level = 0;
    for (i, c) in body.char_indices() {
        match c {
            '{' => level += 1,
            '}' if level == 0 => return Some((&body[..i], &body[i + 1..])),
            '}' => level -= 1,
            _ => (),
        }
    }
    None
}

fn span(raw: &str) -> Option<usize> {
    raw.parse().ok().filter(|v| (1..=64).contains(v))
}

// Each slot stores the first row free after the current vertical span.
#[derive(Default)]
struct MatrixGrid {
    until: Vec<usize>,
    row: usize,
}
impl MatrixGrid {
    fn place(&mut self, h: usize, w: usize) -> Option<usize> {
        let start = self
            .until
            .iter()
            .position(|&v| v <= self.row)
            .unwrap_or(self.until.len());
        let end = start + w;
        if end > 64 || self.row + h > 64 || (self.row > 0 && end > self.until.len()) {
            return None;
        }
        if self.row == 0 {
            self.until.resize(end, 0)
        }
        let slots = &mut self.until[start..end];
        if slots.iter().any(|&v| v > self.row) {
            return None;
        }
        slots.fill(self.row + h);
        Some(start)
    }
    fn next_row(&mut self) -> Option<()> {
        self.row += 1;
        (self.row <= 64 && !self.until.is_empty() && self.until.iter().all(|&v| v >= self.row))
            .then_some(())
    }
    fn complete(&self) -> bool {
        self.row > 0 && self.until.iter().all(|&v| v == self.row)
    }
}

// Only separators at the current level delimit cells. Nested structures
// (including other matrices) are parsed by the same bounded grammar.
fn matrix(body: &str, italic: bool, depth: usize) -> Option<String> {
    let mut result = String::from("<mtable><mtr>");
    let (mut level, mut start) = (0, 0);
    let mut grid = MatrixGrid::default();
    for (i, c) in body
        .char_indices()
        .chain(std::iter::once((body.len(), ';')))
    {
        match c {
            '{' => level += 1,
            '}' => level -= 1,
            ',' | ';' if level == 0 => {
                let raw = &body[start..i];
                // An empty row is legal only if covered by previous cells.
                if !raw.is_empty() || c == ',' || body[..i].ends_with(',') {
                    let mut attrs = String::new();
                    let expr = if let Some(rest) = raw.strip_prefix(r"\span") {
                        let (h, rest) = argument(rest)?;
                        let (w, rest) = argument(rest)?;
                        let (expr, tail) = argument(rest)?;
                        if !tail.is_empty() {
                            return None;
                        }
                        let (h, w) = (span(h)?, span(w)?);
                        grid.place(h, w)?;
                        if h > 1 {
                            attrs += &format!(" rowspan=\"{h}\"")
                        }
                        if w > 1 {
                            attrs += &format!(" columnspan=\"{w}\"")
                        }
                        expr
                    } else {
                        grid.place(1, 1)?;
                        raw
                    };
                    let expr = if expr == r"\empty" {
                        "<mrow/>".to_owned()
                    } else {
                        presentation(expr, italic, depth + 1)?
                    };
                    result += &format!("<mtd{attrs}>{expr}</mtd>");
                }
                start = i + 1;
                if c == ';' {
                    grid.next_row()?;
                    if i < body.len() {
                        result += "</mtr><mtr>";
                    }
                }
            }
            _ => (),
        }
    }
    result += "</mtr></mtable>";
    (level == 0 && grid.complete()).then_some(result)
}
fn presentation(mut input: &str, italic: bool, depth: usize) -> Option<String> {
    if input.len() > 16384 || depth > 32 || input.is_empty() {
        return None;
    }
    if linear(input) {
        return Some(tokens(input, italic, true));
    }
    let mut out = String::new();
    while !input.is_empty() {
        if input.starts_with('\\') {
            if let Some(rest) = input.strip_prefix(r"\matrix") {
                let (body, tail) = argument(rest)?;
                out += &matrix(body, italic, depth)?;
                input = tail;
                continue;
            }
            let (tag, op, count) = STRUCTURES
                .iter()
                .find(|(_, op, _)| input.starts_with(*op))?;
            input = &input[op.len()..];
            out += &format!("<{tag}>");
            for _ in 0..*count {
                let (arg, rest) = argument(input)?;
                out += &presentation(arg, italic, depth + 1)?;
                input = rest;
            }
            out += &format!("</{tag}>");
        } else {
            let end = input.find('\\').unwrap_or(input.len());
            if !linear(&input[..end]) {
                return None;
            }
            out += &tokens(&input[..end], italic, false);
            input = &input[end..];
        }
    }
    Some(format!("<mrow>{out}</mrow>"))
}
fn centres(
    node: N,
    budget: &mut usize,
    empty: &str,
    convert: impl Fn(N, &mut usize) -> Option<String>,
) -> Option<Vec<Vec<String>>> {
    let mut grid = MatrixGrid::default();
    let mut entries = vec![];
    for row in node.children().filter(Node::is_element) {
        for cell in row.children().filter(Node::is_element) {
            let h = span(cell.attribute("rowspan").unwrap_or("1"))?;
            let w = span(cell.attribute("columnspan").unwrap_or("1"))?;
            let col = grid.place(h, w)?;
            let expr = convert(cell.first_element_child()?, budget)?;
            entries.push((2 * grid.row + h - 1, 2 * col + w - 1, expr));
        }
        grid.next_row()?;
    }
    if !grid.complete() {
        return None;
    }
    let height = grid.row * 2 - 1;
    let width = grid.until.len() * 2 - 1;
    *budget = budget.checked_sub(width * height)?;
    let mut rows = vec![vec![empty.to_owned(); width]; height];
    for (y, x, s) in entries {
        rows[y][x] = s
    }
    Some(rows)
}

// Only transform locally generated tokens. Keep fractions, limits, nested
// matrices and operator attributes intact, without relying on StarMath.
fn expanded_math(tokens: &str) -> Option<String> {
    if !tokens.contains("span=\"") {
        return None;
    }
    fn expand(n: N, src: &str, budget: &mut usize) -> Option<String> {
        if n.tag_name().name() == "mtable"
            && n.children()
                .flat_map(|row| row.children())
                .any(|c| c.has_attribute("rowspan") || c.has_attribute("columnspan"))
        {
            let rows = centres(n, budget, "<mrow/>", |child, b| expand(child, src, b))?;
            let mut out = String::from("<mtable>");
            for row in rows {
                out.push_str("<mtr><mtd>");
                out.push_str(&row.join("</mtd><mtd>"));
                out.push_str("</mtd></mtr>");
            }
            out.push_str("</mtable>");
            return Some(out);
        }
        let mut start = n.range().start;
        let mut out = String::new();
        for child in n.children().filter(Node::is_element) {
            out.push_str(&src[start..child.range().start]);
            out.push_str(&expand(child, src, budget)?);
            start = child.range().end;
        }
        out.push_str(&src[start..n.range().end]);
        Some(out)
    }
    let doc = Document::parse(tokens).ok()?;
    let layout = expand(doc.root_element(), tokens, &mut 4096)?;
    let math =
        format!(r#"<math xmlns="{MATH}" display="block"><semantics>{layout}</semantics></math>"#);
    let check = Document::parse(&math).ok()?;
    (notation(check.root_element(), 0)?.len() <= 16384).then_some(math)
}

// Math ignores mtd spans when printing. Give it a second layout with
// positions at cell centres and half-track offsets for even spans.
// Only translate our own generated MathML, never external annotations.
fn print_matrix(tokens: &str) -> Option<String> {
    if !tokens.contains("span=\"") {
        return None;
    }
    fn convert(node: N, budget: &mut usize) -> Option<String> {
        let mut children = node.children().filter(Node::is_element);
        match node.tag_name().name() {
            "mrow" => children
                .map(|n| convert(n, budget))
                .collect::<Option<Vec<_>>>()
                .map(|parts| parts.join(" ")),
            "mi" | "mn" | "mo" => {
                let s = node.text()?;
                if s.chars().all(|c| c.is_ascii_digit())
                    || (s.len() == 1 && s.chars().next()?.is_ascii_alphabetic())
                {
                    Some(s.into())
                } else if s
                    .chars()
                    .all(|c| c.is_alphanumeric() || "+-=×÷".contains(c))
                {
                    Some(format!("\"{s}\""))
                } else {
                    None
                }
            }
            "mtable" => {
                let rows = centres(node, budget, "{}", convert)?;
                let body = rows
                    .iter()
                    .map(|r| r.join(" # "))
                    .collect::<Vec<_>>()
                    .join(" ## ");
                Some(format!("matrix {{ {body} }}"))
            }
            tag => {
                let a = convert(children.next()?, budget)?;
                if tag == "msqrt" {
                    return Some(format!("sqrt {{{a}}}"));
                }
                let b = convert(children.next()?, budget)?;
                Some(match tag {
                    "mfrac" => format!("{{{{{a}}} over {{{b}}}}}"),
                    "msub" => format!("{{{a}}}_{{{b}}}"),
                    "msup" => format!("{{{a}}}^{{{b}}}"),
                    "mroot" => format!("nroot {{{b}}} {{{a}}}"),
                    "msubsup" => {
                        format!("{{{a}}}_{{{b}}}^{{{}}}", convert(children.next()?, budget)?)
                    }
                    _ => return None,
                })
            }
        }
    }
    let doc = Document::parse(tokens).ok()?;
    let mut budget = 4096;
    convert(doc.root_element(), &mut budget)
}

fn tokens(s: &str, italic: bool, group: bool) -> String {
    let mut tokens = String::new();
    let mut count = 0;
    let mut prev = "";
    for c in s.chars() {
        let tag = if c.is_alphabetic() {
            "mi"
        } else if c.is_numeric() {
            "mn"
        } else {
            "mo"
        };
        if tag != prev || tag == "mo" {
            if !prev.is_empty() {
                tokens += &format!("</{prev}>");
            }
            count += 1;
            tokens += &format!("<{tag}>");
            prev = tag;
        }
        tokens.push(c);
    }
    tokens += &format!("</{prev}>");
    if italic {
        tokens = tokens.replace("<mi>", r#"<mi mathvariant="italic">"#);
    }
    tokens = tokens.replace("<mo>", r#"<mo stretchy="false">"#);
    if group && count > 1 {
        tokens = format!("<mrow>{tokens}</mrow>");
    }
    tokens
}

pub(super) fn fit_print_matrix(o: &Obj) -> Option<Obj> {
    if o.odp_embedded.as_deref() != Some("formula") || !o.text.contains(r"\span") || o.angle != 0. {
        return None;
    }
    let tokens = presentation(&o.text, o.italic, 0)?;
    let aspect = preview::matrix_aspect(&expanded_math(&tokens)?)?;
    let width = o.h * aspect;
    if !width.is_finite() || width <= 0. || width >= o.w {
        return None;
    }
    let mut fitted = o.clone();
    fitted.x += (o.w - width) * 0.5;
    fitted.w = width;
    Some(fitted)
}

// Impress fits a padded inline equality slightly wider and lower than the
// same formula in a package. Correct only the export copy. Mark its graphic
// style so that reopening in Helion restores the original editing rectangle.
pub(super) const EQUALITY_STYLE: &str = "HelionEquality1_";

pub(super) fn fit_equality(o: &Obj) -> Option<Obj> {
    if o.kind != "text"
        || o.odp_embedded.as_deref() != Some("formula")
        || o.angle != 0.
        || o.w < 16.
        || o.y < 1.
        || !linear(&o.text)
        || !o.text.contains('=')
        || !o
            .odp_preview
            .as_ref()
            .is_some_and(|p| p.math_padding && p.current(o) && !p.icon)
    {
        return None;
    }
    let mut fitted = o.clone();
    adjust_equality(&mut fitted, 1.);
    Some(fitted)
}

pub(super) fn adjust_equality(o: &mut Obj, direction: f64) {
    // Slide coordinates are in CSS pixels, exported at 0.75 pt per pixel.
    let inset = direction * 0.3 / 0.75;
    o.x += inset;
    o.w -= 2. * inset;
    o.y -= direction * 0.265 / 0.75;
}

fn package_object(
    z: &mut Archive,
    manifest: &mut String,
    path: &str,
    kind: &str,
    xml: String,
) -> Res<String> {
    let object = {
        put(z, &format!("{path}/content.xml"), xml)?;
        *manifest += &format!(
            r#"<manifest:file-entry manifest:full-path="{path}/" manifest:media-type="application/vnd.oasis.opendocument.{kind}"/><manifest:file-entry manifest:full-path="{path}/content.xml" manifest:media-type="text/xml"/>"#
        );
        format!(
            r#"<draw:object xlink:href="./{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
        )
    };
    Ok(object)
}

pub(super) fn write(
    z: &mut Archive,
    manifest: &mut String,
    mode: FormulaMode,
    id: &str,
    o: &Obj,
) -> Res<Option<String>> {
    if o.kind != "text" {
        return Ok(None);
    }
    let portable = mode != FormulaMode::Native;
    let packaged = matches!(mode, FormulaMode::Print | FormulaMode::Editable);
    let (kind, xml) = match o.odp_embedded.as_deref() {
        Some("text") => {
            let body = odtext(&o.text).replace(
                "<text:p>",
                r#"<text:p text:style-name="EmbeddedParagraph">"#,
            );
            (
                "text",
                format!(
                    r#"<office:document-content xmlns:office="{OFFICE}" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" office:version="1.3"><office:automatic-styles><style:style style:name="EmbeddedParagraph" style:family="paragraph"><style:text-properties fo:font-size="{}pt"/></style:style></office:automatic-styles><office:body><office:text>{body}</office:text></office:body></office:document-content>"#,
                    o.size * 0.75
                ),
            )
        }
        Some("formula") => {
            let Some(tokens) = presentation(&o.text, o.italic, 0) else {
                return Ok(None);
            };
            // Half an em is the smallest spacing step retained by StarMath.
            let tokens = if mode == FormulaMode::InlineEditable
                && linear(&o.text)
                && o.odp_preview
                    .as_ref()
                    .is_some_and(|p| p.math_padding && p.current(o))
            {
                // Compensate for Impress fitting the inline glyphs to the
                // padded frame. Keep the source font size and frame unchanged.
                format!(
                    r#"<mstyle mathsize="101%"><mrow><mspace width="0.5em"/>{tokens}<mspace width="0.5em"/></mrow></mstyle>"#
                )
            } else {
                tokens
            };
            // Only regenerate unambiguous ASCII StarMath. Do not copy
            // arbitrary annotations or stale formula source from the input.
            let annotation = if packaged {
                String::new()
            } else if let Some(layout) = print_matrix(&tokens) {
                format!(
                    r#"<annotation encoding="StarMath 5.0">{}</annotation>"#,
                    esc(&layout)
                )
            } else if portable {
                String::new()
            } else if o
                .text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "+-=".contains(c))
                && o.text.split(['+', '-', '=']).all(|part| {
                    !part.is_empty()
                        && (part.chars().all(|c| c.is_ascii_digit()) || part.len() == 1)
                })
            {
                format!(
                    r#"<annotation encoding="StarMath 5.0">{}</annotation>"#,
                    esc(&o.text)
                )
            } else {
                String::new()
            };
            (
                "formula",
                format!(
                    r#"<math xmlns="{MATH}" display="block"><semantics>{tokens}{annotation}</semantics></math>"#
                ),
            )
        }
        _ => return Ok(None),
    };
    let path = format!("Embedded{id}");
    // ODF 1.3 permits a MathML subtree directly in draw:object. Keep
    // replacement images alongside it for readers without a math engine.
    // Keep an imported replacement only for untouched linear math.
    // If the formula changed, let the reader typeset the new MathML.
    // Impress prints the first alternative. Keep the imported vector preview
    // ahead of the inline equation only while it still matches the editable text.
    if matches!(mode, FormulaMode::Inline | FormulaMode::InlineEditable) && kind == "formula" {
        let image = replacement_image(z, manifest, &path, o)?;
        if !image.is_empty() {
            // Impress imports only the first alternative. Ordinary strict saves
            // must put MathML first or the next Impress save drops the equation.
            let object = format!("<draw:object>{xml}</draw:object>");
            return Ok(Some(if mode == FormulaMode::InlineEditable {
                object + &image
            } else {
                image + &object
            }));
        }
    }
    let linear = mode == FormulaMode::Editable && !o.text.contains('\\');
    if portable && kind == "formula" && !linear {
        let expanded = if packaged {
            presentation(&o.text, o.italic, 0).and_then(|t| expanded_math(&t))
        } else {
            None
        };
        let svg = if let Some(layout) = expanded.as_deref() {
            preview::render(layout, o.w, o.h, true)
        } else {
            preview::svg(&xml, o.w, o.h)
        }
        .ok_or("Unable to render equation")?;
        let file = format!("Pictures/{path}.svg");
        put(z, &file, svg)?;
        *manifest += &format!(
            r#"<manifest:file-entry manifest:full-path="{file}" manifest:media-type="image/svg+xml"/>"#
        );
        // Impress 24.2 prints the SVG while keeping a packaged Math
        // object editable. Image-first frames become bitmaps on save.
        let image = format!(
            r#"<draw:image xlink:href="./{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
        );
        let object = if packaged {
            let part = if let Some(layout) = expanded {
                format!(
                    "<?helion-matrix {}?>{layout}",
                    glib::base64_encode(o.text.as_bytes())
                )
            } else {
                xml
            };
            package_object(z, manifest, &path, kind, part)?
        } else {
            format!("<draw:object>{xml}</draw:object>")
        };
        return Ok(Some(object + &image));
    }
    let object = package_object(z, manifest, &path, kind, xml)?;
    let replacement = replacement_image(z, manifest, &path, o)?;
    Ok(Some(format!("{object}{replacement}")))
}

fn replacement_image(z: &mut Archive, manifest: &mut String, path: &str, o: &Obj) -> Res<String> {
    let mut replacement = String::new();
    if let Some(p) = &o.odp_preview
        && p.current(o)
        && p.encoded.len() <= 12_000_000
    {
        let raw = glib::base64_decode(&p.encoded);
        if let Some(mime) = mime(&raw) {
            let file = format!("ObjectReplacements/{path}");
            put(z, &file, raw)?;
            *manifest += &format!(
                r#"<manifest:file-entry manifest:full-path="{file}" manifest:media-type="{mime}"/>"#
            );
            replacement = format!(
                r#"<draw:image xlink:href="./{file}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#
            );
        }
    }
    Ok(replacement)
}

#[test]
fn padded_equation_uses_current_math() {
    let mut obj = Obj::new("text", 0., 0., 50., 20.);
    let formula = format!(
        r#"<math xmlns="{MATH}"><semantics><mrow><mspace width="0.5em"/><mi>x</mi><mspace width="0.5em"/></mrow><annotation>old</annotation></semantics></math>"#
    );
    read(&formula, &mut obj).unwrap();
    assert_eq!(obj.text, "x");
    let edited = formula.replace("<mi>x</mi>", "<mi>b</mi><mo>=</mo><mn>27</mn>");
    read(&edited, &mut obj).unwrap();
    assert_eq!(obj.text, "b=27");
    assert!(read(&formula.replacen("0.5em", "2em", 1), &mut obj).is_none());
}
#[test]
fn scaled_padding_preserves_the_edited_formula_only() {
    let mut obj = Obj::new("text", 0., 0., 50., 20.);
    let formula = format!(
        r#"<math xmlns="{MATH}"><semantics><mstyle mathsize="101%"><mrow><mspace width="0.5em"/><mi>b</mi><mo>=</mo><mn>27</mn><mspace width="0.5em"/></mrow></mstyle><annotation encoding="StarMath 5.0">stale</annotation></semantics></math>"#
    );
    read(&formula, &mut obj).unwrap();
    assert_eq!(obj.text, "b=27");
    for other in [
        formula.replace("101%", "120%"),
        formula.replace("<mspace width=\"0.5em\"/>", ""),
        formula.replace("</mstyle>", "<mi>z</mi></mstyle>"),
    ] {
        assert!(read(&other, &mut obj).is_none());
    }
}
#[test]
fn editable_objects() {
    let mut d = Deck::default();
    let mut o = Obj::new("text", 12., 14., 230., 80.);
    o.odp_embedded = Some("formula".into());
    o.text = "a=3".into();
    let mut t = o.clone();
    t.odp_embedded = Some("text".into());
    t.text = "A & B".into();
    t.size = 24.;
    o.odp_preview = Some(Preview {
        text: o.text.clone(),
        kind: "formula".into(),
        size: o.size,
        italic: o.italic,
        link: None,
        math_padding: true,
        icon: false,
        encoded: Arc::new(glib::base64_encode(b"VCLMTFsample").into()),
    });
    d.slides[0].objects = vec![o, t];
    let path = std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()));
    for expected in ["a=3", "b=27"] {
        let mut writer = ZipWriter::new(Cursor::new(vec![]));
        super::odp(&d, &mut writer, FormulaMode::InlineEditable).unwrap();
        let bytes = writer.finish().unwrap().into_inner();
        fs::write(&path, &bytes).unwrap();
        let mut z = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let part = xml(&mut z, "content.xml").unwrap();
        assert!(part.contains(r#"presentation:placeholder="true"><draw:object><math "#));
        assert!(part.contains("</draw:object><draw:image"));
        assert_eq!(part.contains("ObjectReplacements/"), expected == "a=3");
        let spaces = if expected == "a=3" { 2 } else { 0 };
        assert_eq!(part.matches("<mspace ").count(), spaces);
        assert_eq!(
            part.matches(r#"<mstyle mathsize="101%">"#).count(),
            spaces / 2
        );
        let reopened = super::read(&path).unwrap();
        assert_eq!(part.contains(EQUALITY_STYLE), expected == "a=3");
        let restored = &reopened.slides[0].objects[0];
        assert_eq!(restored.text, expected);
        let original = &d.slides[0].objects[0];
        assert!((restored.x - original.x).abs() < 1e-6);
        assert!((restored.y - original.y).abs() < 1e-6);
        assert!((restored.w - original.w).abs() < 1e-6);
        let mut second = ZipWriter::new(Cursor::new(vec![]));
        super::odp(&reopened, &mut second, FormulaMode::InlineEditable).unwrap();
        let mut z = ZipArchive::new(second.finish().unwrap()).unwrap();
        assert_eq!(
            xml(&mut z, "content.xml")
                .unwrap()
                .matches("<mspace ")
                .count(),
            spaces
        );
        let inline = super::hybrid_profile(&d, true).unwrap();
        fs::write(&path, &inline).unwrap();
        let mut z = ZipArchive::new(Cursor::new(inline)).unwrap();
        let content = xml(&mut z, "content.xml").unwrap();
        assert_eq!(
            content.find("<draw:image").unwrap() < content.find("<draw:object>").unwrap(),
            expected == "a=3"
        );
        let restored = super::read(&path).unwrap();
        assert_eq!(restored.slides[0].objects[0].text, expected);
        assert_eq!(
            restored.slides[0].objects[0].odp_preview.is_some(),
            expected == "a=3"
        );
        let portable = super::encode(&d, true).unwrap();
        fs::write(&path, &portable).unwrap();
        let mut ordinary = ZipArchive::new(Cursor::new(portable)).unwrap();
        let content = xml(&mut ordinary, "content.xml").unwrap();
        assert!(content.contains(r#"<draw:object xlink:href="./Embeddeds0_0""#));
        assert!(!content.contains("presentation:placeholder"));
        let part = xml(&mut ordinary, "Embeddeds0_0/content.xml").unwrap();
        assert!(part.contains("<math ") && !part.contains("StarMath"));
        assert!(
            ordinary
                .index_for_name("Pictures/Embeddeds0_0.svg")
                .is_none()
        );
        assert_eq!(
            ordinary
                .index_for_name("ObjectReplacements/Embeddeds0_0")
                .is_some(),
            expected == "a=3"
        );
        let reopened = super::read(&path).unwrap();
        let equation = &reopened.slides[0].objects[0];
        assert_eq!(equation.text, expected);
        assert_eq!(equation.odp_preview.is_some(), expected == "a=3");
        fs::write(&path, super::hybrid_profile(&d, false).unwrap()).unwrap();
        let mut zip = ZipArchive::new(Cursor::new(fs::read(&path).unwrap())).unwrap();
        let formula = xml(&mut zip, "Embeddeds0_0/content.xml").unwrap();
        assert!(formula.contains(&format!(">{expected}</annotation>")));
        assert!(formula.contains(r#"<mo stretchy="false">=</mo>"#));
        d = super::read(&path).unwrap();
        let objects = &mut d.slides[0].objects;
        assert_eq!(objects[0].text, expected);
        assert_eq!(objects[1].text, "A & B");
        assert_eq!(objects[1].size, 24.);
        assert_eq!(objects[0].odp_preview.is_some(), expected == "a=3");
        objects[0].text = "b=27".into();
    }
    fs::remove_file(path).unwrap();
}

// Cached Impress artwork belongs to the unedited object only. Preserve
// inert image data separately from the reconstructed, editable subdocument.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Preview {
    text: String,
    kind: String,
    size: f64,
    italic: bool,
    encoded: Arc<String>,
    #[serde(default)]
    math_padding: bool,
    #[serde(default)]
    icon: bool,
    #[serde(default)]
    link: Option<(String, bool)>,
}
impl Preview {
    fn current(&self, o: &Obj) -> bool {
        self.text == o.text
            && Some(&self.kind) == o.odp_embedded.as_ref()
            && self.size == o.size
            && self.italic == o.italic
    }
}
fn mime(raw: &[u8]) -> Option<&'static str> {
    if raw.starts_with(b"BM") {
        Some("image/bmp")
    } else if raw.starts_with(b"VCLMTF") {
        Some("application/x-openoffice-gdimetafile")
    } else if raw.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if raw.starts_with(&[255, 216, 255]) {
        Some("image/jpeg")
    } else {
        None
    }
}
pub(super) fn preview(z: &mut Z, n: N, o: &Obj) -> Option<Preview> {
    let image = n.children().find(|x| x.has_tag_name("image"))?;
    let href = attr(image, "href");
    let path = href.strip_prefix("./").unwrap_or(href);
    if !path.starts_with("ObjectReplacements/") || path.contains("..") {
        return None;
    }
    let mut raw = vec![];
    z.by_name(path)
        .ok()?
        .take(8_000_001)
        .read_to_end(&mut raw)
        .ok()?;
    if raw.len() > 8_000_000 {
        return None;
    }
    mime(&raw)?;
    let math_padding = o.odp_embedded.as_deref() == Some("formula")
        && n.children()
            .find(|v| v.has_tag_name("object"))
            .is_some_and(|obj| {
                let dir = attr(obj, "href")
                    .trim_start_matches("./")
                    .trim_end_matches('/');
                if dir.is_empty() {
                    obj.descendants().any(|v| padded_body(v).is_some())
                } else {
                    xml(z, &format!("{dir}/settings.xml")).is_ok_and(|s| default_math_margins(&s))
                        || xml(z, &format!("{dir}/content.xml")).ok().is_some_and(|s| {
                            Document::parse(&s)
                                .is_ok_and(|d| d.descendants().any(|v| padded_body(v).is_some()))
                        })
                }
            });
    Some(Preview {
        text: o.text.clone(),
        kind: o.odp_embedded.clone()?,
        size: o.size,
        italic: o.italic,
        link: None,
        math_padding,
        icon: false,
        encoded: Arc::new(glib::base64_encode(&raw).into()),
    })
}

// Icons display the cached bitmap in the editor. Keep the sanitized
// subdocument only while the image still represents that object.
pub(super) fn as_icon(o: &mut Obj) -> bool {
    let Some(p) = o.odp_preview.as_mut() else {
        return false;
    };
    p.icon = true;
    o.kind = "image".into();
    o.data = p.encoded.clone();
    o.text.clear();
    true
}
pub(super) fn icon_source(o: &Obj) -> Option<Obj> {
    let p = o.odp_preview.as_ref()?;
    if !p.icon || o.kind != "image" || o.data != p.encoded || o.crop != 1. || o.oval || o.framed {
        return None;
    }
    let mut source = o.clone();
    source.kind = "text".into();
    source.text = p.text.clone();
    source.odp_embedded = Some(p.kind.clone());
    source.size = p.size;
    source.italic = p.italic;
    Some(source)
}

// Resolve only the package-local preview. The original URI remains metadata,
// even when the presentation moves or the referenced document is offline.
fn external(href: &str) -> bool {
    if href.is_empty()
        || href.len() > 4096
        || href.starts_with('/')
        || href.contains('\\')
        || href.chars().any(char::is_control)
    {
        return false;
    }
    if let Some(url) = href.strip_prefix("https://") {
        let host = url.split('/').next().unwrap_or("");
        return !host.is_empty() && !host.contains('@') && !host.contains(' ');
    }
    !href.contains(':')
        && !href.starts_with('#')
        && (href.starts_with("../")
            || href.rsplit_once('.').is_some_and(|(_, ext)| {
                matches!(
                    ext.to_ascii_lowercase().as_str(),
                    "odt" | "ods" | "odp" | "docx" | "xlsx" | "pptx"
                )
            }))
}
pub(super) fn linked(z: &mut Z, n: N, obj: N, o: &mut Obj) -> bool {
    let href = attr(obj, "href");
    if !external(href)
        || z.index_for_name(&format!("{}/content.xml", href.trim_start_matches("./")))
            .is_some()
    {
        return false;
    }
    let mut source = o.clone();
    source.odp_embedded = Some("linked".into());
    let Some(mut p) = preview(z, n, &source) else {
        return false;
    };
    p.link = Some((href.to_owned(), obj.has_tag_name("object-ole")));
    o.kind = "image".into();
    o.data = p.encoded.clone();
    o.odp_preview = Some(p);
    true
}
pub(super) fn write_link(
    z: &mut Archive,
    manifest: &mut String,
    id: &str,
    o: &Obj,
) -> Res<Option<String>> {
    let Some(p) = &o.odp_preview else {
        return Ok(None);
    };
    let Some((href, ole)) = &p.link else {
        return Ok(None);
    };
    if !external(href)
        || o.kind != "image"
        || o.data != p.encoded
        || o.crop != 1.
        || o.oval
        || o.framed
        || o.data.len() > 12_000_000
    {
        return Ok(None);
    }
    let raw = glib::base64_decode(&o.data);
    let Some(ty) = mime(&raw) else {
        return Ok(None);
    };
    let path = format!("ObjectReplacements/Linked{id}");
    put(z, &path, raw)?;
    *manifest += &format!(
        r#"<manifest:file-entry manifest:full-path="{path}" manifest:media-type="{ty}"/>"#
    );
    let tag = if *ole { "object-ole" } else { "object" };
    Ok(Some(format!(
        r#"<draw:{tag} xlink:href="{}" xlink:type="simple" xlink:show="embed"/><draw:image xlink:href="./{path}" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/>"#,
        esc(href)
    )))
}
#[test]
fn offline_link() {
    for href in [
        "file:///etc/hosts",
        "javascript:alert(1)",
        "//host/share",
        "https://user@host/a.odt",
        "./Object 1",
    ] {
        assert!(!external(href));
    }
    for href in ["../source.ods", "https://example.invalid/a.odt?v=1&x=2"] {
        let mut d = Deck::default();
        let mut o = Obj::new("image", 1., 2., 100., 100.);
        o.data = Arc::new(glib::base64_encode(b"VCLMTFsample").into());
        o.odp_preview = Some(Preview {
            text: String::new(),
            kind: "linked".into(),
            size: o.size,
            italic: false,
            math_padding: false,
            icon: false,
            encoded: o.data.clone(),
            link: Some((href.into(), false)),
        });
        d.slides[0].objects = vec![o];
        let path = std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()));
        super::write(&d, &path, true).unwrap();
        let copy = super::read(&path).unwrap();
        assert_eq!(
            copy.slides[0].objects[0]
                .odp_preview
                .as_ref()
                .unwrap()
                .link
                .as_ref()
                .unwrap()
                .0,
            href
        );
        fs::remove_file(path).unwrap();
    }
}

#[test]
fn inline_math_uses_presentation_not_annotation() {
    let doc=Document::parse(r#"<object><math xmlns="http://www.w3.org/1998/Math/MathML"><semantics><mi mathvariant="italic">test</mi><annotation encoding="StarMath 5.0">obsolete</annotation></semantics></math></object>"#).unwrap();
    let mut o = Obj::new("text", 0., 0., 30., 30.);
    read_node(doc.root_element().first_element_child().unwrap(), &mut o).unwrap();
    assert_eq!(o.text, "test");
    assert!(o.italic);
}

#[test]
fn hybrid_equation_roundtrip() {
    let mut d = Deck::default();
    let mut o = Obj::new("text", 12., 14., 230., 80.);
    o.odp_embedded = Some("formula".into());
    o.text = r"x=\frac{\sqrt{9}}{\sup{a}{2}}".into();
    d.slides[0].objects = vec![o];
    let path = std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()));
    for denominator in ["a", "b"] {
        let input = format!(r"x=\frac{{\sqrt{{9}}}}{{\sup{{{denominator}}}{{2}}}}");
        d.slides[0].objects[0].text = input.clone();
        let bytes = super::hybrid(&d).unwrap();
        fs::write(&path, &bytes).unwrap();
        if let Some(dir) = std::env::var_os("HELION_PRINT") {
            fs::write(
                std::path::Path::new(&dir).join("structure.odp"),
                super::print_odp(&d).unwrap(),
            )
            .unwrap();
        }
        if let Some(dir) = std::env::var_os("HELION_INTEROP") {
            fs::write(std::path::Path::new(&dir).join("structure.odp"), &bytes).unwrap();
        }
        let mut z = ZipArchive::new(Cursor::new(bytes)).unwrap();
        assert!(z.index_for_name("Embeddeds0_0/content.xml").is_none());
        assert!(
            !xml(&mut z, "META-INF/manifest.xml")
                .unwrap()
                .contains("opendocument.formula")
        );
        let part = xml(&mut z, "content.xml").unwrap();
        assert!(part.contains(r#"presentation:placeholder="true"><draw:object><math "#));
        assert!(part.contains("</draw:object><draw:image "));
        assert!(!part.contains("StarMath"));
        let svg = xml(&mut z, "Pictures/Embeddeds0_0.svg").unwrap();
        assert!(svg.contains(&format!(">{denominator}</text>")));
        assert!(Document::parse(&svg).is_ok());
        assert!(!part.contains("</mrow><mfrac>"));
        assert!(part.contains("<mfrac>") && part.contains("<msqrt>") && part.contains("<msup>"));
        d = super::read(&path).unwrap();
        assert_eq!(d.slides[0].objects[0].text, input);
    }
    fs::remove_file(path).unwrap();
    assert!(presentation(r"\frac{1}{", false, 0).is_none());
    assert!(presentation(r"\sqrt{<bad/>}", false, 0).is_none());
}

#[test]
fn hybrid_matrix_and_limits() {
    let mut deck = Deck::default();
    deck.slides[0].objects.clear();
    for (i, expr) in [
        r"A=\matrix{1,\frac{1}{2};\sqrt{3},\subsup{x}{i}{2}}",
        r"\limits{∑}{i=1}{n}\sub{a}{i}=\frac{n}{2}",
    ]
    .iter()
    .enumerate()
    {
        let mut o = Obj::new("text", 110., 90. + 270. * i as f64, 540., 190.);
        o.odp_embedded = Some("formula".into());
        o.text = expr.to_string();
        deck.slides[0].objects.push(o);
    }
    let path = std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()));
    for _ in 0..2 {
        let bytes = super::hybrid(&deck).unwrap();
        if let Some(dir) = std::env::var_os("HELION_PRINT") {
            fs::write(
                std::path::Path::new(&dir).join("matrix.odp"),
                super::print_odp(&deck).unwrap(),
            )
            .unwrap();
        }
        if let Some(dir) = std::env::var_os("HELION_INTEROP") {
            fs::write(std::path::Path::new(&dir).join("matrix.odp"), &bytes).unwrap();
        }
        fs::write(&path, bytes).unwrap();
        let next = super::read(&path).unwrap();
        assert_eq!(next.slides[0].objects.len(), 2);
        for (old, new) in deck.slides[0].objects.iter().zip(&next.slides[0].objects) {
            assert_eq!(old.text, new.text);
            assert_eq!(new.odp_embedded.as_deref(), Some("formula"));
        }
        deck = next;
    }
    fs::remove_file(path).unwrap();
    for bad in [
        r"\matrix{1,2;3}",
        r"\matrix{1,,2}",
        r"\matrix{}",
        r"\limits{∑}{i}",
    ] {
        assert!(presentation(bad, false, 0).is_none());
    }
}

#[test]
fn hybrid_merged_matrix() {
    let expr = r"\matrix{\span{2}{1}{x},\span{1}{2}{\frac{a}{b}};c,d}";
    let mut deck = Deck::default();
    let mut obj = Obj::new("text", 120., 120., 560., 240.);
    obj.odp_embedded = Some("formula".into());
    obj.text = expr.into();
    deck.slides[0].objects = vec![obj];
    let path = std::env::temp_dir().join(format!("{}.odp", glib::uuid_string_random()));
    for _ in 0..2 {
        let fitted = fit_print_matrix(&deck.slides[0].objects[0]).unwrap();
        assert!((265.0..280.0).contains(&fitted.w));
        assert!((fitted.x + fitted.w / 2. - 400.).abs() < 1e-6);
        assert!(fit_print_matrix(&fitted).is_none());
        let ordinary = super::encode(&deck, true).unwrap();
        if let Some(dir) = std::env::var_os("HELION_ORDINARY") {
            fs::write(std::path::Path::new(&dir).join("merged.odp"), &ordinary).unwrap();
        }
        fs::write(&path, ordinary).unwrap();
        assert_eq!(super::read(&path).unwrap().slides[0].objects[0].text, expr);
        let print = super::print_odp(&deck).unwrap();
        let mut z = ZipArchive::new(Cursor::new(&print)).unwrap();
        let content = xml(&mut z, "content.xml").unwrap();
        assert!(
            content.contains(r#"<draw:object xlink:href="./Embeddeds0_0""#)
                && content.contains("/><draw:image ")
        );
        let part = xml(&mut z, "Embeddeds0_0/content.xml").unwrap();
        assert_eq!(part.matches("<mtd>").count(), 15);
        assert!(!part.contains("StarMath"));
        let mut changed = deck.slides[0].objects[0].clone();
        read(&part.replace(">x<", ">z<"), &mut changed).unwrap();
        assert!(changed.text.contains('z') && !changed.text.contains(r"\span"));
        fs::write(&path, &print).unwrap();
        assert_eq!(super::read(&path).unwrap().slides[0].objects[0].text, expr);
        if let Some(dir) = std::env::var_os("HELION_PRINT") {
            fs::write(std::path::Path::new(&dir).join("merged.odp"), print).unwrap();
        }
        let bytes = super::hybrid(&deck).unwrap();
        if let Some(dir) = std::env::var_os("HELION_INTEROP") {
            fs::write(std::path::Path::new(&dir).join("merged.odp"), &bytes).unwrap();
        }
        fs::write(&path, bytes).unwrap();
        deck = super::read(&path).unwrap();
        assert_eq!(deck.slides[0].objects[0].text, expr);
    }
    fs::remove_file(path).unwrap();
    assert!(presentation(r"\matrix{\span{2}{2}{\matrix{1;2}};}", false, 0).is_some());
    for bad in [
        r"\matrix{\span{0}{1}{a}}",
        r"\matrix{\span{2}{1}{a}}",
        r"\matrix{\span{1}{65}{a}}",
        r"\matrix{1,\span{2}{1}{2},3;\span{1}{2}{4},5}",
    ] {
        assert!(presentation(bad, false, 0).is_none());
    }
}

#[test]
fn merged_matrix_print_centres() {
    let xml = presentation(
        r"\matrix{\span{2}{1}{x},\span{1}{2}{\frac{a}{b}};c,d}",
        false,
        0,
    )
    .unwrap();
    assert_eq!(
        print_matrix(&xml).unwrap(),
        "matrix { {} # {} # {} # {{a} over {b}} # {} ## x # {} # {} # {} # {} ## {} # {} # c # {} # d }"
    );
    assert!(print_matrix(&presentation(r"\matrix{1,2;3,4}", false, 0).unwrap()).is_none());
}

#[test]
fn impress_matrix_preserves_spacers_after_save() {
    let formula = r"\matrix{\empty,\frac{a}{b},\empty;x,\empty,\empty;\empty,c,d}";
    let tokens = presentation(formula, false, 0).unwrap();
    let xml = format!(r#"<math xmlns="{MATH}">{tokens}</math>"#);
    let mut obj = Obj::new("text", 0., 0., 120., 60.);
    read(&xml, &mut obj).unwrap();
    assert_eq!(obj.text, formula);
    assert_eq!(presentation(&obj.text, false, 0).unwrap(), tokens);
    assert!(read(&xml.replace("<mrow/>", "<mrow><unknown/></mrow>"), &mut obj).is_none());
}
