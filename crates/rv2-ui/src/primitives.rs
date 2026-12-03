//! Atoms: buttons, links, badges.

use dioxus::prelude::*;

/// Visual weight of a [`Button`] or [`LinkButton`].
///
/// `Outline` is the quiet secondary action — "Clear every filter", "Export CSV"
/// — that apps had been hand-writing as `rounded-md border border-rule …` seven
/// times. `Link` is a button that reads as a text link, for an action sitting
/// in running text where a filled control would shout; it is still a
/// `<button>`, because it does something rather than going somewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Danger,
    Ghost,
    Link,
}

impl Variant {
    fn classes(self) -> &'static str {
        match self {
            Variant::Primary => "font-medium bg-ink text-on-ink hover:bg-ink-hover",
            Variant::Secondary => "font-medium bg-raised text-ink hover:bg-raised",
            Variant::Outline => {
                "font-medium border border-rule bg-transparent text-ink hover:bg-raised"
            }
            Variant::Danger => "font-medium bg-fault text-on-ink hover:bg-fault-ink",
            Variant::Ghost => "font-medium bg-transparent text-ink hover:bg-raised",
            Variant::Link => "bg-transparent text-ink-muted underline hover:text-ink",
        }
    }
}

/// Control height.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Size {
    /// Inline with dense content: a demo's controls, a toolbar of many.
    Small,
    #[default]
    Default,
    /// Hero call-to-action.
    Large,
}

impl Size {
    /// The padding and type size for a control of this size.
    ///
    /// A [`Variant::Link`] keeps the type scale and drops the padding: it sits
    /// in a line of text, and padding would push it off the baseline.
    fn classes(self, variant: Variant) -> &'static str {
        match (self, variant == Variant::Link) {
            (Size::Small, false) => "px-3 py-1 text-xs",
            (Size::Default, false) => "px-4 py-2 text-sm",
            (Size::Large, false) => "px-6 py-3 text-base",
            (Size::Small, true) => "text-xs",
            (Size::Default, true) => "text-sm",
            (Size::Large, true) => "text-base",
        }
    }
}

/// Shared by [`Button`] and [`LinkButton`] so the two are visually identical.
///
/// Font weight lives in [`Variant`] rather than here: `Link` is regular weight,
/// and two weight utilities on one element resolve by stylesheet order, not by
/// which was written last.
///
/// `focus-visible` rather than `focus`: a mouse user clicking a button should
/// not get a focus ring, but a keyboard user tabbing to it must.
const CONTROL_BASE: &str = "inline-flex items-center justify-center gap-2 rounded-md \
                            transition-colors focus-visible:outline-none \
                            focus-visible:ring-2 focus-visible:ring-accent \
                            focus-visible:ring-offset-2 disabled:opacity-50 \
                            disabled:pointer-events-none";

#[component]
pub fn Button(
    #[props(default)] variant: Variant,
    #[props(default)] size: Size,
    #[props(default = false)] disabled: bool,
    #[props(default = false)] busy: bool,
    /// Takes first focus when its modal [`crate::Dialog`] opens.
    #[props(default = false)]
    autofocus: bool,
    #[props(default = "button".to_string())] r#type: String,
    #[props(default)] class: String,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let (size, variant) = (size.classes(variant), variant.classes());
    rsx! {
        button {
            class: "{CONTROL_BASE} {variant} {size} {class}",
            r#type: "{r#type}",
            autofocus,
            disabled: disabled || busy,
            "aria-busy": busy,
            onclick: move |event| {
                if !disabled && !busy && let Some(handler) = &onclick {
                    handler.call(event);
                }
            },
            {children}
        }
    }
}

/// What a click on an [`ArmedDeleteButton`] does next.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteClick {
    Arm,
    Confirm,
}

impl DeleteClick {
    #[must_use]
    pub fn next(armed: bool) -> Self {
        if armed {
            DeleteClick::Confirm
        } else {
            DeleteClick::Arm
        }
    }
}

/// Delete in two clicks without a dialog: the first arms it and changes its
/// label, the second confirms.
///
/// For a row action where a modal would be heavier than the loss. The caller
/// owns `armed`. Escape and leaving the button disarm it, and nothing confirms
/// while `busy` or `disabled`. Screen readers do not reliably re-read a focused
/// button whose label changes, so a status beside it speaks the armed label.
#[component]
pub fn ArmedDeleteButton(
    label: String,
    confirm_label: String,
    armed: bool,
    on_armed_change: EventHandler<bool>,
    on_confirm: EventHandler<()>,
    #[props(default = false)] busy: bool,
    #[props(default = false)] disabled: bool,
    #[props(default)] size: Size,
    #[props(default)] class: String,
) -> Element {
    let blocked = busy || disabled;
    let variant = if armed {
        Variant::Danger
    } else {
        Variant::Outline
    };
    let (size, look) = (size.classes(variant), variant.classes());
    rsx! {
        button {
            class: "{CONTROL_BASE} {look} {size} {class}",
            r#type: "button",
            disabled: blocked,
            "aria-busy": busy,
            "data-armed": armed,
            onblur: move |_| {
                if armed {
                    on_armed_change.call(false);
                }
            },
            onkeydown: move |event| {
                if armed && event.key() == Key::Escape {
                    event.prevent_default();
                    on_armed_change.call(false);
                }
            },
            onclick: move |_| {
                if blocked {
                    return;
                }
                match DeleteClick::next(armed) {
                    DeleteClick::Arm => on_armed_change.call(true),
                    DeleteClick::Confirm => {
                        on_armed_change.call(false);
                        on_confirm.call(());
                    }
                }
            },
            if armed { "{confirm_label}" } else { "{label}" }
        }
        span { class: "sr-only", role: "status",
            if armed { "{confirm_label}" }
        }
    }
}

/// An anchor styled as a button.
///
/// A call-to-action that navigates is an `<a>`, not a `<button>` — it must be
/// middle-clickable, openable in a new tab, and crawlable. This crate takes
/// `dioxus` without the router feature so the kit stays renderer-agnostic;
/// callers pass a plain `href` and wrap with `Link` themselves if they want
/// client-side routing.
#[component]
pub fn LinkButton(
    href: String,
    #[props(default)] variant: Variant,
    #[props(default)] size: Size,
    #[props(default)] class: String,
    /// Set for links leaving the site; adds `rel="noopener noreferrer"`, without
    /// which the opened page can reach back through `window.opener`.
    #[props(default = false)]
    external: bool,
    /// The `download` filename, for a link that saves a file rather than
    /// opening a page.
    #[props(default)]
    download: Option<String>,
    /// Renders the link with no `href`.
    ///
    /// `pointer-events: none` alone, which is what the hand-written version
    /// did, stops a mouse and nothing else: the link stays in the tab order and
    /// Enter still follows it. An anchor without an `href` is not focusable and
    /// cannot be followed at all, which is what "disabled" has to mean.
    #[props(default = false)]
    disabled: bool,
    children: Element,
) -> Element {
    let (size, variant) = (size.classes(variant), variant.classes());
    let state = if disabled {
        "opacity-50 pointer-events-none"
    } else {
        ""
    };
    let href = (!disabled).then_some(href);
    let target = external.then_some("_blank");
    let rel = external.then_some("noopener noreferrer");
    let aria_disabled = disabled.then_some("true");
    rsx! {
        a {
            class: "{CONTROL_BASE} {variant} {size} {state} {class}",
            href,
            target,
            rel,
            download,
            aria_disabled,
            {children}
        }
    }
}

/// The classes of a [`TextLink`], for a link the kit cannot render itself.
///
/// The kit has no router (see the crate docs), so an app's router `Link` takes
/// this as its `class` rather than re-typing it — which is how the same link
/// ended up in two different colours.
pub const TEXT_LINK: &str = "text-ink-muted underline hover:text-ink";

/// The same, for a link that is the thing being read rather than a route off
/// it: a role's title, a record's name.
pub const TEXT_LINK_STRONG: &str = "font-medium text-ink underline hover:text-ink-muted";

/// An inline, underlined link that inherits its type size from the text around
/// it.
#[component]
pub fn TextLink(
    href: String,
    /// Opens in a new tab with `rel="noopener noreferrer"`.
    #[props(default = false)]
    external: bool,
    /// The link is the subject of its line, not a route off it.
    #[props(default = false)]
    strong: bool,
    /// Marks a paid or affiliate link for search engines.
    #[props(default = false)]
    sponsored: bool,
    #[props(default)] class: String,
    children: Element,
) -> Element {
    let tone = if strong { TEXT_LINK_STRONG } else { TEXT_LINK };
    let target = external.then_some("_blank");
    let rel = match (external, sponsored) {
        (true, true) => Some("noopener noreferrer sponsored"),
        (true, false) => Some("noopener noreferrer"),
        (false, true) => Some("sponsored"),
        (false, false) => None,
    };
    rsx! {
        a { class: "{tone} {class}", href: "{href}", target, rel, {children} }
    }
}

/// Inline "Read more →" link.
///
/// The arrow is `aria-hidden` — it is decoration, and a screen reader reading
/// "rightwards arrow" after every link is noise.
#[component]
pub fn ArrowLink(href: String, #[props(default)] class: String, children: Element) -> Element {
    rsx! {
        a {
            class: "group inline-flex items-center gap-1 text-sm font-medium text-ink \
                    hover:text-ink-muted focus-visible:outline-none focus-visible:underline {class}",
            href: "{href}",
            {children}
            span { class: "transition-transform group-hover:translate-x-0.5", "aria-hidden": "true", "→" }
        }
    }
}

/// How a [`Badge`] without a category colour is filled.
///
/// An enum rather than a `class`, because the badge already sets a fill and a
/// text colour of its own, and a second pair passed in through `class` won or
/// lost against them by stylesheet order (UI5). A product page once relied on
/// that for every verdict chip it drew.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BadgeFill {
    /// A plain label.
    #[default]
    Default,
    /// The thing labelled passes the reader's filter. Spent on nothing else.
    Takeable,
    /// The emphatic one of a pair, said with fill rather than a hue.
    Strong,
    /// The quiet one of the same pair: present, not asserted.
    Quiet,
    /// A count beside a heading or tab: the parent's text colour at low
    /// strength, so it re-tints with whatever it sits in.
    Tint,
}

impl BadgeFill {
    fn classes(self) -> &'static str {
        match self {
            BadgeFill::Default => "bg-raised text-ink",
            BadgeFill::Takeable => "bg-takeable-soft text-takeable-ink",
            BadgeFill::Strong => "bg-rule text-ink",
            BadgeFill::Quiet => "bg-surface text-ink",
            BadgeFill::Tint => "bg-current/12 text-current tabular-nums",
        }
    }
}

/// Small pill label.
#[component]
pub fn Badge(
    #[props(default)] class: String,
    #[props(default)] fill: BadgeFill,
    /// A CSS colour this badge takes for its text and border, instead of a fill.
    ///
    /// Exists so a set of badges can encode a category rather than merely
    /// label it. A reader scanning a long list sees the colour before they
    /// read the word, which is the whole reason a category has a colour.
    #[props(default)]
    colour: Option<String>,
    children: Element,
) -> Element {
    match colour {
        Some(colour) => rsx! {
            span {
                class: "inline-flex items-center rounded-full border px-2.5 py-0.5 text-xs font-medium {class}",
                style: "color:{colour};border-color:{colour}",
                {children}
            }
        },
        None => rsx! {
            span {
                class: "inline-flex items-center rounded-full px-2.5 py-0.5 \
                        text-xs font-medium {fill.classes()} {class}",
                {children}
            }
        },
    }
}

/// A small filled circle carrying a category's colour.
///
/// Sits beside a filter option so the rail and the results agree visually: the
/// swatch next to "FTSE 250" is the same green as the badge on every FTSE 250
/// company.
#[component]
pub fn Swatch(colour: String, #[props(default)] class: String) -> Element {
    rsx! {
        span {
            class: "inline-block h-2.5 w-2.5 shrink-0 rounded-full {class}",
            style: "background:{colour}",
            aria_hidden: "true",
        }
    }
}

/// How healthy something is, as a dot plus its label.
///
/// The dot is what makes a column of these scannable; the label is what makes
/// it readable when the dot is invisible to you. Both, always — a colour on its
/// own is not a status anyone can act on.
#[component]
pub fn Status(
    label: String,
    tone: StatusTone,
    #[props(default)] detail: Option<String>,
) -> Element {
    rsx! {
        span { class: "inline-flex items-center gap-1.5 text-xs {tone.text()}",
            span {
                class: "inline-block h-1.5 w-1.5 rounded-full {tone.dot()}",
                aria_hidden: "true",
            }
            "{label}"
            if let Some(detail) = detail {
                span { class: "text-ink-faint", "{detail}" }
            }
        }
    }
}

/// How a [`Status`] reads at a glance.
///
/// Named apart from [`crate::typography::Tone`], which grades text emphasis
/// rather than health.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StatusTone {
    Ok,
    Warn,
    Bad,
    #[default]
    Muted,
}

impl StatusTone {
    #[must_use]
    pub fn dot(self) -> &'static str {
        match self {
            Self::Ok => "bg-takeable",
            Self::Warn => "bg-caution",
            Self::Bad => "bg-fault",
            Self::Muted => "bg-ink-faint",
        }
    }

    #[must_use]
    pub fn text(self) -> &'static str {
        match self {
            Self::Ok => "text-takeable-ink",
            Self::Warn => "text-caution-ink",
            Self::Bad => "text-fault-ink",
            Self::Muted => "text-ink-muted",
        }
    }
}

/// A native `details`/`summary` disclosure.
///
/// Native rather than a signal and a conditional render, because the browser
/// already gives this keyboard operation, the right ARIA state and find-in-page
/// that reaches inside a closed section. A hand-rolled one gives up all three.
#[component]
pub fn Disclosure(
    summary: String,
    #[props(default = false)] open: bool,
    #[props(default)] class: String,
    /// A CSS colour for a left rule down the open body, used where the
    /// disclosure carries a graded judgement rather than plain detail.
    #[props(default)]
    accent: Option<String>,
    children: Element,
) -> Element {
    let style = accent
        .map(|c| format!("border-left:3px solid {c};padding-left:0.75rem"))
        .unwrap_or_default();
    rsx! {
        details { class: "group {class}", open,
            summary { class: "cursor-pointer list-none text-sm text-ink hover:text-ink",
                span { class: "mr-1 inline-block transition-transform group-open:rotate-90", aria_hidden: "true", "›" }
                "{summary}"
            }
            div { class: "pt-2", style: "{style}", {children} }
        }
    }
}

/// The `01` / `02` / `03` marker used by feature cards and step lists.
///
/// Zero-padded to two digits so the markers stay optically aligned past nine.
#[component]
pub fn StepMarker(n: u8, #[props(default)] class: String) -> Element {
    rsx! {
        span {
            class: "inline-flex h-8 w-8 shrink-0 items-center justify-center rounded-full \
                    bg-ink text-xs font-semibold tabular-nums text-on-ink {class}",
            "aria-hidden": "true",
            "{n:02}"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_has_distinct_classes() {
        let all = [
            Variant::Primary,
            Variant::Secondary,
            Variant::Outline,
            Variant::Danger,
            Variant::Ghost,
            Variant::Link,
        ];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.classes(), b.classes(), "{a:?} and {b:?} look identical");
            }
        }
    }

    #[test]
    fn every_badge_fill_has_distinct_classes() {
        let all = [
            BadgeFill::Default,
            BadgeFill::Takeable,
            BadgeFill::Strong,
            BadgeFill::Quiet,
            BadgeFill::Tint,
        ];
        for (i, a) in all.iter().enumerate() {
            for b in &all[i + 1..] {
                assert_ne!(a.classes(), b.classes(), "{a:?} and {b:?} look identical");
            }
        }
    }

    #[test]
    fn the_default_variant_is_primary() {
        assert_eq!(Variant::default(), Variant::Primary);
    }

    #[test]
    fn every_size_has_distinct_classes() {
        for variant in [Variant::Primary, Variant::Link] {
            let all = [Size::Small, Size::Default, Size::Large].map(|s| s.classes(variant));
            assert_ne!(
                all[0], all[1],
                "{variant:?}: Small and Default look identical"
            );
            assert_ne!(
                all[1], all[2],
                "{variant:?}: Default and Large look identical"
            );
        }
    }

    /// A text-link button sits on the baseline of the sentence it is in; the
    /// padding every other control carries would lift it off.
    #[test]
    fn a_link_variant_carries_no_padding_at_any_size() {
        for size in [Size::Small, Size::Default, Size::Large] {
            let classes = size.classes(Variant::Link);
            assert!(
                !classes.contains("px-") && !classes.contains("py-"),
                "{size:?}: {classes}"
            );
        }
    }

    /// Weight belongs to the variant so no control carries two weights at once.
    #[test]
    fn the_shared_control_base_sets_no_font_weight() {
        assert!(!CONTROL_BASE.contains("font-"));
    }

    /// The step marker is zero-padded so `01`..`09` stay optically aligned with
    /// `10`+ in a grid. Regressing this silently ruins the alignment.
    #[test]
    fn step_markers_are_zero_padded_to_two_digits() {
        assert_eq!(format!("{:02}", 1u8), "01");
        assert_eq!(format!("{:02}", 12u8), "12");
    }
}

/// One labelled row of a proportional bar chart.
///
/// The number is always rendered as text and the bar sits behind it. That
/// order is deliberate: the bar is the thing a reader scans and the number is
/// the thing they act on, so the number can never be the part that got
/// estimated from a pixel width. A reader with the bar hidden — a screen
/// reader, a high-contrast mode, a printout — loses nothing.
///
/// `of` is the largest count in the set rather than the total, because the
/// question these answer is "which of these is biggest" far more often than
/// "what share of the whole is this". A bar scaled to a total where one bucket
/// holds 95% is six invisible slivers and one full bar.
#[component]
pub fn Bar(
    label: String,
    count: usize,
    /// The largest count in the set, which sets the full width.
    of: usize,
    /// A CSS colour for the fill, where the category already has one the reader
    /// knows.
    #[props(default)]
    colour: Option<String>,
    /// Whether this row is one the reader is hunting for.
    #[props(default = false)]
    emphasis: bool,
    #[props(default)] arrive: crate::Arrive,
    children: Element,
) -> Element {
    // An empty set would otherwise divide by nought and render every bar full.
    let width = if of == 0 {
        0
    } else {
        (count * 100).div_ceil(of).min(100)
    };
    let fill = colour.unwrap_or_else(|| {
        if emphasis {
            "var(--color-takeable)".to_string()
        } else {
            "var(--color-ink-faint)".to_string()
        }
    });

    rsx! {
        div { class: "grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-2 py-0.5",
            span {
                class: if emphasis { "truncate text-xs font-semibold text-ink" } else { "truncate text-xs text-ink-muted" },
                "{label}"
            }
            span { class: "tabular-nums text-xs font-semibold text-ink", "{count}" }
            div { class: "col-span-2 h-1.5 w-full rounded-sm bg-raised",
                div {
                    class: "h-full rounded-sm {arrive.class()}",
                    style: "width:{width}%;background:{fill}",
                    aria_hidden: "true",
                }
            }
            {children}
        }
    }
}
