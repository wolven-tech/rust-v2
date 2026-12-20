//! Helpers shared by the ports, and by `rv2-kit`, which builds on this crate.
//!
//! Public only so `rv2-kit` can share one copy; not part of the component API.

use std::sync::atomic::{AtomicUsize, Ordering};

static NEXT_ID: AtomicUsize = AtomicUsize::new(1);

/// A process-unique number for DOM ids. The React originals use `useId`;
/// call this inside `use_hook` so a component keeps its id across renders.
pub fn next_id() -> usize {
    NEXT_ID.fetch_add(1, Ordering::Relaxed)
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

/// Joins the component's base class with the caller's layout class.
pub fn class_list(base: &str, extra: &str) -> String {
    if extra.is_empty() {
        base.to_string()
    } else {
        format!("{base} {extra}")
    }
}
