use crate::common::render;
use dioxus::prelude::*;
use rv2_kit::illustrations::keyboard_prompt_input::{
    KEY_ROWS, KeyboardPromptInput, ROW_UNITS, TypingMode, char_delay_ms, key_center, next_prompt,
    should_submit, spot_x,
};

#[test]
fn keys_have_centres_and_undrawn_characters_have_none() {
    let (x, y) = key_center('q').expect("q is drawn");
    let (ax, _) = key_center('a').expect("a is drawn");
    assert!(x < 20.0 && y > 35.0 && y < 50.0, "q sits in the tab row");
    assert!(ax > x, "the caps row starts right of the tab row");
    assert_eq!(key_center('#'), None);
    let (space_x, _) = key_center(' ').expect("space is drawn");
    assert!(
        (space_x - 46.7).abs() < 0.1,
        "space is the long key after the bottom modifiers"
    );
    assert_eq!(key_center('Q'), key_center('q'));
}

#[test]
fn every_drawn_row_is_the_same_width_in_key_units() {
    for (row, keys) in KEY_ROWS.iter().enumerate() {
        let units: f64 = keys.iter().map(|key| key.units).sum();
        assert!(
            (units - ROW_UNITS).abs() < 1e-9,
            "row {row} is {units} units wide"
        );
    }
}

#[test]
fn spot_sits_under_the_most_recent_key_after_three_presses() {
    for c in ['a', 's', 'd'] {
        assert_eq!(spot_x(Some(c)), key_center(c).expect("drawn").0);
    }
    assert_eq!(spot_x(None), 50.0);
}

#[test]
fn typing_pace_and_submit_rules() {
    assert_eq!(char_delay_ms(TypingMode::Steady, 3, 'a'), 70);
    assert_eq!(char_delay_ms(TypingMode::Bursty, 4, 'a'), 190);
    assert_eq!(next_prompt(1, 3), 2);
    assert_eq!(next_prompt(2, 3), 0);
    assert!(should_submit(true, false, "hello"));
    assert!(
        !should_submit(true, true, "hello"),
        "Shift + Enter is a line break"
    );
    assert!(!should_submit(true, false, "   "));
    assert!(!should_submit(false, false, "hello"));
}

fn prompt_decorative_app() -> Element {
    rsx! { KeyboardPromptInput { sample_prompts: vec!["Draft a reply".to_string()] } }
}

#[test]
fn decorative_prompt_is_hidden_from_assistive_tech_and_draws_keys() {
    let html = render(prompt_decorative_app);
    assert!(html.contains("aria-hidden=\"true\""));
    assert!(!html.contains("<textarea"));
    assert_eq!(html.matches("data-key=").count(), 48);
    assert!(html.contains("data-key=\"q\""));
}

fn prompt_rest_app() -> Element {
    rsx! {
        KeyboardPromptInput {
            sample_prompts: vec!["Summarize last week's support tickets".to_string()],
            paused: true,
        }
    }
}

#[test]
fn paused_prompt_rests_on_half_its_text_with_the_last_key_lit() {
    let html = render(prompt_rest_app);
    assert!(html.contains(">Summarize last wee<"));
    assert_eq!(html.matches("data-lit=\"true\"").count(), 1);
    assert!(
        html.contains("data-key=\"e\" data-lit=\"true\"")
            || html.contains("data-lit=\"true\" data-key=\"e\"")
    );
}

fn prompt_one_pill_app() -> Element {
    rsx! { KeyboardPromptInput { sample_prompts: vec!["Draft a reply".to_string()] } }
}

#[test]
fn scene_has_one_pill_one_keyboard_and_one_floor() {
    let html = render(prompt_one_pill_app);
    assert_eq!(html.matches("class=\"kit-kbp__field\"").count(), 1);
    assert_eq!(html.matches("class=\"kit-kbp__keyboard\"").count(), 1);
    assert_eq!(html.matches("kit-glow__backdrop").count(), 1);
    assert_eq!(html.matches("class=\"kit-kbp__mark\"").count(), 1);
}

#[test]
fn keyboard_draws_six_rows_from_the_function_row_to_the_bottom_row() {
    let html = render(prompt_one_pill_app);
    assert_eq!(html.matches("data-row=").count(), 6);
    assert!(html.contains("data-row=\"0\""));
    assert!(html.contains("data-row=\"5\""));
}

fn prompt_interactive_app() -> Element {
    rsx! { KeyboardPromptInput { on_submit: |_| {}, value: "Summarise" } }
}

#[test]
fn interactive_prompt_is_a_labelled_textarea_with_its_text() {
    let html = render(prompt_interactive_app);
    assert!(html.contains("<textarea"));
    assert!(html.contains("aria-label=\"Prompt\""));
    assert!(html.contains("Summarise"));
    assert!(html.contains("data-mode=\"interactive\""));
}

#[test]
fn keyboard_draws_function_modifier_and_space_rows() {
    let html = render(prompt_decorative_app);
    assert_eq!(html.matches("kit-kbp__key--fn").count(), 13);
    assert_eq!(html.matches("kit-kbp__key--mod").count(), 10);
    assert!(html.contains("kit-kbp__key--space"));
}

#[test]
fn keyboard_stylesheet_sets_no_font_size_below_the_eleven_pixel_floor() {
    let css = include_str!("../../assets/keyboard-prompt-input.css");
    for part in css.split("font-size:").skip(1) {
        let value: String = part
            .trim_start()
            .chars()
            .take_while(|c| c.is_ascii_digit() || *c == '.')
            .collect();
        if let Ok(px) = value.parse::<f64>() {
            assert!(px >= 11.0, "font-size {px}px in keyboard stylesheet");
        }
    }
}

#[test]
fn keyboard_pill_is_narrower_than_the_keyboard_and_the_floor_is_wider_than_it() {
    let css = include_str!("../../assets/keyboard-prompt-input.css");
    assert!(css.contains("max-width: 720px;"));
    assert!(css.contains("width: min(100%, 340px);"));
    assert!(css.contains("padding: 0 3% 64px;"));
}

#[test]
fn keyboard_pill_halo_is_an_identity_colour_spread_on_all_four_sides() {
    let css = include_str!("../../assets/keyboard-prompt-input.css");
    let field = css
        .split(".kit-kbp__field {")
        .nth(1)
        .and_then(|rest| rest.split('}').next())
        .expect("field rule");
    assert!(field.contains("0 0 0 3px color-mix(in srgb, var(--kit-id-2)"));
    assert!(field.contains("0 0 22px 6px color-mix(in srgb, var(--kit-id-2)"));
}
