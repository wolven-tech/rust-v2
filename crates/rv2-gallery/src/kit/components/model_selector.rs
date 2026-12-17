use crate::kit::Item;
use dioxus::prelude::*;

fn model_demo_options() -> Vec<rv2_kit::components::model_selector::ModelOption> {
    use rv2_kit::components::model_selector::ModelOption;
    let rated =
        |id: &str, name: &str, note: &str, ranks: [u8; 3], seconds: f64, price: f64| ModelOption {
            option_note: Some(note.into()),
            speed_rank: Some(ranks[0]),
            quality_rank: Some(ranks[1]),
            cost_rank: Some(ranks[2]),
            first_token_time: Some(seconds),
            price_per_million: Some(price),
            ..ModelOption::new(id, name)
        };
    vec![
        rated("fast", "Model Fast", "Quick replies", [5, 2, 2], 0.6, 0.5),
        rated(
            "deep",
            "Model Deep",
            "Careful reasoning",
            [2, 5, 4],
            1.9,
            15.0,
        ),
        rated("long", "Model Long", "Long documents", [1, 4, 5], 3.1, 30.0),
        ModelOption {
            option_note: Some("Routes each message".into()),
            ..ModelOption::new("auto", "Model Auto")
        },
    ]
}

#[component]
pub fn ModelSelectorDemo() -> Element {
    use rv2_kit::components::model_selector::{MenuSide, ModelSelector, ThinkingEffort};
    let mut last = use_signal(String::new);
    let mut model = use_signal(|| Some("deep".to_string()));
    let mut thinking = use_signal(|| true);
    let mut web_search = use_signal(|| false);
    let mut effort = use_signal(|| ThinkingEffort::Medium);
    rsx! {
        Item { slug: "model-selector", name: "ModelSelector",
            ModelSelector {
                model_options: model_demo_options(),
                selected_model_id: model(),
                on_model_change: move |id: String| {
                    last.set(format!("model {id}"));
                    model.set(Some(id));
                },
                thinking_on: Some(thinking()),
                on_thinking_change: move |on: bool| {
                    last.set(format!("thinking {on}"));
                    thinking.set(on);
                },
                web_search_on: Some(web_search()),
                on_web_search_change: move |on: bool| {
                    last.set(format!("web search {on}"));
                    web_search.set(on);
                },
                thinking_effort: Some(effort()),
                on_effort_change: move |e: ThinkingEffort| {
                    last.set(format!("effort {e:?}"));
                    effort.set(e);
                },
            }
            div { class: "gl-out", "data-out": "model-selector", "{last()}" }
            div { class: "gl-open-demo", style: "min-height: 640px;",
                div { style: "display: flex; flex-direction: column; justify-content: space-between; gap: var(--kit-space-3); min-height: 600px; padding: var(--kit-space-3); border: 1px solid var(--kit-rule-soft); border-radius: var(--kit-radius-card); background: var(--kit-surface); box-sizing: border-box;",
                    p { style: "margin: 0; color: var(--kit-ink-muted); font-size: var(--kit-text-lg);", "Ask a follow-up about the renewal terms" }
                    div { style: "display: flex; align-items: center;",
                        ModelSelector {
                            model_options: model_demo_options(),
                            selected_model_id: Some("deep".to_string()),
                            initial_highlight: Some("fast".to_string()),
                            initial_open: true,
                            menu_side: MenuSide::Top,
                            thinking_on: Some(true),
                            web_search_on: Some(false),
                            thinking_effort: Some(ThinkingEffort::Medium),
                        }
                    }
                }
            }
        }
    }
}
