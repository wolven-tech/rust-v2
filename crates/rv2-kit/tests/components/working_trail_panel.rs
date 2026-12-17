use crate::common::{count, render};
use dioxus::prelude::*;
use rv2_kit::components::working_trail_panel::{
    TrailSource, TrailStep, WorkingTrailPanel, elapsed_label, rail_start, visible_source_count,
};

#[test]
fn working_trail_at_rest_is_working_with_no_completion_row() {
    fn app() -> Element {
        rsx! {
            WorkingTrailPanel {
                trail_steps: vec![TrailStep::Thinking { text: "Thinking about it.".into() }],
                auto_finish: false,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("kit-trail__status\">Working<"));
    assert_eq!(count(&html, "class=\"kit-trail__done\""), 0);
}

#[test]
fn working_trail_at_rest_marks_the_active_step_and_only_offers_the_header_and_more_controls() {
    fn app() -> Element {
        rsx! {
            WorkingTrailPanel {
                trail_steps: vec![
                    TrailStep::Thinking { text: "Reading the question.".into() },
                    TrailStep::Search {
                        query_label: "pricing changes".into(),
                        sources: vec![
                            TrailSource { source_label: "Pricing page".into(), source_href: None, source_mark: None },
                            TrailSource { source_label: "Changelog".into(), source_href: None, source_mark: None },
                        ],
                        hidden_source_count: 1,
                    },
                    TrailStep::Thinking { text: "Comparing tiers.".into() },
                    TrailStep::Thinking { text: "Summarising changes.".into() },
                ],
                step_pause: 0,
                auto_finish: false,
            }
        }
    }
    let html = render(app);
    assert!(html.contains("kit-trail__status\">Working<"));
    assert_eq!(count(&html, "class=\"kit-trail__step is-active\""), 1);
    assert_eq!(count(&html, "class=\"kit-trail__done\""), 0);
    assert_eq!(count(&html, "<input"), 0);
    assert_eq!(count(&html, "<button"), 2);
    assert!(html.contains("1 more source"));
}

#[test]
fn working_trail_with_five_steps_folds_all_but_the_active_step_and_three_before_it() {
    fn app() -> Element {
        rsx! {
            WorkingTrailPanel {
                trail_steps: (1..=5)
                    .map(|n| TrailStep::Thinking { text: format!("Thought {n}") })
                    .collect::<Vec<_>>(),
                step_pause: 0,
                auto_finish: false,
            }
        }
    }
    let html = render(app);
    assert_eq!(count(&html, "class=\"kit-trail__node\""), 4);
    assert!(!html.contains("Thought 1<"));
    assert!(html.contains("Thought 2<"));
    assert!(html.contains("Thought 5<"));
    assert!(html.contains("Show 1 earlier step"));
}

#[test]
fn rail_start_keeps_four_steps_until_earlier_steps_are_unfolded() {
    assert_eq!(rail_start(4, false), 0);
    assert_eq!(rail_start(5, false), 1);
    assert_eq!(rail_start(9, false), 5);
    assert_eq!(rail_start(9, true), 0);
}

fn trail_app() -> Element {
    use rv2_kit::components::working_trail_panel::{TrailSource, TrailStep, WorkingTrailPanel};
    let sources = (1..=4)
        .map(|n| TrailSource {
            source_label: format!("site{n}.example"),
            source_href: None,
            source_mark: None,
        })
        .collect();
    let steps = vec![
        TrailStep::Search {
            query_label: "Pricing change".into(),
            sources,
            hidden_source_count: 1,
        },
        TrailStep::Thinking {
            text: "Compare the two plans".into(),
        },
    ];
    rsx! {
        WorkingTrailPanel { trail_steps: steps, step_pause: 0 }
    }
}

#[test]
fn trail_more_control_sits_in_the_chip_flow_and_names_the_hidden_count() {
    let html = render(trail_app);
    let flow = html.find("kit-trail__flow").expect("flow");
    let more = html.find("1 more source").expect("more control");
    assert!(flow < more);
    assert!(html.contains("Compare the two plans"));
}

#[test]
fn trail_text_wraps_at_word_boundaries_on_phone_and_its_rail_is_edged_in_dark() {
    let css = include_str!("../../assets/working-trail-panel.css");
    assert!(css.contains(".kit-trail__text, .kit-trail__query { overflow-wrap: break-word; }"));
    assert!(css.contains("[data-theme=\"dark\"] .kit-trail,"));
    assert!(css.contains("--kit-trail-edge: color-mix"));
}

#[test]
fn elapsed_label_and_source_reveal_count() {
    assert_eq!(elapsed_label(7_000), "0:07");
    assert_eq!(visible_source_count(5, 2, false), 3);
    assert_eq!(visible_source_count(5, 2, true), 5);
}

#[test]
fn trail_renders_thinking_steps_and_timer() {
    fn app() -> Element {
        rsx! { WorkingTrailPanel { trail_steps: vec![TrailStep::Thinking { text: "Checking".into() }], step_pause: 0 } }
    }
    let html = render(app);
    assert!(html.contains("0:00"));
    assert!(html.contains("aria-expanded=\"true\""));
}
