//! The icons the ported files use, as inline SVG.
//!
//! Each icon is a component drawing lucide's (ISC, `LICENSE-lucide`) or
//! tabler's (MIT, `LICENSE-tabler`) paths at 24×24 with `currentColor`
//! strokes, so `sh:size-4` and text colour style it as the originals do.

use dioxus::prelude::*;

/// A 24×24 stroked icon frame; `children` are the icon's paths.
#[component]
pub fn IconFrame(#[props(default)] class: Option<String>, children: Element) -> Element {
    rsx! {
        svg {
            xmlns: "http://www.w3.org/2000/svg",
            width: "24",
            height: "24",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            class: class.unwrap_or_default(),
            {children}
        }
    }
}

/// lucide `chevron-right`.
#[component]
pub fn ChevronRightIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "m9 18 6-6-6-6" } } }
}

/// lucide `chevron-left`.
#[component]
pub fn ChevronLeftIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "m15 18-6-6 6-6" } } }
}

/// lucide `chevron-down`.
#[component]
pub fn ChevronDownIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "m6 9 6 6 6-6" } } }
}

/// lucide `chevron-up`.
#[component]
pub fn ChevronUpIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "m18 15-6-6-6 6" } } }
}

/// lucide `chevrons-up-down`.
#[component]
pub fn ChevronsUpDownIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "m7 15 5 5 5-5" } path { d: "m7 9 5-5 5 5" } } }
}

/// lucide `ellipsis` (`MoreHorizontal`).
#[component]
pub fn MoreHorizontalIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        IconFrame { class,
            circle { cx: "12", cy: "12", r: "1" }
            circle { cx: "19", cy: "12", r: "1" }
            circle { cx: "5", cy: "12", r: "1" }
        }
    }
}

/// lucide `check`.
#[component]
pub fn CheckIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "M20 6 9 17l-5-5" } } }
}

/// lucide `x`.
#[component]
pub fn XIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "M18 6 6 18" } path { d: "m6 6 12 12" } } }
}

/// lucide `circle`.
#[component]
pub fn CircleIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, circle { cx: "12", cy: "12", r: "10" } } }
}

/// lucide `minus`.
#[component]
pub fn MinusIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "M5 12h14" } } }
}

/// lucide `search`.
#[component]
pub fn SearchIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, circle { cx: "11", cy: "11", r: "8" } path { d: "m21 21-4.3-4.3" } } }
}

/// lucide `loader-circle` (`Loader2`).
#[component]
pub fn Loader2Icon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "M21 12a9 9 0 1 1-6.219-8.56" } } }
}

/// lucide `arrow-left`.
#[component]
pub fn ArrowLeftIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "m12 19-7-7 7-7" } path { d: "M19 12H5" } } }
}

/// lucide `arrow-right`.
#[component]
pub fn ArrowRightIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, path { d: "M5 12h14" } path { d: "m12 5 7 7-7 7" } } }
}

/// lucide `panel-left`.
#[component]
pub fn PanelLeftIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        IconFrame { class,
            rect { width: "18", height: "18", x: "3", y: "3", rx: "2" }
            path { d: "M9 3v18" }
        }
    }
}

/// lucide `grip-vertical`.
#[component]
pub fn GripVerticalIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        IconFrame { class,
            circle { cx: "9", cy: "12", r: "1" }
            circle { cx: "9", cy: "5", r: "1" }
            circle { cx: "9", cy: "19", r: "1" }
            circle { cx: "15", cy: "12", r: "1" }
            circle { cx: "15", cy: "5", r: "1" }
            circle { cx: "15", cy: "19", r: "1" }
        }
    }
}

/// lucide `info`.
#[component]
pub fn InfoIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        IconFrame { class,
            circle { cx: "12", cy: "12", r: "10" }
            path { d: "M12 16v-4" }
            path { d: "M12 8h.01" }
        }
    }
}

/// lucide `circle-alert`.
#[component]
pub fn CircleAlertIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        IconFrame { class,
            circle { cx: "12", cy: "12", r: "10" }
            line { x1: "12", x2: "12", y1: "8", y2: "12" }
            line { x1: "12", x2: "12.01", y1: "16", y2: "16" }
        }
    }
}

/// lucide `circle-check`.
#[component]
pub fn CircleCheckIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! { IconFrame { class, circle { cx: "12", cy: "12", r: "10" } path { d: "m9 12 2 2 4-4" } } }
}

/// lucide `triangle-alert`.
#[component]
pub fn TriangleAlertIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        IconFrame { class,
            path { d: "m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3" }
            path { d: "M12 9v4" }
            path { d: "M12 17h.01" }
        }
    }
}

/// lucide `octagon-x`.
#[component]
pub fn OctagonXIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        IconFrame { class,
            path { d: "m15 9-6 6" }
            path { d: "M2.586 16.726A2 2 0 0 1 2 15.312V8.688a2 2 0 0 1 .586-1.414l4.688-4.688A2 2 0 0 1 8.688 2h6.624a2 2 0 0 1 1.414.586l4.688 4.688A2 2 0 0 1 22 8.688v6.624a2 2 0 0 1-.586 1.414l-4.688 4.688a2 2 0 0 1-1.414.586H8.688a2 2 0 0 1-1.414-.586z" }
            path { d: "m9 9 6 6" }
        }
    }
}

/// lucide `file`.
#[component]
pub fn FileIcon(#[props(default)] class: Option<String>) -> Element {
    rsx! {
        IconFrame { class,
            path { d: "M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z" }
            path { d: "M14 2v4a2 2 0 0 0 2 2h4" }
        }
    }
}

/// Declares lucide icons from their path data: `Name => ["d", …]`.
macro_rules! lucide {
    ($($(#[$doc:meta])* $name:ident => [$($d:literal),* $(,)?];)*) => {
        $(
            $(#[$doc])*
            #[component]
            pub fn $name(#[props(default)] class: Option<String>) -> Element {
                rsx! { IconFrame { class, $(path { d: $d })* } }
            }
        )*
    };
}

lucide! {
    /// lucide `arrow-down`.
    ArrowDownIcon => ["M12 5v14", "m19 12-7 7-7-7"];
    /// lucide `arrow-up`.
    ArrowUpIcon => ["m5 12 7-7 7 7", "M12 19V5"];
    /// lucide `arrow-up-right`.
    ArrowUpRightIcon => ["M7 7h10v10", "M7 17 17 7"];
    /// lucide `gallery-vertical-end`.
    GalleryVerticalEndIcon => ["M7 2h10", "M5 6h14", "M5 10h14a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z"];
    /// lucide `archive-x`.
    ArchiveXIcon => ["M3 3h18v5H3z", "M5 8v11a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8", "m9.5 17 5-5", "m9.5 12 5 5"];
    /// lucide `audio-waveform`.
    AudioWaveformIcon => ["M2 13a2 2 0 0 0 2-2V7a2 2 0 0 1 4 0v13a2 2 0 0 0 4 0V4a2 2 0 0 1 4 0v13a2 2 0 0 0 4 0v-4a2 2 0 0 1 2-2"];
    /// lucide `badge-check`.
    BadgeCheckIcon => ["M3.85 8.62a4 4 0 0 1 4.78-4.77 4 4 0 0 1 6.74 0 4 4 0 0 1 4.78 4.78 4 4 0 0 1 0 6.74 4 4 0 0 1-4.77 4.78 4 4 0 0 1-6.75 0 4 4 0 0 1-4.78-4.77 4 4 0 0 1 0-6.76Z", "m9 12 2 2 4-4"];
    /// lucide `bell`.
    BellIcon => ["M10.268 21a2 2 0 0 0 3.464 0", "M3.262 15.326A1 1 0 0 0 4 17h16a1 1 0 0 0 .74-1.673C19.41 13.956 18 12.499 18 8A6 6 0 0 0 6 8c0 4.499-1.411 5.956-2.738 7.326"];
    /// lucide `blocks`.
    BlocksIcon => ["M10 22V7a1 1 0 0 0-1-1H4a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-5a1 1 0 0 0-1-1H2", "M15 2h6a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1h-6a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z"];
    /// lucide `book-open`.
    BookOpenIcon => ["M12 7v14", "M3 18a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h5a4 4 0 0 1 4 4 4 4 0 0 1 4-4h5a1 1 0 0 1 1 1v13a1 1 0 0 1-1 1h-6a3 3 0 0 0-3 3 3 3 0 0 0-3-3z"];
    /// lucide `bot`.
    BotIcon => ["M12 8V4H8", "M4 8h16a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2v-8a2 2 0 0 1 2-2z", "M2 14h2", "M20 14h2", "M15 13v2", "M9 13v2"];
    /// lucide `calendar`.
    CalendarIcon => ["M8 2v4", "M16 2v4", "M5 4h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z", "M3 10h18"];
    /// lucide `command`.
    CommandIcon => ["M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"];
    /// lucide `copy`.
    CopyIcon => ["M10 8h10a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H10a2 2 0 0 1-2-2V10a2 2 0 0 1 2-2z", "M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"];
    /// lucide `corner-up-left`.
    CornerUpLeftIcon => ["M20 20v-7a4 4 0 0 0-4-4H4", "M9 14 4 9l5-5"];
    /// lucide `corner-up-right`.
    CornerUpRightIcon => ["m15 14 5-5-5-5", "M4 20v-7a4 4 0 0 1 4-4h12"];
    /// lucide `credit-card`.
    CreditCardIcon => ["M4 5h16a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V7a2 2 0 0 1 2-2z", "M2 10h20"];
    /// lucide `file-text`.
    FileTextIcon => ["M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z", "M14 2v4a2 2 0 0 0 2 2h4", "M10 9H8", "M16 13H8", "M16 17H8"];
    /// lucide `folder`.
    FolderIcon => ["M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"];
    /// lucide `forward`.
    ForwardIcon => ["m15 17 5-5-5-5", "M4 18v-2a4 4 0 0 1 4-4h12"];
    /// lucide `frame`.
    FrameIcon => ["M22 6H2", "M22 18H2", "M6 2v20", "M18 2v20"];
    /// lucide `globe`.
    GlobeIcon => ["M12 2a10 10 0 1 0 0 20 10 10 0 1 0 0-20z", "M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20", "M2 12h20"];
    /// lucide `house` (`Home`).
    HomeIcon => ["M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8", "M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"];
    /// lucide `inbox`.
    InboxIcon => ["M22 12h-6l-2 3h-4l-2-3H2", "M5.45 5.11 2 12v6a2 2 0 0 0 2 2h16a2 2 0 0 0 2-2v-6l-3.45-6.89A2 2 0 0 0 16.76 4H7.24a2 2 0 0 0-1.79 1.11z"];
    /// lucide `keyboard`.
    KeyboardIcon => ["M10 8h.01", "M12 12h.01", "M14 8h.01", "M16 12h.01", "M18 8h.01", "M6 8h.01", "M7 16h10", "M8 12h.01", "M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2z"];
    /// lucide `life-buoy`.
    LifeBuoyIcon => ["M12 2a10 10 0 1 0 0 20 10 10 0 1 0 0-20z", "m4.93 4.93 4.24 4.24", "m14.83 9.17 4.24-4.24", "m14.83 14.83 4.24 4.24", "m9.17 14.83-4.24 4.24", "M12 8a4 4 0 1 0 0 8 4 4 0 1 0 0-8z"];
    /// lucide `chart-line` (`LineChart`).
    LineChartIcon => ["M3 3v16a2 2 0 0 0 2 2h16", "m19 9-5 5-4-4-3 3"];
    /// lucide `link`.
    LinkIcon => ["M10 13a5 5 0 0 0 7.54.54l3-3a5 5 0 0 0-7.07-7.07l-1.72 1.71", "M14 11a5 5 0 0 0-7.54-.54l-3 3a5 5 0 0 0 7.07 7.07l1.71-1.71"];
    /// lucide `lock`.
    LockIcon => ["M5 11h14a2 2 0 0 1 2 2v7a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-7a2 2 0 0 1 2-2z", "M7 11V7a5 5 0 0 1 10 0v4"];
    /// lucide `log-out`.
    LogOutIcon => ["m16 17 5-5-5-5", "M21 12H9", "M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"];
    /// lucide `map`.
    MapIcon => ["M14.106 5.553a2 2 0 0 0 1.788 0l3.659-1.83A1 1 0 0 1 21 4.619v12.764a1 1 0 0 1-.553.894l-4.553 2.277a2 2 0 0 1-1.788 0l-4.212-2.106a2 2 0 0 0-1.788 0l-3.659 1.83A1 1 0 0 1 3 19.381V6.618a1 1 0 0 1 .553-.894l4.553-2.277a2 2 0 0 1 1.788 0z", "M15 5.764v15", "M9 3.236v15"];
    /// lucide `menu`.
    MenuIcon => ["M4 12h16", "M4 6h16", "M4 18h16"];
    /// lucide `message-circle`.
    MessageCircleIcon => ["M7.9 20A9 9 0 1 0 4 16.1L2 22Z"];
    /// lucide `message-circle-question`.
    MessageCircleQuestionIcon => ["M7.9 20A9 9 0 1 0 4 16.1L2 22Z", "M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3", "M12 17h.01"];
    /// lucide `paintbrush`.
    PaintbrushIcon => ["m14.622 17.897-10.68-2.913", "M18.376 2.622a1 1 0 1 1 3.002 3.002L17.36 9.643a.5.5 0 0 0 0 .707l.944.944a2.41 2.41 0 0 1 0 3.408l-.944.944a.5.5 0 0 1-.707 0L8.354 7.348a.5.5 0 0 1 0-.707l.944-.944a2.41 2.41 0 0 1 3.408 0l.944.944a.5.5 0 0 0 .707 0z", "M9 8c-1.804 2.71-3.97 3.46-6.583 3.948a.507.507 0 0 0-.302.819l7.32 8.883a1 1 0 0 0 1.185.204C12.735 20.405 16 16.792 16 15"];
    /// lucide `chart-pie` (`PieChart`).
    PieChartIcon => ["M21 12c.552 0 1.005-.449.95-.998a10 10 0 0 0-8.953-8.951c-.55-.055-.998.398-.998.95v8a1 1 0 0 0 1 1z", "M21.21 15.89A10 10 0 1 1 8 2.83"];
    /// lucide `plus`.
    PlusIcon => ["M5 12h14", "M12 5v14"];
    /// lucide `send`.
    SendIcon => ["M14.536 21.686a.5.5 0 0 0 .937-.024l6.5-19a.496.496 0 0 0-.635-.635l-19 6.5a.5.5 0 0 0-.024.937l7.93 3.18a2 2 0 0 1 1.112 1.11z", "m21.854 2.147-10.94 10.939"];
    /// lucide `settings`.
    SettingsIcon => ["M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z", "M12 9a3 3 0 1 0 0 6 3 3 0 1 0 0-6z"];
    /// lucide `settings-2`.
    Settings2Icon => ["M20 7h-9", "M14 17H5", "M17 14a3 3 0 1 0 0 6 3 3 0 1 0 0-6z", "M7 4a3 3 0 1 0 0 6 3 3 0 1 0 0-6z"];
    /// lucide `share`.
    ShareIcon => ["M12 2v13", "m16 6-4-4-4 4", "M4 12v8a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2v-8"];
    /// lucide `sidebar`.
    SidebarIcon => ["M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z", "M9 3v18"];
    /// lucide `sparkles`.
    SparklesIcon => ["M9.937 15.5A2 2 0 0 0 8.5 14.063l-6.135-1.582a.5.5 0 0 1 0-.962L8.5 9.936A2 2 0 0 0 9.937 8.5l1.582-6.135a.5.5 0 0 1 .963 0L14.063 8.5A2 2 0 0 0 15.5 9.937l6.135 1.581a.5.5 0 0 1 0 .964L15.5 14.063a2 2 0 0 0-1.437 1.437l-1.582 6.135a.5.5 0 0 1-.963 0z", "M20 3v4", "M22 5h-4", "M4 17v2", "M5 18H3"];
    /// lucide `square-terminal`.
    SquareTerminalIcon => ["m7 11 2-2-2-2", "M11 13h4", "M5 3h14a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"];
    /// lucide `star`.
    StarIcon => ["M11.525 2.295a.53.53 0 0 1 .95 0l2.31 4.679a2.123 2.123 0 0 0 1.595 1.16l5.166.756a.53.53 0 0 1 .294.904l-3.736 3.638a2.123 2.123 0 0 0-.611 1.878l.882 5.14a.53.53 0 0 1-.771.56l-4.618-2.428a2.122 2.122 0 0 0-1.973 0L6.396 21.01a.53.53 0 0 1-.77-.56l.881-5.139a2.122 2.122 0 0 0-.611-1.879L2.16 9.795a.53.53 0 0 1 .294-.906l5.165-.755a2.122 2.122 0 0 0 1.597-1.16z"];
    /// lucide `star-off`.
    StarOffIcon => ["M8.34 8.34 2 9.27l5 4.87L5.82 21 12 17.77 18.18 21l-.59-3.43", "M18.42 12.76 22 9.27l-6.91-1L12 2l-1.44 2.91", "m2 2 20 20"];
    /// lucide `trash`.
    TrashIcon => ["M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6", "M3 6h18", "M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"];
    /// lucide `trash-2`.
    Trash2Icon => ["M3 6h18", "M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6", "M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2", "M10 11v6", "M14 11v6"];
    /// lucide `video`.
    VideoIcon => ["m16 13 5.223 3.482a.5.5 0 0 0 .777-.416V7.87a.5.5 0 0 0-.752-.432L16 10.5", "M4 6h10a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2z"];
}

/// Declares tabler outline icons from their path data.
macro_rules! tabler {
    ($($(#[$doc:meta])* $name:ident => [$($d:literal),* $(,)?];)*) => {
        $(
            $(#[$doc])*
            #[component]
            pub fn $name(#[props(default)] class: Option<String>) -> Element {
                rsx! { IconFrame { class, $(path { d: $d })* } }
            }
        )*
    };
}

tabler! {
    /// tabler `camera`.
    IconCamera => ["M5 7h1a2 2 0 0 0 2 -2a1 1 0 0 1 1 -1h6a1 1 0 0 1 1 1a2 2 0 0 0 2 2h1a2 2 0 0 1 2 2v9a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-9a2 2 0 0 1 2 -2", "M9 13a3 3 0 1 0 6 0a3 3 0 0 0 -6 0"];
    /// tabler `chart-bar`.
    IconChartBar => ["M3 13a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z", "M15 9a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v10a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z", "M9 5a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v14a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z", "M4 20h14"];
    /// tabler `chevron-down`.
    IconChevronDown => ["M6 9l6 6l6 -6"];
    /// tabler `chevron-left`.
    IconChevronLeft => ["M15 6l-6 6l6 6"];
    /// tabler `chevron-right`.
    IconChevronRight => ["M9 6l6 6l-6 6"];
    /// tabler `chevrons-left`.
    IconChevronsLeft => ["M11 7l-5 5l5 5", "M17 7l-5 5l5 5"];
    /// tabler `chevrons-right`.
    IconChevronsRight => ["M7 7l5 5l-5 5", "M13 7l5 5l-5 5"];
    /// tabler `circle-check` (drawn outline; the original is filled).
    IconCircleCheckFilled => ["M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0 -18", "M9 12l2 2l4 -4"];
    /// tabler `circle-plus` (drawn outline; the original is filled).
    IconCirclePlusFilled => ["M12 3a9 9 0 1 0 0 18a9 9 0 0 0 0 -18", "M9 12h6", "M12 9v6"];
    /// tabler `credit-card`.
    IconCreditCard => ["M3 8a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v8a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3z", "M3 10l18 0", "M7 15l.01 0", "M11 15l2 0"];
    /// tabler `dashboard`.
    IconDashboard => ["M12 13m-2 0a2 2 0 1 0 4 0a2 2 0 1 0 -4 0", "M13.45 11.55l2.05 -2.05", "M6.4 20a9 9 0 1 1 11.2 0z"];
    /// tabler `database`.
    IconDatabase => ["M12 6m-8 0a8 3 0 1 0 16 0a8 3 0 1 0 -16 0", "M4 6v6a8 3 0 0 0 16 0v-6", "M4 12v6a8 3 0 0 0 16 0v-6"];
    /// tabler `dots`.
    IconDots => ["M5 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M12 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M19 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"];
    /// tabler `dots-vertical`.
    IconDotsVertical => ["M12 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M12 19m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M12 5m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"];
    /// tabler `file-ai`.
    IconFileAi => ["M14 3v4a1 1 0 0 0 1 1h4", "M10 21h-3a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2h7l5 5v4", "M14 21v-4a2 2 0 1 1 4 0v4", "M14 19h4", "M21 15v6"];
    /// tabler `file-description`.
    IconFileDescription => ["M14 3v4a1 1 0 0 0 1 1h4", "M17 21h-10a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2h7l5 5v11a2 2 0 0 1 -2 2z", "M9 17h6", "M9 13h6"];
    /// tabler `file-word`.
    IconFileWord => ["M14 3v4a1 1 0 0 0 1 1h4", "M17 21h-10a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2h7l5 5v11a2 2 0 0 1 -2 2z", "M9 12l1.333 5l1.667 -4l1.667 4l1.333 -5"];
    /// tabler `folder`.
    IconFolder => ["M5 4h4l3 3h7a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-11a2 2 0 0 1 2 -2"];
    /// tabler `grip-vertical`.
    IconGripVertical => ["M9 5m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M9 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M9 19m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M15 5m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M15 12m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0", "M15 19m-1 0a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"];
    /// tabler `help`.
    IconHelp => ["M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0", "M12 17l0 .01", "M12 13.5a1.5 1.5 0 0 1 1 -1.5a2.6 2.6 0 1 0 -3 -4"];
    /// tabler `inner-shadow-top`.
    IconInnerShadowTop => ["M5.636 5.636a9 9 0 1 0 12.728 12.728a9 9 0 0 0 -12.728 -12.728z", "M16.243 7.757a6 6 0 0 0 -8.486 0"];
    /// tabler `layout-columns`.
    IconLayoutColumns => ["M4 4m0 2a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2z", "M12 4l0 16"];
    /// tabler `list-details`.
    IconListDetails => ["M13 5h8", "M13 9h5", "M13 15h8", "M13 19h5", "M3 4m0 1a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z", "M3 14m0 1a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1z"];
    /// tabler `loader`.
    IconLoader => ["M12 6l0 -3", "M16.25 7.75l2.15 -2.15", "M18 12l3 0", "M16.25 16.25l2.15 2.15", "M12 18l0 3", "M7.75 16.25l-2.15 2.15", "M6 12l-3 0", "M7.75 7.75l-2.15 -2.15"];
    /// tabler `logout`.
    IconLogout => ["M14 8v-2a2 2 0 0 0 -2 -2h-7a2 2 0 0 0 -2 2v12a2 2 0 0 0 2 2h7a2 2 0 0 0 2 -2v-2", "M9 12h12l-3 -3", "M18 15l3 -3"];
    /// tabler `mail`.
    IconMail => ["M3 7a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-10z", "M3 7l9 6l9 -6"];
    /// tabler `notification`.
    IconNotification => ["M10 6h-3a2 2 0 0 0 -2 2v9a2 2 0 0 0 2 2h9a2 2 0 0 0 2 -2v-3", "M17 7m-3 0a3 3 0 1 0 6 0a3 3 0 1 0 -6 0"];
    /// tabler `plus`.
    IconPlus => ["M12 5l0 14", "M5 12l14 0"];
    /// tabler `report`.
    IconReport => ["M8 5h-2a2 2 0 0 0 -2 2v12a2 2 0 0 0 2 2h5.697", "M18 14v4h4", "M18 11v-4a2 2 0 0 0 -2 -2h-2", "M8 3m0 2a2 2 0 0 1 2 -2h2a2 2 0 0 1 2 2v0a2 2 0 0 1 -2 2h-2a2 2 0 0 1 -2 -2z", "M18 18m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0", "M8 11h4", "M8 15h3"];
    /// tabler `search`.
    IconSearch => ["M10 10m-7 0a7 7 0 1 0 14 0a7 7 0 1 0 -14 0", "M21 21l-6 -6"];
    /// tabler `settings`.
    IconSettings => ["M10.325 4.317c.426 -1.756 2.924 -1.756 3.35 0a1.724 1.724 0 0 0 2.573 1.066c1.543 -.94 3.31 .826 2.37 2.37a1.724 1.724 0 0 0 1.065 2.572c1.756 .426 1.756 2.924 0 3.35a1.724 1.724 0 0 0 -1.066 2.573c.94 1.543 -.826 3.31 -2.37 2.37a1.724 1.724 0 0 0 -2.572 1.065c-.426 1.756 -2.924 1.756 -3.35 0a1.724 1.724 0 0 0 -2.573 -1.066c-1.543 .94 -3.31 -.826 -2.37 -2.37a1.724 1.724 0 0 0 -1.065 -2.572c-1.756 -.426 -1.756 -2.924 0 -3.35a1.724 1.724 0 0 0 1.066 -2.573c-.94 -1.543 .826 -3.31 2.37 -2.37c1 .608 2.296 .07 2.572 -1.065z", "M9 12a3 3 0 1 0 6 0a3 3 0 0 0 -6 0"];
    /// tabler `share-3`.
    IconShare3 => ["M13 4v4c-6.575 1.028 -9.02 6.788 -10 12c-.037 .206 5.384 -5.962 10 -6v4l8 -7l-8 -7z"];
    /// tabler `trash`.
    IconTrash => ["M4 7l16 0", "M10 11l0 6", "M14 11l0 6", "M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2 -2l1 -12", "M9 7v-3a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v3"];
    /// tabler `trending-down`.
    IconTrendingDown => ["M3 7l6 6l4 -4l8 8", "M21 10l0 7l-7 0"];
    /// tabler `trending-up`.
    IconTrendingUp => ["M3 17l6 -6l4 4l8 -8", "M14 7l7 0l0 7"];
    /// tabler `user-circle`.
    IconUserCircle => ["M12 12m-9 0a9 9 0 1 0 18 0a9 9 0 1 0 -18 0", "M12 10m-3 0a3 3 0 1 0 6 0a3 3 0 1 0 -6 0", "M6.168 18.849a4 4 0 0 1 3.832 -2.849h4a4 4 0 0 1 3.834 2.855"];
    /// tabler `users`.
    IconUsers => ["M9 7m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0", "M3 21v-2a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4v2", "M16 3.13a4 4 0 0 1 0 7.75", "M21 21v-2a4 4 0 0 0 -3 -3.85"];
}
