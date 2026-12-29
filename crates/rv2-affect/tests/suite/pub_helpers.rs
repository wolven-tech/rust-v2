//! Public helpers with no caller inside the crate. Forks import them, so they
//! stay and keep their behaviour.

use rv2_affect::blocks::testimonial_wall::fit_columns;
use rv2_affect::illustrations::model_wheel::row_opacity;
use rv2_affect::message_actions::version_count;
use rv2_affect::motion::number_ticker::{column_offset_percent, roll_target};
use rv2_affect::tooltip::has_label;

#[test]
fn ticker_rolls_forward_and_back_through_the_wrap() {
    assert_eq!(roll_target(9, 0, true), 10);
    assert_eq!(roll_target(0, 9, false), -1);
    assert_eq!(roll_target(3, 5, true), 5);
    assert_eq!(column_offset_percent(0.0), 0.0);
}

#[test]
fn wall_fits_columns_to_its_width_and_the_maximum() {
    assert_eq!(fit_columns(800.0, 3), 3);
    assert_eq!(fit_columns(600.0, 3), 2);
    assert_eq!(fit_columns(360.0, 3), 1);
    assert_eq!(fit_columns(800.0, 2), 2);
}

#[test]
fn a_wheel_row_fades_out_as_it_turns_away_from_the_front() {
    assert_eq!(row_opacity(0.0), 1.0);
    assert!(row_opacity(45.0) < 1.0);
    assert!(row_opacity(90.0) < 1e-9);
    assert_eq!(row_opacity(120.0), 0.0);
}

#[test]
fn a_message_always_has_at_least_one_version() {
    assert_eq!(version_count(0), 1);
    assert_eq!(version_count(3), 3);
}

#[test]
fn an_empty_tooltip_label_has_nothing_to_show() {
    assert!(!has_label(""));
    assert!(has_label("Save"));
}
