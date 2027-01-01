use super::*;

// Physical cache records point at the original dates. Virtual fields have
// no record column. Their items index the date ranges, including both caps.
pub(super) struct Calendar {
    first: usize,
    mode: usize,
    start: String,
    end: String,
    year: i32,
    last: i32,
}
impl Calendar {
    pub fn new(f: &Field, first: usize, mode: usize) -> Option<Self> {
        let start = f.indices.first_key_value()?.0.strip_prefix('d')?.to_owned();
        let end = f.indices.last_key_value()?.0.strip_prefix('d')?.to_owned();
        Some(Self {
            first,
            mode,
            year: start[..4].parse().ok()?,
            last: end[..4].parse().ok()?,
            start,
            end,
        })
    }
    pub fn base(&self) -> String {
        format!(r#"<fieldGroup par="{}"/>"#, self.first)
    }
    pub fn fields(&self) -> String {
        let mut out = format!(r#"<field x="{}"/>"#, self.first);
        if self.mode != 2 {
            out += &format!(r#"<field x="{}"/>"#, self.first + 1);
        }
        out
    }
    pub fn indices(&self, label: &str) -> String {
        let year = label
            .get(..4)
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(self.year);
        let mut out = format!(
            r#"<x v="{}"/>"#,
            (year - self.year + 1).clamp(0, self.last - self.year + 2)
        );
        if self.mode != 2 {
            let period = label
                .get(if self.mode == 3 { 6.. } else { 5.. })
                .and_then(|v| v.parse::<usize>().ok())
                .unwrap_or(0);
            out += &format!(r#"<x v="{period}"/>"#);
        }
        out
    }
    pub fn append(
        &self,
        base: usize,
        row: bool,
        cache: &mut String,
        table: &mut String,
        names: &mut BTreeSet<String>,
    ) {
        for mode in [2, self.mode]
            .into_iter()
            .take(if self.mode == 2 { 1 } else { 2 })
        {
            let (unit, values) = match mode {
                2 => (
                    "years",
                    (self.year..=self.last)
                        .map(|v| v.to_string())
                        .collect::<Vec<_>>(),
                ),
                3 => ("quarters", (1..=4).map(|v| format!("T{v}")).collect()),
                _ => ("months", (1..=12).map(|v| format!("{v:02}")).collect()),
            };
            let mut name = format!("{} ({})", dates::MODES[mode], base + 1);
            while !names.insert(name.to_uppercase()) {
                name.push('_');
            }
            let axis = if row { "axisRow" } else { "axisCol" };
            let count = values.len() + 2;
            *cache += &format!(
                r#"<cacheField name="{name}" databaseField="0"><fieldGroup base="{base}"><rangePr groupBy="{unit}" autoStart="1" autoEnd="1" startDate="{}" endDate="{}"/><groupItems count="{count}"><s v="&lt;{}"/>"#,
                self.start,
                self.end,
                &self.start[..10]
            );
            for v in values {
                *cache += &format!(r#"<s v="{v}"/>"#);
            }
            *cache += &format!(
                r#"<s v="&gt;{}"/></groupItems></fieldGroup></cacheField>"#,
                &self.end[..10]
            );
            *table += &format!(
                r#"<pivotField axis="{axis}" defaultSubtotal="0" showAll="0"><items count="{count}">"#
            );
            for i in 0..count {
                *table += &format!(r#"<item x="{i}"/>"#);
            }
            *table += "</items></pivotField>";
        }
    }
}
