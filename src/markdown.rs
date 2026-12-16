#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Segment<'a> {
    pub prose: bool,
    pub text: &'a str,
    pub offset: usize,
}

#[must_use]
pub fn is_fence(line: &str) -> bool {
    let trimmed = line.trim_start();
    trimmed.starts_with("```") || trimmed.starts_with("~~~")
}

#[must_use]
pub fn split_inline_code(line: &str) -> Vec<Segment<'_>> {
    let mut segments = Vec::new();
    let mut prose_start = 0;
    let mut index = 0;
    while index < line.len() {
        let rest = &line[index..];
        let Some(length) = protected_length(line, index) else {
            index += rest.chars().next().map_or(1, char::len_utf8);
            continue;
        };
        if index > prose_start {
            segments.push(Segment {
                prose: true,
                text: &line[prose_start..index],
                offset: prose_start,
            });
        }
        segments.push(Segment {
            prose: false,
            text: &line[index..index + length],
            offset: index,
        });
        index += length;
        prose_start = index;
    }
    if prose_start < line.len() {
        segments.push(Segment {
            prose: true,
            text: &line[prose_start..],
            offset: prose_start,
        });
    }
    segments
}

fn protected_length(line: &str, index: usize) -> Option<usize> {
    let rest = &line[index..];
    if let Some(after) = rest.strip_prefix('`') {
        return after.find('`').map(|close| close + 2);
    }
    if let Some(after) = rest.strip_prefix("](") {
        return after.find(')').map(|close| close + 3);
    }
    if let Some(after) = rest.strip_prefix('<') {
        let opens_tag = after
            .chars()
            .next()
            .is_some_and(|next| next.is_ascii_alphabetic() || next == '/' || next == '!');
        if opens_tag {
            return rest.find('>').map(|close| close + 1);
        }
    }
    let starts_word = line[..index]
        .chars()
        .next_back()
        .is_none_or(|previous| !previous.is_alphanumeric());
    if starts_word && (rest.starts_with("http://") || rest.starts_with("https://")) {
        let end = rest
            .find(|character: char| {
                character.is_whitespace() || matches!(character, ')' | '>' | '"')
            })
            .unwrap_or(rest.len());
        return Some(end);
    }
    None
}

#[must_use]
pub fn is_invisible(character: char) -> bool {
    matches!(
        character,
        '\u{00AD}'
            | '\u{180E}'
            | '\u{200B}'..='\u{200F}'
            | '\u{202A}'..='\u{202E}'
            | '\u{2060}'..='\u{2064}'
            | '\u{FE0F}'
            | '\u{FEFF}'
            | '\u{E0000}'..='\u{E007F}'
    )
}

#[must_use]
pub fn is_odd_space(character: char) -> bool {
    matches!(
        character,
        '\u{00A0}' | '\u{2007}' | '\u{2009}' | '\u{200A}' | '\u{202F}'
    )
}

#[must_use]
pub fn is_emoji(character: char) -> bool {
    matches!(
        character,
        '\u{1F000}'..='\u{1FAFF}' | '\u{2600}'..='\u{27BF}' | '\u{2B50}' | '\u{2B55}'
    )
}

#[must_use]
pub fn is_dash(character: char) -> bool {
    matches!(character, '\u{2012}'..='\u{2015}')
}

#[must_use]
pub fn is_smart_quote(character: char) -> bool {
    matches!(character, '\u{2018}'..='\u{201F}')
}

#[must_use]
pub fn is_list_marker(text: &str) -> bool {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return false;
    }
    if matches!(trimmed, "-" | "*" | "+" | ">") || trimmed.chars().all(|character| character == '#')
    {
        return true;
    }
    trimmed
        .strip_suffix('.')
        .or_else(|| trimmed.strip_suffix(')'))
        .is_some_and(|digits| {
            !digits.is_empty() && digits.chars().all(|character| character.is_ascii_digit())
        })
}
