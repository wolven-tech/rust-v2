//! Line icons for the library chrome: 24-unit grid, 1.75 stroke, `currentColor`,
//! so an icon takes the colour and hover state of the text beside it.

use dioxus::prelude::*;
use rv2_gallery::registry::Group;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Search,
    Grid,
    Package,
    Wave,
    Bot,
    Component,
    Monitor,
    Blocks,
    Image,
    Sparkles,
    PanelLeft,
    Close,
    Menu,
    Sun,
    Moon,
    Laptop,
    Phone,
    Replay,
    Copy,
    Check,
    File,
    Chevron,
}

impl Glyph {
    /// Path data for each icon, one `d` per stroke.
    fn paths(self) -> &'static [&'static str] {
        match self {
            Glyph::Search => &["M11 4a7 7 0 1 0 0 14a7 7 0 1 0 0-14", "M20 20l-4-4"],
            Glyph::Grid => &[
                "M4 4h6v6H4z",
                "M14 4h6v6h-6z",
                "M4 14h6v6H4z",
                "M14 14h6v6h-6z",
            ],
            Glyph::Package => &[
                "M12 3l8 4.5v9L12 21l-8-4.5v-9z",
                "M4 7.5l8 4.5l8-4.5",
                "M12 12v9",
            ],
            Glyph::Wave => &["M3 12c2.5-6 5.5-6 8 0s5.5 6 8 0", "M21 12h-2"],
            Glyph::Bot => &[
                "M5 9h14v10H5z",
                "M12 5v4",
                "M10 5h4",
                "M9 14h.01",
                "M15 14h.01",
                "M2 13v3",
                "M22 13v3",
            ],
            Glyph::Component => &[
                "M12 3l3 3l-3 3l-3-3z",
                "M18 9l3 3l-3 3l-3-3z",
                "M12 15l3 3l-3 3l-3-3z",
                "M6 9l3 3l-3 3l-3-3z",
            ],
            Glyph::Monitor => &["M3 4h18v12H3z", "M8 20h8", "M12 16v4"],
            Glyph::Blocks => &["M4 4h16v6H4z", "M4 14h7v6H4z", "M15 14h5v6h-5z"],
            Glyph::Image => &["M4 4h16v16H4z", "M9 9h.01", "M20 15l-5-5L5 20"],
            Glyph::Sparkles => &[
                "M10 3l1.8 5.2L17 10l-5.2 1.8L10 17l-1.8-5.2L3 10l5.2-1.8z",
                "M18 15l.8 2.2L21 18l-2.2.8L18 21l-.8-2.2L15 18l2.2-.8z",
            ],
            Glyph::PanelLeft => &["M4 4h16v16H4z", "M9 4v16"],
            Glyph::Close => &["M6 6l12 12", "M18 6L6 18"],
            Glyph::Menu => &["M4 7h16", "M4 12h16", "M4 17h16"],
            Glyph::Sun => &[
                "M12 8a4 4 0 1 0 0 8a4 4 0 1 0 0-8",
                "M12 2v2",
                "M12 20v2",
                "M2 12h2",
                "M20 12h2",
                "M4.9 4.9l1.4 1.4",
                "M17.7 17.7l1.4 1.4",
                "M4.9 19.1l1.4-1.4",
                "M17.7 6.3l1.4-1.4",
            ],
            Glyph::Moon => &["M20 14.5A8 8 0 1 1 9.5 4a6.5 6.5 0 0 0 10.5 10.5z"],
            Glyph::Laptop => &["M5 5h14v10H5z", "M2 19h20"],
            Glyph::Phone => &["M7 2h10v20H7z", "M11 18h2"],
            Glyph::Replay => &["M4 12a8 8 0 1 0 2.3-5.7", "M4 4v4h4"],
            Glyph::Copy => &["M9 9h11v11H9z", "M5 15H4V4h11v1"],
            Glyph::Check => &["M5 12l5 5L20 7"],
            Glyph::File => &["M6 3h8l4 4v14H6z", "M14 3v4h4", "M9 13h6", "M9 17h6"],
            Glyph::Chevron => &["M9 6l6 6l-6 6"],
        }
    }
}

/// The icon that stands for a group wherever the group is named.
pub fn group_glyph(group: Group) -> Glyph {
    match group {
        Group::Agents => Glyph::Bot,
        Group::Components => Glyph::Component,
        Group::Screens => Glyph::Monitor,
        Group::Blocks => Glyph::Blocks,
        Group::Illustrations => Glyph::Image,
        Group::Motion => Glyph::Sparkles,
    }
}

/// Decorative: hidden from assistive technology, so the control or text beside
/// it carries the name.
#[component]
pub fn Icon(glyph: Glyph, #[props(default = 16)] size: u32) -> Element {
    rsx! {
        svg {
            class: "lib-icon",
            width: "{size}",
            height: "{size}",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.75",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            "focusable": "false",
            for d in glyph.paths() {
                path { d: "{d}" }
            }
        }
    }
}
