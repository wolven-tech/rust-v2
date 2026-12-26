//! `cva`-style variant tables and `cn`, the class merge every component runs its
//! caller's `class` through.
//!
//! A variant table is an enum with a `class()` method returning its `sh:`
//! string; [`join`] concatenates a base and the chosen variants. [`cn`] then
//! merges the caller's override: when an override class names the same
//! utility group under the same variant chain as a base class, the base class
//! is dropped, as `tailwind-merge` does. Classes are compared with the `sh:`
//! prefix removed, so an app's unprefixed `w-full` replaces the crate's
//! `sh:w-9` and the result does not depend on which stylesheet loads last.
//!
//! The groups are the ones the ported files use: spacing, sizing, colour,
//! typography, radius, border, display, position and gap. An override outside
//! them is appended and never drops anything.

/// The base classes plus each non-empty part, separated by single spaces.
pub fn join(parts: &[&str]) -> String {
    let mut out = String::new();
    for part in parts.iter().flat_map(|part| part.split_whitespace()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(part);
    }
    out
}

/// `base` with `extra` merged in: conflicting base classes are dropped and the
/// override classes appended in their order.
pub fn cn(base: &str, extra: Option<&str>) -> String {
    let mut kept: Vec<&str> = base.split_whitespace().collect();
    for class in extra.unwrap_or("").split_whitespace() {
        if let Some((variants, group)) = key(class) {
            kept.retain(|existing| match key(existing) {
                Some((other_variants, other_group)) => {
                    other_variants != variants || !overrides(group, other_group)
                }
                None => true,
            });
        }
        kept.push(class);
    }
    kept.join(" ")
}

/// `cn` over an owned override, the shape every component's `class` prop has.
pub fn merge(base: &str, extra: &Option<String>) -> String {
    cn(base, extra.as_deref())
}

/// The utility group of one class, with its prefix, variants and `!` removed;
/// `None` for a class no group covers.
pub fn group_of(class: &str) -> Option<&'static str> {
    key(class).map(|(_, group)| group)
}

/// Whether an override in `over` drops a base class in `base`.
fn overrides(over: &str, base: &str) -> bool {
    if over == base {
        return true;
    }
    let family: &[&str] = match over {
        "p" => &["px", "py", "pt", "pr", "pb", "pl", "ps", "pe"],
        "px" => &["pr", "pl", "ps", "pe"],
        "py" => &["pt", "pb"],
        "m" => &["mx", "my", "mt", "mr", "mb", "ml", "ms", "me"],
        "mx" => &["mr", "ml", "ms", "me"],
        "my" => &["mt", "mb"],
        "size" => &["w", "h"],
        "gap" => &["gap-x", "gap-y"],
        "rounded" => &[
            "rounded-t",
            "rounded-r",
            "rounded-b",
            "rounded-l",
            "rounded-s",
            "rounded-e",
            "rounded-tl",
            "rounded-tr",
            "rounded-br",
            "rounded-bl",
        ],
        "border-w" => &[
            "border-w-x",
            "border-w-y",
            "border-w-t",
            "border-w-r",
            "border-w-b",
            "border-w-l",
        ],
        "inset" => &["inset-x", "inset-y", "top", "right", "bottom", "left"],
        _ => &[],
    };
    family.contains(&base)
}

/// `(variant chain, group)` for a class.
fn key(class: &str) -> Option<(String, &'static str)> {
    let mut segments = split_variants(class);
    if segments.first() == Some(&"sh") && segments.len() > 1 {
        segments.remove(0);
    }
    let utility = segments.pop()?;
    let utility = utility.trim_start_matches('!').trim_end_matches('!');
    let utility = utility.strip_prefix('-').unwrap_or(utility);
    let group = utility_group(utility)?;
    Some((segments.join(":"), group))
}

/// Splits on `:` outside brackets and parentheses.
fn split_variants(class: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (at, ch) in class.char_indices() {
        match ch {
            '[' | '(' => depth += 1,
            ']' | ')' => depth -= 1,
            ':' if depth == 0 => {
                parts.push(&class[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&class[start..]);
    parts
}

/// `name` when `utility` is `name` or `name-<anything>`.
fn has_stem(utility: &str, name: &str) -> bool {
    utility == name
        || utility
            .strip_prefix(name)
            .is_some_and(|rest| rest.starts_with('-'))
}

fn value<'a>(utility: &'a str, name: &str) -> &'a str {
    utility
        .strip_prefix(name)
        .and_then(|rest| rest.strip_prefix('-'))
        .unwrap_or("")
}

fn is_length(value: &str) -> bool {
    value.chars().next().is_some_and(|ch| ch.is_ascii_digit())
        || value.starts_with("[length:")
        || (value.starts_with('[')
            && value
                .trim_matches(['[', ']'])
                .chars()
                .next()
                .is_some_and(|ch| ch.is_ascii_digit()))
}

fn utility_group(utility: &str) -> Option<&'static str> {
    const DISPLAY: [&str; 13] = [
        "block",
        "inline-block",
        "inline",
        "flex",
        "inline-flex",
        "grid",
        "inline-grid",
        "hidden",
        "contents",
        "table",
        "table-row",
        "table-cell",
        "flow-root",
    ];
    const POSITION: [&str; 5] = ["static", "fixed", "absolute", "relative", "sticky"];
    const SPACING: [&str; 18] = [
        "px", "py", "pt", "pr", "pb", "pl", "ps", "pe", "p", "mx", "my", "mt", "mr", "mb", "ml",
        "ms", "me", "m",
    ];
    const SIZING: [&str; 7] = ["min-w", "max-w", "min-h", "max-h", "size", "w", "h"];
    const FONT_SIZES: [&str; 13] = [
        "xs", "sm", "base", "lg", "xl", "2xl", "3xl", "4xl", "5xl", "6xl", "7xl", "8xl", "9xl",
    ];

    if DISPLAY.contains(&utility) {
        return Some("display");
    }
    if POSITION.contains(&utility) {
        return Some("position");
    }
    for name in SPACING {
        if utility.starts_with(name) && has_stem(utility, name) && utility != name {
            return Some(name);
        }
    }
    for name in SIZING {
        if has_stem(utility, name) && utility != name {
            return Some(name);
        }
    }
    for name in ["gap-x", "gap-y", "gap"] {
        if has_stem(utility, name) && utility != name {
            return Some(name);
        }
    }
    for name in [
        "inset-x", "inset-y", "inset", "top", "right", "bottom", "left",
    ] {
        if has_stem(utility, name) && utility != name {
            return Some(name);
        }
    }
    if has_stem(utility, "text") {
        let rest = value(utility, "text");
        return match rest {
            "" => None,
            "left" | "center" | "right" | "justify" | "start" | "end" => Some("text-align"),
            "wrap" | "nowrap" | "balance" | "pretty" | "ellipsis" | "clip" => None,
            _ if FONT_SIZES.contains(&rest) || is_length(rest) => Some("font-size"),
            _ => Some("text-color"),
        };
    }
    if has_stem(utility, "bg") {
        let rest = value(utility, "bg");
        let other = [
            "cover",
            "contain",
            "auto",
            "center",
            "top",
            "bottom",
            "left",
            "right",
            "repeat",
            "no-repeat",
            "fixed",
            "local",
            "scroll",
        ];
        if rest.is_empty()
            || other.contains(&rest)
            || [
                "clip-", "origin-", "linear", "radial", "conic", "blend-", "repeat-",
            ]
            .iter()
            .any(|stem| rest.starts_with(stem))
        {
            return None;
        }
        return Some("bg-color");
    }
    if has_stem(utility, "font") {
        return match value(utility, "font") {
            "sans" | "serif" | "mono" => Some("font-family"),
            "" => None,
            _ => Some("font-weight"),
        };
    }
    if has_stem(utility, "leading") && utility != "leading" {
        return Some("leading");
    }
    if has_stem(utility, "tracking") && utility != "tracking" {
        return Some("tracking");
    }
    if has_stem(utility, "rounded") {
        let rest = value(utility, "rounded");
        let side = rest.split('-').next().unwrap_or("");
        return Some(match side {
            "t" => "rounded-t",
            "r" => "rounded-r",
            "b" => "rounded-b",
            "l" => "rounded-l",
            "s" => "rounded-s",
            "e" => "rounded-e",
            "tl" => "rounded-tl",
            "tr" => "rounded-tr",
            "br" => "rounded-br",
            "bl" => "rounded-bl",
            _ => "rounded",
        });
    }
    if has_stem(utility, "border") {
        let rest = value(utility, "border");
        if rest.is_empty() || is_length(rest) {
            return Some("border-w");
        }
        if matches!(
            rest,
            "solid" | "dashed" | "dotted" | "double" | "none" | "hidden"
        ) {
            return Some("border-style");
        }
        let (side, after) = rest.split_once('-').unwrap_or((rest, ""));
        if matches!(side, "x" | "y" | "t" | "r" | "b" | "l" | "s" | "e") {
            if after.is_empty() || is_length(after) {
                return Some(match side {
                    "x" => "border-w-x",
                    "y" => "border-w-y",
                    "t" => "border-w-t",
                    "r" => "border-w-r",
                    "b" => "border-w-b",
                    _ => "border-w-l",
                });
            }
            return None;
        }
        if rest.starts_with("collapse")
            || rest.starts_with("separate")
            || rest.starts_with("spacing")
        {
            return None;
        }
        return Some("border-color");
    }
    if has_stem(utility, "ring") {
        let rest = value(utility, "ring");
        if rest.starts_with("offset") || rest == "inset" {
            return None;
        }
        if rest.is_empty() || is_length(rest) {
            return Some("ring-w");
        }
        return Some("ring-color");
    }
    None
}
