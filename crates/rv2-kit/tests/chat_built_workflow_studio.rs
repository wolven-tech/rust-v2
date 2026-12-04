//! Chat-built workflow studio: the structure of each state the screen names, rendered without a browser, and the
//! pure rules behind the canvas, the logs and the composer. Motion, focus and pane drags are checked in the gallery.

use dioxus::prelude::*;
use rv2_kit::screens::chat_built_workflow_studio::{
    Chat, ChatBuiltWorkflowStudio, ChatMessage, ChatState, Dir, Edge, Group, GroupTone, LogRow,
    MessageBody, Pane, Question, QuestionAction, Run, RunMode, RunState, Sheet, SlashCommand,
    Speaker, Step, StepResult, StepState, Table, View, Workflow, WorkflowStatus, card_visible,
    centred_pan, commands_for, count_words, default_selected, filter_chats, fit_zoom,
    format_duration_default, group_heads, key_target, layout_cells, log_heads, nearest_step,
    origin_of, resize_value, run_summary, step_name, world_size, zoom_by,
};

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn count_of(html: &str, needle: &str) -> usize {
    html.matches(needle).count()
}

/// Whether the logs row titled `title` reads pressed. A plain text search would land on the canvas card with the
/// same title, which is drawn before the logs.
fn log_row_pressed(html: &str, title: &str) -> bool {
    html.split("class=\"kit-wbs__log-row\"").skip(1).any(|row| {
        let row = row.split("</button>").next().unwrap_or_default();
        row.contains(title) && row.contains("aria-pressed=\"true\"")
    })
}

fn table(columns: &[&str], rows: &[&[&str]]) -> Table {
    Table {
        columns: columns.iter().map(|c| c.to_string()).collect(),
        rows: rows
            .iter()
            .map(|row| row.iter().map(|cell| cell.to_string()).collect())
            .collect(),
    }
}

#[allow(clippy::too_many_arguments)]
fn step(
    key: &str,
    title: &str,
    kind: &str,
    provider: &str,
    state: StepState,
    items: (u32, u32),
    duration_ms: Option<u64>,
    summary: &str,
) -> Step {
    Step {
        step_key: key.into(),
        title: title.into(),
        kind: kind.into(),
        provider: provider.into(),
        icon: "•".into(),
        state,
        items_in: items.0,
        items_out: items.1,
        duration_ms,
        summary: summary.into(),
        ..Step::default()
    }
}

fn sample_steps() -> Vec<Step> {
    let mut pull = step(
        "pull",
        "Pull pitches",
        "Read",
        "Sheets",
        StepState::Done,
        (0, 6),
        Some(640),
        "Read 6 pitches",
    );
    pull.source = Some("Story pitches".into());
    pull.output_rows = table(
        &["pitch", "headline", "status", "send_date"],
        &[&["Harbour rents", "", "Open", ""]],
    );
    let mut blurb = step(
        "blurb",
        "Write blurb",
        "Draft",
        "AI model",
        StepState::Done,
        (6, 4),
        Some(3_900),
        "One blurb per pitch",
    );
    blurb.input_rows = table(&["pitch", "headline"], &[&["Harbour rents", "Rents up"]]);
    let ask = step(
        "ask",
        "Ask for a headline",
        "Draft",
        "Email",
        StepState::Done,
        (2, 2),
        Some(1_200),
        "Asked for 2 headlines",
    );
    let length = step(
        "length",
        "Length check",
        "Check",
        "Code",
        StepState::Done,
        (4, 3),
        Some(210),
        "3 passed, 1 failed",
    );
    let queue = step(
        "queue",
        "Write to send list",
        "Queue",
        "Sheets",
        StepState::Done,
        (3, 3),
        Some(1_100),
        "Set status and send date",
    );
    let mut flag = step(
        "flag",
        "Flag for editor",
        "Check",
        "Chat",
        StepState::Skipped,
        (0, 0),
        None,
        "",
    );
    flag.skip_reason = Some("no items on this branch".into());
    vec![pull, blurb, ask, length, queue, flag]
}

fn sample_workflow() -> Workflow {
    let edge = |from: &str, to: &str, label: &str, branch: Option<&str>| Edge {
        from: from.into(),
        to: to.into(),
        label: label.into(),
        branch: branch.map(str::to_string),
    };
    Workflow {
        title: "Weekly newsletter drafts".into(),
        path: vec!["Team / Editorial".into(), "Weekly newsletter drafts".into()],
        status: WorkflowStatus::NeedsYou,
        steps: sample_steps(),
        groups: vec![
            Group {
                name: "Read".into(),
                tone: GroupTone::One,
            },
            Group {
                name: "Draft".into(),
                tone: GroupTone::Two,
            },
            Group {
                name: "Check".into(),
                tone: GroupTone::Three,
            },
            Group {
                name: "Queue".into(),
                tone: GroupTone::Four,
            },
        ],
        edges: vec![
            edge("pull", "blurb", "6 pitches", None),
            edge("blurb", "length", "4 with a headline", None),
            edge("blurb", "ask", "2 without", Some("No headline")),
            edge("length", "queue", "3 passed", None),
            edge("length", "flag", "1 failed", Some("Failed checks")),
        ],
    }
}

fn sample_run(mode: RunMode, started_at_ms: u64) -> Run {
    let result = |key: &str, state: StepState, items: (u32, u32)| StepResult {
        step_key: key.into(),
        state,
        items_in: items.0,
        items_out: items.1,
        duration_ms: None,
    };
    Run {
        mode,
        started_at_ms,
        state: RunState::Passed,
        results: vec![
            result("pull", StepState::Done, (0, 6)),
            result("blurb", StepState::Done, (6, 4)),
            result("ask", StepState::Done, (2, 2)),
            result("length", StepState::Done, (4, 3)),
            result("queue", StepState::Done, (3, 3)),
            result("flag", StepState::Skipped, (0, 0)),
        ],
    }
}

fn sample_logs() -> Vec<LogRow> {
    let row = |key: &str, title: &str, group: &str, ms: Option<u64>| LogRow {
        step_key: key.into(),
        title: title.into(),
        group: group.into(),
        duration_ms: ms,
    };
    vec![
        row("pull", "Pull pitches", "Read", Some(640)),
        row("blurb", "Write blurb", "Draft", Some(3_900)),
        row("ask", "Ask for a headline", "Draft", Some(1_200)),
        row("length", "Length check", "Check", Some(210)),
        row("queue", "Write to send list", "Queue", Some(1_100)),
        row("flag", "Flag for editor", "Check", None),
    ]
}

fn sample_sheets() -> Vec<Sheet> {
    vec![Sheet {
        name: "Story pitches".into(),
        at_label: "Read before Pull pitches".into(),
        table: table(&["pitch", "headline"], &[&["Harbour rents", "Rents up"]]),
    }]
}

fn sample_question() -> Question {
    Question {
        block_id: "live-test".into(),
        text: "Run a live test on Story pitches?".into(),
        note: Some("Overwrites status and send date on 3 rows".into()),
        action_list: vec![
            QuestionAction {
                action_id: "run-live".into(),
                label: "Run live test".into(),
                run: Some(RunMode::Live),
            },
            QuestionAction {
                action_id: "not-yet".into(),
                label: "Not yet".into(),
                run: None,
            },
        ],
        answered: None,
    }
}

fn sample_messages() -> Vec<ChatMessage> {
    vec![
        ChatMessage {
            id: "a1".into(),
            speaker: Speaker::Assistant,
            body: MessageBody::Text("Built: 6 steps. I will test with sample rows first.".into()),
        },
        ChatMessage {
            id: "a2".into(),
            speaker: Speaker::Assistant,
            body: MessageBody::SheetCard {
                sheet_name: "Story pitches".into(),
                caption: "Rows read before the first step".into(),
            },
        },
        ChatMessage {
            id: "a3".into(),
            speaker: Speaker::Assistant,
            body: MessageBody::Text("Test passed. Sample rows only.".into()),
        },
    ]
}

fn sample_chats() -> Vec<Chat> {
    vec![
        Chat {
            id: "c1".into(),
            title: "Newsletter drafts".into(),
            scope: "Editorial".into(),
            state: ChatState::NeedsYou,
        },
        Chat {
            id: "c2".into(),
            title: "Pitch sorting".into(),
            scope: "Editorial".into(),
            state: ChatState::Done,
        },
    ]
}

fn rest_app() -> Element {
    rsx! {
        ChatBuiltWorkflowStudio {
            prompt: "Every Friday, turn the pitches in my Story pitches sheet into newsletter blurbs and queue them for the send list.",
            chats: sample_chats(),
            workspace: "Editorial",
            assistant_name: "Studio",
            initials: "DD",
            workflow: sample_workflow(),
            runs: vec![sample_run(RunMode::Sample, 1_000)],
            logs: sample_logs(),
            sheets: sample_sheets(),
            messages: sample_messages(),
            question: Some(sample_question()),
        }
    }
}

fn loading_app() -> Element {
    rsx! {
        ChatBuiltWorkflowStudio { loading: true }
    }
}

fn empty_app() -> Element {
    rsx! {
        ChatBuiltWorkflowStudio { empty: true }
    }
}

fn ready_app() -> Element {
    rsx! {
        ChatBuiltWorkflowStudio {
            workflow: sample_workflow(),
            logs: sample_logs(),
            sheets: sample_sheets(),
        }
    }
}

fn building_app() -> Element {
    rsx! {
        ChatBuiltWorkflowStudio {
            building: true,
            workflow: sample_workflow(),
            messages: sample_messages(),
        }
    }
}

fn live_app() -> Element {
    rsx! {
        ChatBuiltWorkflowStudio {
            workflow: sample_workflow(),
            runs: vec![sample_run(RunMode::Live, 2_000)],
            logs: sample_logs(),
            sheets: sample_sheets(),
        }
    }
}

#[test]
fn rest_state_draws_six_steps_with_a_dashed_skipped_branch() {
    let html = render(rest_app);
    assert_eq!(count_of(&html, "class=\"kit-wbs__step\""), 6);
    assert_eq!(count_of(&html, "data-state=\"skipped\""), 1);
    assert!(html.contains("Skipped: no items on this branch"));
    assert!(html.contains("aria-label=\"Steps of Weekly newsletter drafts\""));
}

#[test]
fn rest_state_shows_the_group_tags_of_the_workflow_in_order() {
    let html = render(rest_app);
    for tag in ["Read", "Draft", "Check", "Queue"] {
        assert!(html.contains("kit-wbs__group-tag"), "{tag}");
        assert!(html.contains(&format!(">{tag}<")), "{tag}");
    }
}

#[test]
fn rest_state_question_has_exactly_two_answer_buttons_and_shares_the_status_wording() {
    let html = render(rest_app);
    assert_eq!(count_of(&html, "class=\"kit-wbs__answer\""), 2);
    assert!(html.contains("Run live test"));
    assert!(html.contains("Not yet"));
    assert!(html.contains("Needs you"));
    assert!(count_of(&html, "Run a live test on Story pitches?") >= 2);
}

#[test]
fn rest_state_logs_open_on_the_write_to_send_list_row_with_the_output_tab_active() {
    let html = render(rest_app);
    assert!(log_row_pressed(&html, "Write to send list"));
    assert!(!log_row_pressed(&html, "Pull pitches"));
    let at = html.find("aria-selected=\"true\"").expect("a selected tab");
    let tail = &html[at..];
    let output = tail.find("Output (").expect("the output tab");
    assert!(tail.find("Input (").is_none_or(|input| output < input));
    assert!(html.contains("Sample data"));
    assert!(html.contains("Sample test passed. 5 of 5 steps done."));
}

#[test]
fn rest_state_has_no_loading_placeholders_and_no_running_step() {
    let html = render(rest_app);
    assert!(!html.contains("aria-busy=\"true\""));
    assert!(!html.contains("data-state=\"running\""));
}

#[test]
fn loading_state_shows_placeholders_and_keeps_the_composer() {
    let html = render(loading_app);
    assert!(html.contains("aria-busy=\"true\""));
    assert_eq!(count_of(&html, "kit-wbs__ph"), 3);
    assert!(html.contains("class=\"kit-wbs__input\""));
    assert_eq!(count_of(&html, "class=\"kit-wbs__step\""), 0);
}

#[test]
fn empty_state_invites_a_first_prompt_and_has_no_log_rows() {
    let html = render(empty_app);
    assert!(html.contains("Describe the automation you want"));
    assert!(html.contains("Describe the automation in the chat"));
    assert_eq!(count_of(&html, "class=\"kit-wbs__log-row\""), 0);
}

#[test]
fn ready_state_says_the_next_run_uses_sample_rows() {
    let html = render(ready_app);
    assert!(html.contains("The next test run uses sample rows."));
    assert_eq!(count_of(&html, "class=\"kit-wbs__log-row\""), 6);
}

#[test]
fn building_state_marks_steps_to_drop_in_and_splits_the_reply_into_words() {
    let html = render(building_app);
    assert_eq!(count_of(&html, "data-building=\"true\""), 6 + 5);
    assert!(html.contains("kit-wbs__word"));
}

#[test]
fn a_live_run_names_its_real_source_in_the_logs_tag() {
    let html = render(live_app);
    assert!(html.contains("Live: Story pitches"));
}

#[test]
fn layout_puts_a_branch_on_the_row_below_its_source() {
    let steps = sample_steps();
    let cells = layout_cells(&steps, &sample_workflow().edges);
    assert_eq!(cells[0], (0, 0));
    assert_eq!(cells[1], (1, 0));
    assert_eq!(cells[2], (2, 1));
    assert_eq!(cells[3], (2, 0));
    assert_eq!(cells[4], (3, 0));
    assert_eq!(cells[5], (3, 1));
    assert_eq!(origin_of(cells[2]).1 - origin_of(cells[3]).1, 152.0);
}

#[test]
fn group_tags_mark_only_the_first_step_of_each_group_in_drawn_order() {
    let steps = sample_steps();
    let cells = layout_cells(&steps, &sample_workflow().edges);
    assert_eq!(
        group_heads(&steps, &cells),
        vec![true, true, false, true, true, false]
    );
}

#[test]
fn world_size_covers_every_card_with_a_margin() {
    let cells = vec![(0usize, 0usize), (3, 1)];
    let (width, height) = world_size(&cells);
    let (x, y) = origin_of((3, 1));
    assert!(width >= x + 200.0 + 56.0);
    assert!(height >= y + 96.0 + 56.0);
    assert_eq!(world_size(&[]), (0.0, 0.0));
}

#[test]
fn arrow_down_from_the_flow_reaches_the_branch_below() {
    let steps = sample_steps();
    let cells = layout_cells(&steps, &sample_workflow().edges);
    let centres: Vec<(f64, f64)> = cells
        .iter()
        .map(|&cell| {
            let (x, y) = origin_of(cell);
            (x + 100.0, y + 48.0)
        })
        .collect();
    assert_eq!(nearest_step(&centres, 1, Dir::Down), Some(2));
    assert_eq!(nearest_step(&centres, 0, Dir::Right), Some(1));
    assert_eq!(nearest_step(&centres, 1, Dir::Left), Some(0));
    assert_eq!(nearest_step(&centres, 0, Dir::Left), None);
    assert_eq!(nearest_step(&centres, 0, Dir::Up), None);
}

#[test]
fn step_names_read_state_items_and_duration_in_words() {
    let steps = sample_steps();
    assert_eq!(
        step_name(&steps[4], format_duration_default),
        "Write to send list, Done, three items, 1.1 s"
    );
    assert_eq!(
        step_name(&steps[5], format_duration_default),
        "Flag for editor, Skipped, no items on this branch"
    );
    assert_eq!(
        step_name(&steps[2], format_duration_default),
        "Ask for a headline, Done, two items, 1.2 s"
    );
}

#[test]
fn durations_read_in_milliseconds_seconds_then_minutes() {
    assert_eq!(format_duration_default(450), "450 ms");
    assert_eq!(format_duration_default(1_100), "1.1 s");
    assert_eq!(format_duration_default(65_000), "1 min 5 s");
}

#[test]
fn counts_up_to_ten_are_words_and_larger_counts_are_digits() {
    assert_eq!(count_words(2), "two");
    assert_eq!(count_words(10), "ten");
    assert_eq!(count_words(12), "12");
}

#[test]
fn the_default_selected_step_is_the_last_one_that_finished() {
    assert_eq!(default_selected(&sample_steps()), Some(4));
    assert_eq!(default_selected(&[]), None);
}

#[test]
fn run_summary_counts_only_steps_that_ran() {
    let steps = sample_steps();
    assert_eq!(
        run_summary(&sample_run(RunMode::Sample, 1), &steps),
        "Sample test passed. 5 of 5 steps done."
    );
    let failed = Run {
        mode: RunMode::Live,
        started_at_ms: 3,
        state: RunState::Failed,
        results: vec![StepResult {
            step_key: "length".into(),
            state: StepState::Failed,
            items_in: 4,
            items_out: 0,
            duration_ms: None,
        }],
    };
    assert_eq!(
        run_summary(&failed, &steps),
        "Live test failed: Length check failed."
    );
}

#[test]
fn log_rows_open_a_group_only_when_the_group_changes() {
    assert_eq!(
        log_heads(&sample_logs()),
        vec![true, true, false, true, true, true]
    );
}

#[test]
fn fit_zoom_never_enlarges_past_full_size_or_shrinks_past_the_floor() {
    assert_eq!(fit_zoom((1000.0, 500.0), (500.0, 500.0)), 0.5);
    assert_eq!(fit_zoom((100.0, 100.0), (800.0, 800.0)), 1.0);
    assert_eq!(fit_zoom((5000.0, 100.0), (500.0, 500.0)), 0.4);
    assert_eq!(fit_zoom((100.0, 100.0), (0.0, 0.0)), 1.0);
}

#[test]
fn zoom_steps_are_exact_to_the_hundredth_and_held_within_bounds() {
    assert_eq!(zoom_by(1.0, -0.1), 0.9);
    assert_eq!(zoom_by(0.4, -0.1), 0.4);
    assert_eq!(zoom_by(1.0, 0.1), 1.0);
}

#[test]
fn a_centred_pan_puts_the_point_in_the_middle_of_the_board() {
    let (pan_x, pan_y) = centred_pan((300.0, 200.0), 1.0, (800.0, 600.0));
    assert_eq!((pan_x, pan_y), (100.0, 100.0));
}

#[test]
fn a_card_is_visible_only_when_it_fits_the_board_under_the_view() {
    let board = (800.0, 600.0);
    let view = View {
        pan_x: 0.0,
        pan_y: 0.0,
        zoom: 1.0,
    };
    assert!(card_visible(view, (0.0, 0.0), board));
    assert!(!card_visible(view, (700.0, 0.0), board));
}

#[test]
fn pane_drags_clamp_to_their_bounds_and_the_logs_grow_upward() {
    assert_eq!(resize_value(360.0, 500.0, 1.0, 280.0, 560.0), 560.0);
    assert_eq!(resize_value(360.0, -500.0, 1.0, 280.0, 560.0), 280.0);
    assert_eq!(resize_value(240.0, -100.0, -1.0, 44.0, 640.0), 340.0);
}

#[test]
fn pane_keys_step_and_jump_to_the_bounds() {
    assert_eq!(key_target(Pane::Logs, &Key::ArrowUp, 240.0), Some(256.0));
    assert_eq!(key_target(Pane::Logs, &Key::ArrowDown, 240.0), Some(224.0));
    assert_eq!(key_target(Pane::Chat, &Key::Home, 360.0), Some(280.0));
    assert_eq!(key_target(Pane::Chat, &Key::End, 360.0), Some(560.0));
    assert_eq!(key_target(Pane::Chat, &Key::Enter, 360.0), None);
}

#[test]
fn a_slash_opens_the_commands_that_start_with_the_word_typed() {
    let all = commands_for("/");
    assert_eq!(all.len(), 3);
    let test = commands_for("/te");
    assert_eq!(test.len(), 1);
    assert_eq!(test[0].2, SlashCommand::Test);
    assert!(commands_for("hello").is_empty());
}

#[test]
fn chat_search_matches_titles_ignoring_case() {
    let chats = sample_chats();
    assert_eq!(filter_chats(&chats, "NEWS").len(), 1);
    assert_eq!(filter_chats(&chats, "  ").len(), 2);
}

#[test]
fn the_pane_bounds_keep_the_chat_between_its_limits() {
    assert_eq!(Pane::Chat.bounds(), (280.0, 560.0, 360.0));
    assert_eq!(Pane::Logs.bounds().0, 44.0);
}
