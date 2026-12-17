use dioxus::prelude::*;
use rv2_kit::motion::folded_warm_backdrop::{
    Accumulator, COLUMNS, COVERAGE_TARGET, FoldedColors, FoldedWarmBackdrop, Regulator, Rgb, Sim,
    Stats, advance_phase, clamp_unit, ease_palette, fade_stop_percent, grid_size, is_still,
    parse_serialised, regulate, render, role_css, sample,
};

fn render_app(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn default_app() -> Element {
    rsx! {
        FoldedWarmBackdrop {
            p { "Plan the week before it plans you." }
        }
    }
}

fn no_children_app() -> Element {
    rsx! {
        FoldedWarmBackdrop {}
    }
}

fn still_app() -> Element {
    rsx! {
        FoldedWarmBackdrop { speed: 0.0, p { "Still field" } }
    }
}

fn styled_app() -> Element {
    rsx! {
        FoldedWarmBackdrop {
            class: "hero",
            style: "height: 320px; border-radius: 12px;",
            fade: -1.0,
            intensity: 2.0,
            p { "Clamped" }
        }
    }
}

fn surface_paper_app() -> Element {
    rsx! {
        FoldedWarmBackdrop {
            colors: FoldedColors {
                paper: Some("var(--kit-surface)".into()),
                ..FoldedColors::default()
            },
            p { "Paper follows the surface" }
        }
    }
}

fn button_app() -> Element {
    rsx! {
        FoldedWarmBackdrop {
            button { r#type: "button", "Start a plan" }
        }
    }
}

#[test]
fn default_render_stacks_field_fade_then_content() {
    let html = render_app(default_app);
    let field = html.find("kit-folded__field").expect("field rendered");
    let fade = html.find("kit-folded__fade").expect("fade rendered");
    let content = html.find("kit-folded__content").expect("content rendered");
    assert!(field < fade && fade < content);
    assert!(html.contains("kit-folded__canvas"));
    assert!(html.contains("Plan the week before it plans you."));
}

#[test]
fn no_children_still_renders_the_field_with_no_content() {
    let html = render_app(no_children_app);
    assert!(html.contains("kit-folded__canvas"));
    assert!(html.contains("kit-folded__content"));
}

#[test]
fn field_and_fade_are_hidden_from_assistive_tech_and_out_of_the_tab_order() {
    let html = render_app(default_app);
    let field_start = html.find("kit-folded__field").expect("field rendered");
    let content_start = html.find("kit-folded__content").expect("content rendered");
    let field = &html[field_start..content_start];
    assert!(field.contains("aria-hidden=\"true\""));
    assert!(field.contains("inert"));
    assert!(!field.contains("tabindex"));
    assert!(!field.contains("<button"));
}

#[test]
fn default_speed_is_animated_and_zero_speed_is_still() {
    assert!(html_contains(default_app, "data-motion=\"animated\""));
    assert!(html_contains(still_app, "data-motion=\"still\""));
}

fn html_contains(app: fn() -> Element, needle: &str) -> bool {
    render_app(app).contains(needle)
}

#[test]
fn unset_colour_roles_fall_back_to_the_built_in_paper() {
    let html = render_app(default_app);
    assert!(html.contains("--kit-folded-paper: var(--kit-ground)"));
}

#[test]
fn paper_role_from_the_host_reaches_the_root_style() {
    let html = render_app(surface_paper_app);
    assert!(html.contains("--kit-folded-paper: var(--kit-surface)"));
}

#[test]
fn fade_and_intensity_are_clamped_into_the_style() {
    let html = render_app(styled_app);
    assert!(html.contains("--kit-folded-fade-stop: 8%"));
    assert!(html.contains("--kit-folded-intensity: 1"));
}

#[test]
fn host_class_and_style_are_kept_on_the_root() {
    let html = render_app(styled_app);
    assert!(html.contains("class=\"kit-folded hero\""));
    assert!(html.contains("height: 320px; border-radius: 12px;"));
}

#[test]
fn interactive_children_stay_outside_the_backdrop_and_remain_buttons() {
    let html = render_app(button_app);
    let content = html.find("kit-folded__content").expect("content rendered");
    let button = html.find("<button").expect("button rendered");
    assert!(content < button);
    assert!(html.contains("Start a plan"));
}

#[test]
fn fade_stop_runs_from_eight_to_eighty_percent() {
    assert_eq!(fade_stop_percent(0.0), 8.0);
    assert_eq!(fade_stop_percent(1.0), 80.0);
    assert_eq!(fade_stop_percent(-3.0), 8.0);
    assert_eq!(fade_stop_percent(9.0), 80.0);
}

#[test]
fn intensity_and_fade_clamp_and_treat_nan_as_zero() {
    assert_eq!(clamp_unit(f64::NAN), 0.0);
    assert_eq!(clamp_unit(0.25), 0.25);
    assert_eq!(clamp_unit(7.0), 1.0);
}

#[test]
fn speed_that_is_zero_negative_or_nan_is_still() {
    assert!(is_still(0.0));
    assert!(is_still(-4.0));
    assert!(is_still(f64::NAN));
    assert!(!is_still(48.0));
}

#[test]
fn still_field_keeps_its_phase_while_time_passes() {
    assert_eq!(advance_phase(0.25, 5_000.0, 0.0), (0.25, 0));
}

#[test]
fn phase_advances_by_visible_time_and_wraps_at_one_loop() {
    let (phase, wraps) = advance_phase(0.0, 500.0, 1.0);
    assert!((phase - 0.5).abs() < 1e-12);
    assert_eq!(wraps, 0);
    let (phase, wraps) = advance_phase(0.9, 200.0, 1.0);
    assert!((phase - 0.1).abs() < 1e-9);
    assert_eq!(wraps, 1);
}

#[test]
fn changing_speed_does_not_move_the_field_by_itself() {
    let (slow, _) = advance_phase(0.4, 0.0, 96.0);
    let (fast, _) = advance_phase(0.4, 0.0, 12.0);
    assert_eq!(slow, fast);
}

#[test]
fn the_field_at_phase_one_is_the_field_at_phase_zero() {
    let reg = Regulator {
        shift: 0.1,
        tilt: -0.2,
    };
    for row in 0..8 {
        for col in 0..8 {
            let (u, v) = ((col as f64 + 0.5) / 8.0, (row as f64 + 0.5) / 8.0);
            let start = sample(u, v, 0.0, reg);
            let end = sample(u, v, 1.0, reg);
            assert!((start.cover - end.cover).abs() < 1e-9);
            assert!((start.role - end.role).abs() < 1e-9);
        }
    }
}

#[test]
fn grid_keeps_56_columns_and_follows_the_aspect_ratio() {
    assert_eq!(grid_size(560.0, 300.0), Some((COLUMNS, 30)));
    assert_eq!(grid_size(560.0, 0.0), None);
    assert_eq!(grid_size(0.0, 300.0), None);
    assert_eq!(grid_size(100.0, 10_000.0), Some((COLUMNS, 80)));
    assert_eq!(grid_size(10_000.0, 1.0), Some((COLUMNS, 10)));
}

#[test]
fn render_returns_four_bytes_per_cell_with_alpha_at_most_full() {
    let bands: [Rgb; 4] = [[200.0, 120.0, 40.0]; 4];
    let (pixels, stats) = render(&bands, 0.3, Regulator::default(), 16, 10);
    assert_eq!(pixels.len(), 16 * 10 * 4);
    assert!(stats.cover >= 0.0 && stats.cover <= 1.0);
    for cell in pixels.as_chunks::<4>().0 {
        if cell[3] > 0 {
            assert_eq!(&cell[..3], &[200, 120, 40]);
        }
    }
}

#[test]
fn regulator_raises_shift_when_coverage_is_low_and_limits_it() {
    let low = regulate(
        Regulator::default(),
        Stats {
            cover: 0.0,
            balance: 0.0,
        },
    );
    assert!(low.shift > 0.0);
    let high = regulate(
        Regulator::default(),
        Stats {
            cover: 1.0,
            balance: 0.0,
        },
    );
    assert!(high.shift < 0.0);
    let runaway = regulate(
        Regulator {
            shift: 0.34,
            tilt: 0.0,
        },
        Stats {
            cover: 0.0,
            balance: 0.0,
        },
    );
    assert!(runaway.shift <= 0.35);
}

const _: () = assert!(COVERAGE_TARGET > 0.0 && COVERAGE_TARGET < 1.0);

#[test]
fn regulator_turns_tilt_against_a_heavy_side_and_limits_it() {
    let heavy_right = regulate(
        Regulator::default(),
        Stats {
            cover: COVERAGE_TARGET,
            balance: 0.5,
        },
    );
    assert!(heavy_right.tilt < 0.0);
    let runaway = regulate(
        Regulator {
            shift: 0.0,
            tilt: -0.29,
        },
        Stats {
            cover: COVERAGE_TARGET,
            balance: 1.0,
        },
    );
    assert!(runaway.tilt >= -0.3);
}

#[test]
fn accumulator_reports_no_mean_until_a_frame_is_pushed() {
    let mut acc = Accumulator::default();
    assert_eq!(acc.mean(), None);
    acc.push(Stats {
        cover: 0.2,
        balance: -0.1,
    });
    acc.push(Stats {
        cover: 0.4,
        balance: 0.1,
    });
    let mean = acc.mean().expect("two frames pushed");
    assert!((mean.cover - 0.3).abs() < 1e-12);
    assert!(mean.balance.abs() < 1e-12);
}

#[test]
fn palette_easing_is_identity_at_zero_time_and_converges() {
    let shown: [Rgb; 5] = [[0.0; 3]; 5];
    let target: [Rgb; 5] = [[255.0, 255.0, 255.0]; 5];
    assert_eq!(ease_palette(shown, target, 0.0), shown);
    let near = ease_palette(shown, target, 5_000.0);
    assert!((near[1][0] - 255.0).abs() < 1.0);
}

#[test]
fn simulation_regulates_only_at_a_loop_boundary() {
    let target: [Rgb; 5] = [[10.0, 10.0, 10.0]; 5];
    let mut sim = Sim::new(target);
    sim.paint(COLUMNS, 12, true);
    sim.advance(400.0, 1.0, &target);
    sim.advance(400.0, 1.0, &target);
    assert_eq!(sim.reg, Regulator::default());
    sim.advance(400.0, 1.0, &target);
    assert_ne!(sim.reg, Regulator::default());
    assert_eq!(sim.acc, Accumulator::default());
}

#[test]
fn still_paints_do_not_feed_the_regulator() {
    let target: [Rgb; 5] = [[10.0, 10.0, 10.0]; 5];
    let mut sim = Sim::new(target);
    sim.paint(COLUMNS, 12, false);
    assert_eq!(sim.acc.mean(), None);
}

#[test]
fn canvas_colour_strings_parse_to_channels() {
    assert_eq!(parse_serialised("#0f172a"), Some([15.0, 23.0, 42.0]));
    assert_eq!(
        parse_serialised("rgba(255, 0, 16, 0.5)"),
        Some([255.0, 0.0, 16.0])
    );
    assert_eq!(parse_serialised("rgb(1, 2, 3)"), Some([1.0, 2.0, 3.0]));
    assert_eq!(parse_serialised("oklch(0.5 0.1 290)"), None);
    assert_eq!(parse_serialised("#12345"), None);
}

#[test]
fn unset_roles_take_the_built_in_values_and_set_roles_win() {
    let defaults = FoldedColors::default().roles_css();
    assert_eq!(defaults.len(), 5);
    assert_eq!(defaults[0], "var(--kit-ground)");
    let custom = FoldedColors {
        accent: Some("var(--kit-id-1)".into()),
        ..FoldedColors::default()
    }
    .roles_css();
    assert_eq!(custom[4], "var(--kit-id-1)");
    assert_eq!(custom[1], defaults[1]);
}

#[test]
fn role_values_that_could_break_the_inline_style_are_replaced() {
    assert_eq!(
        role_css(Some("red; background: url(x)"), "var(--kit-ground)"),
        "var(--kit-ground)"
    );
    assert_eq!(
        role_css(Some("   "), "var(--kit-ground)"),
        "var(--kit-ground)"
    );
    assert_eq!(
        role_css(Some(" var(--kit-id-2) "), "var(--kit-ground)"),
        "var(--kit-id-2)"
    );
}
