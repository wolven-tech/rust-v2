//! Which SSG pages `complete_ssg` renders again, and how it checks the result.

use std::time::SystemTime;

/// Every rendered page carries exactly one canonical link; the template has
/// none, and a page rendered inside another page's template has two.
const CANONICAL: &str = "rel=\"canonical\"";

pub fn canonical_count(html: &str) -> usize {
    html.matches(CANONICAL).count()
}

/// Whether a static route's page must be rendered again: it is absent, older
/// than the server binary that would render it, or not exactly one page.
pub fn page_needs_render(
    written: Option<SystemTime>,
    built: SystemTime,
    html: Option<&str>,
) -> bool {
    written.is_none_or(|written| written < built)
        || html.is_none_or(|html| canonical_count(html) != 1)
}
