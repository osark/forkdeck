use super::options::*;

fn rows() -> Vec<Row> {
    ["a", "b", "c", "d", "e"]
        .map(|r| Row {
            row: r.into(),
            text: r.into(),
            ..Default::default()
        })
        .to_vec()
}

#[test]
fn shows_the_first_3_rows() {
    let rows = rows();
    let (shown, hidden) = clamp_rows(&rows, false);
    assert_eq!(BLAST_CLAMP, 3);
    assert_eq!(shown, &rows[..3]);
    assert_eq!(hidden, 2);
    let (shown, hidden) = clamp_rows(&rows, true);
    assert_eq!((shown.len(), hidden), (5, 2));
    assert_eq!(clamp_rows(&rows[..3], false).1, 0);
    assert_eq!(clamp_rows(&[], false), (&[][..], 0));
}

#[test]
fn grid_columns_wrap_at_5() {
    assert_eq!([1, 2, 3, 4].map(grid_columns), [1, 2, 3, 4]);
    assert_eq!([5, 9].map(grid_columns), [3, 3]);
}

#[test]
fn mode_falls_back_to_cards() {
    assert_eq!(parse_mode(Some("table")), Mode::Table);
    assert_eq!(parse_mode(Some("cards")), Mode::Cards);
    assert_eq!(parse_mode(None), Mode::Cards);
    assert_eq!(parse_mode(Some("grid")), Mode::Cards);
}

#[test]
fn finds_measured_and_estimated() {
    assert_eq!(
        evidence_tags("Measured on 3 runs. The cost is estimated."),
        ["measured", "estimated"]
    );
    assert!(evidence_tags("Nothing here.").is_empty());
    assert!(evidence_tags("unmeasured").is_empty());
}
