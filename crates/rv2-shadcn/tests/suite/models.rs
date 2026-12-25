//! The pure behaviour models: roving focus, slider keys, the one-time-code
//! model and resizable panels.

use rv2_shadcn::primitives::otp::{OtpPattern, accept, slots};
use rv2_shadcn::primitives::range::{at_fraction, key_step, nearest_thumb, percent, snap};
use rv2_shadcn::primitives::resize::{key_delta, move_handle};
use rv2_shadcn::primitives::roving::{Axis, step, typeahead};

#[test]
fn tabs_roving_moves_right_and_wraps() {
    let open = [false, false, false];
    assert_eq!(
        step(Some(0), &open, "ArrowRight", Axis::Horizontal, false, true),
        Some(1)
    );
    assert_eq!(
        step(Some(2), &open, "ArrowRight", Axis::Horizontal, false, true),
        Some(0)
    );
    assert_eq!(
        step(Some(0), &open, "ArrowLeft", Axis::Horizontal, false, true),
        Some(2)
    );
    assert_eq!(
        step(Some(1), &open, "Home", Axis::Horizontal, false, true),
        Some(0)
    );
    assert_eq!(
        step(Some(0), &open, "End", Axis::Horizontal, false, true),
        Some(2)
    );
}

#[test]
fn roving_skips_disabled_items() {
    let disabled = [false, true, false];
    assert_eq!(
        step(
            Some(0),
            &disabled,
            "ArrowRight",
            Axis::Horizontal,
            false,
            true
        ),
        Some(2)
    );
    assert_eq!(
        step(
            Some(2),
            &disabled,
            "ArrowLeft",
            Axis::Horizontal,
            false,
            true
        ),
        Some(0)
    );
    assert_eq!(
        step(
            None,
            &[true, true],
            "ArrowRight",
            Axis::Horizontal,
            false,
            true
        ),
        None
    );
}

#[test]
fn roving_ignores_the_other_axis_and_other_keys() {
    let open = [false, false];
    assert_eq!(
        step(Some(0), &open, "ArrowDown", Axis::Horizontal, false, true),
        None
    );
    assert_eq!(
        step(Some(0), &open, "ArrowRight", Axis::Vertical, false, true),
        None
    );
    assert_eq!(step(Some(0), &open, "a", Axis::Both, false, true), None);
}

#[test]
fn radio_roving_moves_on_both_axes() {
    let open = [false, false, false];
    assert_eq!(
        step(Some(0), &open, "ArrowDown", Axis::Both, false, true),
        Some(1)
    );
    assert_eq!(
        step(Some(1), &open, "ArrowRight", Axis::Both, false, true),
        Some(2)
    );
    assert_eq!(
        step(Some(0), &open, "ArrowUp", Axis::Both, false, true),
        Some(2)
    );
}

#[test]
fn roving_reverses_horizontal_keys_right_to_left() {
    let open = [false, false, false];
    assert_eq!(
        step(Some(1), &open, "ArrowLeft", Axis::Horizontal, true, true),
        Some(2)
    );
}

#[test]
fn roving_without_loop_stops_at_the_ends() {
    let open = [false, false];
    assert_eq!(
        step(Some(1), &open, "ArrowRight", Axis::Horizontal, false, false),
        Some(1)
    );
}

#[test]
fn typeahead_finds_and_cycles() {
    let labels: Vec<String> = ["Apple", "Banana", "Blueberry", "Cherry"]
        .map(String::from)
        .to_vec();
    let enabled = [false; 4];
    assert_eq!(typeahead(&labels, &enabled, None, "b"), Some(1));
    assert_eq!(typeahead(&labels, &enabled, Some(1), "b"), Some(2));
    assert_eq!(typeahead(&labels, &enabled, Some(2), "bb"), Some(1));
    assert_eq!(typeahead(&labels, &enabled, Some(0), "blu"), Some(2));
    assert_eq!(typeahead(&labels, &enabled, None, "z"), None);
}

#[test]
fn slider_keys_step_page_and_jump() {
    assert_eq!(
        key_step(50.0, 0.0, 100.0, 1.0, "ArrowRight", false, false),
        Some(51.0)
    );
    assert_eq!(
        key_step(50.0, 0.0, 100.0, 1.0, "ArrowDown", false, false),
        Some(49.0)
    );
    assert_eq!(
        key_step(50.0, 0.0, 100.0, 1.0, "PageUp", false, false),
        Some(60.0)
    );
    assert_eq!(
        key_step(50.0, 0.0, 100.0, 1.0, "ArrowLeft", true, false),
        Some(40.0)
    );
    assert_eq!(
        key_step(50.0, 0.0, 100.0, 1.0, "Home", false, false),
        Some(0.0)
    );
    assert_eq!(
        key_step(50.0, 0.0, 100.0, 1.0, "End", false, false),
        Some(100.0)
    );
    assert_eq!(
        key_step(99.5, 0.0, 100.0, 1.0, "ArrowUp", false, false),
        Some(100.0)
    );
    assert_eq!(key_step(50.0, 0.0, 100.0, 1.0, "Enter", false, false), None);
}

#[test]
fn slider_snaps_to_its_step_and_clamps() {
    assert_eq!(snap(0.34, 0.0, 1.0, 0.1), 0.3);
    assert_eq!(snap(7.0, 0.0, 10.0, 5.0), 5.0);
    assert_eq!(snap(120.0, 0.0, 100.0, 1.0), 100.0);
    assert_eq!(at_fraction(0.5, 0.0, 200.0, 10.0), 100.0);
    assert_eq!(percent(25.0, 0.0, 50.0), 50.0);
    assert_eq!(nearest_thumb(&[20.0, 80.0], 70.0), 1);
}

#[test]
fn otp_paste_spreads_across_slots() {
    let code = accept("12 34-56", OtpPattern::Digits, 6);
    assert_eq!(code, "123456");
    let view = slots(&code, 6, false);
    let chars: Vec<Option<char>> = view.iter().map(|slot| slot.char).collect();
    assert_eq!(chars, "123456".chars().map(Some).collect::<Vec<_>>());
}

#[test]
fn otp_drops_disallowed_characters_and_overflow() {
    assert_eq!(accept("1a2b3c4d5e6f7", OtpPattern::Digits, 6), "123456");
    assert_eq!(accept("ab12", OtpPattern::Chars, 6), "ab");
    assert_eq!(accept("ab-12", OtpPattern::DigitsAndChars, 3), "ab1");
}

#[test]
fn otp_marks_the_next_slot_active_with_a_caret() {
    let view = slots("12", 4, true);
    assert!(view[2].is_active && view[2].has_fake_caret);
    assert!(!view[1].is_active);
    let full = slots("1234", 4, true);
    assert!(full[3].is_active && !full[3].has_fake_caret);
    assert!(slots("12", 4, false).iter().all(|slot| !slot.is_active));
}

#[test]
fn resizable_moves_a_handle_within_limits() {
    assert_eq!(
        move_handle(&[50.0, 50.0], &[], &[], 0, 10.0),
        vec![60.0, 40.0]
    );
    assert_eq!(
        move_handle(&[50.0, 50.0], &[0.0, 30.0], &[], 0, 40.0),
        vec![70.0, 30.0]
    );
    assert_eq!(
        move_handle(&[30.0, 30.0, 40.0], &[], &[], 1, -10.0),
        vec![30.0, 20.0, 50.0]
    );
    assert_eq!(
        move_handle(&[50.0, 50.0], &[], &[], 1, 10.0),
        vec![50.0, 50.0]
    );
}

#[test]
fn resizable_keyboard_follows_the_group_axis() {
    assert_eq!(
        key_delta("ArrowRight", false, 10.0, 50.0, 0.0, 100.0),
        Some(10.0)
    );
    assert_eq!(
        key_delta("ArrowLeft", false, 10.0, 50.0, 0.0, 100.0),
        Some(-10.0)
    );
    assert_eq!(
        key_delta("ArrowDown", true, 5.0, 50.0, 0.0, 100.0),
        Some(5.0)
    );
    assert_eq!(key_delta("ArrowDown", false, 5.0, 50.0, 0.0, 100.0), None);
    assert_eq!(
        key_delta("Home", false, 10.0, 50.0, 20.0, 80.0),
        Some(-30.0)
    );
    assert_eq!(key_delta("End", false, 10.0, 50.0, 20.0, 80.0), Some(30.0));
}
