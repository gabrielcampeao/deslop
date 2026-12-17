use crate::finding::{Category, Finding};
use crate::lexicon::is_word_char;
use crate::markdown::is_emoji;

pub const MAX_CENTERED: usize = 6;
pub const MAX_HUGE_SPACING: usize = 4;
pub const MAX_STOCK_ICONS: usize = 8;

struct Rule {
    needle: &'static str,
    category: Category,
    advice: &'static str,
}

const fn rule(needle: &'static str, category: Category, advice: &'static str) -> Rule {
    Rule {
        needle,
        category,
        advice,
    }
}

const GLOW: &str = "drop the glow, let contrast do the work";
const SHADOW: &str = "use one subtle shadow level or none";
const GRADIENT: &str = "use a flat fill";
const GLASS: &str = "use a solid surface";
const MOTION: &str = "animate only what explains a state change";
const RADIUS: &str = "pick one small radius and keep it";
const COPY: &str = "say what the product does, with a number or a noun";
const SHELL: &str = "put the next task on screen, not a greeting or a status line";

const RULES: &[Rule] = &[
    rule("text-shadow", Category::Glow, GLOW),
    rule("drop-shadow", Category::Glow, GLOW),
    rule("shadow-glow", Category::Glow, GLOW),
    rule("glow", Category::Glow, GLOW),
    rule("blur-3xl", Category::Glow, GLOW),
    rule("blur-2xl", Category::Glow, GLOW),
    rule("filter: blur", Category::Glow, GLOW),
    rule("box-shadow", Category::Shadow, SHADOW),
    rule("shadow-lg", Category::Shadow, SHADOW),
    rule("shadow-xl", Category::Shadow, SHADOW),
    rule("shadow-2xl", Category::Shadow, SHADOW),
    rule("shadow-inner", Category::Shadow, SHADOW),
    rule("inset 0", Category::Shadow, SHADOW),
    rule("linear-gradient", Category::Gradient, GRADIENT),
    rule("radial-gradient", Category::Gradient, GRADIENT),
    rule("conic-gradient", Category::Gradient, GRADIENT),
    rule("bg-gradient-to-", Category::Gradient, GRADIENT),
    rule("bg-linear-to-", Category::Gradient, GRADIENT),
    rule("bg-clip-text", Category::Gradient, GRADIENT),
    rule("backdrop-blur", Category::Glass, GLASS),
    rule("backdrop-filter", Category::Glass, GLASS),
    rule("bg-white/5", Category::Glass, GLASS),
    rule("bg-white/10", Category::Glass, GLASS),
    rule("glassmorphism", Category::Glass, GLASS),
    rule("animate-pulse", Category::Motion, MOTION),
    rule("animate-bounce", Category::Motion, MOTION),
    rule("animate-ping", Category::Motion, MOTION),
    rule("hover:scale-", Category::Motion, MOTION),
    rule("hover:-translate-y", Category::Motion, MOTION),
    rule("transition-all", Category::Motion, MOTION),
    rule("rounded-2xl", Category::Radius, RADIUS),
    rule("rounded-3xl", Category::Radius, RADIUS),
    rule("supercharge", Category::GenericCopy, COPY),
    rule("unlock the", Category::GenericCopy, COPY),
    rule("unleash", Category::GenericCopy, COPY),
    rule("revolutionize", Category::GenericCopy, COPY),
    rule("next-gen", Category::GenericCopy, COPY),
    rule("cutting-edge", Category::GenericCopy, COPY),
    rule("game-changer", Category::GenericCopy, COPY),
    rule("effortless", Category::GenericCopy, COPY),
    rule("seamless", Category::GenericCopy, COPY),
    rule("elevate your", Category::GenericCopy, COPY),
    rule("empower", Category::GenericCopy, COPY),
    rule("all-in-one", Category::GenericCopy, COPY),
    rule("blazing fast", Category::GenericCopy, COPY),
    rule("lightning fast", Category::GenericCopy, COPY),
    rule("ai-powered", Category::GenericCopy, COPY),
    rule("powered by ai", Category::GenericCopy, COPY),
    rule("trusted by thousands", Category::GenericCopy, COPY),
    rule("built for the future", Category::GenericCopy, COPY),
    rule("reimagined", Category::GenericCopy, COPY),
    rule("welcome back", Category::GenericCopy, SHELL),
    rule("good morning", Category::GenericCopy, SHELL),
    rule("good afternoon", Category::GenericCopy, SHELL),
    rule("good evening", Category::GenericCopy, SHELL),
    rule("all systems operational", Category::GenericCopy, SHELL),
];

const PURPLE_FAMILY: &[&str] = &["purple", "violet", "indigo", "fuchsia"];
const COLOR_PREFIXES: &[&str] = &[
    "bg-", "text-", "from-", "via-", "to-", "border-", "ring-", "shadow-", "fill-", "stroke-",
];
const STOCK_FONTS: &[&str] = &[
    "inter",
    "roboto",
    "poppins",
    "arial",
    "montserrat",
    "open sans",
];
const HUGE_SPACING: &[&str] = &[
    "py-24", "py-32", "py-40", "py-48", "gap-16", "gap-24", "my-32",
];
const PRIVILEGED: &[&str] = &["admin", "administrator", "owner", "superuser"];
const UNSAFE: &str = "default to the least privileged choice; promote on a separate screen";
const VOID_ELEMENTS: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track",
    "wbr",
];

#[must_use]
pub fn check(source: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut centered = 0;
    let mut spacing = 0;
    let mut icons = 0;
    for (index, line) in source.lines().enumerate() {
        let number = index + 1;
        let lower = line.to_ascii_lowercase();
        for rule in RULES {
            if let Some(byte) = find_word(&lower, rule.needle) {
                findings.push(at(
                    line,
                    number,
                    byte,
                    rule.needle,
                    rule.category,
                    rule.advice,
                ));
            }
        }
        purple_classes(line, &lower, number, &mut findings);
        purple_hex(line, number, &mut findings);
        stock_font(line, &lower, number, &mut findings);
        if let Some((byte, character)) = line
            .char_indices()
            .find(|&(_, character)| is_emoji(character))
        {
            findings.push(at(
                line,
                number,
                byte,
                &character.to_string(),
                Category::Emoji,
                "use a real icon or plain text",
            ));
        }
        centered += count_word(&lower, "text-center") + count_word(&lower, "text-align: center");
        spacing += HUGE_SPACING
            .iter()
            .map(|needle| count_word(&lower, needle))
            .sum::<usize>();
        icons += count_word(&lower, "lucide") + count_word(&lower, "heroicons");
    }
    totals(centered, spacing, icons, &mut findings);
    findings.extend(nested_cards(source));
    findings.extend(unsafe_defaults(source));
    findings.sort_by_key(|finding| (finding.line, finding.column));
    findings
}

fn at(
    line: &str,
    number: usize,
    byte: usize,
    snippet: &str,
    category: Category,
    advice: &str,
) -> Finding {
    Finding::new(
        category,
        number,
        line[..byte].chars().count() + 1,
        snippet,
        advice,
    )
}

fn find_word(haystack: &str, needle: &str) -> Option<usize> {
    haystack
        .match_indices(needle)
        .map(|(byte, _)| byte)
        .find(|&byte| bounded(haystack, byte, needle))
}

fn count_word(haystack: &str, needle: &str) -> usize {
    haystack
        .match_indices(needle)
        .filter(|&(byte, _)| bounded(haystack, byte, needle))
        .count()
}

fn bounded(haystack: &str, byte: usize, needle: &str) -> bool {
    let length = needle.len();
    let open_ended = !needle.ends_with(|character: char| character.is_ascii_alphanumeric());
    let before = haystack[..byte]
        .chars()
        .next_back()
        .is_some_and(|character| is_word_char(character) || character == '-');
    let after = haystack[byte + length..]
        .chars()
        .next()
        .is_some_and(|character| character.is_ascii_alphabetic());
    !before && (open_ended || !after)
}

fn purple_classes(line: &str, lower: &str, number: usize, findings: &mut Vec<Finding>) {
    for prefix in COLOR_PREFIXES {
        for color in PURPLE_FAMILY {
            let needle = format!("{prefix}{color}");
            if let Some(byte) = lower
                .match_indices(&needle)
                .map(|(byte, _)| byte)
                .find(|&byte| {
                    !lower[..byte]
                        .chars()
                        .next_back()
                        .is_some_and(|character| is_word_char(character) || character == '-')
                })
            {
                findings.push(at(
                    line,
                    number,
                    byte,
                    &needle,
                    Category::Palette,
                    "purple and indigo are the default of generated UI; pick a brand color",
                ));
                return;
            }
        }
    }
}

fn purple_hex(line: &str, number: usize, findings: &mut Vec<Finding>) {
    let bytes = line.as_bytes();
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
        if digits == 6 && is_purple(&line[index + 1..index + 7]) {
            findings.push(at(
                line,
                number,
                index,
                &line[index..index + 7],
                Category::Palette,
                "purple and indigo are the default of generated UI; pick a brand color",
            ));
        }
        index += 1 + digits;
    }
}

#[must_use]
pub fn is_purple(hex: &str) -> bool {
    let channel = |range: std::ops::Range<usize>| {
        hex.get(range)
            .and_then(|digits| u8::from_str_radix(digits, 16).ok())
            .map(f64::from)
    };
    let (Some(red), Some(green), Some(blue)) = (channel(0..2), channel(2..4), channel(4..6)) else {
        return false;
    };
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let delta = max - min;
    if max <= 0.0 || delta / max < 0.35 || max < 60.0 {
        return false;
    }
    let hue = if (max - red).abs() < f64::EPSILON {
        60.0 * ((green - blue) / delta).rem_euclid(6.0)
    } else if (max - green).abs() < f64::EPSILON {
        60.0 * ((blue - red) / delta + 2.0)
    } else {
        60.0 * ((red - green) / delta + 4.0)
    };
    (235.0..=300.0).contains(&hue)
}

fn stock_font(line: &str, lower: &str, number: usize, findings: &mut Vec<Finding>) {
    if !lower.contains("font") {
        return;
    }
    for font in STOCK_FONTS {
        if let Some(byte) = find_word(lower, font) {
            findings.push(at(
                line,
                number,
                byte,
                font,
                Category::Font,
                "pick a typeface with character and pair it on purpose",
            ));
            return;
        }
    }
}

fn totals(centered: usize, spacing: usize, icons: usize, findings: &mut Vec<Finding>) {
    if centered > MAX_CENTERED {
        findings.push(Finding::new(
            Category::Layout,
            1,
            1,
            format!("{centered} centered blocks"),
            "align text to a grid; center only the hero",
        ));
    }
    if spacing > MAX_HUGE_SPACING {
        findings.push(Finding::new(
            Category::Layout,
            1,
            1,
            format!("{spacing} oversized gaps"),
            "tighten spacing so content carries the page",
        ));
    }
    if icons > MAX_STOCK_ICONS {
        findings.push(Finding::new(
            Category::Icons,
            1,
            1,
            format!("{icons} stock icon references"),
            "fewer icons, drawn or chosen for this product",
        ));
    }
}

#[derive(Debug)]
struct Open {
    name: String,
    card: bool,
}

fn nested_cards(source: &str) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut stack: Vec<Open> = Vec::new();
    let mut rest = source;
    let mut consumed = 0;
    while let Some(open) = rest.find('<') {
        let after = &rest[open..];
        let Some(end) = after.find('>') else {
            break;
        };
        let tag = &after[..=end];
        let position = consumed + open;
        consumed += open + end + 1;
        rest = &after[end + 1..];
        let body = tag.trim_start_matches('<');
        if body.starts_with('!') || body.starts_with('?') {
            continue;
        }
        let closing = body.starts_with('/');
        let name: String = body
            .trim_start_matches('/')
            .chars()
            .take_while(|character| {
                character.is_ascii_alphanumeric() || *character == '-' || *character == '.'
            })
            .collect::<String>()
            .to_ascii_lowercase();
        if name.is_empty() {
            continue;
        }
        if closing {
            if let Some(found) = stack.iter().rposition(|entry| entry.name == name) {
                stack.truncate(found);
            }
            continue;
        }
        let card = is_card(tag);
        if card && stack.iter().any(|entry| entry.card) {
            let line = source[..position].matches('\n').count() + 1;
            let column = source[..position]
                .rsplit('\n')
                .next()
                .map_or(0, |prefix| prefix.chars().count())
                + 1;
            findings.push(Finding::new(
                Category::Nesting,
                line,
                column,
                format!("<{name}>"),
                "a bordered or shadowed box inside another one; remove one layer",
            ));
        }
        let self_closing = tag.ends_with("/>") || VOID_ELEMENTS.contains(&name.as_str());
        if !self_closing {
            stack.push(Open { name, card });
        }
    }
    findings
}

fn class_value(tag: &str) -> Option<&str> {
    ["class=\"", "classname=\"", "class='", "classname='"]
        .iter()
        .find_map(|key| {
            let lower = tag.to_ascii_lowercase();
            let start = lower.find(key)? + key.len();
            let quote = key.chars().next_back()?;
            let length = tag[start..].find(quote)?;
            Some(&tag[start..start + length])
        })
}

fn is_card(tag: &str) -> bool {
    let style_border = {
        let lower = tag.to_ascii_lowercase();
        lower.contains("border:") || lower.contains("box-shadow")
    };
    style_border
        || class_value(tag).is_some_and(|classes| {
            classes.split_whitespace().any(|token| {
                let token = token.rsplit(':').next().unwrap_or(token);
                let border = token == "border"
                    || (token.starts_with("border-")
                        && !matches!(token, "border-none" | "border-0" | "border-transparent")
                        && !token.starts_with("border-t")
                        && !token.starts_with("border-b")
                        && !token.starts_with("border-l")
                        && !token.starts_with("border-r")
                        && !token.starts_with("border-x")
                        && !token.starts_with("border-y"));
                border
                    || token.starts_with("ring-")
                    || (token.starts_with("shadow") && token != "shadow-none")
            })
        })
}

struct Choice {
    line: usize,
    column: usize,
    chosen: bool,
    privileged: bool,
}

fn unsafe_defaults(source: &str) -> Vec<Finding> {
    let lower = source.to_ascii_lowercase();
    let mut findings = Vec::new();
    let mut options: Option<Vec<Choice>> = None;
    let mut cursor = 0;
    while let Some(open) = lower[cursor..].find('<') {
        let start = cursor + open;
        let Some(length) = lower[start..].find('>') else {
            break;
        };
        let tag = &lower[start + 1..start + length];
        cursor = start + length + 1;
        let name: String = tag
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '/')
            .collect();
        let line = lower[..start].matches('\n').count() + 1;
        let line_start = lower[..start].rfind('\n').map_or(0, |index| index + 1);
        let column = source[line_start..start].chars().count() + 1;
        match name.as_str() {
            "select" => options = Some(Vec::new()),
            "option" => {
                if let Some(list) = options.as_mut() {
                    let label_end = lower[cursor..]
                        .find('<')
                        .map_or(lower.len(), |index| cursor + index);
                    let label = &lower[cursor..label_end];
                    list.push(Choice {
                        line,
                        column,
                        chosen: find_word(tag, "selected").is_some(),
                        privileged: privileged(tag) || privileged(label),
                    });
                }
            }
            "/select" => {
                if let Some(list) = options.take() {
                    let default = list
                        .iter()
                        .find(|choice| choice.chosen)
                        .or_else(|| list.first());
                    if let Some(choice) = default.filter(|choice| choice.privileged) {
                        findings.push(Finding::new(
                            Category::UnsafeDefault,
                            choice.line,
                            choice.column,
                            "privileged option is the default",
                            UNSAFE,
                        ));
                    }
                }
            }
            "input" => {
                let toggle =
                    find_word(tag, "radio").is_some() || find_word(tag, "checkbox").is_some();
                if toggle && find_word(tag, "checked").is_some() && privileged(tag) {
                    findings.push(Finding::new(
                        Category::UnsafeDefault,
                        line,
                        column,
                        "privileged choice is checked",
                        UNSAFE,
                    ));
                }
            }
            _ => {}
        }
    }
    findings
}

fn privileged(text: &str) -> bool {
    PRIVILEGED
        .iter()
        .any(|word| find_word(text, word).is_some())
}
