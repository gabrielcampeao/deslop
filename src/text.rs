use crate::finding::{Category, Finding};
use crate::lexicon;
use crate::markdown::{
    is_dash, is_emoji, is_fence, is_invisible, is_odd_space, is_smart_quote, split_inline_code,
    Segment,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub words: usize,
}

impl Report {
    #[must_use]
    pub fn density(&self) -> f64 {
        if self.words == 0 {
            return 0.0;
        }
        let findings = u32::try_from(self.findings.len()).unwrap_or(u32::MAX);
        let words = u32::try_from(self.words).unwrap_or(u32::MAX);
        f64::from(findings) * 100.0 / f64::from(words)
    }
}

#[must_use]
pub fn check(input: &str) -> Report {
    let mut findings = Vec::new();
    let mut words = 0;
    let mut fenced = false;
    for (index, line) in input.lines().enumerate() {
        if is_fence(line) {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        for segment in split_inline_code(line) {
            if segment.prose {
                words += segment.text.split_whitespace().count();
                scan_segment(line, segment, index + 1, &mut findings);
            }
        }
    }
    findings.sort_by_key(|finding| (finding.line, finding.column));
    Report { findings, words }
}

fn column(line: &str, byte: usize) -> usize {
    line[..byte].chars().count() + 1
}

fn scan_segment(line: &str, segment: Segment<'_>, number: usize, findings: &mut Vec<Finding>) {
    let characters: Vec<(usize, char)> = segment.text.char_indices().collect();
    for (position, &(byte, character)) in characters.iter().enumerate() {
        let at = segment.offset + byte;
        let found = classify(&characters, position, character);
        if let Some((category, snippet, advice)) = found {
            findings.push(Finding::new(
                category,
                number,
                column(line, at),
                snippet,
                advice,
            ));
        }
    }
    let lower = segment.text.to_ascii_lowercase();
    let mut byte = 0;
    while byte < segment.text.len() {
        if let Some(entry) = lexicon::match_at(&lower, segment.text, byte) {
            let snippet = &segment.text[byte..byte + entry.phrase.len()];
            let advice = if entry.replacement.is_empty() {
                String::from("delete it")
            } else {
                format!("write \"{}\"", entry.replacement)
            };
            findings.push(Finding::new(
                entry.category,
                number,
                column(line, segment.offset + byte),
                snippet,
                advice,
            ));
            byte += entry.phrase.len();
            continue;
        }
        byte += segment.text[byte..]
            .chars()
            .next()
            .map_or(1, char::len_utf8);
    }
}

fn classify(
    characters: &[(usize, char)],
    position: usize,
    character: char,
) -> Option<(Category, String, &'static str)> {
    if is_dash(character) {
        return Some((
            Category::Punctuation,
            character.to_string(),
            "use a comma, a period or \"to\"",
        ));
    }
    if is_smart_quote(character) {
        return Some((
            Category::Punctuation,
            character.to_string(),
            "use a straight quote",
        ));
    }
    if character == '\u{2026}' {
        return Some((
            Category::Punctuation,
            character.to_string(),
            "use three periods",
        ));
    }
    if is_invisible(character) || is_odd_space(character) {
        return Some((
            Category::InvisibleChar,
            format!("U+{:04X}", u32::from(character)),
            "remove the hidden character",
        ));
    }
    if is_emoji(character) {
        return Some((Category::Emoji, character.to_string(), "remove the emoji"));
    }
    if character == '-' && is_compound_hyphen(characters, position) {
        return Some((
            Category::Punctuation,
            String::from("-"),
            "split the hyphenated compound",
        ));
    }
    None
}

#[must_use]
pub fn is_compound_hyphen(characters: &[(usize, char)], position: usize) -> bool {
    let before = position
        .checked_sub(1)
        .and_then(|previous| characters.get(previous))
        .is_some_and(|&(_, previous)| previous.is_alphabetic());
    let after = characters
        .get(position + 1)
        .is_some_and(|&(_, next)| next.is_alphabetic());
    before && after
}
