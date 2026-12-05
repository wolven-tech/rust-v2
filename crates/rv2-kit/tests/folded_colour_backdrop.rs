use dioxus::prelude::*;
use rv2_kit::motion::folded_colour_backdrop::{
    DEFAULT_SPEED_SECONDS, FoldedColourBackdrop, FoldedMotion, FoldedPalette, css_colour,
    loop_attribute, loop_seconds, motion_for, palette_declarations, root_style, unit_interval,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn default_palette_is_made_of_rv2_registers_only() {
    let palette = FoldedPalette::default();
    for role in [
        &palette.paper,
        &palette.light,
        &palette.mid,
        &palette.deep,
        &palette.accent,
    ] {
        assert!(role.contains("var(--kit-"), "{role} is not a register");
        assert!(!role.contains('#'), "{role} carries a literal colour");
    }
}

#[test]
fn css_colour_keeps_plain_expressions_and_trims_them() {
    assert_eq!(
        css_colour("  var(--kit-accent) ", "var(--kit-ink)"),
        "var(--kit-accent)"
    );
    assert_eq!(css_colour("#0f766e", "var(--kit-ink)"), "#0f766e");
}

#[test]
fn css_colour_replaces_a_value_that_could_break_the_style_attribute() {
    assert_eq!(
        css_colour("red; } body { display: none", "var(--kit-ink)"),
        "var(--kit-ink)"
    );
    assert_eq!(css_colour("", "var(--kit-ink)"), "var(--kit-ink)");
    assert_eq!(css_colour("red /* x", "var(--kit-ink)"), "var(--kit-ink)");
}

#[test]
fn palette_declarations_name_all_five_roles_under_the_theme() {
    let palette = FoldedPalette::new("#fff", "#eee", "#ccc", "#888", "#f0a");
    let fallback = FoldedPalette::rv2_light();
    let css = palette_declarations("day", &palette, &fallback);
    for role in ["paper", "light", "mid", "deep", "accent"] {
        assert!(css.contains(&format!("--kit-fold-day-{role}:")), "{role}");
    }
    assert!(css.contains("--kit-fold-day-accent: #f0a;"));
}

#[test]
fn loop_seconds_treats_zero_negative_and_nan_as_still() {
    assert_eq!(loop_seconds(0.0), None);
    assert_eq!(loop_seconds(-3.0), None);
    assert_eq!(loop_seconds(f64::NAN), None);
    assert_eq!(loop_seconds(40.0), Some(40.0));
    assert_eq!(motion_for(0.0), FoldedMotion::Still);
    assert_eq!(motion_for(DEFAULT_SPEED_SECONDS), FoldedMotion::Live);
    assert_eq!(loop_attribute(0.0), "0");
    assert_eq!(loop_attribute(70.0), "70");
}

const _: () = assert!(
    DEFAULT_SPEED_SECONDS >= 20.0,
    "default speed is slow and positive"
);

#[test]
fn fade_and_intensity_are_clamped_to_the_unit_range() {
    assert_eq!(unit_interval(2.0, 1.0), 1.0);
    assert_eq!(unit_interval(-0.5, 0.75), 0.0);
    assert_eq!(unit_interval(f64::NAN, 0.75), 0.75);
    assert_eq!(unit_interval(0.25, 1.0), 0.25);
}

#[test]
fn root_style_without_a_dark_palette_uses_the_rv2_dark_registers() {
    let style = root_style(&FoldedPalette::default(), None, 0.0, 0.5, "height: 320px;");
    assert!(style.contains("--kit-fold-fade: 0;"));
    assert!(style.contains("--kit-fold-intensity: 0.5;"));
    assert!(style.contains("--kit-fold-night-paper: var(--kit-ground);"));
    assert!(style.ends_with("height: 320px;"));
}

#[test]
fn root_style_with_a_dark_palette_writes_the_supplied_night_roles() {
    let dark = FoldedPalette::new("#101", "#202", "#303", "#404", "#505");
    let style = root_style(&FoldedPalette::default(), Some(&dark), 1.0, 0.75, "");
    assert!(style.contains("--kit-fold-night-deep: #404;"));
    assert!(style.contains("--kit-fold-night-accent: #505;"));
}

fn hero_app() -> Element {
    rsx! {
        FoldedColourBackdrop {
            palette: FoldedPalette::new(
                "var(--kit-surface)",
                "color-mix(in srgb, var(--kit-id-1) 18%, var(--kit-surface))",
                "color-mix(in srgb, var(--kit-id-1) 48%, var(--kit-surface))",
                "var(--kit-id-5)",
                "color-mix(in srgb, var(--kit-id-4) 55%, var(--kit-surface))",
            ),
            dark_palette: Some(FoldedPalette::rv2_dark()),
            class_name: "kit-fold--hero",
            p { "Plan the next release with fewer surprises." }
        }
    }
}

#[test]
fn live_field_renders_a_hidden_canvas_behind_the_content() {
    let html = render(hero_app);
    assert!(html.contains("data-motion=\"live\""));
    assert!(html.contains("data-loop=\"40\""));
    assert!(html.contains("kit-fold--hero"));
    assert!(html.contains("<canvas"));
    assert!(html.contains("kit-fold__still"));
    assert!(html.contains("kit-fold__fade"));
    assert!(html.contains("kit-fold__probe"));
    let art = html.find("kit-fold__art").expect("art layer rendered");
    let content = html.find("kit-fold__content").expect("content rendered");
    assert!(art < content, "field must precede content");
    let hidden = html.find("aria-hidden=\"true\"").expect("field is hidden");
    assert!(hidden < content, "the field is hidden before the content");
}

#[test]
fn children_render_inside_the_content_layer_and_are_not_hidden() {
    let html = render(hero_app);
    let content = html.find("kit-fold__content").expect("content rendered");
    let text = html
        .find("Plan the next release with fewer surprises.")
        .expect("child rendered");
    assert!(content < text);
    assert!(!html[content..text].contains("aria-hidden"));
}

#[test]
fn live_field_does_not_claim_to_be_drawing_until_the_script_runs() {
    let html = render(hero_app);
    assert!(!html.contains("data-live"));
}

#[test]
fn dark_palette_and_palette_values_reach_the_inline_style() {
    let html = render(hero_app);
    assert!(html.contains("--kit-fold-day-paper: var(--kit-surface);"));
    assert!(html.contains("--kit-fold-night-paper: var(--kit-ground);"));
}

fn still_app() -> Element {
    rsx! {
        FoldedColourBackdrop {
            speed: 0.0,
            fade: 0.0,
            intensity: 2.0,
            p { "Still field" }
        }
    }
}

#[test]
fn zero_speed_renders_a_still_field_with_clamped_fade_and_intensity() {
    let html = render(still_app);
    assert!(html.contains("data-motion=\"still\""));
    assert!(html.contains("data-loop=\"0\""));
    assert!(html.contains("--kit-fold-fade: 0;"));
    assert!(html.contains("--kit-fold-intensity: 1;"));
    assert!(html.contains("Still field"));
}

fn card_app() -> Element {
    rsx! {
        FoldedColourBackdrop {
            fade: 0.1,
            speed: 70.0,
            style: "height: 180px;",
            {rsx! {}}
        }
    }
}

#[test]
fn caller_style_is_appended_after_the_field_variables() {
    let html = render(card_app);
    assert!(html.contains("--kit-fold-fade: 0.1;"));
    assert!(html.contains("height: 180px;"));
    assert!(html.contains("data-loop=\"70\""));
}
