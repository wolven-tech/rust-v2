use std::time::{Duration, UNIX_EPOCH};
use xtask::ssg_template::{canonical_count, page_needs_render};

/// An unrendered template: no canonical link.
const TEMPLATE: &str = "<!DOCTYPE html>\n<html lang=\"en\">\n  <head>\n    <meta charset=\"UTF-8\" />\n    <link rel=\"alternate\" type=\"text/plain\" href=\"/llms.txt\" />\n    <link rel=\"preload\" as=\"script\" href=\"/./assets/web-dxh2ea882dbc831bf24.js\" crossorigin>\n  </head>\n  <body>\n    <div id=\"main\"></div>\n    <script type=\"module\" async src=\"/./assets/web-dxh2ea882dbc831bf24.js\"></script>\n  </body>\n</html>\n";

/// A page rendered into it: one canonical link.
const HOME: &str = "<title>Home | rv2</title><!DOCTYPE html>\n<html lang=\"en\">\n  <head>\n    <meta charset=\"UTF-8\" />\n    <link rel=\"alternate\" type=\"text/plain\" href=\"/llms.txt\" />\n    <link rel=\"preload\" as=\"script\" href=\"/./assets/web-dxh2ea882dbc831bf24.js\" crossorigin>\n  <meta name=\"description\" content=\"Home\"/><link rel=\"canonical\" href=\"https://example.com/\"/><script type=\"application/ld+json\">{}</script></head>\n  <body>\n    <div id=\"main\"><div class=\"shell\" data-node-hydration=\"0\"><p>Home</p></div><script>window.initial_dioxus_hydration_data=\"AA==\";</script></div>\n    <script type=\"module\" async src=\"/./assets/web-dxh2ea882dbc831bf24.js\"></script>\n  </body>\n</html>\n";

#[test]
fn a_page_rendered_once_has_one_canonical_and_the_template_none() {
    assert_eq!(canonical_count(HOME), 1);
    assert_eq!(canonical_count(TEMPLATE), 0);
}

#[test]
fn a_current_page_with_one_canonical_is_kept() {
    let built = UNIX_EPOCH + Duration::from_secs(100);
    let written = Some(built + Duration::from_secs(1));
    assert!(!page_needs_render(written, built, Some(HOME)));
}

#[test]
fn a_missing_or_older_page_is_rendered_again() {
    let built = UNIX_EPOCH + Duration::from_secs(100);
    assert!(page_needs_render(None, built, None));
    assert!(page_needs_render(None, built, Some(HOME)));
    assert!(page_needs_render(
        Some(built - Duration::from_secs(1)),
        built,
        Some(HOME)
    ));
}

#[test]
fn a_template_or_a_page_inside_another_page_is_rendered_again() {
    let built = UNIX_EPOCH + Duration::from_secs(100);
    let written = Some(built + Duration::from_secs(1));
    let nested = HOME.replace(
        "</head>",
        "<link rel=\"canonical\" href=\"https://example.com/about/\"/></head>",
    );
    assert!(page_needs_render(written, built, Some(TEMPLATE)));
    assert!(page_needs_render(written, built, Some(&nested)));
    assert!(page_needs_render(written, built, None));
}

#[test]
fn a_second_json_ld_block_does_not_make_a_page_stale() {
    let built = UNIX_EPOCH + Duration::from_secs(100);
    let written = Some(built + Duration::from_secs(1));
    let faq = HOME.replace(
        "</head>",
        "<script type=\"application/ld+json\">{}</script></head>",
    );
    assert!(!page_needs_render(written, built, Some(&faq)));
}
