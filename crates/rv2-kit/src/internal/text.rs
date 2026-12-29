//! Text formatters several components render the same way. Components whose
//! spec asks for a different form keep their own.

/// `m:ss`, with hours in front past one hour.
pub fn clock_secs(total_seconds: u64) -> String {
    let (h, m, s) = (
        total_seconds / 3600,
        total_seconds / 60 % 60,
        total_seconds % 60,
    );
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// `HH:MM` of the UTC day an epoch second falls in.
pub fn day_clock(epoch_secs: i64) -> String {
    let day_secs = epoch_secs.rem_euclid(86_400);
    format!("{:02}:{:02}", day_secs / 3600, (day_secs % 3600) / 60)
}

/// The first character, upper-cased; empty for an empty label.
pub fn initial_of(label: &str) -> String {
    label
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default()
}

/// Upper-cased first letters of the first two words.
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// `n` and the noun, singular only for exactly one.
pub fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {many}")
    }
}

/// A count with a comma every three digits: `1,800`.
pub fn group_thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `list` with the first `key` removed when present, else `key` appended.
pub fn toggled(list: &[String], key: &str) -> Vec<String> {
    let mut next = list.to_vec();
    match next.iter().position(|k| k == key) {
        Some(at) => {
            next.remove(at);
        }
        None => next.push(key.to_string()),
    }
    next
}

/// 64-bit FNV-1a of the bytes. Sample numbers and DOM ids are derived from it,
/// so changing it changes rendered output.
pub fn fnv1a64(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// English month abbreviations, January first.
pub const MONTHS_SHORT: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// The x31 byte hash identity colours are keyed on. Changing it shifts every
/// agent's colour, so callers that need a stable slot or hue share this one.
pub fn str_hash(key: &str) -> u32 {
    key.bytes().fold(0u32, |hash, b| {
        hash.wrapping_mul(31).wrapping_add(u32::from(b))
    })
}
