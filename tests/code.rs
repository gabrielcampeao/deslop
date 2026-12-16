use std::path::Path;

use deslop::code::{check, Language};
use deslop::finding::Category;

fn categories(source: &str, language: Language) -> Vec<Category> {
    check(source, language)
        .into_iter()
        .map(|finding| finding.category)
        .collect()
}

#[test]
fn language_comes_from_extension() {
    assert_eq!(Language::from_path(Path::new("a.rs")), Some(Language::Rust));
    assert_eq!(
        Language::from_path(Path::new("a.TS")),
        Some(Language::CStyle)
    );
    assert_eq!(Language::from_path(Path::new("a.py")), Some(Language::Hash));
    assert_eq!(Language::from_path(Path::new("a.css")), Some(Language::Css));
    assert_eq!(Language::from_path(Path::new("a.md")), None);
}

#[test]
fn rust_line_and_block_comments_are_found() {
    let source = "fn a() {}\n// note\nfn b() {}\n/* block\nstill */\n";
    let findings = check(source, Language::Rust);
    assert_eq!(findings.len(), 2);
    assert_eq!((findings[0].line, findings[0].column), (2, 1));
    assert_eq!(findings[1].line, 4);
}

#[test]
fn urls_inside_strings_are_not_comments() {
    let source = "let a = \"http://x\";\nlet b = r#\"say \"//\" now\"#;\nlet c = '/';\n";
    assert_eq!(categories(source, Language::Rust).len(), 0);
}

#[test]
fn lifetimes_do_not_open_strings() {
    let source = "fn f<'a>(x: &'a str) -> &'a str { x }\n// tail\n";
    assert_eq!(categories(source, Language::Rust), vec![Category::Comment]);
}

#[test]
fn escaped_quotes_stay_inside_strings() {
    let source = "const s = \"a \\\" // b\";\nconst t = `x // y`;\n";
    assert_eq!(categories(source, Language::CStyle).len(), 0);
}

#[test]
fn hash_comments_skip_shebang_and_strings() {
    let source = "#!/bin/sh\necho \"# not\"\nx=1 # yes\ny=${#x}\n";
    assert_eq!(categories(source, Language::Hash), vec![Category::Comment]);
}

#[test]
fn python_triple_strings_hide_hashes() {
    let source = "s = \"\"\"\n# inside\n\"\"\"\n";
    assert_eq!(categories(source, Language::Hash).len(), 0);
}

#[test]
fn unfinished_markers_and_stubs_are_found() {
    let marker = ["TO", "DO"].concat();
    let stub = ["to", "do!()"].concat();
    let source = format!("let a = \"{marker} later\";\nfn f() {{ {stub} }}\n");
    let found = categories(&source, Language::Rust);
    assert!(found.contains(&Category::Unfinished));
    assert!(found.contains(&Category::Stub));
}

#[test]
fn marker_inside_a_word_is_ignored() {
    let word = ["TO", "DOS"].concat();
    assert_eq!(
        categories(&format!("let {word} = 1;\n"), Language::Rust).len(),
        0
    );
}

#[test]
fn python_pass_body_is_a_stub() {
    let source = "def f():\n    pass\n";
    assert_eq!(categories(source, Language::Hash), vec![Category::Stub]);
}

#[test]
fn css_double_slash_in_url_is_fine() {
    let source = "a { background: url(http://x/y.png); }\n/* note */\n";
    assert_eq!(categories(source, Language::Css), vec![Category::Comment]);
}

#[test]
fn lifetime_before_block_comment_is_not_a_char() {
    let source = "fn f<'a>(x: &'a/* c */str) {}\n";
    assert_eq!(categories(source, Language::Rust), vec![Category::Comment]);
}
