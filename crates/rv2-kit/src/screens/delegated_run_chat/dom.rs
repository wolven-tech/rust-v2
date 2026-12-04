//! Browser calls of the delegated run chat. Off wasm (SSR, tests) each does nothing.

#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::Cell;
    use std::rc::Rc;

    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;

    fn element(id: &str) -> Option<web_sys::Element> {
        web_sys::window()?.document()?.get_element_by_id(id)
    }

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

    /// Centres the card on the canvas when it lies outside the canvas's visible box.
    pub(super) fn glide(canvas_id: &str, card_id: &str) {
        let (Some(canvas), Some(card)) = (element(canvas_id), element(card_id)) else {
            return;
        };
        let a = card.get_bounding_client_rect();
        let b = canvas.get_bounding_client_rect();
        let off = a.left() < b.left()
            || a.right() > b.right()
            || a.top() < b.top()
            || a.bottom() > b.bottom();
        if !off {
            return;
        }
        let options = web_sys::ScrollToOptions::new();
        options.set_left(a.left() + a.width() / 2.0 - (b.left() + b.width() / 2.0));
        options.set_top(a.top() + a.height() / 2.0 - (b.top() + b.height() / 2.0));
        options.set_behavior(if motion_allowed() {
            web_sys::ScrollBehavior::Smooth
        } else {
            web_sys::ScrollBehavior::Auto
        });
        canvas.scroll_by_with_scroll_to_options(&options);
    }

    /// Drag-to-pan on the canvas background. Listeners live as long as the page.
    pub(super) fn install_pan(canvas_id: &str) {
        const MARK: &str = "data-drc-pan";
        let Some(canvas) = element(canvas_id) else {
            return;
        };
        if canvas.has_attribute(MARK) {
            return;
        }
        let _ = canvas.set_attribute(MARK, "1");
        let start = Rc::new(Cell::new(None::<(i32, i32, i32, i32)>));

        let on_down = {
            let (canvas, start) = (canvas.clone(), start.clone());
            Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |event: web_sys::PointerEvent| {
                if event.button() != 0 {
                    return;
                }
                let on_control = event
                    .target()
                    .and_then(|target| target.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|el| {
                        matches!(el.closest("button, input, textarea, select"), Ok(Some(_)))
                    });
                if on_control {
                    return;
                }
                start.set(Some((
                    event.client_x(),
                    event.client_y(),
                    canvas.scroll_left(),
                    canvas.scroll_top(),
                )));
                let _ = canvas.set_pointer_capture(event.pointer_id());
            })
        };
        let on_move = {
            let (canvas, start) = (canvas.clone(), start.clone());
            Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |event: web_sys::PointerEvent| {
                let Some((x, y, left, top)) = start.get() else {
                    return;
                };
                canvas.set_scroll_left(left - (event.client_x() - x));
                canvas.set_scroll_top(top - (event.client_y() - y));
            })
        };
        let on_end = {
            let start = start.clone();
            Closure::<dyn FnMut(web_sys::PointerEvent)>::new(move |_: web_sys::PointerEvent| {
                start.set(None);
            })
        };
        let _ = canvas
            .add_event_listener_with_callback("pointerdown", on_down.as_ref().unchecked_ref());
        let _ = canvas
            .add_event_listener_with_callback("pointermove", on_move.as_ref().unchecked_ref());
        let _ =
            canvas.add_event_listener_with_callback("pointerup", on_end.as_ref().unchecked_ref());
        let _ = canvas
            .add_event_listener_with_callback("pointercancel", on_end.as_ref().unchecked_ref());
        on_down.forget();
        on_move.forget();
        on_end.forget();
    }
}

/// Whether the viewer allows motion. False off wasm.
pub(super) fn motion_allowed() -> bool {
    #[cfg(target_arch = "wasm32")]
    return web::motion_allowed();
    #[cfg(not(target_arch = "wasm32"))]
    false
}

pub(super) fn glide(canvas_id: &str, card_id: &str) {
    #[cfg(target_arch = "wasm32")]
    web::glide(canvas_id, card_id);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (canvas_id, card_id);
}

pub(super) fn install_pan(canvas_id: &str) {
    #[cfg(target_arch = "wasm32")]
    web::install_pan(canvas_id);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = canvas_id;
}
