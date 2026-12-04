use dioxus::prelude::*;
use rv2_kit::motion::tidal_wash_backdrop::{
    BLOBS, FRAME_INTERVAL_MS, LOOP_SECONDS, Spot, TidalWashBackdrop, TidePalette, fade_stops,
    field_frame, loop_seconds, palette_style, regulate, safe_color, unit,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn warm_palette() -> TidePalette {
    TidePalette {
        paper: "#fdf6ec".into(),
        light: "#ffd6a5".into(),
        mid: "#fb8b24".into(),
        deep: "#9a3412".into(),
        accent: "#e85d04".into(),
    }
}

#[test]
fn loop_seconds_treats_zero_negative_and_non_finite_as_still() {
    assert_eq!(loop_seconds(0.0), 0.0);
    assert_eq!(loop_seconds(-4.0), 0.0);
    assert_eq!(loop_seconds(f64::NAN), 0.0);
    assert_eq!(loop_seconds(f64::INFINITY), 0.0);
    assert_eq!(loop_seconds(90.0), 90.0);
}

#[test]
fn unit_clamps_strength_and_fade_into_range() {
    assert_eq!(unit(1.7), 1.0);
    assert_eq!(unit(-0.2), 0.0);
    assert_eq!(unit(f64::NAN), 0.0);
    assert_eq!(unit(0.75), 0.75);
}

#[test]
fn default_loop_length_and_frame_cap_are_contract_values() {
    assert_eq!(LOOP_SECONDS, 36.0);
    assert!((40.0..=45.0).contains(&FRAME_INTERVAL_MS));
    assert_eq!(BLOBS.len(), 4);
}

#[test]
fn zero_fade_leaves_no_paper_at_the_top_edge() {
    let (solid, reach) = fade_stops(0.0);
    assert_eq!(solid, 0.0);
    assert!(reach > solid);
}

#[test]
fn full_fade_keeps_paper_solid_across_the_top_third_into_the_band() {
    let (solid, reach) = fade_stops(1.0);
    assert!(solid < reach && reach <= 1.0);
    assert!(
        reach > 1.0 / 3.0,
        "the top third must still sit inside the fade band"
    );
}

#[test]
fn the_loop_closes_at_its_wrap_point() {
    let start = field_frame(0.0);
    let end = field_frame(1.0);
    for (a, b) in start.iter().zip(end.iter()) {
        assert!((a.x - b.x).abs() < 1e-9, "x seam: {} vs {}", a.x, b.x);
        assert!((a.y - b.y).abs() < 1e-9, "y seam: {} vs {}", a.y, b.y);
    }
}

#[test]
fn successive_frames_differ_while_the_loop_plays() {
    assert_ne!(field_frame(0.1), field_frame(0.2));
}

#[test]
fn regulator_moves_the_centroid_halfway_to_its_target() {
    let mut spots = [Spot {
        slot: 1,
        x: 0.9,
        y: 0.6,
        radius: 0.5,
    }; 2];
    regulate(&mut spots);
    let mean_x = (spots[0].x + spots[1].x) / 2.0;
    assert!((mean_x - 0.7).abs() < 1e-9, "mean_x {mean_x}");
    assert!((spots[0].y - 0.6).abs() < 1e-9);
}

#[test]
fn colour_does_not_gather_in_one_corner_over_the_loop() {
    for step in 0..=20 {
        let frame = field_frame(f64::from(step) / 20.0);
        let mean_x = frame.iter().map(|s| s.x).sum::<f64>() / frame.len() as f64;
        assert!(
            (0.3..=0.7).contains(&mean_x),
            "step {step}: mean_x {mean_x}"
        );
    }
}

#[test]
fn safe_color_accepts_plain_colour_syntax_only() {
    assert_eq!(safe_color("#f8fafc"), Some("#f8fafc".to_string()));
    assert_eq!(
        safe_color("oklch(60% 0.1 200 / 0.5)"),
        Some("oklch(60% 0.1 200 / 0.5)".to_string())
    );
    assert_eq!(safe_color("red;}body{"), None);
    assert_eq!(safe_color("url(x.png)"), None);
    assert_eq!(safe_color("   "), None);
}

#[test]
fn no_palette_writes_no_overrides_and_a_full_palette_writes_all_five() {
    assert_eq!(palette_style(None), "");
    let style = palette_style(Some(&warm_palette()));
    for slot in ["paper", "light", "mid", "deep", "accent"] {
        assert!(
            style.contains(&format!("--kit-tide-{slot}: ")),
            "{slot} missing"
        );
    }
    assert!(style.contains("--kit-tide-paper: #fdf6ec;"));
}

#[test]
fn an_invalid_palette_entry_leaves_its_slot_on_the_theme_default() {
    let mut palette = warm_palette();
    palette.mid = "red;}body{".into();
    let style = palette_style(Some(&palette));
    assert!(!style.contains("--kit-tide-mid"));
    assert!(style.contains("--kit-tide-deep: #9a3412;"));
}

fn default_app() -> Element {
    rsx! {
        TidalWashBackdrop {
            h2 { "Hero headline" }
        }
    }
}

fn still_app() -> Element {
    rsx! {
        TidalWashBackdrop {
            cycle_seconds: 0.0,
            p { "Still hero" }
        }
    }
}

fn palette_app() -> Element {
    rsx! {
        TidalWashBackdrop {
            palette: Some(warm_palette()),
            fade: 0.0,
            p { "Warm example" }
        }
    }
}

fn hostile_palette_app() -> Element {
    let palette = TidePalette {
        paper: "x;}</style><script>".into(),
        ..warm_palette()
    };
    rsx! {
        TidalWashBackdrop {
            palette: Some(palette),
            p { "Hostile" }
        }
    }
}

fn styled_app() -> Element {
    rsx! {
        TidalWashBackdrop {
            class: "hero-wash",
            style: "border-radius: 16px;",
            p { "Styled" }
        }
    }
}

#[test]
fn default_field_is_a_hidden_canvas_under_the_content() {
    let html = render(default_app);
    assert!(html.contains("kit-tide__canvas"));
    assert!(html.contains("data-cycle=\"36\""));
    assert!(html.contains("data-fade=\"1\""));
    assert!(html.contains("data-strength=\"0.75\""));
    let backdrop = html.find("kit-tide__backdrop").expect("backdrop rendered");
    let content = html.find("kit-tide__content").expect("content rendered");
    let headline = html.find("Hero headline").expect("children rendered");
    assert!(backdrop < content && content < headline);
}

#[test]
fn the_field_is_hidden_from_assistive_tech_and_children_are_not() {
    let html = render(default_app);
    let backdrop = html.find("kit-tide__backdrop").expect("backdrop rendered");
    let content = html.find("kit-tide__content").expect("content rendered");
    assert!(html[backdrop..content].contains("aria-hidden=\"true\""));
    assert!(!html[content..].contains("aria-hidden=\"true\""));
}

#[test]
fn zero_cycle_renders_a_still_field_with_its_loop_length_zero() {
    let html = render(still_app);
    assert!(html.contains("data-cycle=\"0\""));
    assert!(html.contains("Still hero"));
}

#[test]
fn a_host_palette_reaches_the_root_as_inline_overrides() {
    let html = render(palette_app);
    assert!(html.contains("--kit-tide-paper: #fdf6ec;"));
    assert!(html.contains("--kit-tide-accent: #e85d04;"));
    assert!(html.contains("data-fade=\"0\""));
}

#[test]
fn hostile_palette_text_never_reaches_the_markup() {
    let html = render(hostile_palette_app);
    assert!(!html.contains("--kit-tide-paper"));
    assert!(!html.contains("<script>"));
    assert!(html.contains("Hostile"));
}

#[test]
fn class_and_style_land_on_the_root_beside_the_field_classes() {
    let html = render(styled_app);
    assert!(html.contains("kit-tide hero-wash"));
    assert!(html.contains("border-radius: 16px;"));
}
