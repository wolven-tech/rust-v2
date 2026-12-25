//! shadcn's `input-otp` (the `input-otp` package): a one-time-code field.
//!
//! One real `<input>` lies transparent over the slots and holds the whole
//! code, so typing, deleting, autofill (`autocomplete="one-time-code"`) and a
//! paste all go through the browser; the slots only draw its characters. A
//! paste is filtered to `pattern` and spread across the slots
//! ([`crate::primitives::otp::accept`]).

use dioxus::prelude::*;

use crate::class::merge;
use crate::icons::MinusIcon;
pub use crate::primitives::otp::OtpPattern;
use crate::primitives::otp::{self, Slot};
use crate::primitives::state::{Controllable, use_controllable};

#[derive(Clone, Copy)]
struct OtpContext {
    value: Controllable<String>,
    max_length: usize,
    focused: Signal<bool>,
}

/// A code field drawn as one box per character, such as a six-digit login code.
#[component]
pub fn InputOTP(
    max_length: usize,
    /// The code; controlled when `Some`.
    #[props(default)]
    value: ReadSignal<Option<String>>,
    #[props(default)] default_value: String,
    #[props(default)] on_change: Option<EventHandler<String>>,
    /// Called once the code has `max_length` characters.
    #[props(default)]
    on_complete: Option<EventHandler<String>>,
    #[props(default)] pattern: OtpPattern,
    #[props(default)] id: Option<String>,
    #[props(default)] name: Option<String>,
    #[props(default)] disabled: bool,
    #[props(default)] container_class: Option<String>,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let state = use_controllable(value, move || default_value, on_change);
    let mut focused = use_signal(|| false);
    use_context_provider(|| OtpContext {
        value: state,
        max_length,
        focused,
    });
    let current = state.get();
    rsx! {
        div {
            "data-slot": "input-otp",
            "data-input-otp-container": "true",
            style: "position: relative; cursor: text; user-select: none; pointer-events: none;",
            class: merge("sh:flex sh:items-center sh:gap-2 sh:has-disabled:opacity-50", &container_class),
            {children}
            div { style: "position: absolute; inset: 0; pointer-events: none;",
                input {
                    id,
                    name,
                    value: "{current}",
                    autocomplete: "one-time-code",
                    inputmode: pattern.input_mode(),
                    maxlength: "{max_length}",
                    disabled,
                    "aria-label": "One-time code",
                    "data-input-otp": "true",
                    spellcheck: "false",
                    style: "position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; pointer-events: all; background: transparent; border: 0; outline: none; caret-color: transparent; font-size: 1px; letter-spacing: -0.5em; color: transparent;",
                    class: merge("sh:disabled:cursor-not-allowed", &class),
                    oninput: move |event: FormEvent| {
                        let next = otp::accept(&event.value(), pattern, max_length);
                        let complete = next.chars().count() == max_length;
                        state.set(next.clone());
                        if complete && let Some(handler) = on_complete {
                            handler.call(next);
                        }
                    },
                    onfocus: move |_| focused.set(true),
                    onblur: move |_| focused.set(false),
                    ..attributes,
                }
            }
        }
    }
}

/// A run of adjacent slots, joined edge to edge.
#[component]
pub fn InputOTPGroup(
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    rsx! {
        div { "data-slot": "input-otp-group", class: merge("sh:flex sh:items-center", &class), ..attributes, {children} }
    }
}

/// One character box of a code; `index` is its position in the code.
#[component]
pub fn InputOTPSlot(
    index: usize,
    #[props(default)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_context::<OtpContext>();
    let slots = otp::slots(
        &context.value.get(),
        context.max_length,
        (context.focused)(),
    );
    let Slot {
        char,
        is_active,
        has_fake_caret,
    } = slots.get(index).cloned().unwrap_or_default();
    rsx! {
        div {
            "data-slot": "input-otp-slot",
            "data-active": is_active,
            class: merge(
                "sh:relative sh:flex sh:h-9 sh:w-9 sh:items-center sh:justify-center sh:border-y sh:border-r sh:border-input sh:text-sm sh:shadow-xs sh:transition-all sh:outline-none sh:first:rounded-l-md sh:first:border-l sh:last:rounded-r-md sh:aria-invalid:border-destructive sh:data-[active=true]:z-10 sh:data-[active=true]:border-ring sh:data-[active=true]:ring-[3px] sh:data-[active=true]:ring-ring/50 sh:data-[active=true]:aria-invalid:border-destructive sh:data-[active=true]:aria-invalid:ring-destructive/20 sh:dark:bg-input/30 sh:dark:data-[active=true]:aria-invalid:ring-destructive/40",
                &class,
            ),
            ..attributes,
            if let Some(char) = char {
                "{char}"
            }
            if has_fake_caret {
                div { class: "sh:pointer-events-none sh:absolute sh:inset-0 sh:flex sh:items-center sh:justify-center",
                    div { class: "sh:h-4 sh:w-px sh:animate-caret-blink sh:bg-foreground sh:duration-1000" }
                }
            }
        }
    }
}

/// A dash between two groups of slots.
#[component]
pub fn InputOTPSeparator(
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    rsx! {
        div { "data-slot": "input-otp-separator", role: "separator", ..attributes, MinusIcon {} }
    }
}
