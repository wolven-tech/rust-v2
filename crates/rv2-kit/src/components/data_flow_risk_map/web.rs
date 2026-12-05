use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen::closure::Closure;

/// The two listeners and the closures they call, removed when the map unmounts.
struct Listeners {
    document: web_sys::Document,
    window: web_sys::Window,
    pointer: Closure<dyn FnMut(JsValue)>,
    scroll: Closure<dyn FnMut(JsValue)>,
}

impl Drop for Listeners {
    fn drop(&mut self) {
        let _ = self.document.remove_event_listener_with_callback(
            "pointerdown",
            self.pointer.as_ref().unchecked_ref(),
        );
        let _ = self.window.remove_event_listener_with_callback_and_bool(
            "scroll",
            self.scroll.as_ref().unchecked_ref(),
            true,
        );
    }
}

/// True unless the viewer asked for reduced motion; false when the media query cannot be read.
pub(super) fn motion_allowed() -> bool {
    web_sys::window()
        .and_then(|window| {
            window
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .is_some_and(|query| !query.matches())
}

pub(super) fn use_close_outside(root: String, mut on_close: impl FnMut() + 'static) {
    let slot = use_hook(|| Rc::new(RefCell::new(None::<Listeners>)));
    let keep = slot.clone();
    use_hook(move || {
        let Some(window) = web_sys::window() else {
            return;
        };
        let Some(document) = window.document() else {
            return;
        };
        // The listeners report from outside the Dioxus runtime, so they hand over a channel to this task.
        let (tx, mut rx) = futures_channel::mpsc::unbounded::<()>();
        let pointer_tx = tx.clone();
        let scroll_tx = tx;
        let pointer = Closure::<dyn FnMut(JsValue)>::new(move |event: JsValue| {
            let inside = js_sys::Reflect::get(&event, &"target".into())
                .ok()
                .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                .and_then(|el| el.closest(&format!("#{root}")).ok().flatten())
                .is_some();
            if !inside {
                let _ = pointer_tx.unbounded_send(());
            }
        });
        let scroll = Closure::<dyn FnMut(JsValue)>::new(move |_event: JsValue| {
            let _ = scroll_tx.unbounded_send(());
        });
        let _ = document
            .add_event_listener_with_callback("pointerdown", pointer.as_ref().unchecked_ref());
        let _ = window.add_event_listener_with_callback_and_bool(
            "scroll",
            scroll.as_ref().unchecked_ref(),
            true,
        );
        *keep.borrow_mut() = Some(Listeners {
            document,
            window,
            pointer,
            scroll,
        });
        spawn(async move {
            while rx.recv().await.is_ok() {
                on_close();
            }
        });
    });
    use_drop(move || {
        slot.borrow_mut().take();
    });
}
