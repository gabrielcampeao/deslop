use deslop::finding::Category;
use deslop::text::check;

fn categories(input: &str) -> Vec<Category> {
    check(input)
        .findings
        .into_iter()
        .map(|finding| finding.category)
        .collect()
}

#[test]
fn clean_prose_has_no_findings() {
    assert_eq!(
        categories("Measure first. Then cut the slow path.").len(),
        0
    );
}

#[test]
fn every_marker_family_is_found() {
    let found = categories(
        "Great question! We delve \u{2014} into a state-of-the-art \u{1F680} idea\u{200B}. Arguably fine.",
    );
    for expected in [
        Category::Sycophancy,
        Category::StockPhrase,
        Category::Punctuation,
        Category::Emoji,
        Category::InvisibleChar,
        Category::Hedging,
    ] {
        assert!(found.contains(&expected), "missing {expected}");
    }
}

#[test]
fn positions_are_one_based_characters() {
    let report = check("ok\n\u{00E9}t\u{00E9} \u{2014} x");
    let finding = &report.findings[0];
    assert_eq!((finding.line, finding.column), (2, 5));
}

#[test]
fn code_spans_and_fences_are_ignored() {
    assert_eq!(
        categories("Use `delve` here.\n```\nrobust \u{2014}\n```\n").len(),
        0
    );
}

#[test]
fn density_counts_per_hundred_words() {
    let report = check("robust word word word");
    assert!((report.density() - 25.0).abs() < f64::EPSILON);
}

#[test]
fn empty_input_has_zero_density() {
    assert!(check("").density().abs() < f64::EPSILON);
}

#[test]
fn links_tags_and_urls_are_ignored() {
    let input = "<a href=\"#1-quick-start\">Go</a> see [docs](docs/how-it-works.md) or https://x.dev/a-b now.";
    assert_eq!(categories(input).len(), 0);
}

#[test]
fn phrase_inside_a_longer_word_is_ignored() {
    assert_eq!(categories("An unrobust idea.").len(), 0);
}

#[test]
fn lone_hyphens_are_not_compounds() {
    assert_eq!(categories("- item -flag x- y 3-4").len(), 0);
}
