//! Every browser call the crate makes, through `web-sys`, never `eval`.
//!
//! On `wasm32` each function reaches the DOM; elsewhere (SSR, tests) it does
//! nothing, so components render under `dioxus-ssr`. Listeners and timers are
//! returned as handles that release themselves on drop, and every live handle
//! is counted on both targets: [`live_handles`] is how a test proves a
//! component released what it took when it unmounted (ADR 006, S6 and S7).
//!
//! Callbacks reach the component through a channel drained by a task spawned in
//! the component's scope, so they run inside the Dioxus runtime and stop when
//! the scope is dropped.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;
pub use rv2_affect::popover::{Rect, Size};

thread_local! {
    static LIVE: Cell<usize> = const { Cell::new(0) };
    static COOKIE_WRITES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// The calling component's DOM id for `stem`, from its scope id, as rv2-ui's
/// fields do. A server render and the browser's hydration of the same tree
/// assign the same scope ids, so both derive the same id; hydration keeps the
/// server's ids, so an id that differs on the client finds no element.
pub fn next_id(stem: &str) -> String {
    format!("sh-{stem}-{}", current_scope_id().0)
}

/// Listener and timer handles alive on this thread.
pub fn live_handles() -> usize {
    LIVE.with(Cell::get)
}

/// Cookie strings written on this thread off-wasm, oldest first; drained.
pub fn take_cookie_writes() -> Vec<String> {
    COOKIE_WRITES.with(|writes| std::mem::take(&mut *writes.borrow_mut()))
}

struct Counted;

impl Counted {
    fn new() -> Self {
        LIVE.with(|live| live.set(live.get() + 1));
        Counted
    }
}

impl Drop for Counted {
    fn drop(&mut self) {
        LIVE.with(|live| live.set(live.get().saturating_sub(1)));
    }
}

/// What a keyboard or pointer event carried, for global listeners.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EventInfo {
    pub key: String,
    pub ctrl: bool,
    pub meta: bool,
    pub shift: bool,
    pub alt: bool,
    pub x: f64,
    pub y: f64,
}

/// A listener on `window` or a media query, removed on drop.
pub struct Listener {
    _count: Counted,
    #[cfg(target_arch = "wasm32")]
    _inner: web::Watch,
}

/// A pending `setTimeout`, cleared on drop.
pub struct Timeout {
    _count: Counted,
    #[cfg(target_arch = "wasm32")]
    _inner: web::Timer,
}

/// Listens for `event` on `window`. Call inside a component: the callback runs in
/// a task spawned in the current scope.
pub fn listen_window(event: &'static str, callback: impl FnMut(EventInfo) + 'static) -> Listener {
    #[cfg(target_arch = "wasm32")]
    {
        Listener {
            _count: Counted::new(),
            _inner: web::listen_window(event, callback),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (event, callback);
        Listener {
            _count: Counted::new(),
        }
    }
}

/// Listens for `matchMedia(query)` changes; the callback gets the new match.
pub fn listen_media(query: &'static str, callback: impl FnMut(bool) + 'static) -> Listener {
    #[cfg(target_arch = "wasm32")]
    {
        Listener {
            _count: Counted::new(),
            _inner: web::listen_media(query, callback),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (query, callback);
        Listener {
            _count: Counted::new(),
        }
    }
}

/// Whether `query` matches now; false with no browser.
pub fn matches_media(query: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        web::matches_media(query)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = query;
        false
    }
}

/// Runs `callback` once after `ms`, in the current scope, unless the handle is
/// dropped first. With no browser it never fires.
pub fn timeout(ms: u32, callback: impl FnOnce() + 'static) -> Timeout {
    #[cfg(target_arch = "wasm32")]
    {
        Timeout {
            _count: Counted::new(),
            _inner: web::timeout(ms, callback),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (ms, callback);
        Timeout {
            _count: Counted::new(),
        }
    }
}

/// A slot for a handle a component owns, emptied when the component unmounts.
pub type Slot<T> = Rc<RefCell<Option<T>>>;

/// A handle slot released in `use_drop`.
pub fn use_slot<T: 'static>() -> Slot<T> {
    let slot = use_hook(|| Rc::new(RefCell::new(None::<T>)));
    let release = slot.clone();
    use_drop(move || {
        release.borrow_mut().take();
    });
    slot
}

/// A window listener held for the component's lifetime.
pub fn use_window_listener(event: &'static str, callback: impl FnMut(EventInfo) + 'static) {
    let slot = use_slot::<Listener>();
    use_hook(move || {
        *slot.borrow_mut() = Some(listen_window(event, callback));
    });
}

/// Whether `query` matches, kept current by a listener held for the
/// component's lifetime.
pub fn use_media(query: &'static str) -> Signal<bool> {
    // Starts false, as the server rendered it, and reads the query after
    // mount, as shadcn's `useIsMobile` does: a first render that differs
    // from the server's HTML leaves hydration with the server's markup.
    let mut matches = use_signal(|| false);
    let slot = use_slot::<Listener>();
    use_hook(move || {
        *slot.borrow_mut() = Some(listen_media(query, move |now| matches.set(now)));
    });
    use_effect(move || matches.set(matches_media(query)));
    matches
}

/// Opens the `<dialog id>` as a modal: the browser traps focus, makes the page
/// inert and closes it on Escape.
pub fn show_modal(id: &str) {
    #[cfg(target_arch = "wasm32")]
    web::show_modal(id);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

/// Closes the `<dialog id>`; the browser returns focus to the opener.
pub fn close_dialog(id: &str) {
    #[cfg(target_arch = "wasm32")]
    web::close_dialog(id);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

/// `document.cookie`; empty with no browser.
pub fn cookie() -> String {
    #[cfg(target_arch = "wasm32")]
    {
        web::cookie()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        String::new()
    }
}

/// Writes one cookie string. Off-wasm the string is recorded for tests.
pub fn set_cookie(value: &str) {
    #[cfg(target_arch = "wasm32")]
    web::set_cookie(value);
    #[cfg(not(target_arch = "wasm32"))]
    COOKIE_WRITES.with(|writes| writes.borrow_mut().push(value.to_string()));
}

/// Focuses the element `id`.
pub fn focus(id: &str) {
    #[cfg(target_arch = "wasm32")]
    web::focus(id);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

/// The element's `getBoundingClientRect`.
pub fn rect(id: &str) -> Option<Rect> {
    #[cfg(target_arch = "wasm32")]
    {
        web::rect(id)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = id;
        None
    }
}

/// The window's inner size.
pub fn viewport() -> Size {
    #[cfg(target_arch = "wasm32")]
    {
        web::viewport()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Size {
            width: 1024.0,
            height: 768.0,
        }
    }
}

/// Scroll position and extent of an element.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollMetrics {
    pub top: f64,
    pub left: f64,
    pub height: f64,
    pub width: f64,
    pub client_height: f64,
    pub client_width: f64,
}

/// The element's scroll position and extent.
pub fn scroll_metrics(id: &str) -> Option<ScrollMetrics> {
    #[cfg(target_arch = "wasm32")]
    {
        web::scroll_metrics(id)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = id;
        None
    }
}

/// Smooth-scrolls the element by `(left, top)` pixels.
pub fn scroll_by(id: &str, left: f64, top: f64) {
    #[cfg(target_arch = "wasm32")]
    web::scroll_by(id, left, top);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, left, top);
}

/// Scrolls the element to its bottom edge.
pub fn scroll_to_bottom(id: &str) {
    #[cfg(target_arch = "wasm32")]
    web::scroll_to_bottom(id);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = id;
}

/// Routes further events of `pointer_id` to the element.
pub fn set_pointer_capture(id: &str, pointer_id: i32) {
    #[cfg(target_arch = "wasm32")]
    web::pointer_capture(id, pointer_id, true);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, pointer_id);
}

/// Releases a capture taken with [`set_pointer_capture`].
pub fn release_pointer_capture(id: &str, pointer_id: i32) {
    #[cfg(target_arch = "wasm32")]
    web::pointer_capture(id, pointer_id, false);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (id, pointer_id);
}

/// Calls `callback` on a pointer press outside every element in `inside`,
/// for the component's lifetime.
pub fn use_outside_press(inside: Vec<String>, callback: impl FnMut() + 'static) {
    let slot = use_slot::<Listener>();
    use_hook(move || {
        *slot.borrow_mut() = Some(listen_outside(inside, callback));
    });
}

/// Listens for a `pointerdown` on `window` whose target is outside every
/// element in `inside`.
pub fn listen_outside(inside: Vec<String>, callback: impl FnMut() + 'static) -> Listener {
    #[cfg(target_arch = "wasm32")]
    {
        Listener {
            _count: Counted::new(),
            _inner: web::listen_outside(inside, callback),
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (inside, callback);
        Listener {
            _count: Counted::new(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use dioxus::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    use super::{EventInfo, Rect, ScrollMetrics, Size};

    fn window() -> Option<web_sys::Window> {
        web_sys::window()
    }

    fn element(id: &str) -> Option<web_sys::Element> {
        window()?.document()?.get_element_by_id(id)
    }

    pub(super) struct Watch {
        target: Option<web_sys::EventTarget>,
        name: &'static str,
        callback: Option<Closure<dyn FnMut(web_sys::Event)>>,
    }

    impl Drop for Watch {
        fn drop(&mut self) {
            if let (Some(target), Some(callback)) = (&self.target, &self.callback) {
                let _ = target.remove_event_listener_with_callback(
                    self.name,
                    callback.as_ref().unchecked_ref(),
                );
            }
        }
    }

    fn info(event: &web_sys::Event) -> EventInfo {
        if let Some(key) = event.dyn_ref::<web_sys::KeyboardEvent>() {
            return EventInfo {
                key: key.key(),
                ctrl: key.ctrl_key(),
                meta: key.meta_key(),
                shift: key.shift_key(),
                alt: key.alt_key(),
                ..EventInfo::default()
            };
        }
        if let Some(pointer) = event.dyn_ref::<web_sys::MouseEvent>() {
            return EventInfo {
                x: f64::from(pointer.client_x()),
                y: f64::from(pointer.client_y()),
                ..EventInfo::default()
            };
        }
        EventInfo::default()
    }

    fn watch<T: 'static>(
        target: Option<web_sys::EventTarget>,
        name: &'static str,
        read: impl Fn(&web_sys::Event) -> T + 'static,
        mut callback: impl FnMut(T) + 'static,
    ) -> Watch {
        let Some(target) = target else {
            return Watch {
                target: None,
                name,
                callback: None,
            };
        };
        let (tx, mut rx) = futures_channel::mpsc::unbounded::<T>();
        let closure = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
            let _ = tx.unbounded_send(read(&event));
        });
        let _ = target.add_event_listener_with_callback(name, closure.as_ref().unchecked_ref());
        spawn(async move {
            while let Ok(value) = rx.recv().await {
                callback(value);
            }
        });
        Watch {
            target: Some(target),
            name,
            callback: Some(closure),
        }
    }

    pub(super) fn listen_window(
        name: &'static str,
        callback: impl FnMut(EventInfo) + 'static,
    ) -> Watch {
        watch(window().map(Into::into), name, info, callback)
    }

    pub(super) fn listen_media(query: &str, callback: impl FnMut(bool) + 'static) -> Watch {
        let target = window()
            .and_then(|window| window.match_media(query).ok().flatten())
            .map(Into::into);
        watch(
            target,
            "change",
            |event| {
                event
                    .dyn_ref::<web_sys::MediaQueryListEvent>()
                    .is_some_and(web_sys::MediaQueryListEvent::matches)
            },
            callback,
        )
    }

    pub(super) fn matches_media(query: &str) -> bool {
        window()
            .and_then(|window| window.match_media(query).ok().flatten())
            .is_some_and(|list| list.matches())
    }

    pub(super) struct Timer {
        id: Option<i32>,
        _callback: Option<Closure<dyn FnMut()>>,
    }

    impl Drop for Timer {
        fn drop(&mut self) {
            if let (Some(id), Some(window)) = (self.id, window()) {
                window.clear_timeout_with_handle(id);
            }
        }
    }

    pub(super) fn timeout(ms: u32, callback: impl FnOnce() + 'static) -> Timer {
        let (tx, mut rx) = futures_channel::mpsc::unbounded::<()>();
        let closure = Closure::<dyn FnMut()>::new(move || {
            let _ = tx.unbounded_send(());
        });
        let id = window().and_then(|window| {
            window
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    closure.as_ref().unchecked_ref(),
                    i32::try_from(ms).unwrap_or(i32::MAX),
                )
                .ok()
        });
        spawn(async move {
            if rx.recv().await.is_ok() {
                callback();
            }
        });
        Timer {
            id,
            _callback: Some(closure),
        }
    }

    pub(super) fn show_modal(id: &str) {
        if let Some(dialog) =
            element(id).and_then(|el| el.dyn_into::<web_sys::HtmlDialogElement>().ok())
            && !dialog.open()
        {
            let _ = dialog.show_modal();
        }
    }

    pub(super) fn close_dialog(id: &str) {
        if let Some(dialog) =
            element(id).and_then(|el| el.dyn_into::<web_sys::HtmlDialogElement>().ok())
            && dialog.open()
        {
            dialog.close();
        }
    }

    fn html_document() -> Option<web_sys::HtmlDocument> {
        window()?.document()?.dyn_into().ok()
    }

    pub(super) fn cookie() -> String {
        html_document()
            .and_then(|document| document.cookie().ok())
            .unwrap_or_default()
    }

    pub(super) fn set_cookie(value: &str) {
        if let Some(document) = html_document() {
            let _ = document.set_cookie(value);
        }
    }

    pub(super) fn focus(id: &str) {
        if let Some(el) = element(id).and_then(|el| el.dyn_into::<web_sys::HtmlElement>().ok()) {
            let _ = el.focus();
        }
    }

    pub(super) fn rect(id: &str) -> Option<Rect> {
        let el = element(id)?;
        let mut rect = el.get_bounding_client_rect();
        // An `as_child` trigger is a `display: contents` span with no box of
        // its own; its child carries the geometry.
        if rect.width() == 0.0
            && rect.height() == 0.0
            && let Some(child) = el.first_element_child()
        {
            rect = child.get_bounding_client_rect();
        }
        Some(Rect {
            top: rect.top(),
            left: rect.left(),
            width: rect.width(),
            height: rect.height(),
        })
    }

    pub(super) fn viewport() -> Size {
        let window = window();
        let read =
            |value: Option<wasm_bindgen::JsValue>| value.and_then(|v| v.as_f64()).unwrap_or(0.0);
        Size {
            width: read(window.as_ref().and_then(|w| w.inner_width().ok())),
            height: read(window.as_ref().and_then(|w| w.inner_height().ok())),
        }
    }

    pub(super) fn scroll_metrics(id: &str) -> Option<ScrollMetrics> {
        let el = element(id)?;
        Some(ScrollMetrics {
            top: f64::from(el.scroll_top()),
            left: f64::from(el.scroll_left()),
            height: f64::from(el.scroll_height()),
            width: f64::from(el.scroll_width()),
            client_height: f64::from(el.client_height()),
            client_width: f64::from(el.client_width()),
        })
    }

    pub(super) fn scroll_by(id: &str, left: f64, top: f64) {
        if let Some(el) = element(id) {
            let options = web_sys::ScrollToOptions::new();
            options.set_left(left);
            options.set_top(top);
            options.set_behavior(web_sys::ScrollBehavior::Smooth);
            el.scroll_by_with_scroll_to_options(&options);
        }
    }

    pub(super) fn scroll_to_bottom(id: &str) {
        if let Some(el) = element(id) {
            el.set_scroll_top(el.scroll_height());
        }
    }

    pub(super) fn pointer_capture(id: &str, pointer_id: i32, capture: bool) {
        if let Some(el) = element(id) {
            let _ = if capture {
                el.set_pointer_capture(pointer_id)
            } else {
                el.release_pointer_capture(pointer_id)
            };
        }
    }
    pub(super) fn listen_outside(
        inside: Vec<String>,
        mut callback: impl FnMut() + 'static,
    ) -> Watch {
        watch(
            window().map(Into::into),
            "pointerdown",
            move |event| {
                let Some(target) = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Node>().ok())
                else {
                    return false;
                };
                !inside
                    .iter()
                    .filter_map(|id| element(id))
                    .any(|el| el.contains(Some(&target)))
            },
            move |outside: bool| {
                if outside {
                    callback();
                }
            },
        )
    }
}
