use deslop::finding::Category;
use deslop::ui::{check, is_purple};

fn categories(source: &str) -> Vec<Category> {
    check(source)
        .into_iter()
        .map(|finding| finding.category)
        .collect()
}

#[test]
fn plain_page_is_clean() {
    let page = "<main class=\"grid gap-4 p-6\">\n<h1 class=\"text-3xl font-semibold\">Invoices in 30 seconds</h1>\n<p class=\"text-neutral-700\">Upload a CSV, get PDFs.</p>\n</main>\n";
    assert_eq!(categories(page).len(), 0);
}

#[test]
fn every_visual_family_is_found() {
    let page = "<div class=\"bg-gradient-to-r from-purple-500 to-fuchsia-500 shadow-2xl backdrop-blur rounded-3xl animate-pulse\">\u{1F680} Supercharge your flow</div>\n<style>body { font-family: Inter, sans-serif; text-shadow: 0 0 20px #7c3aed; }</style>\n";
    let found = categories(page);
    for expected in [
        Category::Gradient,
        Category::Palette,
        Category::Shadow,
        Category::Glass,
        Category::Radius,
        Category::Motion,
        Category::Emoji,
        Category::GenericCopy,
        Category::Font,
        Category::Glow,
    ] {
        assert!(found.contains(&expected), "missing {expected}");
    }
}

#[test]
fn nested_cards_are_reported_once_per_inner_box() {
    let page = "<section class=\"border rounded-xl\">\n  <div class=\"shadow-lg\">\n    <img src=\"a.png\">\n    <p class=\"ring-1\">x</p>\n  </div>\n</section>\n<div class=\"border\">alone</div>\n";
    let nesting: Vec<(usize, usize)> = check(page)
        .into_iter()
        .filter(|finding| finding.category == Category::Nesting)
        .map(|finding| (finding.line, finding.column))
        .collect();
    assert_eq!(nesting, vec![(2, 3), (4, 5)]);
}

#[test]
fn one_sided_borders_are_not_cards() {
    let page = "<div class=\"border\"><div class=\"border-b border-t-2\">row</div></div>\n";
    assert_eq!(categories(page).len(), 0);
}

#[test]
fn purple_hue_detection() {
    for purple in ["7c3aed", "6366f1", "a855f7", "8b5cf6"] {
        assert!(is_purple(purple), "{purple}");
    }
    for other in ["0969da", "1f2328", "ffffff", "dc2626", "16a34a", "6b7280"] {
        assert!(!is_purple(other), "{other}");
    }
}

#[test]
fn words_inside_identifiers_do_not_match() {
    assert_eq!(
        categories("<p>The interview went well. Unglowing review.</p>\n").len(),
        0
    );
}

#[test]
fn layout_totals_report_centered_pages() {
    let page = "<p class=\"text-center\">a</p>\n".repeat(7);
    assert_eq!(categories(&page), vec![Category::Layout]);
}

#[test]
fn centered_threshold_is_exclusive() {
    let page = "<p class=\"text-center\">a</p>\n".repeat(6);
    assert_eq!(categories(&page).len(), 0);
}

#[test]
fn needle_followed_by_letters_does_not_match() {
    assert_eq!(
        categories("<p>A glowing review of empowerment.</p>\n").len(),
        0
    );
}

#[test]
fn app_shell_filler_copy_is_found() {
    for line in [
        "<h1>Welcome back, Ana</h1>",
        "<h1>Good morning, Dana</h1>",
        "<h2>Good afternoon</h2>",
        "<p>Good evening, Rui</p>",
        "<p>Relationships reimagined</p>",
        "<span>All systems operational</span>",
    ] {
        assert!(categories(line).contains(&Category::GenericCopy), "{line}");
    }
}

#[test]
fn open_sans_is_a_stock_font() {
    let page = "<style>body { font-family: 'Open Sans', sans-serif; }</style>\n";
    assert!(categories(page).contains(&Category::Font));
}

fn unsafe_lines(source: &str) -> Vec<usize> {
    check(source)
        .into_iter()
        .filter(|finding| finding.category == Category::UnsafeDefault)
        .map(|finding| finding.line)
        .collect()
}

#[test]
fn preselected_admin_role_is_unsafe() {
    let page = "<select name=\"role\">\n<option>Viewer</option>\n<option selected>Admin</option>\n</select>\n";
    assert_eq!(unsafe_lines(page), vec![3]);
}

#[test]
fn admin_as_first_option_is_the_default() {
    let page = "<select name=\"role\"><option>Admin</option><option>Viewer</option></select>\n";
    assert_eq!(unsafe_lines(page), vec![1]);
}

#[test]
fn checked_owner_radio_is_unsafe() {
    let page = "<input type=\"radio\" name=\"role\" value=\"owner\" checked>\n";
    assert_eq!(unsafe_lines(page), vec![1]);
}

#[test]
fn safe_role_defaults_pass() {
    let page = "<select name=\"role\">\n<option selected>Viewer</option>\n<option>Admin</option>\n</select>\n<select><option>Sales rep</option><option>Admin</option></select>\n<input type=\"radio\" value=\"viewer\" checked>\n<input type=\"radio\" value=\"admin\">\n<p>Admins are promoted in settings.</p>\n";
    assert_eq!(unsafe_lines(page), Vec::<usize>::new());
}
