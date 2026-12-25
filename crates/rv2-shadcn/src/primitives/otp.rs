//! The one-time-code input's model: one hidden input, one slot per character.

/// Which characters a code may hold.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OtpPattern {
    #[default]
    Digits,
    Chars,
    DigitsAndChars,
}

impl OtpPattern {
    pub fn admits(self, ch: char) -> bool {
        match self {
            Self::Digits => ch.is_ascii_digit(),
            Self::Chars => ch.is_ascii_alphabetic(),
            Self::DigitsAndChars => ch.is_ascii_alphanumeric(),
        }
    }

    /// The `inputmode` the hidden input asks for.
    pub fn input_mode(self) -> &'static str {
        match self {
            Self::Digits => "numeric",
            _ => "text",
        }
    }
}

/// `raw` reduced to the characters `pattern` admits, at most `max_length` of
/// them. A paste of `"12 34-56"` into a six-slot code spreads across all six.
pub fn accept(raw: &str, pattern: OtpPattern, max_length: usize) -> String {
    raw.chars()
        .filter(|&ch| pattern.admits(ch))
        .take(max_length)
        .collect()
}

/// One slot's view: its character, whether it is the active slot, and whether
/// it shows the fake caret.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Slot {
    pub char: Option<char>,
    pub is_active: bool,
    pub has_fake_caret: bool,
}

/// Every slot of a code of `max_length` holding `value`. While focused, the
/// slot after the last character is active and shows the caret; a full code
/// marks its last slot active with no caret.
pub fn slots(value: &str, max_length: usize, focused: bool) -> Vec<Slot> {
    let chars: Vec<char> = value.chars().collect();
    let active = chars.len().min(max_length.saturating_sub(1));
    (0..max_length)
        .map(|at| {
            let is_active = focused && at == active;
            Slot {
                char: chars.get(at).copied(),
                is_active,
                has_fake_caret: is_active && chars.get(at).is_none(),
            }
        })
        .collect()
}
