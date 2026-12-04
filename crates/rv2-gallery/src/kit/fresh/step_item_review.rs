use dioxus::prelude::*;

use rv2_kit::screens::step_item_review::{
    Activity, Field, Item, Output, Step, StepItemReview, StepStatus,
};

fn output(body: &str, size: &str, flag: Option<&str>) -> Output {
    Output {
        body: body.into(),
        size_label: size.into(),
        flag: flag.map(String::from),
    }
}

fn previous(body: &str, size: &str) -> Option<Output> {
    Some(output(body, size, None))
}

fn post(key: &str, title: &str, body: &str, size: &str, flag: Option<&str>) -> Item {
    Item {
        key: key.into(),
        title: title.into(),
        size_label: Some(size.into()),
        flag: flag.map(String::from),
        input: vec![Field {
            name: "topic".into(),
            value: title.into(),
        }],
        output: output(body, size, None),
        previous_output: previous("Last week's version of this post, kept short", "44 words"),
    }
}

fn act(
    label: &str,
    ms: u64,
    source: Option<&str>,
    note: Option<&str>,
    why: Option<&str>,
) -> Activity {
    Activity {
        label: label.into(),
        duration_ms: ms,
        source: source.map(String::from),
        note: note.map(String::from),
        why: why.map(String::from),
    }
}

fn demo_steps() -> Vec<Step> {
    let write = vec![
        post(
            "coffee",
            "Brewing at home: 3 mistakes",
            "Most home brews go wrong at the grind. Fix the grind first, then the water.",
            "212 characters",
            None,
        ),
        post(
            "roaster",
            "Meet the roaster",
            "We spent a morning with the team that roasts our house blend.",
            "188 characters",
            None,
        ),
        post(
            "gifts",
            "Holiday gift guide",
            "Four gift ideas for four budgets, from a dripper under twenty to a month of beans.",
            "412 characters",
            Some("Over the 280-character limit for this channel"),
        ),
    ];
    let write_activity = vec![
        act(
            "Looking at past posts",
            640,
            Some("Last 12 posts"),
            None,
            None,
        ),
        act(
            "Reading the brand voice",
            920,
            Some("Voice guide v3"),
            None,
            None,
        ),
        act(
            "Planning",
            2_750,
            None,
            Some("Four budget bands"),
            Some("Four bands fit the channel's length limit only if each gets one line."),
        ),
        act("Writing", 4_380, None, Some("Second draft"), None),
    ];
    vec![
        Step {
            key: "monday".into(),
            label: "Every Monday".into(),
            status: StepStatus::Done,
            items: vec![],
            model_tag: None,
            activity: vec![act("Starting the run", 120, None, None, None)],
        },
        Step {
            key: "ideas".into(),
            label: "Read ideas".into(),
            status: StepStatus::Done,
            items: vec![post(
                "idea-1",
                "Idea sheet",
                "Eight ideas, three kept.",
                "3 ideas",
                None,
            )],
            model_tag: Some("model A".into()),
            activity: vec![act(
                "Reading the idea sheet",
                410,
                Some("Ideas tab"),
                None,
                None,
            )],
        },
        Step {
            key: "write".into(),
            label: "Write post".into(),
            status: StepStatus::NeedsFix,
            items: write,
            model_tag: Some("model B".into()),
            activity: write_activity,
        },
        Step {
            key: "check".into(),
            label: "Check post".into(),
            status: StepStatus::NeedsFix,
            items: vec![post(
                "gifts-check",
                "Holiday gift guide",
                "Length and tone check",
                "1 check",
                Some("Length check failed"),
            )],
            model_tag: Some("model C".into()),
            activity: vec![act("Counting characters", 180, None, None, None)],
        },
        Step {
            key: "save".into(),
            label: "Save to sheet".into(),
            status: StepStatus::Done,
            items: vec![post(
                "row-1",
                "Sheet row",
                "Saved as row 1285",
                "1 row",
                None,
            )],
            model_tag: None,
            activity: vec![act(
                "Appending the row",
                860,
                Some("Posts sheet"),
                None,
                None,
            )],
        },
    ]
}

#[component]
pub fn StepItemReviewDemo() -> Element {
    let mut last = use_signal(String::new);
    let mut answer = use_signal(|| None::<String>);
    let mut loading = use_signal(|| false);
    let mut empty = use_signal(|| false);

    rsx! {
        div { class: "kit-demo-stack", style: "display: flex; flex-direction: column; gap: 12px;",
            div { style: "display: flex; gap: 8px; flex-wrap: wrap;",
                button { r#type: "button", onclick: move |_| { loading.set(!loading()); }, "Toggle loading" }
                button { r#type: "button", onclick: move |_| { empty.set(!empty()); }, "Toggle not-yet-run" }
            }
            StepItemReview {
                run_title: "Weekly content posts",
                run_stamp: "Run 1284 · started Monday, 08:10",
                run_number: 1284u32,
                steps: demo_steps(),
                default_step: Some("write".to_string()),
                loading: loading(),
                empty: empty(),
                workspace: "Harbour Coffee",
                account_name: "Ines Varga",
                answer: answer(),
                on_rerun: move |(step, item, _note): (String, Option<String>, Option<String>)| {
                    let scope = item.unwrap_or_else(|| "every item".to_string());
                    last.set(format!("Re-run {step}: {scope}"));
                },
                on_ask: move |(step, item, question): (String, String, String)| {
                    last.set(format!("Asked {step}/{item}: {question}"));
                    answer.set(Some(
                        "The price bands fit the limit once each one gets a single line, so the draft keeps all four."
                            .to_string(),
                    ));
                },
                on_navigate: move |label: String| {
                    last.set(format!("Navigate: {label}"));
                },
            }
            p { style: "font-size: 12px; color: var(--kit-ink-muted);", "{last}" }
        }
    }
}
