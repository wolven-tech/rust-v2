//! Work item rotator: a compact spot that shows the work the agents are on now, one item at a time,
//! advancing by itself. The stack and cycle variants share one driver, so a timer tick, a button,
//! a key, a swipe and a strip all move the front item through the same path.
//!
//! Design choice: one timer loop per mounted rotator ticks every 100 ms. It adds to an elapsed count
//! only while nothing pauses it, so a pause resumes with the time left rather than a full interval.
//! Design choice: a change of front item clears the elapsed count and fires `on_change` once, from
//! the one function that moves the front. Nothing else writes the index.
//! Design choice: Previous is the stack's one tab stop and Next has `tabindex="-1"`. The arrow keys
//! on the region reach Next, so every move is available from the keyboard without a second stop.
//! Design choice: the card that just left falls away for 320 ms. Cards behind the front one are
//! placed through the `--kit-wir-depth` custom property, so CSS transitions carry the motion.
//! Design choice: the hidden-tab and reduced-motion checks run inside the timer loop and read the
//! DOM through web-sys and js-sys, never through eval, so a strict CSP can host the component.
//! Not implemented: the swipe fires on release and does not follow the pointer. ARIA has no
//! carousel role, so the region is `role="region"` with `aria-roledescription="carousel"`. Only the
//! open card of the cycle variant grows in; the strips do not animate their own growth. An owner
//! without a colour takes the ink register.
//! Browser checks: stack transitions and the falling card; cycle grow and blur-in; the 48 px swipe
//! threshold on touch; hover and focus pause and resume; hidden-tab pause; the 420 px container
//! breakpoint that trims cycle strips; phone-width ellipsis and no page overflow; light and dark
//! themes; reduced motion stops advance and the owner mark.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use rv2_affect::avatar::{Avatar, AvatarKind, AvatarSize};

use crate::internal::{KIT_CSS, class_list, sleep};

const CSS: Asset = asset!("/assets/work-item-rotator.css");

/// Shortest time, in ms, a front item stays up. Smaller `interval_ms` values are raised to this.
pub const MIN_INTERVAL_MS: u32 = 1200;
/// Horizontal travel, in px, that counts as a swipe.
pub const SWIPE_MIN_PX: f64 = 48.0;
const TICK_MS: u32 = 100;
const LEAVE_MS: u32 = 320;
/// Cards behind the front one that are rendered. Deeper cards are not in the DOM.
const PEEK_DEPTH: usize = 3;

const PR_ICON: &str =
    "M5 3v10M11 13V6a2 2 0 0 0-2-2H7M5 3a1.5 1.5 0 1 0 0 0M11 13a1.5 1.5 0 1 0 0 0";
const MERGED_ICON: &str = "M4 3v7.5M12 4v9M4 3a1.5 1.5 0 1 0 0 0M12 13a1.5 1.5 0 1 0 0 0M12 4a1.5 1.5 0 1 0 0 0M4 10.5 6 8.5";
const BRANCH_ICON: &str = "M5 3v10M5 13a1.5 1.5 0 1 0 0 0M11 4a1.5 1.5 0 1 0 0 0M11 6c0 3-6 2-6 5";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RotatorVariant {
    #[default]
    Stack,
    Cycle,
}

impl RotatorVariant {
    fn as_str(self) -> &'static str {
        match self {
            Self::Stack => "stack",
            Self::Cycle => "cycle",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Priority {
    Urgent,
    High,
    #[default]
    Medium,
    Low,
}

impl Priority {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Urgent => "urgent",
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            Self::Urgent => "Urgent",
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
        }
    }

    /// Bars lit out of three: one for low, two for medium, three for high and for urgent.
    pub fn lit_bars(self) -> u8 {
        match self {
            Self::Urgent | Self::High => 3,
            Self::Medium => 2,
            Self::Low => 1,
        }
    }
}

/// The kind of work an item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Feature,
    Fix,
    Upgrade,
    Docs,
    Refactor,
    Test,
}

impl Glyph {
    fn path(self) -> &'static str {
        match self {
            Self::Feature => "M8 3v10M3 8h10",
            Self::Fix => "M3 13l5-5M9 4.5a2.5 2.5 0 1 1 2.5 2.5L9 4.5z",
            Self::Upgrade => "M8 13V3M4 7l4-4 4 4",
            Self::Docs => "M4 2h5l3 3v9H4zM6 8h4M6 11h4",
            Self::Refactor => "M3 5h8l-2-2M13 11H5l2 2",
            Self::Test => "M3 8.5l3 3 7-7",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefKind {
    Pr,
    Merged,
    Branch,
}

/// Where the work lives. `label` is the pull request number or the branch name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkRef {
    pub kind: RefKind,
    pub label: String,
}

/// Size of a change: a total, or additions and removals shown apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Diff {
    Total(u32),
    Split { add: u32, del: u32 },
}

impl From<u32> for Diff {
    fn from(total: u32) -> Self {
        Self::Total(total)
    }
}

/// The agent on the work. `working` animates its mark and reads "is on it".
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Owner {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
    pub working: bool,
}

/// One item in the rotation. `reference` is the field the spec calls `ref`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkItem {
    pub id: String,
    pub title: String,
    pub text: Option<String>,
    pub icon: Option<Glyph>,
    pub color: Option<String>,
    pub reference: Option<WorkRef>,
    pub time: Option<String>,
    pub priority: Option<Priority>,
    pub users: Option<u64>,
    pub diff: Option<Diff>,
    pub owner: Option<Owner>,
}

impl WorkItem {
    /// An item with only its identity and title; every optional element is omitted.
    pub fn new(id: &str, title: &str) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            text: None,
            icon: None,
            color: None,
            reference: None,
            time: None,
            priority: None,
            users: None,
            diff: None,
            owner: None,
        }
    }
}

/// The interval actually used: at least [`MIN_INTERVAL_MS`].
pub fn clamp_interval(ms: u32) -> u32 {
    ms.max(MIN_INTERVAL_MS)
}

/// Index `delta` steps from `current`, wrapping at both ends. 0 for an empty list.
pub fn wrap_index(current: usize, len: usize, delta: isize) -> usize {
    if len == 0 {
        return 0;
    }
    (current as isize + delta).rem_euclid(len as isize) as usize
}

/// Target index for a navigation key, or `None` for other keys and empty lists.
pub fn key_target(len: usize, current: usize, key: &str) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match key {
        "ArrowRight" | "ArrowDown" => Some(wrap_index(current, len, 1)),
        "ArrowLeft" | "ArrowUp" => Some(wrap_index(current, len, -1)),
        "Home" => Some(0),
        "End" => Some(len - 1),
        _ => None,
    }
}

/// Step for a horizontal swipe of `dx` px: `+1` forward on a leftward swipe, `-1` back on a
/// rightward one, and `None` for a movement shorter than [`SWIPE_MIN_PX`].
pub fn swipe_step(dx: f64) -> Option<isize> {
    if dx <= -SWIPE_MIN_PX {
        Some(1)
    } else if dx >= SWIPE_MIN_PX {
        Some(-1)
    } else {
        None
    }
}

/// Adds one tick to the elapsed time. Returns the new elapsed time, and `true` when the
/// interval has run out, in which case the count restarts at zero.
pub fn timer_step(elapsed: u32, tick: u32, interval: u32) -> (u32, bool) {
    let next = elapsed.saturating_add(tick);
    if next >= interval {
        (0, true)
    } else {
        (next, false)
    }
}

/// Whether automatic advance is held: pointer over the region, focus inside it, a hidden
/// document, or reduced motion.
pub fn is_paused(hovered: bool, focus_within: bool, hidden: bool, reduced: bool) -> bool {
    hovered || focus_within || hidden || reduced
}

/// How far card `index` sits behind the front card `shown`, for a list of `len` items.
pub fn card_depth(len: usize, shown: usize, index: usize) -> usize {
    if len == 0 {
        0
    } else {
        (index + len - shown) % len
    }
}

/// `n / total`, counted from 1; `0 / 0` for an empty list.
pub fn counter_text(shown: usize, total: usize) -> String {
    if total == 0 {
        "0 / 0".to_string()
    } else {
        format!("{} / {total}", shown + 1)
    }
}

/// Accessible name of a slide. `position` counts from 1.
pub fn slide_label(position: usize, total: usize, title: &str) -> String {
    format!("{position} of {total}: {title}")
}

/// A count with a short form: `999`, `1K`, `12.4K`, `1.2M`.
pub fn short_count(n: u64) -> String {
    fn scaled(n: u64, unit: u64, suffix: &str) -> String {
        let tenths = (n * 10 + unit / 2) / unit;
        match (tenths / 10, tenths % 10) {
            (whole, 0) => format!("{whole}{suffix}"),
            (whole, frac) => format!("{whole}.{frac}{suffix}"),
        }
    }
    if n < 1_000 {
        n.to_string()
    } else if n < 999_500 {
        scaled(n, 1_000, "K")
    } else {
        scaled(n, 1_000_000, "M")
    }
}

/// A count with thousands separators: `12,400`.
pub fn full_count(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// State the timer loop and the event handlers share. Refreshed on every render, so the loop
/// reads the current props without the component re-rendering on each tick.
#[derive(Clone, Default)]
struct Shared {
    items: Vec<WorkItem>,
    variant: RotatorVariant,
    interval_ms: u32,
    auto: bool,
    on_change: Option<EventHandler<(WorkItem, usize)>>,
}

#[derive(Clone)]
struct Driver {
    front: Signal<usize>,
    leaving: Signal<Option<String>>,
    elapsed: Rc<Cell<u32>>,
    shared: Rc<RefCell<Shared>>,
}

impl Driver {
    /// The one place the front index changes. Clears the elapsed count, starts the fall of the
    /// card that leaves (stack only), and fires `on_change` once.
    fn go_to(&self, target: usize) {
        let mut front = self.front;
        let mut leaving = self.leaving;
        self.elapsed.set(0);
        let shared: Shared = self.shared.borrow().clone();
        let len = shared.items.len();
        if len == 0 {
            return;
        }
        let from = front().min(len - 1);
        let to = target.min(len - 1);
        if from == to {
            return;
        }
        front.set(to);
        if shared.variant == RotatorVariant::Stack {
            let gone = shared.items[from].id.clone();
            leaving.set(Some(gone.clone()));
            spawn(async move {
                sleep(LEAVE_MS).await;
                if leaving() == Some(gone) {
                    leaving.set(None);
                }
            });
        }
        if let Some(handler) = shared.on_change {
            handler.call((shared.items[to].clone(), to));
        }
    }

    fn step(&self, delta: isize) {
        let len = self.shared.borrow().items.len();
        let current = (self.front)().min(len.saturating_sub(1));
        self.go_to(wrap_index(current, len, delta));
    }
}

/// Timer loop for one rotator. Pauses are checked on every tick, so a hover, a focus or a tab
/// change takes effect within [`TICK_MS`].
async fn run_timer(
    driver: Driver,
    hovered: Signal<bool>,
    focused: Signal<bool>,
    mut hidden: Signal<bool>,
    mut reduced: Signal<bool>,
) {
    loop {
        sleep(TICK_MS).await;
        let is_hidden = document_hidden();
        if hidden() != is_hidden {
            hidden.set(is_hidden);
        }
        let is_reduced = prefers_reduced_motion();
        if reduced() != is_reduced {
            reduced.set(is_reduced);
        }
        let (interval_ms, auto, len) = {
            let shared = driver.shared.borrow();
            (shared.interval_ms, shared.auto, shared.items.len())
        };
        if !auto || len < 2 || is_hidden || is_reduced || hovered() || focused() {
            continue;
        }
        let (elapsed, due) = timer_step(driver.elapsed.get(), TICK_MS, interval_ms);
        driver.elapsed.set(elapsed);
        if due {
            driver.step(1);
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn document_hidden() -> bool {
    web_sys::window()
        .and_then(|window| window.document())
        .is_some_and(|document| document.hidden())
}

#[cfg(not(target_arch = "wasm32"))]
fn document_hidden() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn prefers_reduced_motion() -> bool {
    use wasm_bindgen::{JsCast, JsValue};

    let Some(window) = web_sys::window() else {
        return false;
    };
    let window: JsValue = window.into();
    let Ok(match_media) = js_sys::Reflect::get(&window, &JsValue::from_str("matchMedia")) else {
        return false;
    };
    let Ok(match_media) = match_media.dyn_into::<js_sys::Function>() else {
        return false;
    };
    let query = JsValue::from_str("(prefers-reduced-motion: reduce)");
    let Ok(list) = match_media.call1(&window, &query) else {
        return false;
    };
    js_sys::Reflect::get(&list, &JsValue::from_str("matches"))
        .ok()
        .and_then(|matches| matches.as_bool())
        .unwrap_or(false)
}

#[cfg(not(target_arch = "wasm32"))]
fn prefers_reduced_motion() -> bool {
    false
}

/// One card in the stack, after the depth and leaving state are worked out.
struct Slot {
    key: String,
    position: usize,
    item: WorkItem,
    depth: usize,
    departing: bool,
}

#[component]
pub fn WorkItemRotator(
    #[props(default)] items: Vec<WorkItem>,
    #[props(default)] variant: RotatorVariant,
    #[props(default = true)] auto_advance: bool,
    #[props(default = 3200)] interval_ms: u32,
    #[props(default = "Issues".to_string(), into)] label: String,
    #[props(default)] on_change: Option<EventHandler<(WorkItem, usize)>>,
    #[props(default)] class_name: String,
) -> Element {
    let front = use_signal(|| 0_usize);
    let leaving = use_signal(|| None::<String>);
    let mut hovered = use_signal(|| false);
    let mut focused = use_signal(|| false);
    let hidden = use_signal(|| false);
    let reduced = use_signal(|| false);
    let elapsed = use_hook(|| Rc::new(Cell::new(0_u32)));
    let shared = use_hook(|| Rc::new(RefCell::new(Shared::default())));
    let driver = Driver {
        front,
        leaving,
        elapsed: elapsed.clone(),
        shared: shared.clone(),
    };

    *shared.borrow_mut() = Shared {
        items: items.clone(),
        variant,
        interval_ms: clamp_interval(interval_ms),
        auto: auto_advance,
        on_change: on_change.clone(),
    };

    use_hook({
        let driver = driver.clone();
        move || {
            if cfg!(target_arch = "wasm32") {
                spawn(run_timer(driver, hovered, focused, hidden, reduced));
            }
        }
    });

    let len = items.len();
    let shown = if len == 0 { 0 } else { front().min(len - 1) };
    let paused = is_paused(hovered(), focused(), hidden(), reduced());
    let leaving_id = leaving();
    let counter = counter_text(shown, len);
    let live = if paused { "polite" } else { "off" };
    let announce = items
        .get(shown)
        .map(|item| slide_label(shown + 1, len, &item.title))
        .unwrap_or_default();
    let stack = variant == RotatorVariant::Stack;
    let show_nav = len != 1;
    let slots: Vec<Slot> = if stack {
        items
            .iter()
            .enumerate()
            .map(|(index, item)| Slot {
                key: item.id.clone(),
                position: index + 1,
                item: item.clone(),
                depth: card_depth(len, shown, index),
                departing: leaving_id.as_deref() == Some(item.id.as_str()),
            })
            .filter(|slot| slot.departing || slot.depth <= PEEK_DEPTH)
            .collect()
    } else {
        Vec::new()
    };
    let open = if stack {
        None
    } else {
        items.get(shown).cloned()
    };
    let above = (!stack && len > 1).then(|| items[wrap_index(shown, len, -1)].clone());
    let below = (!stack && len > 1).then(|| items[wrap_index(shown, len, 1)].clone());

    let keys = driver.clone();
    let nav_back = driver.clone();
    let nav_fwd = driver.clone();
    let strip_up = driver.clone();
    let strip_down = driver.clone();

    rsx! {
        document::Link { rel: "stylesheet", href: KIT_CSS }
        document::Link { rel: "stylesheet", href: CSS }
        section {
            class: class_list("kit-wir", &class_name),
            role: "region",
            "aria-roledescription": "carousel",
            "aria-label": "{label}",
            "data-variant": variant.as_str(),
            "data-paused": paused.then_some("true"),
            "data-empty": (len == 0).then_some("true"),
            onmouseenter: move |_| hovered.set(true),
            onmouseleave: move |_| hovered.set(false),
            onfocus: move |_| focused.set(true),
            onblur: move |_| focused.set(false),
            onkeydown: move |event: KeyboardEvent| {
                let name = match event.key() {
                    Key::ArrowRight => "ArrowRight",
                    Key::ArrowDown => "ArrowDown",
                    Key::ArrowLeft => "ArrowLeft",
                    Key::ArrowUp => "ArrowUp",
                    Key::Home => "Home",
                    Key::End => "End",
                    _ => "",
                };
                if let Some(target) = key_target(len, shown, name) {
                    event.prevent_default();
                    keys.go_to(target);
                }
            },
            if stack {
                div { class: "kit-wir__stack",
                    for slot in slots {
                        {
                            let swipe = driver.clone();
                            let Slot { key, position, item, depth, departing } = slot;
                            rsx! {
                                SlideCard {
                                    key: "{key}",
                                    item: item,
                                    position: position,
                                    total: len,
                                    depth: depth,
                                    leaving: departing,
                                    on_swipe: move |step: isize| swipe.step(step),
                                }
                            }
                        }
                    }
                }
            } else {
                div { class: "kit-wir__cycle",
                    if let Some(item) = above {
                        StripButton {
                            item: item,
                            above: true,
                            on_pick: move |_: ()| strip_up.step(-1),
                        }
                    }
                    if let Some(item) = open {
                        {
                            let label = slide_label(shown + 1, len, &item.title);
                            rsx! {
                                article {
                                    key: "{item.id}",
                                    class: "kit-wir__card kit-wir__open",
                                    role: "group",
                                    "aria-roledescription": "slide",
                                    "aria-label": "{label}",
                                    "data-front": "true",
                                    ItemBody { item: item }
                                }
                            }
                        }
                    }
                    if let Some(item) = below {
                        StripButton {
                            item: item,
                            above: false,
                            on_pick: move |_: ()| strip_down.step(1),
                        }
                    }
                }
            }
            div { class: "kit-wir__controls",
                if show_nav {
                    button {
                        class: "kit-wir__nav",
                        r#type: "button",
                        tabindex: "0",
                        "aria-label": "Previous issue",
                        title: "Previous issue",
                        disabled: len == 0,
                        onclick: move |_| nav_back.step(-1),
                        ChevronIcon { back: true }
                    }
                }
                span { class: "kit-wir__counter", "{counter}" }
                if show_nav {
                    button {
                        class: "kit-wir__nav",
                        r#type: "button",
                        tabindex: "-1",
                        "aria-label": "Next issue",
                        title: "Next issue",
                        disabled: len == 0,
                        onclick: move |_| nav_fwd.step(1),
                        ChevronIcon { back: false }
                    }
                }
            }
            div { class: "kit-sr", "aria-live": "{live}", "aria-atomic": "true", "{announce}" }
        }
    }
}

#[component]
fn SlideCard(
    item: WorkItem,
    position: usize,
    total: usize,
    depth: usize,
    leaving: bool,
    on_swipe: EventHandler<isize>,
) -> Element {
    let mut swipe_from = use_signal(|| None::<f64>);
    let front = !leaving && depth == 0;
    let label = slide_label(position, total, &item.title);
    let style = if leaving {
        "z-index: 11".to_string()
    } else {
        format!(
            "z-index: {}; --kit-wir-depth: {depth}",
            10_usize.saturating_sub(depth)
        )
    };
    rsx! {
        article {
            class: "kit-wir__card",
            role: "group",
            "aria-roledescription": "slide",
            "aria-label": "{label}",
            "aria-hidden": (!front).then_some("true"),
            "inert": (!front).then_some("true"),
            "data-depth": (!leaving).then(|| depth.to_string()),
            "data-front": front.then_some("true"),
            "data-leaving": leaving.then_some("true"),
            style: "{style}",
            onpointerdown: move |event: PointerEvent| {
                if front {
                    swipe_from.set(Some(event.client_coordinates().x));
                }
            },
            onpointerup: move |event: PointerEvent| {
                let start = swipe_from();
                swipe_from.set(None);
                if let (true, Some(start)) = (front, start)
                    && let Some(step) = swipe_step(event.client_coordinates().x - start)
                {
                    on_swipe.call(step);
                }
            },
            onpointercancel: move |_| swipe_from.set(None),
            ItemBody { item: item }
        }
    }
}

#[component]
fn StripButton(item: WorkItem, above: bool, on_pick: EventHandler<()>) -> Element {
    let side = if above { "above" } else { "below" };
    rsx! {
        button {
            class: "kit-wir__strip",
            r#type: "button",
            "data-side": side,
            onclick: move |_| on_pick.call(()),
            if let Some(glyph) = item.icon {
                KindTile { glyph: glyph, tint: item.color.clone().unwrap_or_default() }
            }
            span { class: "kit-wir__strip-title", "{item.title}" }
            if let Some(reference) = item.reference.clone() {
                RefBadge { reference: reference }
            }
        }
    }
}

/// The contents of a card, shared by the stack's cards and the cycle's open card.
#[component]
fn ItemBody(item: WorkItem) -> Element {
    let priority = item.priority.unwrap_or_default();
    rsx! {
        header { class: "kit-wir__top",
            if let Some(reference) = item.reference.clone() {
                RefBadge { reference: reference }
            }
            if let Some(when) = item.time.clone() {
                span { class: "kit-wir__time", "{when}" }
            }
        }
        div { class: "kit-wir__titlerow",
            if let Some(glyph) = item.icon {
                KindTile { glyph: glyph, tint: item.color.clone().unwrap_or_default() }
            }
            h3 { class: "kit-wir__title", "{item.title}" }
        }
        if let Some(text) = item.text.clone() {
            p { class: "kit-wir__text", "{text}" }
        }
        footer { class: "kit-wir__foot",
            PriorityBars { priority: priority }
            if let Some(users) = item.users {
                UsersCount { users: users }
            }
            if let Some(diff) = item.diff {
                DiffCount { diff: diff }
            }
            if let Some(owner) = item.owner.clone() {
                OwnerLine { owner: owner }
            }
        }
    }
}

#[component]
fn KindTile(glyph: Glyph, tint: String) -> Element {
    let style = if tint.is_empty() {
        String::new()
    } else {
        format!("--kit-wir-tint: {tint}")
    };
    let d = glyph.path();
    rsx! {
        span { class: "kit-wir__tile", "aria-hidden": "true", style: "{style}",
            svg {
                view_box: "0 0 16 16",
                width: "14",
                height: "14",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.6",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                path { d: d }
            }
        }
    }
}

#[component]
fn RefBadge(reference: WorkRef) -> Element {
    let (kind, word, icon_d) = match reference.kind {
        RefKind::Pr => ("pr", "Pull request", PR_ICON),
        RefKind::Merged => ("merged", "Merged pull request", MERGED_ICON),
        RefKind::Branch => ("branch", "Branch", BRANCH_ICON),
    };
    let merged = reference.kind == RefKind::Merged;
    rsx! {
        span { class: "kit-wir__ref", "data-kind": kind, title: "{word}: {reference.label}",
            svg {
                view_box: "0 0 16 16",
                width: "14",
                height: "14",
                fill: "none",
                stroke: "currentColor",
                stroke_width: "1.5",
                stroke_linecap: "round",
                stroke_linejoin: "round",
                "aria-hidden": "true",
                path { d: icon_d }
            }
            span { class: "kit-sr", "{word}" }
            span { class: "kit-wir__ref-label", "{reference.label}" }
            if merged {
                span { class: "kit-wir__merged", "Merged" }
            }
        }
    }
}

#[component]
fn PriorityBars(priority: Priority) -> Element {
    let lit = priority.lit_bars();
    let word = priority.word();
    let urgent = priority == Priority::Urgent;
    rsx! {
        span {
            class: "kit-wir__prio",
            "data-level": priority.as_str(),
            "data-urgent": urgent.then_some("true"),
            title: "Priority: {word}",
            span { class: "kit-wir__bars", "aria-hidden": "true",
                for index in 0..3_u8 {
                    span {
                        key: "{index}",
                        class: "kit-wir__bar",
                        "data-lit": (index < lit).then_some("true"),
                    }
                }
            }
            span { class: "kit-wir__prio-word", "{word}" }
        }
    }
}

#[component]
fn UsersCount(users: u64) -> Element {
    let short = short_count(users);
    let full = full_count(users);
    rsx! {
        span { class: "kit-wir__users", title: "{full} users",
            span { class: "kit-wir__value", "{short}" }
            span { class: "kit-wir__unit", "users" }
        }
    }
}

#[component]
fn DiffCount(diff: Diff) -> Element {
    match diff {
        Diff::Total(total) => rsx! {
            span { class: "kit-wir__diff", title: "{total} lines changed",
                span { class: "kit-wir__value", "{total}" }
                span { class: "kit-wir__unit", "lines" }
            }
        },
        Diff::Split { add, del } => rsx! {
            span { class: "kit-wir__diff",
                span { class: "kit-wir__add", title: "{add} lines added",
                    span { class: "kit-wir__value", "+{add}" }
                    span { class: "kit-wir__unit", "added" }
                }
                span { class: "kit-wir__del", title: "{del} lines removed",
                    span { class: "kit-wir__value", "−{del}" }
                    span { class: "kit-wir__unit", "removed" }
                }
            }
        },
    }
}

#[component]
fn OwnerLine(owner: Owner) -> Element {
    let working = owner.working;
    rsx! {
        span { class: "kit-wir__owner", "data-working": working.then_some("true"),
            Avatar {
                size: AvatarSize::S20,
                kind: AvatarKind::Agent,
                seed: owner.id.clone(),
                color: owner.color.clone().unwrap_or_default(),
                working: working,
            }
            span { class: "kit-wir__owner-name", "{owner.name}" }
            if working {
                span { class: "kit-wir__on", "is on it" }
            }
        }
    }
}

#[component]
fn ChevronIcon(back: bool) -> Element {
    let d = if back {
        "M10 3 5 8l5 5"
    } else {
        "M6 3l5 5-5 5"
    };
    rsx! {
        svg {
            view_box: "0 0 16 16",
            width: "16",
            height: "16",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "1.6",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: d }
        }
    }
}
