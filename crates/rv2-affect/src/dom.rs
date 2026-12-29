//! Helpers shared by the ports, and by `rv2-kit`, which builds on this crate.
//!
//! Public only so `rv2-kit` can share one copy; not part of the component API.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::core::{Runtime, ScopeId};

/// Ids taken past what the scope encoding holds, or outside any component.
/// They start high so they never meet an encoded id.
static OVERFLOW: AtomicUsize = AtomicUsize::new((1 << 31) + 1);

/// Bits of an id that count the calls within one scope.
const INDEX_BITS: u32 = 16;

/// How many ids each scope of one document has taken, kept on the document's
/// root so a new document (the next page the SSG server renders) starts at 0.
#[derive(Clone, Default)]
struct Taken(Rc<RefCell<HashMap<ScopeId, usize>>>);

/// A number for DOM ids, unique within the document. The React originals use
/// `useId`; call this inside `use_hook` so a component keeps its id across
/// renders.
///
/// It is the calling scope's id and the index of this call within that scope,
/// so a server render and the browser's hydration of the same tree give the
/// same numbers. Hydration keeps the server's ids, and an eval that looks up an
/// id the client numbered differently finds nothing. A process-wide counter did
/// exactly that: the SSG server renders every page in one process.
pub fn next_id() -> usize {
    let Some(scope) = Runtime::try_current().and_then(|rt| rt.try_current_scope_id()) else {
        return OVERFLOW.fetch_add(1, Ordering::Relaxed);
    };
    let taken = dioxus::core::try_consume_context::<Taken>()
        .unwrap_or_else(|| dioxus::core::provide_root_context(Taken::default()));
    let index = {
        let mut counts = taken.0.borrow_mut();
        let count = counts.entry(scope).or_insert(0);
        let index = *count;
        *count += 1;
        index
    };
    let scope = scope.0;
    if index >= 1 << INDEX_BITS || scope >= 1 << (usize::BITS - 1 - INDEX_BITS) {
        return OVERFLOW.fetch_add(1, Ordering::Relaxed);
    }
    (scope << INDEX_BITS | index) + 1
}

/// A JS expression that is true when the viewer has not asked for reduced
/// motion. For `document::eval` snippets that start animations by hand; CSS
/// animations already obey the stylesheet's own media query.
pub fn prefers_motion_script() -> &'static str {
    "!window.matchMedia('(prefers-reduced-motion: reduce)').matches"
}

// The browser helpers below call the DOM through web-sys rather than an eval'd
// string, which a page may only run with `script-src 'unsafe-eval'`. Off wasm
// (SSR, tests) there is no DOM and each helper does nothing.

/// Writes `text` to the clipboard. Fire-and-forget: a refusal (no focus, no
/// permission) is silent, as in the originals.
pub fn copy_to_clipboard(text: &str) {
    #[cfg(target_arch = "wasm32")]
    web::copy_to_clipboard(text);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = text;
}

/// The page clock, `Date.now()`, in milliseconds; 0 with no browser (SSR, tests).
pub fn now_ms() -> f64 {
    #[cfg(target_arch = "wasm32")]
    return js_sys::Date::now();
    #[cfg(not(target_arch = "wasm32"))]
    0.0
}

/// Resolves after `ms` milliseconds through the browser's `setTimeout`
/// (`rv2-affect` has no timer crate: no tokio, no gloo); with no browser
/// (SSR, tests) it resolves at once.
pub async fn sleep(ms: u32) {
    #[cfg(target_arch = "wasm32")]
    web::sleep(ms).await;
    #[cfg(not(target_arch = "wasm32"))]
    let _ = ms;
}

#[cfg(target_arch = "wasm32")]
mod web {
    pub(super) fn copy_to_clipboard(text: &str) {
        let Some(window) = web_sys::window() else {
            return;
        };
        let promise = window.navigator().clipboard().write_text(text);
        wasm_bindgen_futures::spawn_local(async move {
            let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
        });
    }

    pub(super) async fn sleep(ms: u32) {
        let promise = js_sys::Promise::new(&mut |resolve, _reject| {
            let scheduled = web_sys::window().and_then(|window| {
                window
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        &resolve,
                        i32::try_from(ms).unwrap_or(i32::MAX),
                    )
                    .ok()
            });
            if scheduled.is_none() {
                let _ = resolve.call0(&wasm_bindgen::JsValue::NULL);
            }
        });
        let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
    }
}

/// Commas between each three digits of an ASCII digit string: `"1284"` → `"1,284"`.
pub fn group_digit_str(digits: &str) -> String {
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Open state that a host may control: `open` wins when set, otherwise the component keeps its
/// own, seeded from `default_open`. The setter tells `onopenchange` about every real change.
pub fn use_open_state(
    open: Option<bool>,
    default_open: bool,
    onopenchange: Option<dioxus::prelude::EventHandler<bool>>,
) -> (bool, impl FnMut(bool) + Copy) {
    use dioxus::prelude::*;
    let mut own = use_signal(|| default_open);
    let is_open = open.unwrap_or(own());
    let set_open = move |next: bool| {
        if open.is_none() {
            own.set(next);
        }
        if next != is_open
            && let Some(handler) = onopenchange
        {
            handler.call(next);
        }
    };
    (is_open, set_open)
}

/// Each item once, at its first position.
pub fn first_of_each<T: Copy + PartialEq>(items: &[T]) -> Vec<T> {
    let mut out = Vec::with_capacity(items.len());
    for &item in items {
        if !out.contains(&item) {
            out.push(item);
        }
    }
    out
}

/// A listener that passes its event on to `handler`, when there is one.
pub fn forward<T: 'static>(
    handler: Option<dioxus::prelude::EventHandler<T>>,
) -> impl FnMut(T) + 'static {
    move |event| {
        if let Some(handler) = handler {
            handler.call(event);
        }
    }
}

/// Joins the component's base class with the caller's layout class.
pub fn class_list(base: &str, extra: &str) -> String {
    if extra.is_empty() {
        base.to_string()
    } else {
        format!("{base} {extra}")
    }
}
