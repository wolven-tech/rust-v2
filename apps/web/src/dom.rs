//! Browser DOM access for event handlers and effects.
//!
//! The SSG build compiles this natively too, where every `web_sys` call
//! panics, so call these only from code that runs in the browser: handlers and
//! `use_effect`, never a component body.

use wasm_bindgen::JsCast;

pub(crate) fn document() -> Option<web_sys::Document> {
    web_sys::window()?.document()
}

pub(crate) fn element(id: &str) -> Option<web_sys::Element> {
    document()?.get_element_by_id(id)
}

pub(crate) fn focus(id: &str) {
    if let Some(el) = element(id).and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok()) {
        let _ = el.focus();
    }
}

/// Scrolls `scroller` so `target` sits `offset` pixels below its top edge.
pub(crate) fn scroll_to(scroller: &web_sys::Element, target: &web_sys::Element, offset: f64) {
    let shift = target.get_bounding_client_rect().top() - scroller.get_bounding_client_rect().top();
    scroller.set_scroll_top(scroller.scroll_top() + (shift - offset) as i32);
}

/// Local storage, or `None` where the browser refuses it (private modes, a
/// blocked origin): reads and writes there are best effort.
pub(crate) fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub(crate) fn navigate(href: &str) {
    if let Some(window) = web_sys::window() {
        let _ = window.location().assign(href);
    }
}

pub(crate) fn copy_text(text: &str) {
    if let Some(window) = web_sys::window() {
        // The promise is dropped, so a refused write still reads as copied.
        let _ = window.navigator().clipboard().write_text(text);
    }
}

/// A DOM event listener that removes itself when dropped, so a component that
/// holds one until unmount leaves nothing attached behind it.
pub(crate) struct Listener {
    target: web_sys::EventTarget,
    kind: &'static str,
    callback: wasm_bindgen::closure::Closure<dyn FnMut(web_sys::Event)>,
}

pub(crate) fn listen(
    target: web_sys::EventTarget,
    kind: &'static str,
    handler: impl FnMut(web_sys::Event) + 'static,
) -> Option<Listener> {
    let callback = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(handler);
    target
        .add_event_listener_with_callback(kind, callback.as_ref().unchecked_ref())
        .ok()?;
    Some(Listener {
        target,
        kind,
        callback,
    })
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.kind, self.callback.as_ref().unchecked_ref());
    }
}
