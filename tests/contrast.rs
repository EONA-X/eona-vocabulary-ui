//! WCAG contrast of text colours this app overrides after toolkit bumps moved
//! the charter's status tokens (`--eona-success`, `--eona-error`) to lighter
//! values that no longer read on the light theme's white surface.

use std::fs;

const LIGHT: &str = r#":root:not([data-theme="dark"])"#;

fn css(path: &str) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn strip_comments(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("/*") {
        out.push_str(&rest[..i]);
        rest = rest[i..].split_once("*/").map_or("", |(_, r)| r);
    }
    out + rest
}

/// First declaration of `prop` inside the rule whose selector list contains
/// exactly `selector`.
fn declaration(sheet: &str, selector: &str, prop: &str) -> Option<String> {
    let sheet = strip_comments(sheet);
    for rule in sheet.split('}') {
        let Some((sels, body)) = rule.split_once('{') else { continue };
        if !sels.split(',').any(|s| s.trim() == selector) {
            continue;
        }
        for decl in body.split(';') {
            if let Some((k, v)) = decl.split_once(':')
                && k.trim() == prop
            {
                return Some(v.trim().to_string());
            }
        }
    }
    None
}

/// Resolve `#rrggbb` or `var(--name)` (searched in main.css, then tokens.css's
/// light block, i.e. its first definition).
fn resolve(value: &str) -> (u8, u8, u8) {
    let v = value.trim();
    if let Some(name) = v.strip_prefix("var(").and_then(|s| s.strip_suffix(')')) {
        for sheet in [css("styles/main.css"), css("styles/vendor/tokens.css")] {
            for line in sheet.lines() {
                if let Some(rest) = line.trim().strip_prefix(&format!("{name}:")) {
                    let val = rest.split(';').next().unwrap().split("/*").next().unwrap();
                    return resolve(val);
                }
            }
        }
        panic!("cannot resolve {name}");
    }
    let hex = v.strip_prefix('#').unwrap_or_else(|| panic!("not a colour: {v}"));
    let n = u32::from_str_radix(hex, 16).unwrap();
    ((n >> 16) as u8, (n >> 8) as u8, n as u8)
}

fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
    let c = |x: u8| {
        let s = x as f64 / 255.0;
        if s <= 0.03928 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * c(r) + 0.7152 * c(g) + 0.0722 * c(b)
}

fn contrast(a: (u8, u8, u8), b: (u8, u8, u8)) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

const WHITE: (u8, u8, u8) = (255, 255, 255);

fn assert_light_text(selector: &str) {
    let main = css("styles/main.css");
    let sel = format!("{LIGHT} {selector}");
    let color = declaration(&main, &sel, "color")
        .unwrap_or_else(|| panic!("styles/main.css has no light-theme override for {selector}"));
    let ratio = contrast(resolve(&color), WHITE);
    assert!(ratio >= 4.5, "{selector} is {ratio:.2}:1 on white");
    if let Some(border) = declaration(&main, &sel, "border-color") {
        assert!(contrast(resolve(&border), WHITE) >= 3.0, "{selector} border too faint");
    }
}

#[test]
fn light_theme_status_text_stays_readable() {
    assert_light_text(".badge--datatype-property");
    assert_light_text(".badge--deprecated");
    assert_light_text(".eovoc-state__title");
}

fn assert_badge_reads(selector: &str) {
    let main = css("styles/main.css");
    let fg = declaration(&main, selector, "color").unwrap();
    let bg = declaration(&main, selector, "background").unwrap();
    let ratio = contrast(resolve(&fg), resolve(&bg));
    assert!(ratio >= 4.5, "{selector} is {ratio:.2}:1");
}

#[test]
fn shape_badge_text_reads_on_its_fill() {
    assert_badge_reads(".dataset-card__badge--shape");
}

#[test]
fn crosswalk_badge_text_reads_on_its_fill() {
    assert_badge_reads(".dataset-card__badge--crosswalk");
}

/// The hero band is navy, like the toolkit's `.filter-btn.active`; the app must
/// override the chip so the selected one stays a visible shape.
#[test]
fn selected_chip_differs_from_the_navy_hero_band() {
    let main = css("styles/main.css");
    let sel = ".eovoc-catalog__controls .filter-btn.active";
    let bg = declaration(&main, sel, "background").unwrap_or_else(|| panic!("no {sel} rule"));
    let fg = declaration(&main, sel, "color").unwrap();
    let navy = resolve("var(--eona-navy)");
    assert!(contrast(resolve(&bg), navy) >= 3.0, "chip fill vs hero band");
    assert!(contrast(resolve(&fg), resolve(&bg)) >= 4.5, "chip label vs chip fill");
}
