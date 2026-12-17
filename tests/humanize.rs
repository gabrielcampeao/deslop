use deslop::humanize::humanize;

#[test]
fn em_dash_becomes_comma() {
    assert_eq!(humanize("Fast \u{2014} and cheap."), "Fast, and cheap.");
}

#[test]
fn digit_range_uses_to() {
    assert_eq!(humanize("Pages 10\u{2013}20."), "Pages 10 to 20.");
}

#[test]
fn hyphenated_compound_is_split() {
    assert_eq!(
        humanize("A state-of-the-art model."),
        "A state of the art model."
    );
}

#[test]
fn email_keeps_one_word() {
    assert_eq!(humanize("Send an e-mail now."), "Send an email now.");
}

#[test]
fn opener_is_removed_and_next_word_capitalized() {
    assert_eq!(
        humanize("Certainly! It's important to note that the cache is cold."),
        "The cache is cold."
    );
}

#[test]
fn stock_word_keeps_case() {
    assert_eq!(
        humanize("Furthermore, we leverage Rust."),
        "Also, we use Rust."
    );
}

#[test]
fn conclusion_filler_is_removed() {
    assert_eq!(humanize("In conclusion, ship it."), "Ship it.");
}

#[test]
fn closing_pleasantry_is_removed() {
    assert_eq!(
        humanize("Run the tests. I hope this helps!"),
        "Run the tests."
    );
}

#[test]
fn smart_quotes_and_ellipsis_are_plain() {
    assert_eq!(
        humanize("\u{201C}Wait\u{2026}\u{201D} he said."),
        "\"Wait...\" he said."
    );
}

#[test]
fn hidden_characters_and_emoji_are_removed() {
    assert_eq!(humanize("Done\u{200B} \u{2705} now."), "Done now.");
}

#[test]
fn inline_code_is_untouched() {
    assert_eq!(
        humanize("Call `leverage-mode \u{2014} x` then go."),
        "Call `leverage-mode \u{2014} x` then go."
    );
}

#[test]
fn fenced_code_is_untouched() {
    let input = "Intro.\n```\nlet a = b - c; \u{2014}\n```\nOut.\n";
    assert_eq!(humanize(input), input);
}

#[test]
fn list_item_keeps_marker() {
    assert_eq!(humanize("- Great question! Use a lock."), "- Use a lock.");
}

#[test]
fn indentation_and_line_endings_survive() {
    assert_eq!(
        humanize("    plain line\r\nnext\n"),
        "    plain line\r\nnext\n"
    );
}

#[test]
fn words_inside_other_words_are_kept() {
    assert_eq!(humanize("The harnessed horse."), "The harnessed horse.");
}

#[test]
fn clean_text_is_unchanged() {
    let input = "Measure first. Then cut the slow path.";
    assert_eq!(humanize(input), input);
}

#[test]
fn urls_survive_rewrite() {
    let input = "Read https://example.dev/state-of-the-art and [this](a-b.md).";
    assert_eq!(humanize(input), input);
}

#[test]
fn dash_after_comma_leaves_one_comma() {
    assert_eq!(humanize("Fast, \u{2014} cheap."), "Fast, cheap.");
}

#[test]
fn removed_word_leaves_no_orphan_mark() {
    assert_eq!(
        humanize("Docs at https://x.dev. Arguably?"),
        "Docs at https://x.dev."
    );
    assert_eq!(humanize("It works. Certainly!"), "It works.");
}

#[test]
fn removed_word_leaves_no_empty_parentheses() {
    assert_eq!(
        humanize("Docs at https://x.dev (arguably)."),
        "Docs at https://x.dev."
    );
    assert_eq!(humanize("Use it (arguably) now."), "Use it now.");
}

#[test]
fn real_question_marks_stay() {
    assert_eq!(humanize("Why? Because. Really?!"), "Why? Because. Really?!");
    assert_eq!(humanize("Wait... what?"), "Wait... what?");
    assert_eq!(humanize("Call f() now."), "Call f() now.");
}

#[test]
fn dropped_mark_keeps_output_stable() {
    let once = humanize(". ? ");
    assert_eq!(humanize(&once), once);
    assert_eq!(
        humanize("Read http://x.y. Arguably?0 more"),
        "Read http://x.y. 0 more"
    );
}

#[test]
fn prose_after_a_bare_url_is_still_cleaned() {
    let once = deslop::humanize::humanize_line("see http://:\u{202f};d now");
    assert!(!once.contains('\u{202f}'), "{once:?}");
    let twice = deslop::humanize::humanize_line("x http://, \u{2026}0");
    assert!(!twice.contains('\u{2026}'), "{twice:?}");
    assert!(twice.starts_with("x http://,"), "{twice:?}");
}
