use deslop::finding::Category;
use deslop::svg::{check, palette, strip};

const DIRTY: &str = r##"<?xml version="1.0"?>
<!-- Generator: Tool -->
<svg xmlns="http://www.w3.org/2000/svg" xmlns:inkscape="http://www.inkscape.org/namespaces/inkscape" inkscape:version="1.3" width="10" height="10">
<metadata><rdf:RDF><dc:creator>someone</dc:creator></rdf:RDF></metadata>
<sodipodi:namedview id="n"/>
<title>Mark</title>
<rect x="0" y="0" width="10" height="10" fill="#111111" inkscape:label="box"/>
</svg>
"##;

#[test]
fn strip_removes_comments_metadata_and_editor_attributes() {
    let clean = strip(DIRTY);
    for gone in [
        "<!--", "metadata", "rdf:", "dc:", "inkscape", "sodipodi", "someone",
    ] {
        assert!(!clean.contains(gone), "still has {gone}: {clean}");
    }
    for kept in [
        "<title>Mark</title>",
        "fill=\"#111111\"",
        "xmlns=\"http://www.w3.org/2000/svg\"",
        "<?xml",
    ] {
        assert!(clean.contains(kept), "lost {kept}: {clean}");
    }
}

#[test]
fn stripped_file_checks_clean() {
    assert_eq!(check(&strip(DIRTY)).len(), 0);
}

#[test]
fn strip_is_idempotent() {
    let once = strip(DIRTY);
    assert_eq!(strip(&once), once);
}

#[test]
fn glow_effects_are_reported() {
    let svg = "<svg><filter id=\"g\"><feGaussianBlur stdDeviation=\"4\"/></filter></svg>";
    let found: Vec<Category> = check(svg)
        .into_iter()
        .map(|finding| finding.category)
        .collect();
    assert!(found.iter().all(|category| *category == Category::Glow));
    assert_eq!(found.len(), 2);
}

#[test]
fn palette_expands_short_hex_and_dedupes() {
    let colors =
        palette("<a fill=\"#FFF\" stroke=\"#ffffff\"/><b fill=\"#0969da\"/> #12345 &#123;");
    assert_eq!(
        colors.into_iter().collect::<Vec<_>>(),
        vec!["#0969da", "#ffffff"]
    );
}

#[test]
fn wide_palette_is_reported() {
    let svg = "<svg fill=\"#000\" a=\"#111\" b=\"#222\" c=\"#333\" d=\"#444\" e=\"#555\"/>";
    let found: Vec<Category> = check(svg)
        .into_iter()
        .map(|finding| finding.category)
        .collect();
    assert_eq!(found, vec![Category::Palette]);
}

#[test]
fn nested_and_self_closing_children_do_not_swallow_the_document() {
    let svg =
        "<svg><metadata><metadata/><metadatax/><metadata>a</metadata></metadata><rect/></svg>";
    assert_eq!(strip(svg), "<svg><rect/></svg>");
}

#[test]
fn text_after_a_nested_close_stays_removed() {
    let svg = "<svg><metadata><metadata>a</metadata>leak</metadata><rect/></svg>";
    assert_eq!(strip(svg), "<svg><rect/></svg>");
}
