//! shadcn's `sonner`: a toast region and a queue.
//!
//! [`toast`] (and [`toast_success`], [`toast_error`] …) push onto one global
//! queue that [`Toaster`] renders. Each toast's dismissal timer is a
//! `setTimeout` owned by that toast's component, cleared when the toast is
//! dismissed or unmounts (ADR 006, S7). A loading toast has no timer until
//! [`toast_update`] settles it, which is how `toast.promise` is expressed.
//! The theme follows rv2's `data-theme`; `next-themes` has no counterpart.
//!
//! Port losses: sonner's stacked, swipeable presentation is replaced by a
//! plain column of toasts; positions other than bottom-right are not ported.

use dioxus::prelude::*;

use crate::class::merge;
use crate::dom::{self, Slot, Timeout};
use crate::icons::{CircleCheckIcon, InfoIcon, Loader2Icon, OctagonXIcon, TriangleAlertIcon};

/// What a toast reports.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastKind {
    #[default]
    Default,
    Success,
    Info,
    Warning,
    Error,
    Loading,
}

impl ToastKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Success => "success",
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Loading => "loading",
        }
    }
}

/// One toast in the queue.
#[derive(Clone, Debug, PartialEq)]
pub struct ToastData {
    pub id: u64,
    pub kind: ToastKind,
    pub title: String,
    pub description: Option<String>,
    /// Milliseconds before it dismisses itself; a loading toast waits.
    pub duration: u32,
}

/// The default lifetime of a toast, as sonner's.
pub const DEFAULT_DURATION: u32 = 4_000;

/// The ordered queue of toasts, newest last. Pure, so it is tested alone.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToastQueue {
    next: u64,
    pub toasts: Vec<ToastData>,
}

impl ToastQueue {
    /// Adds a toast and returns its id.
    pub fn push(
        &mut self,
        kind: ToastKind,
        title: impl Into<String>,
        description: Option<String>,
    ) -> u64 {
        self.next += 1;
        self.toasts.push(ToastData {
            id: self.next,
            kind,
            title: title.into(),
            description,
            duration: DEFAULT_DURATION,
        });
        self.next
    }

    /// Removes the toast `id`; false when it was already gone.
    pub fn dismiss(&mut self, id: u64) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|toast| toast.id != id);
        self.toasts.len() != before
    }

    /// Replaces a toast's kind and title, as a settled promise does.
    pub fn update(&mut self, id: u64, kind: ToastKind, title: impl Into<String>) -> bool {
        match self.toasts.iter_mut().find(|toast| toast.id == id) {
            Some(toast) => {
                toast.kind = kind;
                toast.title = title.into();
                true
            }
            None => false,
        }
    }

    /// The `max` newest toasts, newest first.
    pub fn visible(&self, max: usize) -> Vec<ToastData> {
        self.toasts.iter().rev().take(max).cloned().collect()
    }
}

static QUEUE: GlobalSignal<ToastQueue> = Signal::global(ToastQueue::default);

/// Shows a toast; returns its id for [`toast_dismiss`] or [`toast_update`].
pub fn toast(title: impl Into<String>) -> u64 {
    QUEUE.write().push(ToastKind::Default, title, None)
}

/// Shows a toast of `kind` with an optional description.
pub fn toast_with(kind: ToastKind, title: impl Into<String>, description: Option<String>) -> u64 {
    QUEUE.write().push(kind, title, description)
}

/// Shows a success toast.
pub fn toast_success(title: impl Into<String>) -> u64 {
    toast_with(ToastKind::Success, title, None)
}

/// Shows an error toast.
pub fn toast_error(title: impl Into<String>) -> u64 {
    toast_with(ToastKind::Error, title, None)
}

/// Shows a loading toast that stays until it is updated or dismissed.
pub fn toast_loading(title: impl Into<String>) -> u64 {
    toast_with(ToastKind::Loading, title, None)
}

/// Settles a toast, such as a loading toast whose work finished.
pub fn toast_update(id: u64, kind: ToastKind, title: impl Into<String>) {
    QUEUE.write().update(id, kind, title);
}

/// Dismisses a toast.
pub fn toast_dismiss(id: u64) {
    QUEUE.write().dismiss(id);
}

/// The region where toasts appear, bottom-right; render it once.
#[component]
pub fn Toaster(
    /// At most this many toasts show at once.
    #[props(default = 3)]
    visible_toasts: usize,
    #[props(default)] class: Option<String>,
) -> Element {
    let toasts = QUEUE.read().visible(visible_toasts);
    rsx! {
        section { "aria-label": "Notifications", tabindex: "-1",
            ol {
                "data-slot": "toaster",
                "aria-live": "polite",
                class: merge("sh:toaster sh:group sh:fixed sh:right-4 sh:bottom-4 sh:z-[100] sh:flex sh:w-[356px] sh:max-w-[calc(100%-2rem)] sh:flex-col-reverse sh:gap-2", &class),
                for data in toasts {
                    Toast { key: "{data.id}", data }
                }
            }
        }
    }
}

/// One toast of the region, dismissing itself after its duration.
#[component]
pub fn Toast(data: ToastData) -> Element {
    let timer: Slot<Timeout> = dom::use_slot();
    let id = data.id;
    let settled = data.kind != ToastKind::Loading;
    if settled && timer.borrow().is_none() {
        *timer.borrow_mut() = Some(dom::timeout(data.duration, move || toast_dismiss(id)));
    }
    let close = timer.clone();
    rsx! {
        li {
            role: "status",
            "data-slot": "toast",
            "data-type": data.kind.as_str(),
            class: "sh:group sh:flex sh:w-full sh:items-start sh:gap-2 sh:rounded-md sh:border sh:border-border sh:bg-popover sh:p-4 sh:text-sm sh:text-popover-foreground sh:shadow-lg",
            span { class: "sh:mt-0.5 sh:flex sh:shrink-0",
                match data.kind {
                    ToastKind::Success => rsx! { CircleCheckIcon { class: "sh:size-4" } },
                    ToastKind::Info => rsx! { InfoIcon { class: "sh:size-4" } },
                    ToastKind::Warning => rsx! { TriangleAlertIcon { class: "sh:size-4" } },
                    ToastKind::Error => rsx! { OctagonXIcon { class: "sh:size-4" } },
                    ToastKind::Loading => rsx! { Loader2Icon { class: "sh:size-4 sh:animate-spin" } },
                    ToastKind::Default => rsx! {},
                }
            }
            div { class: "sh:grid sh:flex-1 sh:gap-1",
                div { "data-title": "", class: "sh:font-medium", "{data.title}" }
                if let Some(description) = data.description {
                    div { "data-description": "", class: "sh:text-muted-foreground", "{description}" }
                }
            }
            button {
                r#type: "button",
                "aria-label": "Close toast",
                class: "sh:shrink-0 sh:rounded-xs sh:opacity-70 sh:hover:opacity-100",
                onclick: move |_| {
                    close.borrow_mut().take();
                    toast_dismiss(id);
                },
                "×"
            }
        }
    }
}
