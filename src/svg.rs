use std::collections::BTreeSet;

use crate::finding::{Category, Finding};

pub const MAX_COLORS: usize = 5;

const METADATA_MARKERS: &[&str] = &[
    "<metadata",
    "<!--",
    "<rdf:",
    "inkscape:",
    "sodipodi:",
    "xmlns:dc",
    "xmlns:cc",
    "<dc:",
];

const GLOW_MARKERS: &[&str] = &[
    "<filter",
    "fegaussianblur",
    "fedropshadow",
    "femorphology",
    "lineargradient",
    "radialgradient",
    "drop-shadow(",
    "blur(",
];

const REMOVED_PREFIXES: &[&str] = &["rdf:", "dc:", "cc:", "inkscape:", "sodipodi:"];

#[must_use]
pub fn check(svg: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, line) in svg.lines().enumerate() {
        let lower = line.to_ascii_lowercase();
        for marker in METADATA_MARKERS {
            if let Some(byte) = lower.find(marker) {
                findings.push(Finding::new(
                    Category::Metadata,
                    index + 1,
                    line[..byte].chars().count() + 1,
                    *marker,
                    "run deslop strip",
                ));
            }
        }
        for marker in GLOW_MARKERS {
            if let Some(byte) = lower.find(marker) {
                findings.push(Finding::new(
                    Category::Glow,
                    index + 1,
                    line[..byte].chars().count() + 1,
                    *marker,
                    "use flat fills, no blur, shadow or gradient",
                ));
            }
        }
    }
    let colors = palette(svg);
    if colors.len() > MAX_COLORS {
        findings.push(Finding::new(
            Category::Palette,
            1,
            1,
            colors.into_iter().collect::<Vec<_>>().join(" "),
            format!("keep the palette at {MAX_COLORS} colors or fewer"),
        ));
    }
    findings
}

#[must_use]
pub fn palette(svg: &str) -> BTreeSet<String> {
    let mut colors = BTreeSet::new();
    let bytes = svg.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] != b'#' || (index > 0 && bytes[index - 1] == b'&') {
            index += 1;
            continue;
        }
        let digits = bytes[index + 1..]
            .iter()
            .take_while(|byte| byte.is_ascii_hexdigit())
            .count();
        let ends_cleanly = bytes
            .get(index + 1 + digits)
            .is_none_or(|byte| !byte.is_ascii_alphanumeric() && *byte != b'_' && *byte != b'-');
        if ends_cleanly && (digits == 3 || digits == 6) {
            let hex = svg[index + 1..index + 1 + digits].to_ascii_lowercase();
            let full = if digits == 3 {
                hex.chars().flat_map(|digit| [digit, digit]).collect()
            } else {
                hex
            };
            colors.insert(format!("#{full}"));
        }
        index += 1 + digits;
    }
    colors
}

#[must_use]
pub fn strip(svg: &str) -> String {
    let mut output = String::with_capacity(svg.len());
    let mut rest = svg;
    while let Some(open) = rest.find('<') {
        output.push_str(&rest[..open]);
        rest = &rest[open..];
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.find("-->").map_or("", |close| &after[close + 3..]);
            continue;
        }
        let Some(close) = tag_end(rest) else {
            output.push_str(rest);
            return output;
        };
        let tag = &rest[..=close];
        rest = &rest[close + 1..];
        let name = tag_name(tag);
        if is_removed_element(name) {
            if !tag.ends_with("/>") && !tag.starts_with("</") {
                rest = skip_element(rest, name);
            }
            continue;
        }
        output.push_str(&clean_tag(tag));
    }
    output.push_str(rest);
    output
}

fn tag_end(text: &str) -> Option<usize> {
    let mut quote = None;
    for (index, character) in text.char_indices() {
        match (quote, character) {
            (None, '"' | '\'') => quote = Some(character),
            (Some(open), _) if open == character => quote = None,
            (None, '>') => return Some(index),
            _ => {}
        }
    }
    None
}

fn tag_name(tag: &str) -> &str {
    let body = tag.trim_start_matches('<').trim_start_matches('/');
    let end = body
        .find(|character: char| character.is_whitespace() || character == '>' || character == '/')
        .unwrap_or(body.len());
    &body[..end]
}

fn is_removed_element(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == "metadata"
        || REMOVED_PREFIXES
            .iter()
            .any(|prefix| lower.starts_with(prefix))
}

fn skip_element<'a>(text: &'a str, name: &str) -> &'a str {
    let opening = format!("<{name}");
    let closing = format!("</{name}");
    let mut depth = 1;
    let mut rest = text;
    while depth > 0 {
        let next_close = rest.find(&closing);
        let next_open = rest.find(&opening);
        match (next_open, next_close) {
            (Some(open), Some(close)) if open < close => {
                depth += 1;
                rest = &rest[open + opening.len()..];
            }
            (_, Some(close)) => {
                depth -= 1;
                let after = &rest[close..];
                rest = tag_end(after).map_or("", |end| &after[end + 1..]);
            }
            (_, None) => return "",
        }
    }
    rest
}

fn clean_tag(tag: &str) -> String {
    if tag.starts_with("</") || tag.starts_with("<?") || tag.starts_with("<!") {
        return tag.to_owned();
    }
    let self_closing = tag.ends_with("/>");
    let inner = tag
        .trim_start_matches('<')
        .trim_end_matches('>')
        .trim_end_matches('/');
    let name = tag_name(tag);
    let mut output = format!("<{name}");
    for attribute in attributes(&inner[name.len()..]) {
        let key = attribute.split('=').next().unwrap_or_default().trim();
        if !is_removed_attribute(key) {
            output.push(' ');
            output.push_str(attribute);
        }
    }
    output.push_str(if self_closing { "/>" } else { ">" });
    output
}

fn is_removed_attribute(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    REMOVED_PREFIXES
        .iter()
        .any(|prefix| lower.starts_with(prefix))
        || REMOVED_PREFIXES
            .iter()
            .any(|prefix| lower == format!("xmlns:{}", prefix.trim_end_matches(':')))
}

fn attributes(text: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = None;
    let mut quote = None;
    for (index, character) in text.char_indices() {
        match (quote, character) {
            (None, '"' | '\'') => quote = Some(character),
            (Some(open), _) if open == character => quote = None,
            (None, space) if space.is_whitespace() => {
                if let Some(begin) = start.take() {
                    found.push(&text[begin..index]);
                }
            }
            _ => {
                if start.is_none() {
                    start = Some(index);
                }
            }
        }
    }
    if let Some(begin) = start {
        found.push(&text[begin..]);
    }
    found
}
