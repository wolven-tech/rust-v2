//! Resizable panels: sizes in percent, moved by a handle between two panels.

/// `sizes` with the handle between panel `handle` and `handle + 1` moved by
/// `delta` percent (positive grows the panel before it). Each panel keeps at
/// least its `min` and at most its `max`; the pair's total is preserved.
pub fn move_handle(
    sizes: &[f64],
    mins: &[f64],
    maxs: &[f64],
    handle: usize,
    delta: f64,
) -> Vec<f64> {
    let mut next = sizes.to_vec();
    if handle + 1 >= sizes.len() {
        return next;
    }
    let (before, after) = (handle, handle + 1);
    let total = sizes[before] + sizes[after];
    let min_of = |at: usize| mins.get(at).copied().unwrap_or(0.0);
    let max_of = |at: usize| maxs.get(at).copied().unwrap_or(100.0);
    let low = min_of(before).max(total - max_of(after));
    let high = max_of(before).min(total - min_of(after));
    if low > high {
        return next;
    }
    let grown = (sizes[before] + delta).clamp(low, high);
    next[before] = round(grown);
    next[after] = round(total - grown);
    next
}

/// The keyboard move for a separator (WAI-ARIA window splitter): arrows by
/// `step` percent along the group's axis, Home and End to the before panel's
/// min and max. `None` for other keys.
pub fn key_delta(
    key: &str,
    vertical: bool,
    step: f64,
    before: f64,
    min: f64,
    max: f64,
) -> Option<f64> {
    match (key, vertical) {
        ("ArrowRight", false) | ("ArrowDown", true) => Some(step),
        ("ArrowLeft", false) | ("ArrowUp", true) => Some(-step),
        ("Home", _) => Some(min - before),
        ("End", _) => Some(max - before),
        _ => None,
    }
}

fn round(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}
