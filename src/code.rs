use std::path::Path;

use crate::finding::{Category, Finding};
use crate::lexicon::is_word_char;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Rust,
    CStyle,
    Css,
    Hash,
}

impl Language {
    #[must_use]
    pub fn from_path(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "rs" => Some(Self::Rust),
            "js" | "mjs" | "cjs" | "jsx" | "ts" | "tsx" | "c" | "h" | "cc" | "cpp" | "hpp"
            | "java" | "kt" | "go" | "swift" | "cs" | "scala" | "dart" => Some(Self::CStyle),
            "css" | "scss" | "less" => Some(Self::Css),
            "py" | "rb" | "sh" | "bash" | "zsh" | "yml" | "yaml" | "toml" | "r" | "pl" | "ps1" => {
                Some(Self::Hash)
            }
            _ => None,
        }
    }
}

const UNFINISHED_CASED: &[&str] = &[
    concat!("TO", "DO"),
    concat!("FIX", "ME"),
    concat!("X", "XX"),
    concat!("HA", "CK"),
];

const UNFINISHED_ANY_CASE: &[&str] = &[
    concat!("lorem ", "ipsum"),
    concat!("your_api", "_key"),
    concat!("your api ", "key"),
    concat!("replace", "_me"),
    concat!("replace ", "me"),
    concat!("place", "holder"),
    concat!("<ins", "ert"),
    concat!("not ", "implemented"),
];

const STUBS: &[&str] = &[
    concat!("to", "do!("),
    concat!("unimple", "mented!("),
    concat!("raise NotImple", "mentedError"),
];

#[must_use]
pub fn check(source: &str, language: Language) -> Vec<Finding> {
    let mut findings = comments(source, language);
    findings.extend(unfinished(source, language));
    findings.sort_by_key(|finding| (finding.line, finding.column));
    findings
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Code,
    LineComment,
    BlockComment,
    Text { quote: char, triple: bool },
    Raw { hashes: usize },
}

fn comments(source: &str, language: Language) -> Vec<Finding> {
    let characters: Vec<char> = source.chars().collect();
    let mut findings = Vec::new();
    let mut state = State::Code;
    let mut line = 1;
    let mut column = 1;
    let mut index = 0;
    while index < characters.len() {
        let current = characters[index];
        let next = characters.get(index + 1).copied();
        let mut step = 1;
        match state {
            State::Code => {
                if let Some((found, length)) = comment_start(&characters, index, language, line) {
                    findings.push(Finding::new(
                        Category::Comment,
                        line,
                        column,
                        excerpt(&characters, index),
                        "delete the comment and let names explain the code",
                    ));
                    state = found;
                    step = length;
                } else if let Some((found, length)) = string_start(&characters, index, language) {
                    state = found;
                    step = length;
                } else if language == Language::Rust && current == '\'' {
                    step = rust_char_length(&characters, index);
                }
            }
            State::LineComment => {
                if current == '\n' {
                    state = State::Code;
                }
            }
            State::BlockComment => {
                if current == '*' && next == Some('/') {
                    state = State::Code;
                    step = 2;
                }
            }
            State::Text { quote, triple } => {
                if current == '\\' {
                    step = if next == Some('\r') { 3 } else { 2 };
                } else if current == '\n'
                    && language == Language::CStyle
                    && quote == '\''
                    && !triple
                {
                    state = State::Code;
                } else if current == quote {
                    if !triple {
                        state = State::Code;
                    } else if next == Some(quote) && characters.get(index + 2) == Some(&quote) {
                        state = State::Code;
                        step = 3;
                    }
                }
            }
            State::Raw { hashes } => {
                if current == '"'
                    && characters
                        .get(index + 1..index + 1 + hashes)
                        .is_some_and(|tail| tail.iter().all(|&character| character == '#'))
                {
                    state = State::Code;
                    step = 1 + hashes;
                }
            }
        }
        for &passed in characters.iter().skip(index).take(step) {
            if passed == '\n' {
                line += 1;
                column = 1;
            } else {
                column += 1;
            }
        }
        index += step;
    }
    findings
}

fn comment_start(
    characters: &[char],
    index: usize,
    language: Language,
    line: usize,
) -> Option<(State, usize)> {
    let current = characters[index];
    let next = characters.get(index + 1).copied();
    match language {
        Language::Rust | Language::CStyle => match (current, next) {
            ('/', Some('/')) => Some((State::LineComment, 2)),
            ('/', Some('*')) => Some((State::BlockComment, 2)),
            _ => None,
        },
        Language::Css => (current == '/' && next == Some('*')).then_some((State::BlockComment, 2)),
        Language::Hash => {
            let shebang = line == 1 && index == 0 && next == Some('!');
            let separated = index == 0 || characters[index - 1].is_whitespace();
            (current == '#' && separated && !shebang).then_some((State::LineComment, 1))
        }
    }
}

fn string_start(characters: &[char], index: usize, language: Language) -> Option<(State, usize)> {
    let current = characters[index];
    if language == Language::Rust && current == 'r' {
        if let Some(found) = rust_raw_start(characters, index) {
            return Some(found);
        }
    }
    let quotes: &[char] = match language {
        Language::Rust => &['"'],
        Language::CStyle => &['"', '\'', '`'],
        Language::Css | Language::Hash => &['"', '\''],
    };
    if !quotes.contains(&current) || (current == '\'' && is_apostrophe(characters, index)) {
        return None;
    }
    let triple = matches!(language, Language::Hash | Language::CStyle)
        && characters.get(index + 1) == Some(&current)
        && characters.get(index + 2) == Some(&current);
    let length = if triple { 3 } else { 1 };
    Some((
        State::Text {
            quote: current,
            triple,
        },
        length,
    ))
}

fn is_apostrophe(characters: &[char], index: usize) -> bool {
    let follows_letter = index > 0 && characters[index - 1].is_alphabetic();
    let ending: String = characters[index + 1..]
        .iter()
        .take(3)
        .take_while(|&&character| is_word_char(character))
        .map(char::to_ascii_lowercase)
        .collect();
    let closes = characters.get(index + 1 + ending.len()) == Some(&'\'');
    follows_letter
        && !closes
        && matches!(ending.as_str(), "t" | "s" | "d" | "m" | "re" | "ve" | "ll")
}

fn rust_raw_start(characters: &[char], index: usize) -> Option<(State, usize)> {
    let preceded = match index {
        0 => false,
        1 => characters[0] != 'b' && is_word_char(characters[0]),
        _ => {
            let before = characters[index - 1];
            if before == 'b' {
                is_word_char(characters[index - 2])
            } else {
                is_word_char(before)
            }
        }
    };
    if preceded {
        return None;
    }
    let hashes = characters[index + 1..]
        .iter()
        .take_while(|&&character| character == '#')
        .count();
    (characters.get(index + 1 + hashes) == Some(&'"'))
        .then_some((State::Raw { hashes }, hashes + 2))
}

fn rust_char_length(characters: &[char], index: usize) -> usize {
    match characters.get(index + 1) {
        Some('\\') => characters
            .get(index + 3..)
            .unwrap_or_default()
            .iter()
            .position(|&character| character == '\'')
            .map_or(1, |offset| offset + 4),
        Some(_) if characters.get(index + 2) == Some(&'\'') => 3,
        _ => 1,
    }
}

fn excerpt(characters: &[char], index: usize) -> String {
    let text: String = characters[index..]
        .iter()
        .take_while(|&&character| character != '\n')
        .take(60)
        .collect();
    text.trim_end().to_owned()
}

fn unfinished(source: &str, language: Language) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (index, line) in source.lines().enumerate() {
        let number = index + 1;
        let lower = line.to_ascii_lowercase();
        for marker in UNFINISHED_CASED {
            push_matches(
                line,
                line,
                marker,
                number,
                Category::Unfinished,
                &mut findings,
            );
        }
        for marker in UNFINISHED_ANY_CASE {
            push_matches(
                line,
                &lower,
                marker,
                number,
                Category::Unfinished,
                &mut findings,
            );
        }
        for marker in STUBS {
            push_matches(line, line, marker, number, Category::Stub, &mut findings);
        }
        let trimmed = line.trim();
        if language == Language::Hash && (trimmed == "pass" || trimmed == "...") {
            let column = line.len() - line.trim_start().len() + 1;
            findings.push(Finding::new(
                Category::Stub,
                number,
                column,
                trimmed,
                "write the real body",
            ));
        }
    }
    findings
}

fn push_matches(
    line: &str,
    haystack: &str,
    marker: &str,
    number: usize,
    category: Category,
    findings: &mut Vec<Finding>,
) {
    let word_marker = marker.chars().all(is_word_char);
    for (byte, _) in haystack.match_indices(marker) {
        let end = byte + marker.len();
        if word_marker {
            let before = haystack[..byte]
                .chars()
                .next_back()
                .is_some_and(is_word_char);
            let after = haystack[end..].chars().next().is_some_and(is_word_char);
            if before || after {
                continue;
            }
        }
        let advice = if category == Category::Stub {
            "write the real body"
        } else {
            "finish the work or remove the marker"
        };
        findings.push(Finding::new(
            category,
            number,
            line[..byte].chars().count() + 1,
            &line[byte..end],
            advice,
        ));
    }
}
