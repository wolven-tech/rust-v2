//! The browser helpers do nothing off wasm: SSR and tests have no DOM, and a
//! helper that touched one there would panic instead of rendering.

// The crate root's lint allowances do not reach a file compiled from here.
// Each helper and re-export is used by some components, and few by this file.
#[allow(clippy::redundant_closure, dead_code, unused_imports)]
#[path = "../src/internal.rs"]
mod internal;

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

#[test]
fn quiet_focus_does_nothing_without_a_browser() {
    internal::focus_id_quiet("kit-missing");
}

#[test]
fn scrolling_focus_after_a_frame_does_nothing_without_a_browser() {
    internal::focus_after_frame_scrolling("kit-missing");
}

#[test]
fn reduced_motion_is_assumed_without_a_browser() {
    assert!(internal::prefers_reduced_motion());
}

#[test]
fn sleep_resolves_at_once_without_a_browser() {
    let mut sleeping = pin!(internal::sleep(5_000));
    let mut context = Context::from_waker(Waker::noop());
    assert_eq!(sleeping.as_mut().poll(&mut context), Poll::Ready(()));
}

#[test]
fn focus_on_mount_lives_with_the_shared_helpers() {
    let handler: fn(dioxus::prelude::MountedEvent) = internal::focus_on_mount;
    let _ = handler;
}
