use dioxus::prelude::*;
use rv2_kit::blocks::single_agent_dashboard::{
    Endpoint, HourLatency, Interval, LatencyRange, ModelOption, RunTransit, RunWindow,
    ScheduledRun, SingleAgentDashboard, StateTotal, TimeRole, TimeSplit, TimeState, TokenBudget,
    TokenRun, ToolActivity, ToolDef, utc_clock,
};

use crate::kit::blocks::MIN;

const HOUR: u64 = 60 * MIN;

/// Midnight UTC of the demo day.
const DAY_START: u64 = 19_000 * 24 * HOUR;

/// The demo clock starts at 08:00.
const CLOCK_START: u64 = DAY_START + 8 * HOUR;

fn tool_activity(open: EventHandler<()>) -> ToolActivity {
    const TOOLS: [&str; 5] = [
        "Search",
        "Fetch page",
        "Write note",
        "Run checks",
        "Open ticket",
    ];
    let counts: Vec<Vec<u32>> = (0..14_usize)
        .map(|d| {
            (0..TOOLS.len())
                .map(|t| ((d * 7 + t * 13) % 23 + 14) as u32)
                .collect()
        })
        .collect();
    let window_total: u64 = counts.iter().flatten().map(|c| u64::from(*c)).sum();
    let today_total: u64 = counts
        .last()
        .map_or(0, |row| row.iter().map(|c| u64::from(*c)).sum());
    ToolActivity {
        days: (1..=14).map(|d| format!("Day {d}")).collect(),
        tools: TOOLS
            .iter()
            .enumerate()
            .map(|(i, label)| ToolDef {
                id: format!("tool-{i}"),
                label: label.to_string(),
            })
            .collect(),
        counts,
        today_total,
        window_total,
        window_label: "14 days".into(),
        open_href: None,
        on_open: Some(open),
    }
}

fn time_split(open: EventHandler<()>) -> TimeSplit {
    let names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let states = vec![
        TimeState {
            id: "working".into(),
            label: "Working".into(),
            role: TimeRole::Working,
        },
        TimeState {
            id: "tool".into(),
            label: "Tool calls".into(),
            role: TimeRole::Tool,
        },
        TimeState {
            id: "waiting".into(),
            label: "Waiting on a person".into(),
            role: TimeRole::Waiting,
        },
        TimeState {
            id: "idle".into(),
            label: "Idle".into(),
            role: TimeRole::Idle,
        },
    ];
    let busy = 4 * HOUR + 80 * MIN + 2 * HOUR;
    let durations: Vec<Vec<u64>> = (0..names.len() as u64)
        .map(|d| {
            let wobble = (d % 3) * 10 * MIN;
            vec![
                4 * HOUR + wobble,
                80 * MIN,
                2 * HOUR,
                8 * HOUR - busy - wobble,
            ]
        })
        .collect();
    let per_state: Vec<u64> = (0..states.len())
        .map(|s| durations.iter().map(|row| row[s]).sum())
        .collect();
    let total: u64 = per_state.iter().sum();
    let totals = per_state
        .iter()
        .map(|ms| StateTotal {
            ms: *ms,
            share: *ms as f64 / total as f64,
        })
        .collect();
    TimeSplit {
        days: names.iter().map(|d| d.to_string()).collect(),
        states,
        durations,
        totals,
        total,
        on_open: Some(open),
    }
}

fn token_budget(open: EventHandler<()>) -> TokenBudget {
    const TOKENS: [u64; 12] = [
        90_000, 140_000, 210_000, 180_000, 260_000, 120_000, 95_000, 310_000, 150_000, 175_000,
        220_000, 130_000,
    ];
    let models = [
        ("alpha", "Model Alpha"),
        ("beta", "Model Beta"),
        ("gamma", "Model Gamma"),
        ("delta", "Model Delta"),
    ];
    let runs = TOKENS
        .iter()
        .enumerate()
        .map(|(i, tokens)| TokenRun {
            id: format!("run-{}", i + 1),
            tokens: *tokens,
            model_id: models[i % models.len()].0.into(),
        })
        .collect();
    TokenBudget {
        runs,
        limit: 250_000,
        average: TOKENS.iter().sum::<u64>() / TOKENS.len() as u64,
        models: models
            .iter()
            .map(|(id, label)| ModelOption {
                id: id.to_string(),
                label: label.to_string(),
            })
            .collect(),
        on_open: Some(open),
    }
}

fn latency(open: EventHandler<()>) -> LatencyRange {
    const MEDIANS: [f64; 17] = [
        1.2, 1.4, 1.1, 1.3, 1.6, 1.8, 2.1, 2.4, 2.0, 1.9, 1.7, 1.5, 1.6, 1.8, 2.2, 1.9, 1.4,
    ];
    LatencyRange {
        hours: (6..=22)
            .zip(MEDIANS)
            .map(|(hour, median)| HourLatency {
                label: format!("{hour:02}"),
                median_s: median,
                low_s: (median - 0.5).max(0.3),
                high_s: median + 0.8,
            })
            .collect(),
        current_s: 2.0,
        stable_low_s: 0.7,
        stable_high_s: 2.0,
        on_open: Some(open),
    }
}

fn transit(open: EventHandler<()>, clock_ms: u64) -> RunTransit {
    RunTransit {
        from: Endpoint {
            name: "Legacy store".into(),
            system: "Postgres".into(),
            site: Some("eu-west-1".into()),
        },
        to: Endpoint {
            name: "Primary store".into(),
            system: "Supabase".into(),
            site: Some("eu-central-1".into()),
        },
        job_label: "Customer records move".into(),
        progress: Some(0.42),
        eta_ms: Some(15 * MIN),
        started_at_ms: clock_ms - 2 * MIN,
        on_open: Some(open),
    }
}

fn run_window(start_ms: u64, open: EventHandler<()>, on_move: EventHandler<u64>) -> RunWindow {
    RunWindow {
        day_span: (DAY_START + 8 * HOUR, DAY_START + 12 * HOUR),
        allowed: vec![Interval {
            start_ms: DAY_START + 8 * HOUR,
            end_ms: DAY_START + 11 * HOUR + 30 * MIN,
        }],
        next_run: Some(ScheduledRun {
            job_label: "Reindex search".into(),
            starts_at_ms: start_ms,
            duration_ms: HOUR,
        }),
        running_now: None,
        on_move: Some(on_move),
        on_open: Some(open),
    }
}

#[component]
pub fn SingleAgentDashboardDemo() -> Element {
    let mut clock = use_signal(|| CLOCK_START);
    let mut run_start = use_signal(|| CLOCK_START + 17 * MIN);
    let mut show_latency = use_signal(|| true);
    let mut last = use_signal(String::new);
    let now = clock();
    let open = move |label: &'static str| {
        EventHandler::new(move |_: ()| last.set(format!("Open {label}")))
    };
    rsx! {
        div { class: "gl-row",
            button {
                r#type: "button",
                onclick: move |_| clock.set(clock() + MIN),
                "Advance clock one minute"
            }
            button {
                r#type: "button",
                onclick: move |_| show_latency.set(!show_latency()),
                "Toggle latency card"
            }
        }
        SingleAgentDashboard {
            heading: Some("Triage Agent".to_string()),
            subheading: Some("This week".to_string()),
            clock_ms: now,
            tool_activity: tool_activity(open("tool calls")),
            time_split: time_split(open("time split")),
            token_budget: token_budget(open("token budget")),
            latency_range: show_latency().then(|| latency(open("latency"))),
            run_transit: transit(open("run transit"), now),
            run_window: run_window(
                run_start(),
                open("run window"),
                EventHandler::new(move |to: u64| {
                    run_start.set(to);
                    last.set(format!("Moved run to {}", utc_clock(to)));
                }),
            ),
        }
        div { class: "gl-out", "data-out": "single-agent-dashboard", "{last()}" }
    }
}
