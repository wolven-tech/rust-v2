//! SSR and pure-logic tests for the `rv2_kit::motion` modules, one child module per kit module.

#[path = "../common/mod.rs"]
mod common;

mod blur_swap_container;
mod flowing_gradient_text;
mod folded_colour_backdrop;
mod folded_warm_backdrop;
mod glow_floor_backdrop;
mod glow_floor_backdrop_motion;
mod pointer_tilt_card;
mod tidal_wash_backdrop;

use rv2_kit::motion::folded_colour_backdrop::DEFAULT_SPEED_SECONDS;

fn css_rule<'a>(css: &'a str, selector: &str) -> &'a str {
    css.split(&format!("{selector} {{"))
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .unwrap_or_else(|| panic!("rule {selector} missing"))
}

const _: () = assert!(
    DEFAULT_SPEED_SECONDS >= 20.0,
    "default speed is slow and positive"
);
