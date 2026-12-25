//! Controlled-or-uncontrolled state, as Radix's `useControllableState`.
//!
//! A part passes its controlled prop as a `ReadSignal<Option<T>>` (callers
//! write a plain `Option<T>`), a default for the uncontrolled case and the
//! change handler. Reads follow the controlled value when there is one;
//! writes update the internal value only when uncontrolled and always call
//! the handler.

use dioxus::prelude::*;

/// State that follows a controlled prop when the caller passes one.
pub struct Controllable<T: 'static> {
    value: Memo<T>,
    internal: Signal<T>,
    controlled: ReadSignal<Option<T>>,
    on_change: Option<EventHandler<T>>,
}

impl<T: 'static> Clone for Controllable<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: 'static> Copy for Controllable<T> {}

impl<T: Clone + PartialEq + 'static> Controllable<T> {
    /// The current value, subscribing the caller.
    pub fn get(&self) -> T {
        (self.value)()
    }

    /// The current value, without subscribing.
    pub fn peek(&self) -> T {
        self.value.peek().clone()
    }

    /// Requests `next`: stored when uncontrolled, always reported.
    pub fn set(&self, next: T) {
        if self.controlled.peek().is_none() {
            let mut internal = self.internal;
            internal.set(next.clone());
        }
        if let Some(handler) = self.on_change {
            handler.call(next);
        }
    }
}

/// See the module doc.
pub fn use_controllable<T: Clone + PartialEq + 'static>(
    controlled: ReadSignal<Option<T>>,
    default: impl FnOnce() -> T,
    on_change: Option<EventHandler<T>>,
) -> Controllable<T> {
    let internal = use_signal(default);
    let value = use_memo(move || controlled().unwrap_or_else(|| internal.cloned()));
    Controllable {
        value,
        internal,
        controlled,
        on_change,
    }
}

/// One registered item of a composite widget: its DOM id, value, label and
/// whether it is disabled.
#[derive(Clone, Debug, PartialEq)]
pub struct Member {
    pub id: String,
    pub value: String,
    pub label: String,
    pub disabled: bool,
}

/// The items of a composite widget in mount order, for roving focus.
pub type Collection = Signal<Vec<Member>>;

/// Adds `member` to `collection` for the calling component's lifetime.
/// `disabled` and `label` are refreshed on every render.
pub fn use_member(mut collection: Collection, member: Member) {
    let id = member.id.clone();
    let current = member.clone();
    use_hook(move || collection.write().push(member));
    let stale = collection
        .peek()
        .iter()
        .position(|m| m.id == id)
        .filter(|&slot| collection.peek()[slot] != current);
    if let Some(slot) = stale {
        collection.write()[slot] = current;
    }
    use_drop(move || {
        if let Ok(mut members) = collection.try_write() {
            members.retain(|m| m.id != id);
        }
    });
}

/// The index of `id` in `collection`.
pub fn position(collection: &[Member], id: &str) -> Option<usize> {
    collection.iter().position(|member| member.id == id)
}

/// Each member's disabled flag, for [`crate::primitives::roving::step`].
pub fn disabled_flags(collection: &[Member]) -> Vec<bool> {
    collection.iter().map(|member| member.disabled).collect()
}
