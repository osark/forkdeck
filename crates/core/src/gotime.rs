//! Times and durations in the Go formats.

use std::time::Duration;

use chrono::{DateTime, FixedOffset, Local, SecondsFormat, Utc};

/// Reads an RFC 3339 time as Go does. Go refuses a space, a lower case letter, and second 60.
pub fn parse(s: &str) -> Option<DateTime<FixedOffset>> {
    let b = s.as_bytes();
    if b.get(10) != Some(&b'T') || b.ends_with(b"z") || b.get(17..19) == Some(b"60") {
        return None;
    }
    DateTime::parse_from_rfc3339(s).ok()
}

/// `t` in the zone of `at`, as Go `t.In(at.Location())`. Go uses the local zone for a
/// parsed time that has the local offset, so a daylight saving change counts.
pub fn in_zone_of(t: DateTime<FixedOffset>, at: DateTime<FixedOffset>) -> DateTime<FixedOffset> {
    if at.with_timezone(&Local).fixed_offset().offset() == at.offset() {
        t.with_timezone(&Local).fixed_offset()
    } else {
        t.with_timezone(at.offset())
    }
}

/// The time of a chat line: UTC with `Z`.
pub fn rfc3339_utc(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// A duration as Go prints it, for example `3m0s`.
pub fn duration(d: Duration) -> String {
    let ns = d.as_nanos();
    // `value / unit` with no trailing zeros in the fraction.
    let decimal = |value: u128, unit: u128| {
        let width = unit.ilog10() as usize;
        let text = format!("{}.{:0width$}", value / unit, value % unit);
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    };
    match ns {
        0 => "0s".into(),
        1..1_000 => format!("{ns}ns"),
        1_000..1_000_000 => format!("{}µs", decimal(ns, 1_000)),
        1_000_000..1_000_000_000 => format!("{}ms", decimal(ns, 1_000_000)),
        _ => {
            const MINUTE: u128 = 60_000_000_000;
            let (minutes, rest) = (ns / MINUTE, ns % MINUTE);
            let seconds = decimal(rest, 1_000_000_000);
            match (minutes / 60, minutes % 60) {
                (0, 0) => format!("{seconds}s"),
                (0, m) => format!("{m}m{seconds}s"),
                (h, m) => format!("{h}h{m}m{seconds}s"),
            }
        }
    }
}
