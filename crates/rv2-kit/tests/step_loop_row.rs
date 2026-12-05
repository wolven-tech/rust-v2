use dioxus::prelude::*;
use rv2_kit::agents::step_loop_row::{
    Artifact, ArtifactKind, Focus, Loop, RowLayout, Step, StepLoopRow, StepStatus,
    default_duration, default_iteration, drawn_loops, format_tokens, lit_for, move_step,
    returns_to, row_layout, run_state_key, run_word,
};

const CSS: &str = include_str!("../assets/step-loop-row.css");

fn render(app: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn step(key: &str, label: &str, status: StepStatus) -> Step {
    Step::new(key, label, status)
}

fn run_loop(from: &str, to: &str, count: u32, label: &str) -> Loop {
    Loop {
        loop_key: None,
        from_step: from.into(),
        to_step: to.into(),
        count,
        label: Some(label.into()),
        reasons: Vec::new(),
    }
}

/// The spec's demo run: Draft, Implement, Verify (failed), Peer review (running),
/// Scan (queued).
fn demo_steps() -> Vec<Step> {
    let mut draft = step("draft", "Draft", StepStatus::Done);
    draft.summary = "Outlining the change set".into();
    let mut implement = step("implement", "Implement", StepStatus::Done);
    implement.summary = "Applied the migration and config changes".into();
    implement.elapsed_ms = Some(192_000);
    implement.tokens = Some(48_000);
    let mut verify = step("verify", "Verify", StepStatus::Failed);
    verify.summary = "Two integration checks failed".into();
    verify.elapsed_ms = Some(74_000);
    verify.tokens = Some(1_200_000);
    let mut review = step("review", "Peer review", StepStatus::Running);
    review.summary = "Reading the migration against the config keys".into();
    review.elapsed_ms = Some(41_000);
    review.progress = Some(0.4);
    review.agent.name = Some("Reviewer".into());
    review.model.name = "Forge 2".into();
    let scan = step("scan", "Scan", StepStatus::Queued);
    vec![draft, implement, verify, review, scan]
}

fn demo_loops() -> Vec<Loop> {
    let mut checks = run_loop("verify", "implement", 2, "checks failed");
    checks.reasons = vec![
        "Migration order broke a test".into(),
        "Timeout in the staging probe".into(),
    ];
    let mut changes = run_loop("review", "implement", 1, "changes requested");
    changes.reasons = vec!["Config key naming".into()];
    let vulnerability = run_loop("scan", "implement", 0, "vulnerability");
    vec![checks, changes, vulnerability]
}

fn screenshot(key: &str, title: &str, step_key: &str) -> Artifact {
    Artifact {
        artifact_key: key.into(),
        title: title.into(),
        kind: ArtifactKind::Screenshot,
        step_key: Some(step_key.into()),
        status: Some("pending".into()),
        source: None,
        lines: Vec::new(),
        meta: None,
        source_logo: None,
    }
}

fn demo_artifacts() -> Vec<Artifact> {
    let phone = screenshot("phone", "Checkout screenshot, phone width", "verify");
    let desktop = screenshot("desktop", "Checkout screenshot, desktop width", "verify");
    let log = Artifact {
        artifact_key: "build".into(),
        title: "Build log".into(),
        kind: ArtifactKind::Log,
        step_key: Some("implement".into()),
        status: None,
        source: None,
        lines: vec!["$ build --release".into(), "finished".into()],
        meta: None,
        source_logo: None,
    };
    let scan = Artifact {
        artifact_key: "scan".into(),
        title: "Dependency scan".into(),
        kind: ArtifactKind::Log,
        step_key: Some("scan".into()),
        status: Some("pending".into()),
        source: None,
        lines: Vec::new(),
        meta: None,
        source_logo: None,
    };
    vec![phone, desktop, log, scan]
}

fn demo_at_rest() -> Element {
    rsx! {
        StepLoopRow {
            steps: demo_steps(),
            loops: demo_loops(),
            artifacts: demo_artifacts(),
            subtitle: "Release candidate · release/2.4",
        }
    }
}

fn empty_run() -> Element {
    rsx! {
        StepLoopRow {
            steps: Vec::new(),
            loops: demo_loops(),
            artifacts: demo_artifacts(),
        }
    }
}

/// Counts step cards in `state` only: the header's run status carries `data-state` too.
fn step_state_count(html: &str, state: &str) -> usize {
    html.split("<button")
        .filter(|button| {
            button.contains("class=\"kit-slr__step\"")
                && button.contains(&format!("data-state=\"{state}\""))
        })
        .count()
}

#[test]
fn demo_at_rest_reads_running_peer_review_and_iteration_three() {
    let html = render(demo_at_rest);
    assert!(html.contains("Running · Peer review"));
    assert!(html.contains("Iteration 3"));
    assert_eq!(html.matches("class=\"kit-slr__step\"").count(), 5);
    assert_eq!(step_state_count(&html, "failed"), 1);
    assert_eq!(step_state_count(&html, "running"), 1);
    assert_eq!(step_state_count(&html, "queued"), 1);
}

#[test]
fn demo_draws_three_loop_bubbles_one_dashed_and_four_artifact_tiles() {
    let html = render(demo_at_rest);
    assert_eq!(html.matches("class=\"kit-slr__count\"").count(), 3);
    assert_eq!(html.matches("data-count-zero=\"true\"").count(), 1);
    assert_eq!(html.matches("data-taken=\"true\"").count(), 2);
    assert_eq!(html.matches("class=\"kit-slr__tile\"").count(), 4);
}

#[test]
fn bubble_name_states_trigger_route_and_count() {
    let html = render(demo_at_rest);
    assert!(html.contains("checks failed: Verify back to Implement, 2 times"));
    assert!(html.contains("vulnerability: Scan back to Implement, 0 times"));
}

#[test]
fn step_name_carries_position_and_status_word() {
    let html = render(demo_at_rest);
    assert!(html.contains("Verify, step 3 of 5, Failed"));
    assert!(html.contains("Scan, step 5 of 5, Queued"));
}

#[test]
fn queued_step_names_no_elapsed_time() {
    let html = render(demo_at_rest);
    let scan_name = html
        .split("aria-label=\"")
        .find(|part| part.starts_with("Scan, step 5 of 5"))
        .and_then(|part| part.split('"').next())
        .unwrap_or_default();
    assert!(!scan_name.is_empty());
    assert!(!scan_name.contains("elapsed"));
    assert!(!scan_name.contains("tokens"));
}

#[test]
fn empty_run_shows_header_and_no_arcs_or_tiles() {
    let html = render(empty_run);
    assert!(html.contains("No steps"));
    assert!(!html.contains("class=\"kit-slr__count\""));
    assert!(!html.contains("class=\"kit-slr__tile\""));
}

#[test]
fn no_card_is_open_at_rest() {
    let html = render(demo_at_rest);
    assert!(!html.contains("role=\"dialog\""));
    assert!(!html.contains("kit-slr__scrim"));
}

#[test]
fn run_word_names_running_step_then_failed_then_done() {
    let mut steps = demo_steps();
    assert_eq!(run_word(&steps), "Running · Peer review");
    assert_eq!(run_state_key(&steps), "running");
    steps[3].status = StepStatus::Done;
    assert_eq!(run_word(&steps), "Failed");
    assert_eq!(run_state_key(&steps), "failed");
    for s in steps.iter_mut() {
        s.status = StepStatus::Done;
    }
    assert_eq!(run_word(&steps), "Done");
    assert_eq!(run_state_key(&steps), "done");
    assert_eq!(run_word(&[]), "No steps");
}

#[test]
fn loop_forward_or_missing_is_not_drawn() {
    let steps = demo_steps();
    let forward = run_loop("draft", "verify", 1, "forward");
    let missing = run_loop("verify", "deploy", 1, "missing");
    let back = run_loop("verify", "implement", 2, "back");
    let drawn = drawn_loops(&steps, &[forward, missing, back]);
    assert_eq!(drawn.len(), 1);
    assert_eq!((drawn[0].from, drawn[0].to), (2, 1));
    assert_eq!(drawn[0].key, "verify>implement");
}

#[test]
fn self_loop_is_drawn_and_repeated_keys_resolve_to_the_first() {
    let mut steps = demo_steps();
    steps.push(step("verify", "Second verify", StepStatus::Queued));
    let drawn = drawn_loops(&steps, &[run_loop("verify", "verify", 1, "again")]);
    assert_eq!(drawn.len(), 1);
    assert_eq!((drawn[0].from, drawn[0].to), (2, 2));
}

#[test]
fn iteration_and_returns_follow_drawn_routes() {
    let steps = demo_steps();
    let drawn = drawn_loops(&steps, &demo_loops());
    assert_eq!(default_iteration(&drawn), 3);
    assert_eq!(returns_to(&drawn, "implement"), 3);
    assert_eq!(returns_to(&drawn, "scan"), 0);
}

#[test]
fn route_line_for_scan_is_scan_to_implement() {
    let steps = demo_steps();
    let drawn = drawn_loops(&steps, &demo_loops());
    assert_eq!(
        rv2_kit::agents::step_loop_row::step_routes(&steps, &drawn, 4).as_deref(),
        Some("Scan → Implement")
    );
}

#[test]
fn token_figures_use_short_notation_with_one_decimal_when_needed() {
    assert_eq!(format_tokens(4_800), "4.8K");
    assert_eq!(format_tokens(48_000), "48K");
    assert_eq!(format_tokens(1_200_000), "1.2M");
    assert_eq!(format_tokens(950), "950");
}

#[test]
fn durations_read_seconds_then_minutes_with_padded_seconds() {
    assert_eq!(default_duration(12_000), "12s");
    assert_eq!(default_duration(125_000), "2m 05s");
}

#[test]
fn narrow_widths_stack_and_wide_widths_keep_the_row() {
    assert_eq!(row_layout(Some(360.0), 5), RowLayout::Stacked);
    assert_eq!(
        row_layout(Some(1000.0), 5),
        RowLayout::Row {
            gap_px: 22.0,
            scale: 1.0
        }
    );
    match row_layout(Some(740.0), 5) {
        RowLayout::Row { gap_px, scale } => {
            assert!((gap_px - 15.0).abs() < 1e-9);
            assert!((scale - 1.0).abs() < 1e-9);
        }
        RowLayout::Stacked => panic!("740px should keep the row"),
    }
    match row_layout(Some(600.0), 5) {
        RowLayout::Row { gap_px, scale } => {
            assert!((gap_px - 8.0).abs() < 1e-9);
            assert!(scale < 1.0 && scale > 0.8);
        }
        RowLayout::Stacked => panic!("600px should keep the row and scale"),
    }
}

#[test]
fn unmeasured_row_renders_at_full_scale() {
    assert_eq!(
        row_layout(None, 5),
        RowLayout::Row {
            gap_px: 22.0,
            scale: 1.0
        }
    );
}

#[test]
fn arrow_keys_move_by_row_or_by_stack() {
    assert_eq!(move_step(5, 1, "ArrowRight", false), Some(2));
    assert_eq!(move_step(5, 4, "ArrowRight", false), Some(4));
    assert_eq!(move_step(5, 0, "ArrowLeft", false), Some(0));
    assert_eq!(move_step(5, 1, "ArrowDown", false), None);
    assert_eq!(move_step(5, 1, "ArrowDown", true), Some(2));
    assert_eq!(move_step(5, 3, "ArrowUp", true), Some(2));
    assert_eq!(move_step(5, 2, "Home", false), Some(0));
    assert_eq!(move_step(5, 2, "End", false), Some(4));
    assert_eq!(move_step(5, 2, "Enter", false), None);
    assert_eq!(move_step(0, 0, "Home", false), None);
}

#[test]
fn step_focus_lights_its_loops_and_artifacts_only() {
    let steps = demo_steps();
    let drawn = drawn_loops(&steps, &demo_loops());
    let artifacts = demo_artifacts();
    let lit = lit_for(&steps, &drawn, &artifacts, Focus::Step(2));
    assert!(lit.steps.iter().all(|on| *on));
    assert_eq!(lit.loops, vec![true, false, false]);
    assert_eq!(lit.artifacts, vec![true, true, false, false]);
}

#[test]
fn loop_focus_lights_its_two_steps_and_fades_the_rest() {
    let steps = demo_steps();
    let drawn = drawn_loops(&steps, &demo_loops());
    let artifacts = demo_artifacts();
    let lit = lit_for(&steps, &drawn, &artifacts, Focus::Loop(0));
    assert_eq!(lit.steps, vec![false, true, true, false, false]);
    assert_eq!(lit.loops, vec![true, false, false]);
    assert!(lit.artifacts.iter().all(|on| !on));
}

#[test]
fn styles_use_only_registers_and_reduce_motion() {
    assert!(
        !CSS.contains('#'),
        "colours must come from --kit-* registers"
    );
    assert!(!CSS.contains("rgb("));
    assert!(!CSS.contains("hsl("));
    assert!(CSS.contains("prefers-reduced-motion: reduce"));
    assert!(CSS.contains("container-type: inline-size"));
    assert!(CSS.contains("@container (max-width: 200px)"));
    assert!(CSS.contains(".kit-slr--stacked .kit-slr__line"));
}
