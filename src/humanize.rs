use crate::lexicon;
use crate::markdown::{
    is_dash, is_emoji, is_fence, is_invisible, is_list_marker, is_odd_space, split_inline_code,
};
use crate::text::is_compound_hyphen;

#[must_use]
pub fn humanize(input: &str) -> String {
    let mut output = String::with_capacity(input.len());
    let mut fenced = false;
    for line in input.split_inclusive('\n') {
        let (body, ending) = split_ending(line);
        if is_fence(body) {
            fenced = !fenced;
            output.push_str(line);
            continue;
        }
        if fenced {
            output.push_str(line);
            continue;
        }
        output.push_str(&humanize_line(body));
        output.push_str(ending);
    }
    output
}

fn split_ending(line: &str) -> (&str, &str) {
    if let Some(body) = line.strip_suffix("\r\n") {
        (body, "\r\n")
    } else if let Some(body) = line.strip_suffix('\n') {
        (body, "\n")
    } else {
        (line, "")
    }
}

#[must_use]
pub fn humanize_line(line: &str) -> String {
    let protected = protected_parts(line);
    let mut output = String::with_capacity(line.len());
    for segment in split_inline_code(line) {
        if segment.prose {
            let line_start = segment.offset == 0;
            let normalized = normalize_characters(segment.text);
            let rewritten = tidy(&replace_phrases(&normalized, line_start), line_start);
            let tail = &line[segment.offset + segment.text.len()..];
            let keeps = |candidate: &str| {
                protected_parts(&format!("{output}{candidate}{tail}")) == protected
            };
            let chosen = if keeps(&rewritten) {
                rewritten
            } else if keeps(&normalized) {
                normalized
            } else {
                segment.text.to_owned()
            };
            output.push_str(&chosen);
        } else {
            output.push_str(segment.text);
        }
    }
    if line.trim_end().len() == line.len() {
        output.truncate(output.trim_end().len());
    }
    if is_fence(&output) && !is_fence(line) || protected_parts(&output) != protected_parts(line) {
        return line.to_owned();
    }
    output
}

fn normalize_characters(text: &str) -> String {
    let visible: String = text
        .chars()
        .filter(|&character| !is_invisible(character) && !is_emoji(character))
        .collect();
    let characters: Vec<(usize, char)> = visible.char_indices().collect();
    let mut output = String::with_capacity(visible.len());
    for (position, &(_, character)) in characters.iter().enumerate() {
        match character {
            '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}' => output.push('\''),
            '\u{201C}'..='\u{201F}' => output.push('"'),
            '\u{2026}' => output.push_str("..."),
            '-' if is_compound_hyphen(&characters, position) => {
                if !is_email_prefix(&characters, position) {
                    output.push(' ');
                }
            }
            dash if is_dash(dash) => {
                if is_digit_range(&characters, position) {
                    output.push_str(" to ");
                } else {
                    output.push_str(", ");
                }
            }
            space if is_odd_space(space) => output.push(' '),
            other => output.push(other),
        }
    }
    output
}

fn is_email_prefix(characters: &[(usize, char)], position: usize) -> bool {
    let letter = position
        .checked_sub(1)
        .and_then(|previous| characters.get(previous))
        .is_some_and(|&(_, previous)| previous.eq_ignore_ascii_case(&'e'));
    let standalone = position
        .checked_sub(2)
        .and_then(|previous| characters.get(previous))
        .is_none_or(|&(_, previous)| !lexicon::is_word_char(previous));
    let followed = characters
        .get(position + 1..position + 5)
        .is_some_and(|rest| {
            rest.iter()
                .map(|&(_, next)| next.to_ascii_lowercase())
                .eq("mail".chars())
        });
    letter && standalone && followed
}

fn is_digit_range(characters: &[(usize, char)], position: usize) -> bool {
    let before = characters[..position]
        .iter()
        .rev()
        .find(|&&(_, previous)| previous != ' ')
        .is_some_and(|&(_, previous)| previous.is_ascii_digit());
    let after = characters[position + 1..]
        .iter()
        .find(|&&(_, next)| next != ' ')
        .is_some_and(|&(_, next)| next.is_ascii_digit());
    before && after
}

fn replace_phrases(text: &str, line_start: bool) -> String {
    let lower = text.to_ascii_lowercase();
    let mut output = String::with_capacity(text.len());
    let mut index = 0;
    let mut capitalize = false;
    while index < text.len() {
        if let Some(entry) = lexicon::match_at(&lower, text, index) {
            let end = index + entry.phrase.len();
            if entry.replacement.is_empty() {
                capitalize = capitalize || at_sentence_start(&output, line_start);
                index = skip_separators(text, end);
            } else {
                output.push_str(&match_case(&text[index..end], entry.replacement));
                capitalize = false;
                index = end;
            }
            continue;
        }
        let Some(character) = text[index..].chars().next() else {
            break;
        };
        if capitalize && character.is_alphabetic() {
            output.extend(character.to_uppercase());
            capitalize = false;
        } else {
            if capitalize && !character.is_whitespace() && !is_separator(character) {
                capitalize = false;
            }
            output.push(character);
        }
        index += character.len_utf8();
    }
    output
}

fn is_separator(character: char) -> bool {
    matches!(character, ',' | ';' | ':')
}

fn skip_separators(text: &str, start: usize) -> usize {
    let rest = &text[start..];
    let trimmed =
        rest.trim_start_matches(|character: char| character == ' ' || is_separator(character));
    start + rest.len() - trimmed.len()
}

fn at_sentence_start(output: &str, line_start: bool) -> bool {
    let trimmed = output.trim_end();
    if trimmed.is_empty() {
        return line_start;
    }
    if line_start && is_list_marker(trimmed) {
        return true;
    }
    trimmed.ends_with(['.', '!', '?', ':'])
}

fn match_case(original: &str, replacement: &str) -> String {
    let letters: Vec<char> = original
        .chars()
        .filter(|character| character.is_alphabetic())
        .collect();
    if letters.len() > 1 && letters.iter().all(|character| character.is_uppercase()) {
        return replacement.to_uppercase();
    }
    if original.chars().next().is_some_and(char::is_uppercase) {
        let mut characters = replacement.chars();
        return characters.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(characters).collect()
        });
    }
    replacement.to_owned()
}

fn tidy(text: &str, line_start: bool) -> String {
    let split = if line_start {
        text.len() - text.trim_start().len()
    } else {
        0
    };
    let (indent, rest) = text.split_at(split);
    let mut output = String::from(indent);
    let floor = if line_start { indent.len() } else { 1 };
    let mut previous_space = false;
    for character in rest.chars() {
        if character == ' ' {
            if !previous_space {
                output.push(' ');
            }
            previous_space = true;
            continue;
        }
        previous_space = false;
        if character == ')' && close_empty_parenthesis(&mut output, indent.len()) {
            continue;
        }
        if matches!(character, ',' | '.' | ';' | ':' | '!' | '?')
            && output.ends_with(' ')
            && output.trim_end_matches(' ').ends_with(['.', '!', '?'])
        {
            previous_space = true;
            continue;
        }
        if matches!(character, ',' | '.' | ';' | ':' | '!' | '?')
            && output.len() > floor
            && output.ends_with(' ')
        {
            output.pop();
        }
        if character == ',' && output.ends_with(',') {
            continue;
        }
        if matches!(character, '.' | '!' | '?' | ';' | ':') && output.ends_with(',') {
            output.pop();
        }
        output.push(character);
    }
    if line_start {
        let body = output[indent.len()..].trim_start_matches([',', ' ']);
        let body = body.to_owned();
        output.truncate(indent.len());
        output.push_str(&body);
    }
    output
}

fn close_empty_parenthesis(output: &mut String, keep: usize) -> bool {
    let inner = output.trim_end_matches(' ');
    let Some(before) = inner.strip_suffix('(') else {
        return false;
    };
    if !(before.is_empty() || before.ends_with(' ')) {
        return false;
    }
    let kept = before.trim_end_matches(' ').len().max(keep);
    output.truncate(kept);
    true
}

fn protected_parts(line: &str) -> Vec<&str> {
    split_inline_code(line)
        .into_iter()
        .filter(|segment| !segment.prose)
        .map(|segment| segment.text)
        .collect()
}
