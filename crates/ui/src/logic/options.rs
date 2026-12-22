//! Helpers for the option views: row clamp, grid width, and the Cards or Table switch.

pub use forkdeck_core::model::Row;

pub const BLAST_CLAMP: usize = 3;

/// The `localStorage` key of the view.
pub const STORAGE_KEY: &str = "forkdeck.options";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Cards,
    Table,
}

impl Mode {
    /// The value in `localStorage`.
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Cards => "cards",
            Mode::Table => "table",
        }
    }
}

/// The rows to show, and the number of rows behind the "More" toggle.
pub fn clamp_rows(rows: &[Row], expanded: bool) -> (&[Row], usize) {
    let shown = if expanded {
        rows
    } else {
        &rows[..rows.len().min(BLAST_CLAMP)]
    };
    (shown, rows.len().saturating_sub(BLAST_CLAMP))
}

pub fn grid_columns(n: usize) -> usize {
    if n <= 4 { n.max(1) } else { 3 }
}

pub fn parse_mode(v: Option<&str>) -> Mode {
    if v == Some("table") {
        Mode::Table
    } else {
        Mode::Cards
    }
}

/// The words "measured" and "estimated" of the evidence text. Each one becomes a tag chip.
pub fn evidence_tags(evidence: &str) -> Vec<&'static str> {
    let lower = evidence.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    ["measured", "estimated"]
        .into_iter()
        .filter(|w| words.contains(w))
        .collect()
}
