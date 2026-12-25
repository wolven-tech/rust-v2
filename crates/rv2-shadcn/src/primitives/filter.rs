//! Filtering and ranking for Command and Combobox, in the spirit of `cmdk`'s
//! command score: a case-insensitive match scores higher when it is a prefix,
//! when it starts a word, and when its characters sit close together. Zero
//! means no match.

/// How well `query` matches `text` (and its `keywords`), from 0 (no match)
/// to 1 (equal). An empty query matches everything with 1.
pub fn score(text: &str, keywords: &[String], query: &str) -> f64 {
    let query = query.trim().to_lowercase();
    if query.is_empty() {
        return 1.0;
    }
    let mut best = one(&text.to_lowercase(), &query);
    for keyword in keywords {
        best = best.max(one(&keyword.to_lowercase(), &query) * 0.9);
    }
    best
}

fn one(text: &str, query: &str) -> f64 {
    if text == query {
        return 1.0;
    }
    if text.starts_with(query) {
        return 0.9;
    }
    if let Some(at) = text.find(query) {
        let word_start = text[..at].ends_with([' ', '-', '_', '/']);
        return if word_start { 0.8 } else { 0.6 };
    }
    // Subsequence: every query character in order, penalised by the gaps.
    let mut gaps = 0usize;
    let mut chars = text.chars();
    for wanted in query.chars() {
        let mut skipped = 0;
        loop {
            match chars.next() {
                Some(ch) if ch == wanted => break,
                Some(_) => skipped += 1,
                None => return 0.0,
            }
        }
        gaps += skipped;
    }
    (0.5 - gaps as f64 * 0.02).max(0.05)
}

/// The indices of `items` that match `query`, best first; ties keep their order.
pub fn rank(items: &[(String, Vec<String>)], query: &str) -> Vec<usize> {
    let mut scored: Vec<(usize, f64)> = items
        .iter()
        .enumerate()
        .map(|(at, (text, keywords))| (at, score(text, keywords, query)))
        .filter(|(_, score)| *score > 0.0)
        .collect();
    scored.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    scored.into_iter().map(|(at, _)| at).collect()
}
