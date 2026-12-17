//! The browser helpers do nothing off wasm: SSR and tests have no DOM, and a
//! helper that touched one there would panic instead of rendering.

#[allow(dead_code)]
#[path = "../src/internal.rs"]
mod internal;

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

#[test]
fn copying_does_nothing_without_a_browser() {
    internal::copy_to_clipboard("copied");
}

#[test]
fn sleep_resolves_at_once_without_a_browser() {
    let mut sleeping = pin!(internal::sleep(5_000));
    let mut context = Context::from_waker(Waker::noop());
    assert_eq!(sleeping.as_mut().poll(&mut context), Poll::Ready(()));
}
