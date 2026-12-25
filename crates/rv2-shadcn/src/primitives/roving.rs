//! Roving focus: which item of a composite widget an arrow key moves to.
//!
//! Pure, so tabs, radio groups, toggle groups, menus and listboxes share one
//! tested model. Disabled items are skipped; `looping` wraps at the ends.

/// Which arrow keys move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Axis {
    #[default]
    Horizontal,
    Vertical,
    Both,
}

/// The index focus moves to from `current` on `key`, or `None` when the key
/// is not a navigation key or every item is disabled.
pub fn step(
    current: Option<usize>,
    disabled: &[bool],
    key: &str,
    axis: Axis,
    rtl: bool,
    looping: bool,
) -> Option<usize> {
    let len = disabled.len();
    if len == 0 || disabled.iter().all(|&off| off) {
        return None;
    }
    let horizontal = matches!(axis, Axis::Horizontal | Axis::Both);
    let vertical = matches!(axis, Axis::Vertical | Axis::Both);
    let (forward, backward) = if rtl {
        ("ArrowLeft", "ArrowRight")
    } else {
        ("ArrowRight", "ArrowLeft")
    };
    let first = || (0..len).find(|&at| !disabled[at]);
    let last = || (0..len).rev().find(|&at| !disabled[at]);
    let delta: isize = match key {
        "Home" | "PageUp" => return first(),
        "End" | "PageDown" => return last(),
        k if horizontal && k == forward => 1,
        k if horizontal && k == backward => -1,
        "ArrowDown" if vertical => 1,
        "ArrowUp" if vertical => -1,
        _ => return None,
    };
    let Some(start) = current else {
        return if delta > 0 { first() } else { last() };
    };
    let mut at = start as isize;
    for _ in 0..len {
        at += delta;
        if at < 0 || at >= len as isize {
            if !looping {
                return Some(start);
            }
            at = at.rem_euclid(len as isize);
        }
        if !disabled[at as usize] {
            return Some(at as usize);
        }
    }
    Some(start)
}

/// Typeahead: the next enabled item after `current` whose label starts with
/// `query`, compared case-insensitively. A query of one repeated letter
/// cycles through the items starting with that letter.
pub fn typeahead(
    labels: &[String],
    disabled: &[bool],
    current: Option<usize>,
    query: &str,
) -> Option<usize> {
    if query.is_empty() || labels.is_empty() {
        return None;
    }
    let query = query.to_lowercase();
    let mut chars = query.chars();
    let first_char = chars.next()?;
    let repeated = query.chars().all(|ch| ch == first_char);
    let needle: String = if repeated {
        first_char.to_string()
    } else {
        query.clone()
    };
    let len = labels.len();
    let start = match current {
        Some(at) if repeated || query.chars().count() == 1 => at + 1,
        Some(at) => at,
        None => 0,
    };
    (0..len).map(|offset| (start + offset) % len).find(|&at| {
        !disabled.get(at).copied().unwrap_or(false)
            && labels[at].to_lowercase().starts_with(&needle)
    })
}
