use super::*;
use gtk::{
    AccessibleTextGranularity as Unit, AccessibleTextRange as TextRange, subclass::prelude::*,
};
use unicode_segmentation::UnicodeSegmentation;

fn byte(s: &str, n: u32) -> usize {
    s.char_indices().nth(n as usize).map_or(s.len(), |p| p.0)
}
fn chars(s: &str, n: usize) -> u32 {
    s[..n].chars().count() as u32
}

mod imp {
    use super::*;
    #[derive(Default)]
    pub struct Canvas {
        pub(super) ui: RefCell<std::rc::Weak<Ui>>,
        pub(super) pages: RefCell<std::collections::HashMap<usize, gtk::gsk::RenderNode>>,
        pub(super) geometry: Cell<(i32, f64, bool, bool)>,
        pub doc: RefCell<Rc<Doc>>,
        pub cursor: Cell<u32>,
        pub anchor: Cell<u32>,
        pub lines: RefCell<Vec<usize>>,
        pub cell: RefCell<String>,
    }
    #[glib::object_subclass]
    impl ObjectSubclass for Canvas {
        const NAME: &'static str = "HelionDocumentCanvas";
        type Type = super::Canvas;
        type ParentType = DrawingArea;
        type Interfaces = (gtk::AccessibleText,);
        fn class_init(klass: &mut Self::Class) {
            klass.set_accessible_role(gtk::AccessibleRole::TextBox);
        }
    }
    impl ObjectImpl for Canvas {}
    impl WidgetImpl for Canvas {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            if let Some(u) = self.ui.borrow().upgrade() {
                let w = self.obj().width();
                let key = (w, u.scale(), u.ruler.get(), u.marks.get());
                let mut pages = self.pages.borrow_mut();
                if self.geometry.replace(key) != key {
                    pages.clear();
                }
                u.paint(snapshot, w, &mut pages);
            }
        }
    }
    impl DrawingAreaImpl for Canvas {}
    impl AccessibleTextImpl for Canvas {
        fn contents(&self, start: u32, end: u32) -> Option<glib::Bytes> {
            let d = self.doc.borrow();
            let s = &d.text;
            let a = byte(s, start);
            let b = byte(s, end).max(a);
            let mut bytes = s.as_bytes()[a..b].to_vec();
            bytes.push(0);
            Some(glib::Bytes::from_owned(bytes))
        }
        fn contents_at(&self, offset: u32, unit: Unit) -> Option<(u32, u32, glib::Bytes)> {
            let d = self.doc.borrow();
            let s = &d.text;
            let at = byte(s, offset);
            if at == s.len() {
                return None;
            }
            let (a, b) = match unit {
                Unit::Line => {
                    let lines = self.lines.borrow();
                    let i = lines.partition_point(|&start| start <= at);
                    (
                        *lines.get(i.checked_sub(1)?)?,
                        lines.get(i).copied().unwrap_or(s.len()),
                    )
                }
                Unit::Paragraph => {
                    let r = d.paragraph(at);
                    (r.start, (r.end + 1).min(s.len()))
                }
                Unit::Word | Unit::Sentence => {
                    let (start, t) = if unit == Unit::Word {
                        s.split_word_bound_indices()
                            .find(|(p, t)| p + t.len() > at)?
                    } else {
                        s.split_sentence_bound_indices()
                            .find(|(p, t)| p + t.len() > at)?
                    };
                    (start, start + t.len())
                }
                _ => (at, at + s[at..].chars().next()?.len_utf8()),
            };
            Some((
                chars(s, a),
                chars(s, b),
                glib::Bytes::from_owned(s.as_bytes()[a..b].to_vec()),
            ))
        }
        fn caret_position(&self) -> u32 {
            self.cursor.get()
        }
        fn selection(&self) -> Vec<TextRange> {
            let (a, b) = (self.cursor.get(), self.anchor.get());
            if a == b {
                vec![]
            } else {
                vec![TextRange::new(a.min(b) as usize, a.abs_diff(b) as usize)]
            }
        }
        fn default_attributes(&self) -> Vec<(glib::GString, glib::GString)> {
            vec![
                ("editable".into(), "true".into()),
                (
                    "language".into(),
                    self.doc.borrow().language.as_str().into(),
                ),
            ]
        }
        fn attributes(&self, _: u32) -> Vec<(TextRange, glib::GString, glib::GString)> {
            vec![]
        }
    }
}
glib::wrapper! {
    pub struct Canvas(ObjectSubclass<imp::Canvas>)
    @extends DrawingArea,gtk::Widget,
    @implements gtk::Accessible,gtk::AccessibleText,gtk::Buildable,gtk::ConstraintTarget;
}
impl Canvas {
    pub(super) fn bind_view(&self, u: &Rc<Ui>) {
        self.imp().ui.replace(Rc::downgrade(u));
        let adj = u.scroll.vadjustment();
        let area = self.downgrade();
        adj.connect_value_changed(move |_| {
            if let Some(a) = area.upgrade() {
                a.queue_draw();
            }
        });
        let area = self.downgrade();
        adj.connect_changed(move |_| {
            if let Some(a) = area.upgrade() {
                a.queue_draw();
            }
        });
    }
    pub(super) fn invalidate_pages(&self) {
        self.imp().pages.borrow_mut().clear();
    }

    pub fn sync_text(&self, e: &Editor) {
        use gtk::AccessibleTextContentChange::{Insert, Remove};
        use gtk::accessible::Property;
        let imp = self.imp();
        let s = &e.now;
        let text = &s.doc.text;
        let old = imp.doc.borrow().clone();
        if !Rc::ptr_eq(&old, &s.doc) {
            let a = &old.text;
            let equal = a
                .as_bytes()
                .as_chunks::<128>()
                .0
                .iter()
                .zip(text.as_bytes().as_chunks::<128>().0)
                .take_while(|(x, y)| x == y)
                .count()
                * 128;
            let start = a.floor_char_boundary(equal);
            let start = start
                + a[start..]
                    .chars()
                    .zip(text[start..].chars())
                    .take_while(|(x, y)| x == y)
                    .map(|(c, _)| c.len_utf8())
                    .sum::<usize>();
            let prefix = chars(a, start);
            let tail = a[start..]
                .chars()
                .rev()
                .zip(text[start..].chars().rev())
                .take_while(|(x, y)| x == y)
                .count() as u32;
            let end = a.chars().count() as u32 - tail;
            if end > prefix {
                self.update_contents(Remove, prefix, end)
            }
            imp.doc.replace(s.doc.clone());
            imp.lines
                .replace(e.book.lines.iter().map(|l| l.start).collect());
            let end = text.chars().count() as u32 - tail;
            if end > prefix {
                self.update_contents(Insert, prefix, end)
            }
        }
        let sel = s.selection();
        let (pos, anchor) = if s.pos < s.anchor {
            (sel.start, sel.end)
        } else {
            (sel.end, sel.start)
        };
        let cursor = chars(text, pos);
        let bound = if pos == anchor {
            cursor
        } else {
            chars(text, anchor)
        };
        let prev = imp.cursor.replace(cursor);
        let last = imp.anchor.replace(bound);
        if prev != cursor {
            self.update_caret_position()
        }
        if (prev != last || cursor != bound) && (prev, last) != (cursor, bound) {
            self.update_selection_bound()
        }
        let name = if let Some(g) = table::Grid::at(&s.doc, s.pos) {
            format!(
                "{} {}, {} {} · {}",
                tr("Fila"),
                g.i + 1,
                tr("Columna"),
                g.j + 1,
                &text[g.rows[g.i].cells[g.j].clone()]
            )
        } else {
            tr("Documento").into()
        };
        if *imp.cell.borrow() != name {
            self.update_property(&[Property::Label(&name), Property::MultiLine(true)]);
            if self.has_focus() {
                self.announce(&name, gtk::AccessibleAnnouncementPriority::Low)
            }
            imp.cell.replace(name);
        }
    }
}
