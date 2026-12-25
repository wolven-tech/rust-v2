//! shadcn's `direction` (Radix Direction).
//!
//! Port losses: Radix reads the direction from context in every primitive;
//! here the provider sets the `dir` attribute and parts that need it read
//! [`use_direction`].

use dioxus::prelude::*;

/// Text direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Direction {
    #[default]
    Ltr,
    Rtl,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ltr => "ltr",
            Self::Rtl => "rtl",
        }
    }
}

/// Sets the reading direction (left-to-right or right-to-left) for a subtree.
#[component]
pub fn DirectionProvider(#[props(default)] direction: Direction, children: Element) -> Element {
    use_context_provider(|| direction);
    rsx! {
        div { dir: direction.as_str(), style: "display: contents;", {children} }
    }
}

/// The direction set by the nearest [`DirectionProvider`], left-to-right by default.
pub fn use_direction() -> Direction {
    try_use_context::<Direction>().unwrap_or_default()
}
