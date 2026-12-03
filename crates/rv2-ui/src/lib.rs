//! The shared Dioxus component kit.
//!
//! **Layer 2, WASM-safe.** This is a **rewrite** of rust-v1's `packages/ui`
//! (shadcn/React), not a port — there is no mechanical path from JSX to RSX.
//!
//! The crate takes `dioxus` with `default-features = false` and `lib`/`mounted`
//! deliberately: a component library must not decide the renderer. `apps/app`
//! adds `web`, `apps/web` adds `fullstack`.
//!
//! Styling uses Tailwind utility classes plus small shared CSS contracts for
//! motion and product-shell behaviour. Each app owns a compiled
//! `assets/tailwind.css`; `cargo xtask styles` keeps committed output current.
//!
//! ## The instruction set
//!
//! Apps state intent through this crate rather than writing markup and
//! classes: **registers** (the tokens in `assets/theme.css`), **operands** (the
//! enums — [`Variant`], [`Size`], [`Tone`], [`Width`] …) and **instructions**
//! (the components). `docs/architecture/003-ui-semantic-isa.md` records the
//! rules, `UI1`–`UI9`; `cargo xtask ci` fails an app that writes a raw control,
//! heading or link instead of using one.
//!
//! Two of those rules shape every signature here. `class` is for layout —
//! margins, widths, flex and grid placement — and never for colour or type,
//! because a second colour utility on an element wins or loses by stylesheet
//! order (UI5): a caller that needs a different look has found a missing
//! operand. And composites are built from atoms, never by restating their
//! classes (UI6).
//!
//! ## Scope
//!
//! Deliberately shadcn-shaped but **minimal**: the set was fixed by auditing a
//! real marketing page rather than by porting a component catalogue, and has
//! grown only where an app needed something twice (UI8). Everything here is
//! used by `apps/web` or `apps/app`, with named exceptions: [`CommandSelect`]'s
//! consumer is A Place Ahead, outside this repo, and its preview lives in
//! `apps/app/examples`; [`tactile`]'s consumer is Ready Play Days, and its
//! gallery is `apps/web`'s `/kit`; [`overlay`]'s consumer is jbt-fit and
//! [`RedlineDiff`]'s is Edit Scope, with the same gallery; and the components only the removed hiring app used
//! are listed under "Not decided here" in
//! `docs/architecture/003-ui-semantic-isa.md` until someone keeps or deletes
//! them. There is no tooltip, carousel
//! or date picker, because no page needs one yet — an unused component is
//! bundle weight and maintenance cost with nothing on the other side of the
//! ledger.
//!
//! ## Dependencies
//!
//! `dioxus` only. In particular:
//!
//! - **No router.** Navigation components take plain `href` strings, so the kit
//!   works under any renderer and callers wrap with `Link` if they want
//!   client-side routing.
//! - **No domain types.** Components take primitives, so nothing in this crate
//!   changes when the API's shapes change. `PostCard` lived here once and forced
//!   a `rv2-api-types` dependency on every consumer of the kit; it now lives in
//!   `apps/app`, next to the only thing that renders it.
//! - **No JavaScript for disclosure.** [`site::Faq`] is built on native
//!   `<details>`, so it works in the SSG build before hydration.
//! - **No render loop.** [`motion`] is animated entirely in CSS, because a
//!   spring solver would mean `web-sys` and a per-frame callback in a crate
//!   whose selling point is having neither. Where that costs fidelity, the
//!   component says so.
//!
//! ## A deviation from "minimal", recorded rather than hidden
//!
//! The scope note above says every component here is used by an app. [`motion`]
//! stretches that: it is a set of *playful* components — a pokeable mascot, a
//! foil card, a pull-cord — reimplemented from [FeralUI](https://feralui.dev)'s
//! ideas, and they exist because a kit with no personality is a kit nobody
//! reaches for. They are exercised by `apps/web`'s `/motion` page, which is
//! their honest justification: a showcase, not a feature.
//!
//! If they stop earning their bundle weight, delete the module and the page
//! together.

#![forbid(unsafe_code)]
#![allow(non_snake_case)] // Dioxus components are PascalCase by convention.

pub mod ad_coordinator;
pub mod ad_gate;
pub mod affiliate;
pub mod arrive;
pub mod bet_templates;
pub mod command_select;
pub mod consent_footer;
pub mod feedback;
pub mod form;
pub mod layout;
pub mod ledger;
pub mod motion;
pub mod overlay;
pub mod primitives;
pub mod product_shell;
pub mod queue;
pub mod readout;
pub mod site;
pub mod sparkline;
pub mod tabs;
pub mod tactile;
pub mod timer;
pub mod typography;

pub use crate::affiliate::{AffiliateLink, AffiliateOffer};
pub use crate::arrive::{Arrive, Tally};
pub use crate::bet_templates::{
    ArticleSection, ArticleTemplate, ComparisonTemplate, DirectoryEntry, DirectoryTemplate,
    ToolTemplate,
};
pub use crate::command_select::CommandSelect;
pub use crate::consent_footer::ConsentFooter;
pub use crate::feedback::{
    Boundary, BoundaryPill, Callout, Card, EmptyState, ErrorBanner, GroundingNote, Pad, PageHeader,
    Receipt, Skeleton, Stamp, Surface, Verdict,
};
pub use crate::form::{
    Checkbox, Choice, ChoiceGroup, FieldSet, FieldShell, Input, SegmentFlow, SegmentedControl,
    Select, TextArea, TextField, UnitField, field_description,
};
pub use crate::layout::{Container, Divider, Grid, Section, Space, Width};
pub use crate::ledger::{
    Citation, ColumnKind, Dated, LedgerCell, LedgerColumn, LedgerRow, LedgerTable, RowState,
};
pub use crate::motion::{
    Blob, Crumple, Foil, Fur, GradientBuilder, Hologram, Mood, PullCord, Vacuum,
};
pub use crate::overlay::{
    ConfirmDialog, Dialog, DialogKind, HelpTip, Popover, PopoverAlign, PopoverRole, RowMenu, Toast,
    ToastHandle, ToastProvider, ToastQueue, Toaster, use_toast,
};
pub use crate::primitives::{
    ArmedDeleteButton, ArrowLink, Badge, BadgeFill, Bar, Button, DeleteClick, Disclosure,
    LinkButton, Size, Status, StatusTone, StepMarker, Swatch, TEXT_LINK, TEXT_LINK_STRONG,
    TextLink, Variant,
};
pub use crate::product_shell::{
    NavLink, NavigationRail, PageEntrance, ProcessRail, ProcessStep, ProductHeader, RailLayout,
};
pub use crate::queue::{AttentionQueue, QueueItem, QueueTrail, ReasonStyle};
pub use crate::readout::{
    CompareRow, CompareTable, Density, Gate, GateList, Lean, Meter, Part, Redline, RedlineDiff,
    ResultPanel, SplitBar, Stat, StatStrip,
};
pub use crate::site::{
    Fact, FactList, FactWeight, Faq, FeatureCard, Footer, FooterColumn, Hero, PricingCard, QandA,
    Step, StepList,
};
pub use crate::sparkline::{Sparkline, spark_points};
pub use crate::tabs::{Tab, Tabs};
pub use crate::tactile::{
    Chip, ChipGroup, Masthead, MediaCard, Press, PressButton, PressLink, SaveToggle, Sparkle,
};
pub use crate::timer::{ClockDirection, Pace, SectionTimer, TimerReadout, clock, pace};
pub use crate::typography::{Eyebrow, Heading, HeadingSize, Text, Tone};
