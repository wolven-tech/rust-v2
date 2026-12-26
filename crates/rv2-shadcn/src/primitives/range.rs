//! The slider's value model: keyboard steps, clamping and snapping.

/// `value` moved by `key` (WAI-ARIA slider pattern): arrows by one step,
/// Page Up/Down and Shift+arrow by ten, Home and End to the ends. `None` for
/// any other key. The result is clamped and snapped to `step` from `min`.
pub fn key_step(
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    key: &str,
    shift: bool,
    rtl: bool,
) -> Option<f64> {
    let step = if step > 0.0 { step } else { 1.0 };
    let big = step * 10.0;
    let small = if shift { big } else { step };
    let (right, left) = if rtl { (-1.0, 1.0) } else { (1.0, -1.0) };
    let next = match key {
        "ArrowRight" => value + small * right,
        "ArrowLeft" => value + small * left,
        "ArrowUp" => value + small,
        "ArrowDown" => value - small,
        "PageUp" => value + big,
        "PageDown" => value - big,
        "Home" => min,
        "End" => max,
        _ => return None,
    };
    Some(snap(next, min, max, step))
}

/// `value` clamped to `[min, max]` and snapped to the nearest step from `min`.
pub fn snap(value: f64, min: f64, max: f64, step: f64) -> f64 {
    let step = if step > 0.0 { step } else { 1.0 };
    let snapped = min + ((value - min) / step).round() * step;
    let decimals = step.to_string().split('.').nth(1).map_or(0, str::len) as i32;
    let factor = 10f64.powi(decimals);
    ((snapped * factor).round() / factor).clamp(min, max)
}

/// The value at `fraction` (0 at the start edge, 1 at the end) of the track.
pub fn at_fraction(fraction: f64, min: f64, max: f64, step: f64) -> f64 {
    snap(min + fraction.clamp(0.0, 1.0) * (max - min), min, max, step)
}

/// Where `value` sits on the track, as a percentage.
pub fn percent(value: f64, min: f64, max: f64) -> f64 {
    if max <= min {
        return 0.0;
    }
    ((value - min) / (max - min) * 100.0).clamp(0.0, 100.0)
}

/// The index of the thumb nearest to `value`, for a pointer press on the track.
pub fn nearest_thumb(values: &[f64], value: f64) -> usize {
    values
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| (*a - value).abs().total_cmp(&(*b - value).abs()))
        .map_or(0, |(at, _)| at)
}
