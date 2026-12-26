use crate::common::{render, rule_body};
use dioxus::prelude::*;
use rv2_kit::screens::orchestrator_thread::{
    Attachment, Connection, Decision, DecisionOption, Delivery, OrchestratorThread, Part, RowState,
    ThreadMessage, ToolRow, UploadState, clock_text, count_words, group_seconds, is_away,
    option_for_key, pager_text, retry_seconds, reveal_prefix,
};

fn tool(id: &str, state: RowState) -> ToolRow {
    ToolRow {
        id: id.to_string(),
        entry_label: format!("Lookup {id}"),
        row_state: state,
        duration_ms: Some(300),
        error_text: None,
    }
}

fn running_thread() -> Vec<ThreadMessage> {
    vec![ThreadMessage::Agent {
        id: "a1".to_string(),
        name: "Orchestrator".to_string(),
        time_label: "09:05".to_string(),
        parts: vec![Part::Tools(vec![
            tool("t1", RowState::Running),
            tool("t2", RowState::Running),
            tool("t3", RowState::Running),
        ])],
        is_streaming: false,
        is_stopped: false,
    }]
}

fn finished_thread() -> Vec<ThreadMessage> {
    vec![
        ThreadMessage::User {
            id: "u1".to_string(),
            text: "Check renewals.".to_string(),
            delivery: Delivery::Sent,
        },
        ThreadMessage::Agent {
            id: "a1".to_string(),
            name: "Orchestrator".to_string(),
            time_label: "09:02".to_string(),
            parts: vec![Part::Tools(vec![
                tool("t1", RowState::Done),
                tool("t2", RowState::Done),
            ])],
            is_streaming: false,
            is_stopped: false,
        },
    ]
}

fn at_rest_app() -> Element {
    rsx! {
        OrchestratorThread {
            message_list: running_thread(),
            running_count: 9,
            needs_count: 5,
            approval_chip: Some("Needs approval".to_string()),
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

fn finished_app() -> Element {
    rsx! {
        OrchestratorThread {
            message_list: finished_thread(),
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

fn open_details_tag(html: &str) -> &str {
    let start = html.find("<details").expect("a tool group");
    let end = start + html[start..].find('>').expect("tag end");
    &html[start..end]
}

#[test]
fn parallel_group_at_rest_shows_three_running_rows_and_is_not_folded() {
    let html = render(at_rest_app);
    assert_eq!(html.matches("data-state=\"running\"").count(), 3);
    assert_eq!(html.matches("class=\"kit-ot__tool-row\"").count(), 3);
    assert!(open_details_tag(&html).contains("open"));
    assert!(html.contains("Running 3 tools in parallel"));
}

#[test]
fn finished_group_folds_to_one_summary_line_with_its_total_time() {
    let html = render(finished_app);
    assert!(!open_details_tag(&html).contains("open"));
    assert!(html.contains("Ran 2 tools"));
    assert!(html.contains("0.6s"));
}

#[test]
fn stop_control_sits_above_the_composer_only_while_a_tool_row_runs() {
    let running = render(at_rest_app);
    let stop = running
        .find("class=\"kit-ot__stop\"")
        .expect("stop while running");
    let composer = running.find("class=\"kit-ot__composer").expect("composer");
    assert!(stop < composer);
    assert!(running.contains(">Stop<"));

    let finished = render(finished_app);
    assert!(!finished.contains("kit-ot__stop\""));
}

#[test]
fn composer_has_plus_approval_chip_mic_and_send_and_no_text_buttons_for_attach_or_voice() {
    let html = render(at_rest_app);
    assert!(html.contains("placeholder=\"Message the orchestrator\""));
    assert!(html.contains("aria-label=\"Attach file\""));
    assert!(html.contains("Needs approval"));
    assert!(html.contains("aria-label=\"Voice note\""));
    assert!(html.contains("aria-label=\"Send\""));
    assert!(!html.contains(">Attach<"));
    assert!(!html.contains(">Voice<"));
}

#[test]
fn top_row_holds_two_dot_counts_and_no_title_dock_or_attachment_row_at_rest() {
    let html = render(at_rest_app);
    assert!(html.contains("9 running"));
    assert!(html.contains("5 waiting on you"));
    assert!(html.contains("kit-ot__dot kit-ot__dot--ok"));
    assert!(html.contains("kit-ot__dot kit-ot__dot--warn"));
    assert!(html.contains("aria-label=\"Toggle panel\""));
    assert!(!html.contains("kit-ot__title"));
    assert!(!html.contains("kit-ot__dock"));
    assert!(!html.contains("kit-ot__attachments"));
    assert!(!html.contains("kit-ot__jump"));
}

#[test]
fn thread_column_is_fifty_eight_percent_wide_and_centred() {
    let css = include_str!("../../assets/orchestrator-thread.css");
    let col = rule_body(css, ".kit-ot__col {");
    assert!(col.contains("width: 58%"));
    assert!(col.contains("margin-inline: auto"));
    assert!(css.contains("max-width: min(90%, 520px)"));
}

#[test]
fn away_card_appears_only_past_the_threshold() {
    let minute = 60_000u64;
    assert!(is_away(31 * minute, 0, 30));
    assert!(!is_away(29 * minute, 0, 30));
}

#[test]
fn option_keys_map_digits_to_options_in_range() {
    assert_eq!(option_for_key("2", 3), Some(1));
    assert_eq!(option_for_key("4", 3), None);
    assert_eq!(option_for_key("0", 3), None);
    assert_eq!(option_for_key("x", 3), None);
    assert_eq!(pager_text(0, 3), "1 of 3");
    assert_eq!(group_seconds(&[]), 0.0);
}

#[test]
fn orchestrator_empty_offers_a_new_chat() {
    let html = render(orchestrator_empty_app);
    assert!(html.contains("Start a chat"));
}

fn orchestrator_empty_app() -> Element {
    rsx! { OrchestratorThread { is_empty: true } }
}

#[test]
fn reconnect_countdown_rounds_up_and_stops_at_zero() {
    assert_eq!(retry_seconds(0, 12_000), 12);
    assert_eq!(retry_seconds(11_500, 12_000), 1);
    assert_eq!(retry_seconds(12_000, 12_000), 0);
    assert_eq!(retry_seconds(13_000, 12_000), 0);
}

fn reconnecting_app() -> Element {
    rsx! {
        OrchestratorThread {
            connection_state: Some(Connection::Reconnecting),
            retry_at_ms: Some(1_795_219_200_000 + 12_000),
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn reconnecting_banner_names_the_countdown() {
    let html = render(reconnecting_app);
    assert!(html.contains("Reconnecting…"));
    assert!(html.contains("retry in 12 s"));
}

#[test]
fn stream_reveal_moves_one_word_at_a_time() {
    let text = "a bc  d";
    assert_eq!(count_words(text), 3);
    assert_eq!(reveal_prefix(text, 0), "");
    assert_eq!(reveal_prefix(text, 1), "a ");
    assert_eq!(reveal_prefix(text, 2), "a bc  ");
    assert_eq!(reveal_prefix(text, 3), text);
    assert_eq!(reveal_prefix(text, 99), text);
}

#[test]
fn clock_text_is_minutes_and_two_digit_seconds() {
    assert_eq!(clock_text(192), "3:12");
    assert_eq!(clock_text(5), "0:05");
}

fn thread_messages() -> Vec<ThreadMessage> {
    vec![
        ThreadMessage::User {
            id: "u1".to_string(),
            text: "Draft the summary.".to_string(),
            delivery: Delivery::Failed,
        },
        ThreadMessage::Agent {
            id: "a1".to_string(),
            name: "Orchestrator".to_string(),
            time_label: "09:41".to_string(),
            parts: vec![Part::Text("one two three".to_string())],
            is_streaming: true,
            is_stopped: false,
        },
    ]
}

fn thread_decisions() -> Vec<Decision> {
    vec![Decision {
        id: "d1".to_string(),
        question_text: "Which tone should the summary use?".to_string(),
        task_name: "Q3 summary".to_string(),
        option_list: vec![
            DecisionOption {
                id: "o1".to_string(),
                entry_title: "Plain".to_string(),
                summary: None,
                is_recommended: true,
            },
            DecisionOption {
                id: "o2".to_string(),
                entry_title: "Formal".to_string(),
                summary: None,
                is_recommended: false,
            },
        ],
    }]
}

fn offline_app() -> Element {
    rsx! {
        OrchestratorThread {
            message_list: thread_messages(),
            connection_state: Some(Connection::Offline),
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn offline_connection_shows_the_banner() {
    let html = render(offline_app);
    assert!(html.contains("Offline. New messages wait until the connection returns."));
}

fn online_app() -> Element {
    rsx! {
        OrchestratorThread {
            message_list: thread_messages(),
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn no_banner_while_the_connection_is_up() {
    let html = render(online_app);
    assert!(!html.contains("kit-ot__banner"));
}

fn failed_and_streaming_app() -> Element {
    rsx! {
        OrchestratorThread {
            message_list: thread_messages(),
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn failed_message_offers_retry_and_a_streaming_answer_is_marked_busy() {
    let html = render(failed_and_streaming_app);
    assert!(html.contains("Not sent"));
    assert!(html.contains(">Retry<"));
    assert!(html.contains("data-streaming=\"true\""));
    assert!(html.contains("one two three"));
}

fn attachments_app() -> Element {
    rsx! {
        OrchestratorThread {
            attachment_list: vec![
                Attachment { id: "f1".to_string(), name: "brief.docx".to_string(), upload_state: UploadState::Done },
                Attachment { id: "f2".to_string(), name: "notes.pdf".to_string(), upload_state: UploadState::Failed },
                Attachment { id: "f3".to_string(), name: "data.csv".to_string(), upload_state: UploadState::Uploading(40) },
            ],
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn attachments_show_their_upload_state_and_failures_retry() {
    let html = render(attachments_app);
    assert!(html.contains("Attached"));
    assert!(html.contains("Upload failed"));
    assert!(html.contains("Uploading 40%"));
    assert!(html.contains("aria-label=\"Remove notes.pdf\""));
}

fn jump_app() -> Element {
    rsx! {
        OrchestratorThread {
            message_list: thread_messages(),
            new_below_count: 3,
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn jump_pill_names_the_new_count_and_the_end_key() {
    let html = render(jump_app);
    assert!(html.contains("aria-label=\"Jump to latest, 3 new lines. Press End to jump.\""));
}

fn away_app() -> Element {
    rsx! {
        OrchestratorThread {
            message_list: thread_messages(),
            last_seen_at: Some(0),
            away_after_minutes: 30,
            clock_ms: Some(31 * 60_000),
        }
    }
}

#[test]
fn away_card_shows_after_the_threshold() {
    let html = render(away_app);
    assert!(html.contains("While you were away"));
}

fn decision_app() -> Element {
    rsx! {
        OrchestratorThread {
            message_list: thread_messages(),
            decision_queue: thread_decisions(),
            clock_ms: Some(1_795_219_200_000),
        }
    }
}

#[test]
fn docked_decision_puts_one_option_in_the_tab_order_and_names_the_recommended_one() {
    let html = render(decision_app);
    assert!(html.contains("tabindex=\"0\""));
    assert!(html.contains("tabindex=\"-1\""));
    assert!(html.contains("Recommended"));
    assert!(!html.contains("Recording voice note"));
}
