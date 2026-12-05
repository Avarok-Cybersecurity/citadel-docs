//! Two people resizing one table at once: the column widths and a row's height are single
//! property writes, so concurrent resizes converge, and a resize racing a column insert or delete
//! still leaves a valid table.

mod common;

use cdoc_edit::{Command, Editor, Selection};
use cdoc_model::{Length, RowHeight};
use common::ops::deliver;
use common::tables::{in_cell, set_widths, table, widths, with_table};
use common::{check, peer};

/// Two replicas of one table, synced.
fn pair() -> (Editor<'static>, Editor<'static>) {
    let a = with_table();
    let b = peer(&a, 2);
    (a, b)
}

fn exchange(a: &mut Editor<'_>, b: &mut Editor<'_>, from_a: Vec<u8>, from_b: Vec<u8>) {
    deliver(b, &mut vec![from_a]);
    deliver(a, &mut vec![from_b]);
    assert_eq!(a.model(), b.model(), "the replicas converge");
    check(a);
    check(b);
}

#[test]
fn two_people_resizing_the_same_column_at_once_converge_on_one_width() {
    let (mut a, mut b) = pair();
    let ua = set_widths(&mut a, &[5000, 4000, 4000]).unwrap();
    let ub = set_widths(&mut b, &[9000, 4000, 4000]).unwrap();
    exchange(&mut a, &mut b, ua, ub);
    assert!([[5000, 4000, 4000], [9000, 4000, 4000]].contains(&widths(&a).try_into().unwrap()));
}

#[test]
fn a_resize_and_a_column_change_made_at_once_converge_to_a_valid_table() {
    for insert in [true, false] {
        let (mut a, mut b) = pair();
        let ua = set_widths(&mut a, &[5000, 4000, 4000]).unwrap();
        b.apply(Command::SetSelection(Selection::caret(in_cell(
            &b, 0, 0, 1,
        ))))
        .unwrap();
        let change = if insert {
            Command::InsertColumnRight
        } else {
            Command::DeleteColumn
        };
        let ub = b.apply(change).unwrap().update;
        exchange(&mut a, &mut b, ua, ub);
        let t = table(&a, 0);
        let spans: Vec<u32> = t
            .rows
            .iter()
            .map(|r| r.cells.iter().map(|c| c.properties.col_span).sum())
            .collect();
        assert!(
            spans.iter().all(|&s| s as usize <= t.column_widths.len()),
            "insert {insert}: {spans:?} in {:?}",
            t.column_widths
        );
    }
}

#[test]
fn a_resize_reaches_a_peer_and_a_row_height_too() {
    let (mut a, mut b) = pair();
    let ua = set_widths(&mut a, &[3000, 3000, 7000]).unwrap();
    let at = in_cell(&b, 0, 0, 0);
    let height = Some(RowHeight::AtLeast {
        height: Length(3600),
    });
    let ub = b
        .apply(Command::SetRowHeight { at, row: 0, height })
        .unwrap()
        .update;
    exchange(&mut a, &mut b, ua, ub);
    assert_eq!(widths(&b), [3000, 3000, 7000]);
    assert_eq!(table(&a, 0).rows[0].height, height);
}
