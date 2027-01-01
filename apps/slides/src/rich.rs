use super::*;
use serde::{Deserialize, Serialize};

// GTK text offsets count Unicode scalar values, not UTF-8 bytes.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Style {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub size: Option<f64>,
    pub ink: Option<String>,
    pub font: Option<String>,
    pub highlight: String,
    pub link: String,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub start: usize,
    pub end: usize,
    pub style: Style,
}
#[derive(Default, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Para {
    pub list: usize,
    pub level: usize,
}

pub fn url(s: &str) -> bool {
    (s.starts_with("https://") || s.starts_with("http://"))
        && s.split_once("://").is_some_and(|(_, r)| !r.is_empty())
        && !s
            .chars()
            .any(|c| c.is_control() || c.is_whitespace() || matches!(c, '\'' | '\\' | '"'))
}
fn push(v: &mut Vec<Run>, start: usize, end: usize, style: Style) {
    if end <= start || style == Style::default() {
        return;
    }
    if let Some(last) = v.last_mut()
        && last.end == start
        && last.style == style
    {
        last.end = end
    } else {
        v.push(Run { start, end, style })
    }
}
impl Obj {
    pub fn style_at(&self, at: usize) -> Style {
        self.runs
            .iter()
            .find(|r| r.start <= at && at < r.end)
            .map(|r| r.style.clone())
            .unwrap_or_default()
    }
    pub fn para(&self, n: usize) -> Para {
        self.paras.get(n).copied().unwrap_or(Para {
            list: self.list,
            level: 0,
        })
    }
    pub fn bullet(&self, level: usize) -> char {
        self.odp_bullets
            .as_ref()
            .and_then(|b| b.get(level))
            .copied()
            .flatten()
            .filter(|c| !c.is_control())
            .unwrap_or(['•', '◦', '▪'][level % 3])
    }
    pub fn prefixes(&self) -> Vec<String> {
        let mut counts = [0; 9];
        self.text
            .split('\n')
            .enumerate()
            .map(|(i, _)| {
                let p = self.para(i);
                let n = p.level.min(8);
                counts[n + 1..].fill(0);
                if p.list != 2 {
                    counts[n] = 0
                }
                match p.list {
                    1 => self.bullet(n).to_string(),
                    2 => {
                        counts[n] += 1;
                        if let Some(num) = self.odp_numbers.as_ref().and_then(|m| m[n].as_ref()) {
                            format!("{}{}{}", num.prefix, counts[n], num.suffix)
                        } else {
                            format!("{}.", counts[n])
                        }
                    }
                    _ => String::new(),
                }
            })
            .collect()
    }
    pub fn segments(&self, a: usize, b: usize) -> Vec<(usize, usize, Style)> {
        let mut cursor = a;
        let mut out = vec![];
        for r in &self.runs {
            if r.start >= b {
                break;
            }
            if r.end <= cursor {
                continue;
            }
            if cursor < r.start {
                out.push((cursor, r.start, Style::default()))
            }
            out.push((cursor.max(r.start), r.end.min(b), r.style.clone()));
            cursor = r.end;
        }
        if cursor < b {
            out.push((cursor, b, Style::default()))
        }
        out
    }
    pub fn format_range(&mut self, a: usize, b: usize, edit: impl Fn(&mut Style)) {
        let mut runs = vec![];
        for (x, y, style) in self.segments(0, self.text.chars().count()) {
            if x >= b || y <= a {
                push(&mut runs, x, y, style);
                continue;
            }
            push(&mut runs, x, a, style.clone());
            let mut new = style.clone();
            edit(&mut new);
            push(&mut runs, x.max(a), y.min(b), new);
            push(&mut runs, b, y, style)
        }
        self.runs = runs
    }
    pub fn splice(&mut self, a: usize, b: usize, insert: &str) {
        let at = |n| {
            self.text
                .char_indices()
                .nth(n)
                .map_or(self.text.len(), |v| v.0)
        };
        let (start, end) = (at(a), at(b));
        let count = insert.chars().count();
        let mut runs = vec![];
        for r in &self.runs {
            push(&mut runs, r.start, r.end.min(a), r.style.clone())
        }
        push(&mut runs, a, a + count, self.style_at(a.saturating_sub(1)));
        for r in &self.runs {
            if r.end > b {
                push(
                    &mut runs,
                    r.start.max(b) - b + a + count,
                    r.end - b + a + count,
                    r.style.clone(),
                )
            }
        }
        self.runs = runs;
        if !self.paragraph_margins.is_empty() {
            self.paragraph_margins
                .resize(self.text.split('\n').count(), [0.; 2]);
            let row = self.text[..start].matches('\n').count();
            let margin = self.paragraph_margins[row];
            self.paragraph_margins.splice(
                row + 1..row + 1 + self.text[start..end].matches('\n').count(),
                std::iter::repeat_n(margin, insert.matches('\n').count()),
            );
        }
        if !self.paras.is_empty() {
            self.paras.resize(
                self.text.split('\n').count(),
                Para {
                    list: self.list,
                    level: 0,
                },
            );
            let row = self.text[..start].matches('\n').count();
            let after = row + 1;
            let p = self.para(row);
            self.paras.splice(
                after..after + self.text[start..end].matches('\n').count(),
                std::iter::repeat_n(p, insert.matches('\n').count()),
            );
        }
        self.text.replace_range(start..end, insert)
    }
}
#[test]
fn unicode_and_paragraphs() {
    let mut o = Obj::text("Qué 🍊\nDos", 0., 0., 200., 60., 20., false);
    o.format_range(2, 5, |s| s.bold = Some(true));
    o.format_range(4, 5, |s| s.link = "https://example.org".into());
    o.paras = vec![Para { list: 2, level: 0 }, Para { list: 1, level: 1 }];
    o.splice(0, 0, "¿");
    assert_eq!(o.style_at(5).bold, Some(true));
    assert!(url(&o.style_at(5).link));
    o.splice(3, 5, "");
    assert!(url(&o.style_at(3).link));
    o.splice(4, 4, "\nOtro");
    assert_eq!(o.prefixes(), ["1.", "2.", "◦"]);
    assert!(!url("file:///tmp/test"));
}
