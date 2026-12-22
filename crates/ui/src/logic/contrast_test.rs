//! Reads styles/tokens.css and checks each pair of text and surface colors.

use std::collections::BTreeMap;

const CSS: &str = include_str!("../../styles/tokens.css");

/// The body of the first rule whose selector contains `sel`.
fn block<'a>(source: &'a str, sel: &str) -> &'a str {
    let Some(at) = source.find(sel) else {
        return "";
    };
    let Some(open) = source[at..].find('{').map(|i| at + i) else {
        return "";
    };
    let mut depth = 0;
    for (i, c) in source[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => continue,
        }
        if depth == 0 {
            return &source[open + 1..open + i];
        }
    }
    ""
}

/// The `--md-*` colors of one rule body.
fn colors(body: &str) -> BTreeMap<&str, &str> {
    body.split(';')
        .filter_map(|decl| {
            let (name, value) = decl.split_once(':')?;
            let at = name.find("--md-")?;
            let value = value.trim();
            let hex = value.strip_prefix('#')?;
            (hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()))
                .then_some((name[at + 5..].trim(), value))
        })
        .collect()
}

fn lum(hex: &str) -> f64 {
    let c = [1, 3, 5].map(|i| {
        let v = f64::from(u8::from_str_radix(&hex[i..i + 2], 16).unwrap()) / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

fn ratio(a: &str, b: &str) -> f64 {
    let (x, y) = (lum(a), lum(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

const SURFACES: [&str; 6] = [
    "surface",
    "surface-container-lowest",
    "surface-container-low",
    "surface-container",
    "surface-container-high",
    "surface-container-highest",
];

/// Foreground, background, minimum. 4.5 for text. 3 for large text, icons, and shape edges.
fn pairs() -> Vec<(&'static str, &'static str, f64)> {
    let mut pairs = vec![
        ("primary", "surface", 4.5),
        ("on-primary", "primary", 4.5),
        ("on-primary-container", "primary-container", 4.5),
        ("on-secondary", "secondary", 4.5),
        ("on-secondary-container", "secondary-container", 4.5),
        ("on-tertiary", "tertiary", 4.5),
        ("on-tertiary-container", "tertiary-container", 4.5),
        ("on-error", "error", 4.5),
        ("on-error-container", "error-container", 4.5),
        ("error", "surface", 4.5),
        ("tertiary", "surface", 4.5),
        ("on-success-container", "success-container", 4.5),
        ("on-warning-container", "warning-container", 4.5),
        ("success", "surface", 4.5),
        ("warning", "surface", 4.5),
        ("inverse-on-surface", "inverse-surface", 4.5),
        ("inverse-primary", "inverse-surface", 4.5),
        ("outline", "surface", 3.0),
        ("outline", "surface-container-low", 3.0),
        ("primary", "surface-container-low", 3.0),
        ("primary", "primary-container", 3.0),
    ];
    for s in SURFACES {
        pairs.extend([
            ("on-surface", s, 4.5),
            ("on-surface-variant", s, 4.5),
            ("primary", s, 4.5),
        ]);
    }
    pairs
}

fn light() -> BTreeMap<&'static str, &'static str> {
    colors(block(CSS, ":root[data-theme='light']"))
}

fn dark() -> BTreeMap<&'static str, &'static str> {
    colors(block(CSS, ":root[data-theme='dark']"))
}

#[test]
fn defines_both_themes() {
    assert!(light().len() > 30);
    assert!(light().keys().eq(dark().keys()));
}

#[test]
fn the_automatic_dark_theme_equals_the_dark_theme() {
    let media = block(CSS, "@media (prefers-color-scheme: dark)");
    assert_eq!(colors(block(media, ":root:not([data-theme])")), dark());
}

#[test]
fn each_pair_has_its_contrast() {
    for (name, theme) in [("light", light()), ("dark", dark())] {
        for (fg, bg, min) in pairs() {
            let (Some(f), Some(b)) = (theme.get(fg), theme.get(bg)) else {
                panic!("{name}: missing --md-{fg} or --md-{bg}");
            };
            assert!(ratio(f, b) >= min, "{name}: {fg} on {bg} is below {min}");
        }
    }
}
