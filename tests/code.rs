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

#[test]
fn apostrophe_in_plain_text_does_not_hide_comments() {
    let jsx = "const a = <p>don't stop</p>;\n// first\n";
    assert_eq!(check(jsx, Language::CStyle).len(), 1);

    let yaml = "name: don't\n# note\n";
    assert_eq!(check(yaml, Language::Hash).len(), 1);

    let open_quote = "const a = <p>rock 'n roll</p>;\n// second\n";
    assert_eq!(check(open_quote, Language::CStyle).len(), 1);
}

#[test]
fn comment_markers_inside_strings_stay_ignored() {
    let template = "const s = `a\n// text`;\nconst u = 'a // b';\n";
    assert_eq!(categories(template, Language::CStyle), []);

    let python = "a = r'x # y'\nb = '''one\n# two'''\n";
    assert_eq!(categories(python, Language::Hash), []);

    let shell = "echo 'one\n# two'\n";
    assert_eq!(categories(shell, Language::Hash), []);
}

#[test]
fn quotes_next_to_a_word_still_open_a_string() {
    for source in [
        "import a from'http://x';\n",
        "case'//a': break;\n",
        "case's': f('//a');\n",
        "const a = 'x\\\r\n// text';\r\n",
    ] {
        assert_eq!(categories(source, Language::CStyle), [], "{source}");
    }
    for source in ["grep -e'x # y' f\n", "A=pre'\n# x\n'\n", "%q'a # b'\n"] {
        assert_eq!(categories(source, Language::Hash), [], "{source}");
    }
}

#[test]
fn multiline_strings_of_other_languages_are_not_comments() {
    for source in [
        "String s = \"\"\"\n// inside\n\"\"\";\n",
        "var s = @\"a\n// inside\";\n",
        "var s = '''\n// inside\n''';\n",
    ] {
        assert_eq!(categories(source, Language::CStyle), [], "{source}");
    }
}
