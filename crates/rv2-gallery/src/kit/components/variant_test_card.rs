use crate::kit::Item;
use dioxus::prelude::*;

#[component]
pub fn VariantTestCardDemo() -> Element {
    use rv2_kit::components::series_trend_chart::SeriesTone;
    use rv2_kit::components::variant_test_card::{
        ActionLabel, Arm, Metric, ResultAction, Reveal, StatusChip, VariantTestCard,
    };
    use std::collections::BTreeMap;
    let mut last = use_signal(String::new);
    let mut choice = use_signal(|| None::<String>);
    let arm = |id: &str,
               letter: char,
               name: &str,
               control: bool,
               rate: f64,
               revenue: f64,
               refunds: f64| Arm {
        arm_id: id.into(),
        arm_letter: letter,
        arm_name: name.into(),
        readings: BTreeMap::from([
            ("conversion".to_string(), rate),
            ("revenue".to_string(), revenue),
            ("refunds".to_string(), refunds),
        ]),
        is_control: control,
        sample_size: Some(1_200),
        confidence: BTreeMap::from([("conversion".to_string(), 0.93)]),
        badge_tone: Some(SeriesTone::Ok),
    };
    rsx! {
        Item { slug: "variant-test-card", name: "VariantTestCard",
            VariantTestCard {
                test_name: "Pricing page copy",
                arms: vec![
                    arm("a", 'A', "Current copy", true, 0.042, 4.10, 2.4),
                    arm("b", 'B', "Short copy", false, 0.051, 4.85, 2.1),
                    arm("c", 'C', "Benefit-led copy", false, 0.047, 4.40, 2.9),
                ],
                metric_options: vec![
                    Metric { metric_id: "conversion".into(), metric_label: "Conversion".into(), format: Some(|v| format!("{:.1}%", v * 100.0)), lower_wins: false },
                    Metric { metric_id: "revenue".into(), metric_label: "Revenue".into(), format: Some(|v| format!("${v:.2}")), lower_wins: false },
                    Metric { metric_id: "refunds".into(), metric_label: "Refund rate".into(), format: Some(|v| format!("{v:.1}%")), lower_wins: true },
                ],
                starting_metric: Some("conversion".to_string()),
                chosen_arm: Some(choice()),
                on_choose: move |c: Option<String>| {
                    last.set(format!("choose {c:?}"));
                    choice.set(c);
                },
                status_chip: Some(StatusChip { chip_text: "Significant".into(), chip_tone: SeriesTone::Ok }),
                status_aside: Some("Day 9 of 14, 93% confidence".to_string()),
                result_action: Some(ResultAction { action_text: ActionLabel::Static("Ship winner".into()), on_run: EventHandler::new(move |a: Arm| last.set(format!("ship {}", a.arm_id))) }),
                reveal: Reveal::Tap,
                starting_open: true,
            }
            div { class: "gl-out", "data-out": "variant-test-card", "{last()}" }
        }
    }
}
