use super::*;

impl Spec {
    fn grow(&mut self, m: &Book, s: u32) -> Res<()> {
        let b = self.data;
        let width = b.right - b.left + 1;
        let stop = m
            .settings(s)
            .and_then(|v| v.pivot.as_ref())
            .filter(|p| {
                p.offset.0 >= b.bottom && p.offset.1 < b.right && p.offset.1 + p.width >= b.left
            })
            .map_or(ROWS, |p| p.offset.0);
        while self.data.bottom < stop {
            let next = self.data.bottom + 1;
            let mut occupied = false;
            for c in b.left..=b.right {
                if !m.get_cell_content(s, next, c)?.trim().is_empty() {
                    occupied = true;
                    break;
                }
            }
            if !occupied {
                break;
            }
            check(&area(s, b.top, b.left, next - b.top + 1, width))?;
            self.data.bottom = next;
        }
        Ok(())
    }
}

// Fold changes to dependent reports into the originating edit's undo step.
// Preflight the entire batch before touching any report. Never undo user input.
pub(crate) fn appended(m: &mut Book, edits: usize) -> Res<usize> {
    let mut jobs = Vec::new();
    let active = m.get_selected_sheet();
    for target in 0..m.get_model().workbook.worksheets.len() as u32 {
        let Some(p) = m.settings(target).and_then(|d| d.pivot.as_ref()) else {
            continue;
        };
        if p.fixed_range {
            continue;
        }
        let s = p.sheet(m)?;
        let b = p.data;
        let changed = |r| m.edited_values_in(&area(s, r, b.left, 1, b.right - b.left + 1), edits);
        let append = b.bottom < ROWS && changed(b.bottom + 1);
        if !append
            && !p.appended_from.is_some_and(|first| {
                m.edited_values_in(
                    &area(s, first, b.left, b.bottom - first + 1, b.right - b.left + 1),
                    edits,
                )
            })
        {
            continue;
        }
        let mut draft = p.clone();
        if append {
            draft.grow(m, s)?;
        }
        if p.appended_from.is_none() && b.bottom == draft.data.bottom {
            continue;
        }
        draft.appended_from.get_or_insert(b.bottom + 1);
        jobs.push((target, draft));
    }
    let mut ops = 0;
    for (s, p) in &jobs {
        publish_one(m, p.clone(), Some(*s), &mut ops, true)?;
    }
    let mut backups = vec![];
    for (s, p) in jobs {
        backups.push((s, m.settings(s).unwrap().clone()));
        let result = m
            .set_selected_sheet(s)
            .and_then(|_| publish_one(m, p, Some(s), &mut ops, false));
        m.set_selected_sheet(active)?;
        if let Err(e) = result {
            for _ in 0..ops {
                m.undo()?;
            }
            for (i, prior) in backups {
                *m.settings_mut(i) = prior;
            }
            m.set_selected_sheet(active)?;
            return Err(e);
        }
    }
    Ok(ops)
}

#[test]
fn append_and_undo() {
    let mut m = crate::book::spanish_orders().unwrap();
    let p = Spec::new(&m, 0, Block::from(&area(0, 1, 1, 9, 7)));
    let a = publish(&mut m, p.clone(), None).unwrap();
    let mut fixed = p.clone();
    fixed.fixed_range = true;
    let other = publish(&mut m, fixed, None).unwrap();
    m.set_selected_sheet(0).unwrap();
    let last = |m: &Book, s| m.settings(s).unwrap().pivot.as_ref().unwrap().data.bottom;
    m.set_user_input(0, 13, 1, "Otra tabla").unwrap();
    m.record(1);
    assert_eq!(last(&m, a), 9);
    paste(
        &mut m,
        0,
        10,
        1,
        "P-109\tCentro\tSilla\t2\t40\t80\tListo\nP-110\tCentro\tSilla\t2\t20\t40\tListo",
        9,
    )
    .unwrap();
    m.record(1);
    assert_eq!(m.get_selected_sheet(), 0);
    assert_eq!((last(&m, a), last(&m, other)), (11, 9));
    assert_eq!(m.get_cell_content(a, 5, 2).unwrap(), "3380");
    m.travel(true).unwrap();
    assert_eq!(last(&m, a), 9);
    assert_eq!(m.get_cell_content(0, 10, 1).unwrap(), "");
    m.travel(false).unwrap();
    assert_eq!(last(&m, a), 11);
    m.set_user_input(0, 11, 6, "60").unwrap();
    m.record(1);
    assert_eq!(m.get_cell_content(a, 5, 2).unwrap(), "3400");
    m.set_user_input(0, 10, 6, "90").unwrap();
    m.record(1);
    assert_eq!(m.get_cell_content(a, 5, 2).unwrap(), "3410");
    let copy = decode(&encode(&m).unwrap()).unwrap();
    assert_eq!((last(&copy, a), last(&copy, other)), (11, 9));
}

#[test]
fn blocked_growth_preserves_source_and_all_reports() {
    let mut m = crate::book::spanish_orders().unwrap();
    let p = Spec::new(&m, 0, Block::from(&area(0, 1, 1, 9, 7)));
    let first = publish(&mut m, p.clone(), None).unwrap();
    let second = publish(&mut m, p, None).unwrap();
    m.set_user_input(second, 6, 1, "Reserva").unwrap();
    m.record(1);
    m.set_selected_sheet(0).unwrap();
    paste(&mut m, 0, 10, 1, "P-109\tEste\tSilla\t2\t40\t80\tListo", 9).unwrap();
    m.record(1);
    assert!(m.pivot_warning.is_some());
    assert_eq!(m.get_cell_content(second, 6, 1).unwrap(), "Reserva");
    assert_eq!(m.get_cell_content(0, 10, 1).unwrap(), "P-109");
    for sheet in [first, second] {
        assert_eq!(
            m.settings(sheet)
                .unwrap()
                .pivot
                .as_ref()
                .unwrap()
                .data
                .bottom,
            9
        );
        assert_eq!(m.get_cell_content(sheet, 5, 2).unwrap(), "3260");
    }
    m.travel(true).unwrap();
    assert_eq!(m.get_cell_content(0, 10, 1).unwrap(), "");
}
